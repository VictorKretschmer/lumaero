//! Lumaero: barra de tarefas Frutiger Aero para Windows.
#![cfg_attr(not(test), windows_subsystem = "windows")]
mod bandeja;
mod barra;
mod efeito;
mod inicio;
mod registro;
mod tarefas;
mod desenho;
mod modelo;
mod previa;
mod tema;
mod win;

use barra::{Alvo, Barra, ALT, TELA};
use tema::{AoAbrir, AoClicar, AoMinimizar, Estilo};
use modelo::{App, Modelo};
use previa::Previa;
use std::{cell::RefCell, path::{Path, PathBuf}, time::{Duration, Instant}};
use tema::{Config, Tema};
use windows::{
    core::{implement, w, Ref, Result, BOOL, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::*, Graphics::Gdi::*,
        System::{Com::*, LibraryLoader::GetModuleHandleW, Ole::*, SystemInformation::GetLocalTime, SystemServices::MODIFIERKEYS_FLAGS, Threading::CreateMutexW},
        UI::{Controls::{Dialogs::*, WM_MOUSELEAVE}, HiDpi::*, Input::KeyboardAndMouse::*, Shell::{DragQueryFileW, HDROP}, WindowsAndMessaging::*},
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
        for b in self.barras.drain(..) { unsafe { win::liberar(b.hwnd); let _ = RevokeDragDrop(b.hwnd); for j in [b.hwnd, b.vidros[1], b.vidros[0]] { let _ = DestroyWindow(j); } } }
    }
    fn montar(&mut self) {
        self.desmontar(); if self.cfg.substituir { bandeja::ligar(self.ciclo); win::esconder_barra_do_windows() } else { bandeja::desligar(); win::devolver_barra_do_windows(self.estado) } self.modelo.atualizar_bandeja();
        self.telas = self.medir_telas(); inicio::tecla(self.cfg.inicio, self.ciclo);
        for (m, base, e) in self.telas.clone() {
            let r = (|| -> Result<Barra> {
                let v0 = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT, None)?; let v1 = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT, Some(v0))?; let hw = janela(w!("LumaeroBarra"), WS_EX_LAYERED, Some(v1))?;
                let mut b = Barra::nova(hw, [v0, v1], m, base, e)?; b.icone_iniciar(&self.iniciar); b.aplicar_tema(&self.tema);
                let alvo: IDropTarget = Solto(hw).into(); unsafe { RegisterDragDrop(hw, &alvo)?; } if self.cfg.substituir { win::reservar(hw, RECT { top: base - (ALT * e) as i32, ..m }) } Ok(b)
            })();
            if let Ok(mut b) = r { b.pintar(&self.modelo, &self.tema, &self.cfg, &self.hora, false); unsafe { let _ = ShowWindow(b.hwnd, SW_SHOWNOACTIVATE); } self.barras.push(b) }
        }
    }
    fn i(&self, hw: HWND) -> Option<usize> { self.barras.iter().position(|b| b.hwnd == hw) }
    fn pintar(&mut self, i: usize) { let pv = self.previa.is_some(); self.barras[i].pintar(&self.modelo, &self.tema, &self.cfg, &self.hora, pv) }
    fn mudou(&mut self) { self.cfg.salvar(); for i in 0..self.barras.len() { self.barras[i].aplicar_tema(&self.tema); self.pintar(i) } }

    fn meio_segundo(&mut self) {
        if self.cfg.substituir { win::esconder_barra_do_windows(); bandeja::cuidar() } // o Windows tenta mostrar de novo
        self.espera += 1; if self.cfg.substituir && self.espera % 4 == 0 { self.garantir_espaco() }
        let antes = self.modelo.ativa; self.hora = agora(); let m = self.modelo.atualizar(&self.hora.0); if self.modelo.ativa != antes { for b in &self.barras { for j in [b.vidros[0], b.vidros[1], b.hwnd] { win::por_cima(j) } } } let desliza = self.modelo.deslizando();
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
        let b = &self.barras[i]; if let Some(c) = b.m.cel.get(n) { let x = |v: f32| b.monitor.left + (v * b.e) as i32; let meio = c.x + c.w / 2.; efeito::DESTINO.set(Some(efeito::Destino { icone: RECT { left: x(meio - 14.), top: b.base - ((ALT - 2.) * b.e) as i32, right: x(meio + 14.), bottom: b.base }, monitor: b.monitor, tipo: self.cfg.ao_minimizar })) }
    }
    /// Confere se o Windows guardou o espaco da barra em cada monitor.
    fn garantir_espaco(&self) {
        for (m, util, _) in monitores() { if let Some(b) = self.barras.iter().find(|b| b.monitor == m) { let topo = b.base - (ALT * b.e) as i32; if util > topo { win::area_util(RECT { bottom: topo, ..m }) } } }
    }
    fn quadro(&mut self, i: usize) {
        let abre = match self.barras[i].sobre { Alvo::App(a) => self.barras[i].dentro && self.previa.is_none() && self.barras[i].parado.is_some() && self.modelo.apps.get(a).is_some_and(|a| !a.janelas.is_empty()), _ => false };
        if abre && self.barras[i].parado.is_some_and(|t| t.elapsed() > Duration::from_millis(380)) { self.abrir_previa(i) }
        let desliza = self.modelo.deslizando(); if !desliza { self.modelo.limpar() } if !self.barras[i].passo(abre || desliza) { self.barras[i].dormir() } self.pintar(i);
    }
    fn abrir_previa(&mut self, i: usize) {
        self.previa = None; self.barras[i].parado = None; let b = &self.barras[i]; let Alvo::App(n) = b.sobre else { return }; self.mirar(i, n); let (Some(a), Some(c)) = (self.modelo.apps.get(n), b.m.cel.get(n)) else { return };
        let topo = b.base - (ALT * b.e) as i32; let x = |v: f32| b.monitor.left + (v * b.e) as i32; let org = RECT { left: x(c.x), top: topo, right: x(c.dir()), bottom: b.base };
        self.previa = janela(w!("LumaeroPrevia"), WINDOW_EX_STYLE(0), None).and_then(|hw| { let alvo: IDropTarget = Solto(hw).into(); unsafe { let _ = RegisterDragDrop(hw, &alvo); } Previa::nova(hw, a, self.tema.vidro, org, b.monitor, b.e) }).ok();
    }
    fn mexer(&mut self, i: usize, x: i32) {
        let e = self.barras[i].e; if self.barras[i].mexer(x as f32 / e, &self.tema) { self.previa = None; self.barras[i].parado = Some(Instant::now()) }
    }
    fn soltar_botao(&mut self, i: usize, x: i32, meio: bool) -> Acao {
        self.previa = None; let alvo = self.barras[i].alvo(x as f32 / self.barras[i].e, &self.tema); if let Alvo::App(n) = alvo { self.mirar(i, n) } let b = &mut self.barras[i]; b.parado = None;
        match alvo {
            Alvo::Seta => { self.modelo.aberta ^= true; self.bandeja_mudou(); Acao::Nada }
            Alvo::Bandeja(n) => self.icone_bandeja(n, false),
            Alvo::Iniciar if !meio => Acao::Inicio(Some(i)), Alvo::Sistema if !meio => Acao::Teclas(Some(b'A')), Alvo::Relogio if !meio => Acao::Teclas(Some(b'N')), Alvo::Desktop if !meio => Acao::Desktop,
            Alvo::App(n) => {
                let a = &self.modelo.apps[n];
                if a.janelas.is_empty() || meio { b.clicar(alvo, true); return Acao::Abrir(a.alvo(), vec![]); }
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
        if trocou || self.barras[i].arrasto.is_none() { self.previa = None; self.barras[i].arrasto = Some((Instant::now(), false)) }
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
        b.sair(); self.previa = None; r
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
    let band = com(|p| { let i = p.i(hw)?; if let Alvo::Bandeja(n) = p.barras[i].alvo(x as f32 / p.barras[i].e, &p.tema) { Some(p.icone_bandeja(n, true)) } else { None } }).flatten(); if let Some(a) = band { return executar(a); }
    let Some((apps, cfg, atual)) = com(|p| { p.previa = None; let i = p.i(hw)?; let b = &p.barras[i]; let a = if let Alvo::App(n) = b.alvo(x as f32 / b.e, &p.tema) { p.modelo.apps.get(n).map(|a| (a.nome.clone(), a.alvo(), a.janelas.clone(), a.fixo, (a.exe.clone(), a.aumid.clone(), a.loja()), a.pode_finalizar())) } else { None }; Some((a, p.cfg.clone(), p.tema.clone())) }).flatten() else { return };
    let lista = apps.as_ref().map(|a| { let mut ids: Vec<String> = a.2.iter().take(1).map(|j| win::id_da_janela(win::h(*j))).collect(); ids.extend([a.4.1.clone(), tarefas::id_do_caminho(&a.4.0), a.4.0.clone()]); tarefas::do_app(&ids) }).unwrap_or_default();
    let temas = Tema::todos(); let marca = |v: bool| if v { MF_CHECKED } else { MF_UNCHECKED };
    let id = unsafe {
        let (Ok(m), Ok(mt), Ok(mi)) = (CreatePopupMenu(), CreatePopupMenu(), CreatePopupMenu()) else { return }; let add = |m: HMENU, f: MENU_ITEM_FLAGS, id: usize, s: &str| { let _ = AppendMenuW(m, f, id, &HSTRING::from(s)); };
        let curto = |s: &str| { let s = s.replace('&', "&&"); if s.chars().count() > 60 { s.chars().take(57).collect::<String>() + "..." } else { s } };
        for (i, t) in lista.iter().enumerate() { match t { tarefas::Item::Titulo(s) => { if i > 0 { add(m, MF_SEPARATOR, 0, "") } add(m, MF_STRING | MF_GRAYED, 0, &curto(s)) } tarefas::Item::Linha => add(m, MF_SEPARATOR, 0, ""), tarefas::Item::Atalho(s, _) | tarefas::Item::Arquivo(s, _) => add(m, MF_STRING, 1000 + i, &curto(s)) } }
        let principal = m; let m = if apps.is_some() { m } else { CreatePopupMenu().unwrap_or(m) };
        if let Some((nome, _, js, fixo, _, fim)) = &apps {
            if !lista.is_empty() { add(m, MF_SEPARATOR, 0, "") } add(m, MF_STRING, 1, &curto(nome)); add(m, MF_STRING, 10, if *fixo { "Desafixar da barra de tarefas" } else { "Fixar na barra de tarefas" });
            if *fim { add(m, MF_STRING, 11, "Finalizar tarefa") } if !js.is_empty() { add(m, MF_STRING, 2, if js.len() > 1 { "Fechar todas as janelas" } else { "Fechar janela" }) }
        } else {
        for (e, nome) in Estilo::TODOS { let Ok(s) = CreatePopupMenu() else { continue }; for (i, t) in temas.iter().enumerate().filter(|(_, t)| t.estilo == e) { add(s, MF_STRING | marca(t.nome == atual.nome), 100 + i, &t.nome) } add(mt, MF_POPUP | marca(e == atual.estilo), s.0 as usize, nome) }
        add(mt, MF_SEPARATOR, 0, ""); add(mt, MF_STRING, 16, "Mais temas na internet..."); add(m, MF_POPUP, mt.0 as usize, "Temas");
        if let Ok(s) = CreatePopupMenu() { for (i, (v, nome)) in AoClicar::TODOS.iter().enumerate() { add(s, MF_STRING | marca(cfg.ao_clicar == *v), 20 + i, nome) } add(m, MF_POPUP, s.0 as usize, "Efeito ao clicar") }
        if let Ok(s) = CreatePopupMenu() { for (i, (v, nome)) in AoAbrir::TODOS.iter().enumerate() { add(s, MF_STRING | marca(cfg.ao_abrir == *v), 30 + i, nome) } add(m, MF_POPUP, s.0 as usize, "Efeito ao abrir um app") }
        if let Ok(s) = CreatePopupMenu() { for (i, (v, nome)) in AoMinimizar::TODOS.iter().enumerate() { add(s, MF_STRING | marca(cfg.ao_minimizar == *v), 50 + i, nome) } add(m, MF_POPUP, s.0 as usize, "Efeito ao minimizar") }
        if let Ok(s) = CreatePopupMenu() { for (i, nome) in ["Fina", "Média", "Grande"].iter().enumerate() { add(s, MF_STRING | marca(cfg.altura == 32 + i as u32 * 8), 40 + i, nome) } add(m, MF_POPUP, s.0 as usize, "Tamanho") }
        add(mi, MF_STRING, 3, "Escolher imagem..."); add(mi, MF_STRING | if arq_icone().exists() { MF_ENABLED } else { MF_GRAYED }, 4, "Voltar para a folha"); add(m, MF_POPUP, mi.0 as usize, "Ícone do Iniciar");
        add(m, MF_STRING | marca(cfg.ampliar.unwrap_or(atual.estilo.ampliar())), 5, "Ícones crescem com o mouse"); add(m, MF_STRING | marca(cfg.centralizado.unwrap_or(atual.estilo.centro())), 6, "Ícones no centro"); add(m, MF_STRING | marca(cfg.substituir), 9, "Substituir a barra do Windows"); add(m, MF_STRING | marca(cfg.inicio), 14, "Usar o menu Iniciar do Lumaero"); add(m, MF_SEPARATOR, 0, ""); add(m, MF_STRING, 7, "Desligar a barra\tCtrl+Alt+B"); add(m, MF_STRING, 8, "Fechar o Lumaero");
            let c = principal; if c != m { add(c, MF_POPUP, m.0 as usize, "Personalizar o Lumaero"); add(c, MF_SEPARATOR, 0, ""); add(c, MF_STRING, 15, "Mostrar a área de trabalho"); add(c, MF_STRING, 12, "Gerenciador de Tarefas"); add(c, MF_STRING, 13, "Configurações da barra de tarefas") }
        }
        let m = principal;
        let mut p = POINT::default(); let _ = GetCursorPos(&mut p); let _ = SetForegroundWindow(hw); let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_BOTTOMALIGN | TPM_NONOTIFY, p.x, p.y, None, hw, None); let _ = DestroyMenu(m); r.0 as usize
    };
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
        10 => { let (nome, alvo, _, fixo, (exe, id, loja), _) = apps.unwrap(); let ok = if fixo { registro::desafixar(&alvo) } else { registro::fixar(&nome, &exe, &id, loja, &tema::pasta().join("atalhos")) }; if !ok { unsafe { MessageBoxW(None, w!("O Windows não deixou mudar esse app fixado."), w!("Lumaero"), MB_ICONWARNING); } } }
        n @ 50..=59 => { com(|p| { p.cfg.ao_minimizar = AoMinimizar::TODOS[n - 50].0; p.cfg.salvar() }); }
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
        WM_TIMER => { com(|p| if let Some(i) = p.i(hw) { p.quadro(i) }); }
        WM_LBUTTONDOWN | WM_MBUTTONDOWN => { com(|p| if let Some(i) = p.i(hw) { let a = p.barras[i].alvo(x as f32 / p.barras[i].e, &p.tema); p.barras[i].clicar(a, false) }); }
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
        WM_TIMER => { com(|p| if p.previa.as_mut().is_some_and(|v| v.vigiar()) { p.previa = None }); }
        WM_LBUTTONUP | WM_MBUTTONUP => { let a = com(|p| { let v = p.previa.take()?; let i = v.qual(x, y)?; Some(if m == WM_MBUTTONUP || v.no_xis(i, x, y) { Acao::Fechar(v.janelas[i]) } else { Acao::Ativar(v.janelas[i]) }) }).flatten(); executar(a.unwrap_or(Acao::Nada)) }
        WM_DESTROY => { let _ = RevokeDragDrop(hw); }
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}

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
        b.entrada = 0.; b.medir(&m, t, &cfg); b.entrada = 1.; b.luz = b.m.cel[k % 7].x + 20.; b.sobre = Alvo::App(k % 7); b.fase = 3.; b.medir(&m, t, &cfg); b.desenhar(&m, t, &cfg, &hora, false);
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
        win::menus_escuros(); classe(w!("LumaeroVidro"), Some(proc_vidro)); classe(w!("LumaeroBarra"), Some(proc_barra)); classe(w!("LumaeroPrevia"), Some(proc_previa)); classe(w!("LumaeroCiclo"), Some(proc_ciclo)); classe(w!("LumaeroInicio"), Some(inicio::procedimento)); inicio::atualizar_lista(); classe(w!("LumaeroEfeito"), Some(efeito::procedimento)); classe(w!("Shell_TrayWnd"), Some(bandeja::procedimento));
        let ciclo = janela(w!("LumaeroCiclo"), WINDOW_EX_STYLE(0), None)?; let mut p = Prog::novo(ciclo); win::criar_vigia(p.estado); p.montar(); let ciclo = p.ciclo; PROG.set(Some(p));
        let _ = RegisterHotKey(Some(ciclo), 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'B' as u32); SetTimer(Some(ciclo), 1, 500, None);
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
        for t in Tema::todos() { let i = Instant::now(); for q in 0..60 { b.fase = q as f32 * 0.016; b.desenhar(&m, &t, &Config::default(), &h, false) } println!("{:<22} {:.2} ms", t.nome, i.elapsed().as_secs_f32() * 1000. / 60.) }
    }
    /// O arquivo solto precisa chegar inteiro ao programa, com espaco e acento, passando por um atalho.
    #[test] fn arquivo_chega_ao_programa() {
        let d = std::env::temp_dir().join(format!("lumaero-teste-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); let (a, eco, cmd) = (d.join("ação com espaço.txt"), d.join("eco.txt"), d.join("eco.cmd"));
        std::fs::write(&a, "x").unwrap(); std::fs::write(&cmd, "@echo off\r\nif exist %1 (echo ok> \"%~dp0eco.txt\") else (echo nao> \"%~dp0eco.txt\")\r\n").unwrap();
        win::abrir(cmd.to_string_lossy().into(), vec![a.to_string_lossy().into()]).join().unwrap(); for _ in 0..50 { if eco.exists() { break } std::thread::sleep(Duration::from_millis(100)) }
        std::thread::sleep(Duration::from_millis(200)); assert_eq!(std::fs::read_to_string(&eco).unwrap().trim(), "ok"); let _ = std::fs::remove_dir_all(d);
    }
}
