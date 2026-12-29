//! Lumaero: barra de tarefas Frutiger Aero para Windows.
#![cfg_attr(not(test), windows_subsystem = "windows")]
mod bandeja;
mod barra;
mod efeito;
mod inicio;
mod menu;
mod registro;
mod tarefas;
mod desenho;
mod modelo;
mod previa;
mod tema;
mod win;

use barra::{Alvo, Barra, ALT, CENA, TELA};
use menu::Item;
use tema::{AoAbrir, AoClicar, AoMinimizar, Estilo};
use modelo::{App, Modelo};
use previa::Previa;
use std::{cell::RefCell, path::{Path, PathBuf}, time::{Duration, Instant}};
use tema::{Config, Tema};
use windows::{
    core::{implement, w, Ref, Result, BOOL, PCWSTR, PWSTR},
    Win32::{
        Foundation::*, Graphics::Gdi::*,
        System::{Com::*, LibraryLoader::GetModuleHandleW, Ole::*, SystemInformation::GetLocalTime, SystemServices::MODIFIERKEYS_FLAGS, Threading::CreateMutexW},
        UI::{Accessibility::{SetWinEventHook, HWINEVENTHOOK}, Controls::{Dialogs::*, WM_MOUSELEAVE}, HiDpi::*, Input::KeyboardAndMouse::*, Shell::{DragQueryFileW, HDROP}, WindowsAndMessaging::*},
    },
};

type Imagem = Option<(Vec<u8>, u32, u32)>;
struct Prog { cfg: Config, tema: Tema, modelo: Modelo, barras: Vec<Barra>, previa: Option<Previa>, iniciar: Imagem, hora: (String, String), ciclo: HWND, telas: Vec<(RECT, i32, f32)>, estado: isize, espera: u32 }

/// O que fazer fora do estado do programa, porque o Windows pode chamar a barra de volta no meio.
enum Acao { Nada, Inicio(Option<usize>), Teclas(Option<u8>), Desktop, Abrir(String, Vec<String>), Ativar(isize), Minimizar(isize), Fechar(isize), Bandeja(isize, u32, u32, u32, bool) }
fn executar(a: Acao) {
    if !matches!(a, Acao::Nada | Acao::Inicio(_)) && inicio::aberto() { inicio::fechar() }
    match a {
        Acao::Nada => {}
        Acao::Inicio(i) => {
            let d = com(|p| { if p.barras.is_empty() { return None; } if !p.cfg.inicio { return Some(None); } let i = i.or_else(|| { let mut q = POINT::default(); unsafe { let _ = GetCursorPos(&mut q); } p.barras.iter().position(|b| q.x >= b.monitor.left && q.x < b.monitor.right && q.y >= b.monitor.top && q.y < b.monitor.bottom) }).unwrap_or(0); p.previa = None; let b = &p.barras[i]; Some(Some((b.monitor.left + ((b.m.orbe.x - 6.) * b.e) as i32, b.base - (ALT * b.e) as i32, b.monitor, b.e, p.tema.clone()))) }).flatten();
            match d { Some(Some((x, y, m, e, t))) => inicio::alternar(x, y, m, e, &t), Some(None) => win::tecla_windows(None), None => {} }
        }
        Acao::Teclas(l) => win::tecla_windows(l),
        Acao::Desktop => win::alternar_desktop(),
        Acao::Abrir(p, f) => { win::abrir(p, f); }
        Acao::Ativar(j) => efeito::ativar(j),
        Acao::Bandeja(d, u, m, v, dir) => bandeja::clicar(d, u, m, v, dir),
        Acao::Minimizar(j) => efeito::minimizar(j),
        Acao::Fechar(j) => win::fechar(win::h(j)),
    }
}

thread_local! { static PROG: RefCell<Option<Prog>> = const { RefCell::new(None) }; }
fn com<R>(f: impl FnOnce(&mut Prog) -> R) -> Option<R> { PROG.with(|p| p.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f))) }

fn agora() -> (String, String) { let t = unsafe { GetLocalTime() }; (format!("{:02}:{:02}", t.wHour, t.wMinute), format!("{:02}/{:02}/{}", t.wDay, t.wMonth, t.wYear)) }
fn arq_icone() -> PathBuf { tema::pasta().join("icone-iniciar.img") }

fn janela(classe: PCWSTR, ex: WINDOW_EX_STYLE, dono: Option<HWND>) -> Result<HWND> {
    unsafe { CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | ex, classe, w!("Lumaero"), WS_POPUP, 0, 0, 1, 1, dono, None, Some(GetModuleHandleW(None)?.into()), None) }
}

fn monitores() -> Vec<(RECT, i32, f32)> {
    unsafe extern "system" fn cada(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() }; let (mut x, mut y) = (96, 96); let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        if GetMonitorInfoW(m, &mut i).as_bool() { (*(l.0 as *mut Vec<(RECT, i32, f32)>)).push((i.rcMonitor, i.rcWork.bottom, x as f32 / 96.)) } TRUE
    }
    let mut v: Vec<(RECT, i32, f32)> = vec![]; unsafe { let _ = EnumDisplayMonitors(None, None, Some(cada), LPARAM(&mut v as *mut _ as isize)); } v
}

impl Prog {
    fn novo(ciclo: HWND) -> Prog {
        let cfg = Config::ler(); let ts = Tema::todos(); let tema = ts.iter().find(|t| t.nome == cfg.tema).unwrap_or(&ts[0]).clone();
        let mut p = Prog { cfg, tema, modelo: Modelo::novo(), barras: vec![], previa: None, iniciar: win::imagem(&arq_icone()).ok(), hora: agora(), ciclo, telas: vec![], estado: win::estado_da_barra(), espera: 0 }; p.modelo.atualizar(&p.hora.0); p
    }
    /// Fecha as nossas janelas e devolve a barra do Windows.
    fn desligar(&mut self) { self.desmontar(); inicio::tecla(false, self.ciclo); bandeja::desligar(); self.modelo.atualizar_bandeja(); win::devolver_barra_do_windows(self.estado) }
    /// Monitores e onde fica a base da barra em cada um.
    fn medir_telas(&self) -> Vec<(RECT, i32, f32)> { let k = self.cfg.escala(); monitores().into_iter().map(|(m, util, e)| (m, if self.cfg.substituir { m.bottom } else { util }, e * k)).collect() }
    fn desmontar(&mut self) {
        self.previa = None;
        for b in self.barras.drain(..) { unsafe { win::liberar(b.hwnd); let _ = RevokeDragDrop(b.hwnd); for j in [b.hwnd, b.cena, b.vidros[1], b.vidros[0]] { let _ = DestroyWindow(j); } } }
    }
    fn montar(&mut self) {
        self.desmontar(); if self.cfg.substituir { bandeja::ligar(self.ciclo); win::esconder_barra_do_windows() } else { bandeja::desligar(); win::devolver_barra_do_windows(self.estado) } self.modelo.atualizar_bandeja();
        self.telas = self.medir_telas(); inicio::tecla(self.cfg.inicio, self.ciclo);
        for (m, base, e) in self.telas.clone() {
            let r = (|| -> Result<Barra> {
                let v0 = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT, None)?; let v1 = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT, Some(v0))?; let ce = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT | WS_EX_LAYERED, Some(v1))?; let hw = janela(w!("LumaeroBarra"), WS_EX_LAYERED, Some(ce))?;
                let mut b = Barra::nova(hw, [v0, v1], m, base, e)?; b.cena = ce; b.icone_iniciar(&self.iniciar); b.aplicar_tema(&self.tema, self.cfg.cristal);
                let alvo: IDropTarget = Solto(hw).into(); unsafe { RegisterDragDrop(hw, &alvo)?; } if self.cfg.substituir { win::reservar(hw, RECT { top: base - (ALT * e) as i32, ..m }) } Ok(b)
            })();
            if let Ok(mut b) = r { b.pintar(&self.modelo, &self.tema, &self.cfg, &self.hora, false, false); unsafe { let _ = ShowWindow(b.hwnd, SW_SHOWNOACTIVATE); } self.barras.push(b) }
        }
    }
    fn i(&self, hw: HWND) -> Option<usize> { self.barras.iter().position(|b| b.hwnd == hw) }
    fn pintar(&mut self, i: usize) { self.pintar_parte(i, false) }
    fn pintar_parte(&mut self, i: usize, parte: bool) { let pv = self.previa.is_some(); self.barras[i].pintar(&self.modelo, &self.tema, &self.cfg, &self.hora, pv, parte) }
    fn fechar_previa(&mut self) { if let Some(v) = &mut self.previa { v.fechar() } }
    fn mudou(&mut self) { self.cfg.salvar(); for i in 0..self.barras.len() { self.barras[i].aplicar_tema(&self.tema, self.cfg.cristal); self.pintar(i) } }

    fn meio_segundo(&mut self) {
        if self.cfg.substituir { win::esconder_barra_do_windows(); bandeja::cuidar() } // o Windows tenta mostrar de novo
        self.espera += 1; if self.cfg.substituir && self.espera % 4 == 0 { self.garantir_espaco() }
        let antes = self.modelo.ativa; self.hora = agora(); let m = self.modelo.atualizar(&self.hora.0); if self.modelo.ativa != antes { for b in &self.barras { for j in [b.vidros[0], b.vidros[1], b.cena, b.hwnd] { win::por_cima(j) } } } let desliza = self.modelo.deslizando();
        for i in 0..self.barras.len() {
            let cheia = win::tela_cheia(&self.barras[i].monitor); let virou = cheia != self.barras[i].oculta;
            if virou { self.barras[i].esconder(cheia); if cheia { self.previa = None } } if m || virou { if desliza { self.barras[i].acordar() } self.pintar(i) }
        }
    }
    /// So redesenha quando muda algo que aparece: ha programas que atualizam o icone o tempo todo.
    fn bandeja_mudou(&mut self) {
        let ver = |m: &Modelo| (m.seta, m.aberta, m.band.iter().map(|i| i.chave).collect::<Vec<_>>()); let antes = ver(&self.modelo); self.modelo.atualizar_bandeja(); let depois = ver(&self.modelo); if antes == depois { return; }
        for i in 0..self.barras.len() { self.pintar(i); if antes.2.len() != depois.2.len() || antes.0 != depois.0 { self.barras[i].acordar() } }
    }
    /// Guarda onde esta o icone, para a janela ser sugada para ele.
    fn mirar(&self, i: usize, n: usize) {
        let b = &self.barras[i]; if let Some(c) = b.m.cel.get(n) { let x = |v: f32| b.monitor.left + (v * b.e) as i32; let meio = c.x + c.w / 2.; efeito::DESTINO.set(Some(efeito::Destino { icone: RECT { left: x(meio - 14.), top: b.base - ((ALT - 2.) * b.e) as i32, right: x(meio + 14.), bottom: b.base }, monitor: b.monitor, tipo: self.cfg.ao_minimizar.no(self.tema.estilo) })) }
    }
    /// O mesmo, para uma janela minimizada pelo botao dela.
    fn mirar_janela(&self, j: isize) -> bool {
        let Some(n) = self.modelo.apps.iter().position(|a| a.janelas.contains(&j)) else { return false }; let Some(m) = win::lugar_real(win::h(j)).map(|r| win::monitor_de(&r).0) else { return false };
        let Some(i) = self.barras.iter().position(|b| b.monitor == m && !b.oculta) else { return false }; self.mirar(i, n); true
    }
    /// Confere se o Windows guardou o espaco da barra em cada monitor.
    fn garantir_espaco(&self) {
        for (m, util, _) in monitores() { if let Some(b) = self.barras.iter().find(|b| b.monitor == m) { let topo = b.base - (ALT * b.e) as i32; if util > topo { win::liberar(b.hwnd); win::reservar(b.hwnd, RECT { top: topo, ..m }) } } }
    }
    fn quadro(&mut self, i: usize) {
        let abre = match self.barras[i].sobre { Alvo::App(a) => !menu::aberto() && self.barras[i].dentro && self.previa.as_ref().is_none_or(Previa::saindo) && self.barras[i].parado.is_some() && self.modelo.apps.get(a).is_some_and(|a| !a.janelas.is_empty()), _ => false };
        if abre && self.barras[i].parado.is_some_and(|t| t.elapsed() > Duration::from_millis(380)) { self.abrir_previa(i) }
        let desliza = self.modelo.deslizando(); if !desliza { self.modelo.limpar() } if self.barras[i].pulando().is_some_and(|n| self.modelo.apps.get(n).is_none_or(|a| !a.janelas.is_empty())) { self.barras[i].pousar() }
        if !self.barras[i].passo(abre || desliza) { self.barras[i].dormir() } self.pintar_parte(i, true);
    }
    fn abrir_previa(&mut self, i: usize) {
        if menu::aberto() { self.barras[i].parado = None; return; } // a miniatura cobriria o menu e roubaria o clique
        self.barras[i].parado = None; let b = &self.barras[i]; let Alvo::App(n) = b.sobre else { return }; self.mirar(i, n);
        if self.previa.as_ref().zip(self.modelo.apps.get(n)).is_some_and(|(v, a)| !v.saindo() && !v.janelas.is_empty() && a.janelas.starts_with(&v.janelas)) { return; }
        // a mesma janela desliza para o app novo, se for no mesmo monitor
        let velha = self.previa.take().map(Previa::passar_adiante).filter(|(h, r)| { let ok = win::monitor_de(r).0 == b.monitor; if !ok { unsafe { let _ = DestroyWindow(*h); } } ok }); let (Some(a), Some(c)) = (self.modelo.apps.get(n), b.m.cel.get(n)) else { return };
        let topo = b.base - (ALT * b.e) as i32; let x = |v: f32| b.monitor.left + (v * b.e) as i32; let org = RECT { left: x(c.x), top: topo, right: x(c.dir()), bottom: b.base };
        self.previa = match velha { Some((hw, r)) => Previa::nova(hw, a, &self.tema, org, b.monitor, b.e, Some(r)), None => janela(w!("LumaeroPrevia"), WINDOW_EX_STYLE(0), None).and_then(|hw| { let alvo: IDropTarget = Solto(hw).into(); unsafe { let _ = RegisterDragDrop(hw, &alvo); } Previa::nova(hw, a, &self.tema, org, b.monitor, b.e, None) }) }.ok();
    }
    fn mexer(&mut self, i: usize, x: i32) {
        let e = self.barras[i].e; if self.barras[i].mexer(x as f32 / e, &self.tema) {
            let tem = matches!(self.barras[i].sobre, Alvo::App(n) if self.modelo.apps.get(n).is_some_and(|a| !a.janelas.is_empty()));
            if tem && self.previa.as_ref().is_some_and(|v| !v.saindo()) { self.abrir_previa(i) } else { self.fechar_previa(); self.barras[i].parado = Some(Instant::now()) }
        }
    }
    fn soltar_botao(&mut self, i: usize, x: i32, meio: bool) -> Acao {
        self.barras[i].largar(); let alvo = self.barras[i].alvo(x as f32 / self.barras[i].e, &self.tema); if !matches!(alvo, Alvo::App(n) if !meio && self.modelo.apps[n].janelas.len() > 1) { self.fechar_previa() } if let Alvo::App(n) = alvo { self.mirar(i, n) } let b = &mut self.barras[i]; b.parado = None;
        match alvo {
            Alvo::Seta => { self.modelo.aberta ^= true; self.bandeja_mudou(); Acao::Nada }
            Alvo::Bandeja(n) => self.icone_bandeja(n, false),
            Alvo::Iniciar if !meio => Acao::Inicio(Some(i)), Alvo::Sistema if !meio => Acao::Teclas(Some(b'A')), Alvo::Relogio if !meio => Acao::Teclas(Some(b'N')), Alvo::Desktop if !meio => Acao::Desktop,
            Alvo::App(n) => {
                let a = &self.modelo.apps[n];
                if a.janelas.is_empty() || meio { b.clicar(alvo, true); if self.cfg.ao_abrir.no(self.tema.estilo) == AoAbrir::Mac { b.pular_ate_abrir() } return Acao::Abrir(a.alvo(), vec![]); }
                if a.janelas.len() > 1 { b.sobre = alvo; self.abrir_previa(i); return Acao::Nada; }
                if a.janelas[0] == unsafe { GetForegroundWindow() }.0 as isize { Acao::Minimizar(a.janelas[0]) } else { Acao::Ativar(a.janelas[0]) }
            }
            _ => Acao::Nada,
        }
    }
    fn icone_bandeja(&self, n: usize, direito: bool) -> Acao { self.modelo.band.get(n).map_or(Acao::Nada, |i| Acao::Bandeja(i.dono, i.uid, i.msg, i.versao, direito)) }
    /// Arquivo passando por cima: devolve (pode soltar aqui, o que fazer agora).
    fn arrastar(&mut self, i: usize, x: i32, arquivos: bool) -> (bool, Acao) {
        let (e, esq) = (self.barras[i].e, self.barras[i].monitor.left); let trocou = self.barras[i].mexer((x - esq) as f32 / e, &self.tema); self.barras[i].parado = None;
        if trocou || self.barras[i].arrasto.is_none() { self.fechar_previa(); self.barras[i].arrasto = Some((Instant::now(), false)) }
        let alvo = self.barras[i].sobre; let app = if let Alvo::App(n) = alvo { self.modelo.apps.get(n) } else { None }; let aceita = arquivos && app.is_some_and(|a| a.aceita_arquivo()); let js = app.map(|a| a.janelas.clone()).unwrap_or_default();
        // parou em cima: traz a janela para a frente ou mostra a area de trabalho, para soltar la dentro
        let mut acao = Acao::Nada;
        if let Some((t, false)) = self.barras[i].arrasto { if t.elapsed() > Duration::from_millis(480) {
            self.barras[i].arrasto = Some((t, true));
            if alvo == Alvo::Desktop { self.barras[i].clicar(alvo, false); acao = Acao::Desktop } else if js.len() == 1 { acao = Acao::Ativar(js[0]) } else if js.len() > 1 { self.abrir_previa(i) }
        } }
        (aceita, acao)
    }
    fn soltar(&mut self, i: usize, x: i32, arqs: Vec<String>) -> Acao {
        let b = &mut self.barras[i]; let alvo = b.alvo((x - b.monitor.left) as f32 / b.e, &self.tema); let mut r = Acao::Nada;
        if let Alvo::App(n) = alvo { let a = &self.modelo.apps[n]; if a.aceita_arquivo() && !arqs.is_empty() { b.clicar(alvo, true); r = Acao::Abrir(a.alvo(), arqs) } }
        b.sair(); self.fechar_previa(); r
    }
}

// ---------- arrastar arquivos ----------
#[implement(IDropTarget)]
struct Solto(HWND);
const ARQUIVOS: FORMATETC = FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
thread_local! { static TEM_ARQ: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

impl Solto_Impl {
    fn passar(&self, pt: &POINTL, ef: *mut DROPEFFECT) {
        let hw = self.0; let permitido = unsafe { *ef };
        let (ok, acao) = com(|p| {
            if let Some(i) = p.i(hw) { return p.arrastar(i, pt.x, TEM_ARQ.get()); }
            let mut acao = Acao::Nada;
            if let Some(v) = p.previa.as_mut().filter(|v| v.hwnd == hw) {
                let mut q = POINT { x: pt.x, y: pt.y }; unsafe { let _ = ScreenToClient(hw, &mut q); } let n = v.qual(q.x, q.y); if n != v.sobre { v.arrasto = Some(Instant::now()) } v.mexer(n);
                if let (Some(n), Some(t)) = (n, v.arrasto) { if t.elapsed() > Duration::from_millis(480) { v.arrasto = None; acao = Acao::Ativar(v.janelas[n]) } }
            }
            (false, acao)
        }).unwrap_or((false, Acao::Nada));
        let e = if !ok { DROPEFFECT_NONE } else if permitido.contains(DROPEFFECT_LINK) { DROPEFFECT_LINK } else { permitido & DROPEFFECT_COPY }; unsafe { *ef = e } executar(acao);
    }
}
impl IDropTarget_Impl for Solto_Impl {
    fn DragEnter(&self, d: Ref<'_, IDataObject>, _: MODIFIERKEYS_FLAGS, pt: &POINTL, ef: *mut DROPEFFECT) -> Result<()> { TEM_ARQ.set(d.as_ref().is_some_and(|d| unsafe { d.QueryGetData(&ARQUIVOS) } == S_OK)); self.passar(pt, ef); Ok(()) }
    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, pt: &POINTL, ef: *mut DROPEFFECT) -> Result<()> { self.passar(pt, ef); Ok(()) }
    fn DragLeave(&self) -> Result<()> { let hw = self.0; com(|p| if let Some(i) = p.i(hw) { p.barras[i].sair() }); Ok(()) }
    fn Drop(&self, d: Ref<'_, IDataObject>, _: MODIFIERKEYS_FLAGS, pt: &POINTL, ef: *mut DROPEFFECT) -> Result<()> {
        let arqs = d.as_ref().map(lista).unwrap_or_default(); let hw = self.0; self.passar(pt, ef);
        let a = com(|p| p.i(hw).map(|i| p.soltar(i, pt.x, arqs))).flatten(); executar(a.unwrap_or(Acao::Nada)); Ok(())
    }
}
fn lista(d: &IDataObject) -> Vec<String> {
    unsafe {
        let Ok(mut m) = d.GetData(&ARQUIVOS) else { return vec![] }; let q = HDROP(m.u.hGlobal.0); let n = DragQueryFileW(q, u32::MAX, None);
        let v = (0..n).map(|i| { let mut b = vec![0u16; DragQueryFileW(q, i, None) as usize + 1]; let t = DragQueryFileW(q, i, Some(&mut b)); String::from_utf16_lossy(&b[..t as usize]) }).collect(); ReleaseStgMedium(&mut m); v
    }
}

// ---------- menu ----------
fn menu(hw: HWND, x: i32) {
    if menu::aberto() { menu::cancelar(); unsafe { let _ = PostMessageW(Some(hw), WM_RBUTTONUP, WPARAM(0), LPARAM(x as isize & 0xffff)); } return; }
    let band = com(|p| { let i = p.i(hw)?; if let Alvo::Bandeja(n) = p.barras[i].alvo(x as f32 / p.barras[i].e, &p.tema) { p.previa = None; Some(p.icone_bandeja(n, true)) } else { None } }).flatten(); if let Some(a) = band { return executar(a); }
    let Some((apps, cfg, atual, (area, e))) = com(|p| { p.previa = None; let i = p.i(hw)?; p.barras[i].parado = None; let b = &p.barras[i]; let a = if let Alvo::App(n) = b.alvo(x as f32 / b.e, &p.tema) { p.modelo.apps.get(n).map(|a| (a.nome.clone(), a.alvo(), a.janelas.clone(), a.fixo, (a.exe.clone(), a.aumid.clone(), a.loja()), a.pode_finalizar(), a.g.clone())) } else { None }; let b = &p.barras[i]; Some((a, p.cfg.clone(), p.tema.clone(), (RECT { left: b.monitor.left + 4, top: b.monitor.top + 4, right: b.monitor.right - 4, bottom: b.base - ((ALT + 5.) * b.e) as i32 }, b.e))) }).flatten() else { return };
    let lista = apps.as_ref().map(|a| { let mut ids: Vec<String> = a.2.iter().take(1).map(|j| win::id_da_janela(win::h(*j))).collect(); ids.extend([a.4.1.clone(), tarefas::id_do_caminho(&a.4.0), a.4.0.clone()]); tarefas::do_app(&ids) }).unwrap_or_default();
    let temas = Tema::todos(); let mut m: Vec<Item> = vec![];
    if let Some((nome, _, js, fixo, _, fim, g)) = &apps {
        for (i, t) in lista.iter().enumerate() { match t { tarefas::Item::Titulo(s) => { if i > 0 { m.push(Item::linha()) } m.push(Item::titulo(s)) } tarefas::Item::Linha => m.push(Item::linha()), tarefas::Item::Atalho(s, _) => m.push(Item::novo(1000 + i, s).simb("\u{E8A7}")), tarefas::Item::Arquivo(s, _) => m.push(Item::novo(1000 + i, s).simb("\u{E8A5}")) } }
        if !m.is_empty() { m.push(Item::linha()) } m.push(Item::novo(1, nome).imagem(g, modelo::GRD as u32));
        m.push(if *fixo { Item::novo(10, "Desafixar da barra de tarefas").simb("\u{E77A}") } else { Item::novo(10, "Fixar na barra de tarefas").simb("\u{E718}") });
        if *fim { m.push(Item::novo(11, "Finalizar tarefa").simb("\u{E71A}")) } if !js.is_empty() { m.push(Item::novo(2, if js.len() > 1 { "Fechar todas as janelas" } else { "Fechar janela" }).simb("\u{E8BB}")) }
    } else {
        let mut mt: Vec<Item> = Estilo::TODOS.iter().map(|(e, nome)| { let l = temas.iter().enumerate().filter(|(_, t)| t.estilo == *e).map(|(i, t)| Item::novo(100 + i, &t.nome).marca(t.nome == atual.nome).cores(t.orbe_claro, t.orbe_escuro)).collect(); let c = temas.iter().find(|t| t.estilo == *e).unwrap_or(&atual); Item::com(nome, "", l).marca(*e == atual.estilo).cores(c.orbe_claro, c.orbe_escuro) }).collect();
        mt.extend([Item::linha(), Item::novo(16, "Mais temas na internet...").simb("\u{E774}")]);
        let clicar = AoClicar::TODOS.iter().enumerate().map(|(i, (v, n))| Item::novo(20 + i, n).marca(cfg.ao_clicar == *v)).collect(); let abrir = AoAbrir::TODOS.iter().enumerate().map(|(i, (v, n))| Item::novo(30 + i, n).marca(cfg.ao_abrir == *v)).collect();
        let minim = AoMinimizar::TODOS.iter().enumerate().map(|(i, (v, n))| Item::novo(50 + i, n).marca(cfg.ao_minimizar == *v)).collect(); let tam = ["Fina", "Média", "Grande"].iter().enumerate().map(|(i, n)| Item::novo(40 + i, n).marca(cfg.altura == 32 + i as u32 * 8)).collect();
        let icone = vec![Item::novo(3, "Escolher imagem...").simb("\u{E8B9}"), Item::novo(4, "Voltar para a folha").simb("\u{E7A7}").apagado(!arq_icone().exists())];
        let p = vec![
            Item::com("Temas", "\u{E790}", mt), Item::linha(), Item::com("Efeito ao clicar", "\u{E7C9}", clicar), Item::com("Efeito ao abrir um app", "\u{E8A7}", abrir), Item::com("Efeito ao minimizar", "\u{E921}", minim), Item::linha(), Item::com("Vidro", "\u{EB42}", vec![Item::novo(70, "Com borrão, como no Windows 7").marca(!cfg.cristal), Item::novo(71, "Cristalino, sem borrão").marca(cfg.cristal)]), Item::com("Tamanho", "\u{E740}", tam), Item::com("Ícone do Iniciar", "\u{E8B9}", icone),
            Item::novo(5, "Ícones crescem com o mouse").marca(cfg.ampliar.unwrap_or(atual.estilo.ampliar())), Item::novo(6, "Ícones no centro").marca(cfg.centralizado.unwrap_or(atual.estilo.centro())), Item::novo(9, "Substituir a barra do Windows").marca(cfg.substituir), Item::novo(14, "Usar o menu Iniciar do Lumaero").marca(cfg.inicio),
            Item::linha(), Item::novo(7, "Desligar a barra").atalho("Ctrl+Alt+B").simb("\u{E7E8}"), Item::novo(8, "Fechar o Lumaero").simb("\u{E711}"),
        ];
        m = vec![Item::com("Personalizar o Lumaero", "\u{E771}", p), Item::linha(), Item::novo(15, "Mostrar a área de trabalho").simb("\u{E7F4}"), Item::novo(12, "Gerenciador de Tarefas").simb("\u{E9D9}"), Item::novo(13, "Configurações da barra de tarefas").simb("\u{E713}")];
    }
    let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } let id = menu::mostrar(p.x - 20, area.bottom, area, e, &atual, m); if id == 0 { return; }
    match id {
        1 => executar(Acao::Abrir(apps.unwrap().1, vec![])),
        2 => for j in apps.unwrap().2 { executar(Acao::Fechar(j)) },
        3 => if let Some(a) = escolher(hw) { if win::imagem(&a).is_ok() && std::fs::copy(&a, arq_icone()).is_ok() { recarregar_icone() } else { unsafe { MessageBoxW(None, w!("Não consegui abrir essa imagem."), w!("Lumaero"), MB_ICONWARNING); } } },
        4 => { let _ = std::fs::remove_file(arq_icone()); recarregar_icone() }
        5 => { com(|p| { p.cfg.ampliar = Some(!p.cfg.ampliar.unwrap_or(p.tema.estilo.ampliar())); p.mudou() }); }
        6 => { com(|p| { p.cfg.centralizado = Some(!p.cfg.centralizado.unwrap_or(p.tema.estilo.centro())); p.mudou() }); }
        11 => win::finalizar(&apps.unwrap().2),
        12 => executar(Acao::Abrir(modelo::sistema("taskmgr.exe"), vec![])),
        13 => executar(Acao::Abrir("ms-settings:taskbar".into(), vec![])),
        14 => { com(|p| { p.cfg.inicio ^= true; p.cfg.salvar(); inicio::tecla(p.cfg.inicio, p.ciclo) }); }
        15 => executar(Acao::Desktop),
        16 => executar(Acao::Abrir("https://github.com/VictorKretschmer/lumaero-temas".into(), vec![])),
        n if n >= 1000 => tarefas::executar(&lista[n - 1000]),
        10 => { let (nome, alvo, _, fixo, (exe, id, loja), _, _) = apps.unwrap(); let ok = if fixo { let _ = registro::desafixar(&alvo); com(|p| p.modelo.fixar(|n| n.tirar(&alvo))) } else { let _ = registro::fixar(&nome, &exe, &id, loja, &tema::pasta().join("atalhos")); let (exe, alvo) = registro::estavel(&exe).unwrap_or((exe, alvo)); com(|p| p.modelo.fixar(|n| n.por(registro::Extra { nome, exe, aumid: id, alvo }))) } == Some(true); com(|p| p.meio_segundo()); if !ok { unsafe { MessageBoxW(None, w!("Não consegui salvar esse app fixado."), w!("Lumaero"), MB_ICONWARNING); } } }
        70 | 71 => { com(|p| { p.cfg.cristal = id == 71; p.mudou() }); }
        n @ 50..=69 => { com(|p| { p.cfg.ao_minimizar = AoMinimizar::TODOS[n - 50].0; p.cfg.salvar() }); }
        9 => { com(|p| { p.cfg.substituir ^= true; p.cfg.salvar(); p.montar() }); }
        n @ 20..=29 => { com(|p| { p.cfg.ao_clicar = AoClicar::TODOS[n - 20].0; p.mudou() }); }
        n @ 30..=39 => { com(|p| { p.cfg.ao_abrir = AoAbrir::TODOS[n - 30].0; p.mudou() }); }
        n @ 40..=49 => { com(|p| { p.cfg.altura = 32 + (n as u32 - 40) * 8; p.cfg.salvar(); p.montar() }); }
        7 => { com(|p| p.desligar()); }
        8 => { com(|p| p.desligar()); unsafe { PostQuitMessage(0) } }
        n if n >= 100 => { com(|p| { p.tema = temas[n - 100].clone(); p.cfg.tema = p.tema.nome.clone(); (p.cfg.ampliar, p.cfg.centralizado) = (None, None); p.mudou() }); }
        _ => {}
    }
}
fn recarregar_icone() { com(|p| { p.iniciar = win::imagem(&arq_icone()).ok(); for b in &mut p.barras { b.icone_iniciar(&p.iniciar) } p.mudou() }); }
fn escolher(dono: HWND) -> Option<PathBuf> {
    let mut b = [0u16; 1024]; let filtro: Vec<u16> = "Imagens\0*.png;*.jpg;*.jpeg;*.ico;*.bmp;*.gif\0\0".encode_utf16().collect();
    let mut o = OPENFILENAMEW { lStructSize: size_of::<OPENFILENAMEW>() as u32, hwndOwner: dono, lpstrFilter: PCWSTR(filtro.as_ptr()), lpstrFile: PWSTR(b.as_mut_ptr()), nMaxFile: 1024, lpstrTitle: w!("Imagem do botão Iniciar"), Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR, ..Default::default() };
    unsafe { GetOpenFileNameW(&mut o).as_bool().then(|| PathBuf::from(String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]))) }
}

// ---------- mensagens do Windows ----------
fn xy(l: LPARAM) -> (i32, i32) { ((l.0 & 0xffff) as i16 as i32, (l.0 >> 16 & 0xffff) as i16 as i32) }

unsafe extern "system" fn proc_barra(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (x, _) = xy(l);
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE => { com(|p| if let Some(i) = p.i(hw) {
            if !p.barras[i].rastreia { p.barras[i].rastreia = true; let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 }); } p.mexer(i, x)
        }); }
        WM_MOUSELEAVE => { com(|p| if let Some(i) = p.i(hw) { p.barras[i].rastreia = false; p.barras[i].sair() }); }
        WM_TIMER if wp.0 == CENA => { com(|p| if let Some(i) = p.i(hw) { p.barras[i].pintar_cena(&p.tema) }); }
        WM_TIMER => { com(|p| if let Some(i) = p.i(hw) { p.quadro(i) }); }
        WM_LBUTTONDOWN | WM_MBUTTONDOWN => { com(|p| if let Some(i) = p.i(hw) { let a = p.barras[i].alvo(x as f32 / p.barras[i].e, &p.tema); p.barras[i].apertar(a) }); }
        WM_LBUTTONUP | WM_MBUTTONUP => { let a = com(|p| p.i(hw).map(|i| p.soltar_botao(i, x, m == WM_MBUTTONUP))).flatten(); executar(a.unwrap_or(Acao::Nada)) }
        WM_RBUTTONUP => menu(hw, x),
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}

unsafe extern "system" fn proc_previa(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (x, y) = xy(l);
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => { if com(|p| if let Some(v) = &p.previa { v.pintar() }).is_none() { return DefWindowProcW(hw, m, wp, l); } }
        WM_MOUSEMOVE => { com(|p| if let Some(v) = &mut p.previa { let q = v.qual(x, y); v.mexer(q) }); }
        WM_TIMER => { com(|p| if p.previa.as_mut().is_some_and(|v| v.passo()) { p.previa = None }); }
        WM_LBUTTONUP | WM_MBUTTONUP => { let a = com(|p| { let v = p.previa.as_mut()?; let i = v.qual(x, y)?; let r = Some(if m == WM_MBUTTONUP || v.no_xis(i, x, y) { Acao::Fechar(v.janelas[i]) } else { Acao::Ativar(v.janelas[i]) }); if matches!(r, Some(Acao::Ativar(_))) { v.fechar() } else { p.previa = None } r }).flatten(); executar(a.unwrap_or(Acao::Nada)) }
        WM_DESTROY => { let _ = RevokeDragDrop(hw); }
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}

unsafe extern "system" fn minimizou(_: HWINEVENTHOOK, _: u32, hw: HWND, obj: i32, _: i32, _: u32, _: u32) { let j = hw.0 as isize; if obj == 0 && com(|p| p.mirar_janela(j)) == Some(true) { efeito::sumiu(j) } }

unsafe extern "system" fn proc_ciclo(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_TIMER if wp.0 == 2 => { let _ = KillTimer(Some(hw), 2); com(|p| if !p.barras.is_empty() && p.medir_telas() != p.telas { p.montar() }); }
        WM_TIMER => { com(|p| if !p.barras.is_empty() { p.meio_segundo() }); }
        inicio::TECLA => executar(Acao::Inicio(None)),
        bandeja::AVISO => { com(|p| p.bandeja_mudou()); }
        WM_HOTKEY => { com(|p| if p.barras.is_empty() { p.meio_segundo(); p.montar() } else { p.desligar() }); }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => { SetTimer(Some(hw), 2, 700, None); } // espera o Windows acabar de arrumar os monitores
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}

fn classe(nome: PCWSTR, f: WNDPROC) { unsafe { RegisterClassW(&WNDCLASSW { lpfnWndProc: f, hInstance: GetModuleHandleW(None).unwrap().into(), lpszClassName: nome, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0), ..Default::default() }); } }
unsafe extern "system" fn proc_vidro(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(hw, m, wp, l) }

/// Imagem com todos os temas, usando apps comuns do Windows.
fn folha(arq: &Path) -> Result<()> {
    let windir = std::env::var("WINDIR").unwrap_or_default();
    let mut m = Modelo::com_apps([("Explorador", format!("{windir}\\explorer.exe")), ("Bloco de Notas", modelo::sistema("notepad.exe")), ("Terminal", modelo::sistema("cmd.exe")), ("Tarefas", modelo::sistema("taskmgr.exe")), ("Painel", modelo::sistema("control.exe")), ("Registro", format!("{windir}\\regedit.exe")), ("Lupa", modelo::sistema("magnify.exe"))].iter().map(|(n, e)| App::de_programa(n, e)).collect());
    for (i, a) in m.apps.iter_mut().enumerate() { if i % 2 == 0 { a.janelas = vec![i as isize + 1; 1 + i / 4] } } m.ativa = 1;
    let (w, passo) = (1100usize, TELA as usize + 14); let ts = Tema::todos(); let mut out = vec![0u8; w * passo * ts.len() * 4]; let alt = passo * ts.len();
    for (n, p) in out.chunks_exact_mut(4).enumerate() { let (x, y) = ((n % w) as f32 / w as f32, (n / w) as f32 / alt as f32); let f = (x * 0.6 + y * 0.4) * 255.; p.copy_from_slice(&[(200. - f * 0.45) as u8, (120. + f * 0.25) as u8, (50. + f * 0.35) as u8, 255]) }
    let hora = ("12:00".to_string(), "01/01/2027".to_string()); let cfg = Config::default(); let mut b = Barra::nova(HWND::default(), [HWND::default(); 2], RECT { right: w as i32, bottom: 700, ..Default::default() }, 700, 1.)?;
    for (k, t) in ts.iter().enumerate() {
        b.entrada = 0.; b.medir(&m, t, &cfg); b.entrada = 1.; b.luz = b.m.cel[k % 7].x + 20.; b.sobre = Alvo::App(k % 7); b.fase = 3.; b.medir(&m, t, &cfg); b.desenhar(&m, t, &cfg, &hora, false, false);
        let px = b.pincel.sup.pixels(); let y0 = k * passo + 10;
        for y in 0..TELA as usize { for x in 0..w {
            let s = &px[(y * w + x) * 4..][..4]; let d = &mut out[((y + y0) * w + x) * 4..][..4]; let v = &t.vidro;
            if s[3] > 0 && y as f32 >= TELA - ALT { for (i, c) in [v.b, v.g, v.r].iter().enumerate() { d[i] = (d[i] as f32 * (1. - v.a) + c * 255. * v.a) as u8 } }
            for i in 0..3 { d[i] = (s[i] as f32 + d[i] as f32 * (1. - s[3] as f32 / 255.)).min(255.) as u8 }
        } }
    }
    win::salvar_png(arq, &out, w as u32, alt as u32)
}

fn main() -> Result<()> {
    unsafe {
        let args: Vec<String> = std::env::args().collect(); let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); OleInitialize(None)?;
        if args.len() == 3 && args[1] == "--folha" { return folha(Path::new(&args[2])); }
        if args.len() == 4 && args[1] == "--vigia" { win::vigiar(args[2].parse().unwrap_or(0), args[3].parse().unwrap_or(0)); return Ok(()); }
        let _unica = CreateMutexW(None, true, w!("Lumaero-unica"))?; if GetLastError() == ERROR_ALREADY_EXISTS { return Ok(()); }
        win::menus_escuros(); classe(w!("LumaeroVidro"), Some(proc_vidro)); classe(w!("LumaeroBarra"), Some(proc_barra)); classe(w!("LumaeroPrevia"), Some(proc_previa)); classe(w!("LumaeroCiclo"), Some(proc_ciclo)); classe(w!("LumaeroInicio"), Some(inicio::procedimento)); inicio::atualizar_lista(); classe(w!("LumaeroMenu"), Some(menu::procedimento)); classe(w!("LumaeroEfeito"), Some(efeito::procedimento)); classe(w!("Shell_TrayWnd"), Some(bandeja::procedimento));
        let ciclo = janela(w!("LumaeroCiclo"), WINDOW_EX_STYLE(0), None)?; let mut p = Prog::novo(ciclo); win::criar_vigia(p.estado); p.montar(); let ciclo = p.ciclo; PROG.set(Some(p));
        let _ = RegisterHotKey(Some(ciclo), 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'B' as u32); SetTimer(Some(ciclo), 1, 500, None);
        let _gancho = SetWinEventHook(EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZESTART, None, Some(minimizou), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        let mut m = MSG::default(); while GetMessageW(&mut m, None, 0, 0).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
        PROG.set(None); Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn nome_bonito() { assert!(win::nome_do_programa(&modelo::sistema("notepad.exe")).is_some()); }
    /// Quanto custa cada quadro, por tema: cargo test --release custo -- --ignored --nocapture
    #[test] #[ignore] fn custo_por_quadro() {
        unsafe { let _ = OleInitialize(None); } let m = Modelo::com_apps((0..14).map(|i| { let mut a = App::de_programa(&i.to_string(), &modelo::sistema("notepad.exe")); a.id = i.to_string(); a.janelas = vec![i + 1]; a }).collect());
        let mut b = Barra::nova(HWND::default(), [HWND::default(); 2], RECT { right: 1920, bottom: 1080, ..Default::default() }, 1080, 1.).unwrap(); b.entrada = 1.; b.luz = 900.; b.sobre = Alvo::App(6); let h = agora();
        let mede = |n: &str, f: &mut dyn FnMut()| { let i = Instant::now(); for _ in 0..60 { f() } println!("{n:<22} {:.2} ms", i.elapsed().as_secs_f32() * 1000. / 60.) };
        mede("vazio inteiro", &mut || { b.pincel.comecar(); b.pincel.terminar() }); mede("vazio faixa", &mut || { b.pincel.comecar_em(640, 1088); b.pincel.terminar() });
        let r = desenho::Ret::novo(700., 74., 48., 28.); let br = tema::Cor::BRANCO;
        mede("20 degrades", &mut || { b.pincel.comecar_em(640, 1088); for _ in 0..20 { b.pincel.cheio(r, 3., br.com(0.5), br.com(0.1)) } b.pincel.terminar() });
        mede("20 bordas", &mut || { b.pincel.comecar_em(640, 1088); for _ in 0..20 { b.pincel.borda(r, 3., br.com(0.5), br.com(0.1), 1.) } b.pincel.terminar() });
        mede("20 halos", &mut || { b.pincel.comecar_em(640, 1088); for _ in 0..20 { b.pincel.halo(720., 90., 48., 36., br, 0.5) } b.pincel.terminar() });
        mede("5 recortes redondos", &mut || { b.pincel.comecar_em(640, 1088); for _ in 0..5 { b.pincel.dentro(r, 3., || b.pincel.halo(720., 90., 48., 36., br, 0.5)) } b.pincel.terminar() });
        for parte in [false, true] { println!("parte {parte}"); for t in Tema::todos() { let i = Instant::now(); for q in 0..60 { b.fase = q as f32 * 0.016; b.desenhar(&m, &t, &Config::default(), &h, false, parte); b.luz = 700. + q as f32 * 4.; b.sobre = b.alvo(b.luz, &t) } println!("{:<22} {:.2} ms", t.nome, i.elapsed().as_secs_f32() * 1000. / 60.) } }
    }
    /// Bolhas, nuvens e aurora: quanto custa cada quadro, e se elas se movem mesmo sem ninguem mexer na barra.
    #[test] fn paisagem_se_move() {
        unsafe { let _ = OleInitialize(None); let ex = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT; let mut b = Barra::nova(HWND::default(), [HWND::default(); 2], RECT { right: 1920, bottom: 1080, ..Default::default() }, 1080, 1.).unwrap(); b.cena = CreateWindowExW(ex, w!("STATIC"), None, WS_POPUP, 0, -500, 1, 1, None, None, None, None).unwrap(); b.monitor.top = -5000; b.base = -3000;
            for t in Tema::todos().iter().filter(|t| t.cena != tema::Cena::Nenhuma) { b.pintar_cena(t); let a = b.cena_pixels(); std::thread::sleep(Duration::from_millis(400)); let i = Instant::now(); for _ in 0..20 { b.pintar_cena(t) } println!("{:<14} {:.2} ms por quadro", t.nome, i.elapsed().as_secs_f32() * 50.); assert!(a.iter().zip(b.cena_pixels()).filter(|(x, y)| x.abs_diff(*y) > 4).count() > 200, "{} parada", t.nome) }
            let _ = DestroyWindow(b.cena); }
    }
    /// O arquivo solto precisa chegar inteiro ao programa, com espaco e acento, passando por um atalho.
    #[test] fn arquivo_chega_ao_programa() {
        let d = std::env::temp_dir().join(format!("lumaero-teste-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); let (a, eco, cmd) = (d.join("ação com espaço.txt"), d.join("eco.txt"), d.join("eco.cmd"));
        std::fs::write(&a, "x").unwrap(); std::fs::write(&cmd, "@echo off\r\nif exist %1 (echo ok> \"%~dp0eco.txt\") else (echo nao> \"%~dp0eco.txt\")\r\n").unwrap();
        win::abrir(cmd.to_string_lossy().into(), vec![a.to_string_lossy().into()]).join().unwrap(); for _ in 0..50 { if eco.exists() { break } std::thread::sleep(Duration::from_millis(100)) }
        std::thread::sleep(Duration::from_millis(200)); assert_eq!(std::fs::read_to_string(&eco).unwrap().trim(), "ok"); let _ = std::fs::remove_dir_all(d);
    }
}
