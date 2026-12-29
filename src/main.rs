//! Lumaero: barra de tarefas Frutiger Aero para Windows.
#![cfg_attr(not(test), windows_subsystem = "windows")]
mod ajustes;
mod bandeja;
mod barra;
mod campo;
mod composto;
mod efeito;
mod estilo;
mod grupos;
mod icones;
mod inicio;
mod menu;
mod registro;
mod tarefas;
mod desenho;
mod modelo;
mod plantas;
mod originais;
mod previa;
mod tema;
mod titulos;
mod troca;
mod vidro;
mod win;

use barra::{Papel, Alvo, Barra, ALT, CENA};
use menu::Item;
use tema::{AoAbrir, AoClicar, AoMinimizar, Estilo};
use modelo::{App, Modelo};
use previa::Previa;
use vidro::Vidro;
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
struct Prog { cfg: Config, encaixe: (f32, f32, f32), base: Tema, tema: Tema, espiando: bool, modelo: Modelo, barras: Vec<Barra>, previa: Option<Previa>, iniciar: Imagem, hora: (String, String), ciclo: HWND, telas: Vec<(RECT, i32, f32)>, estado: isize, espera: u32, frente: (isize, [i32; 4], bool) }

/// O que fazer fora do estado do programa, porque o Windows pode chamar a barra de volta no meio.
enum Acao { Nada, Inicio(Option<usize>), Teclas(Option<u8>), Desktop, Abrir(String, Vec<String>), Admin(String), Ativar(isize), Minimizar(isize), Fechar(isize), Bandeja(isize, u32, u32, u32, bool) }
fn executar(a: Acao) {
    if !matches!(a, Acao::Nada | Acao::Inicio(_)) && inicio::aberto() { inicio::fechar() }
    match a {
        Acao::Nada => {}
        Acao::Inicio(i) => {
            let d = com(|p| { if p.barras.is_empty() { return None; } if !p.cfg.inicio { return Some(None); } let i = i.or_else(|| { let mut q = POINT::default(); unsafe { let _ = GetCursorPos(&mut q); } p.barras.iter().position(|b| q.x >= b.monitor.left && q.x < b.monitor.right && q.y >= b.monitor.top && q.y < b.monitor.bottom) }).unwrap_or(0); p.previa = None; if p.barras[i].oculta { p.mostrar_barra(i, true) } let b = &p.barras[i]; b.levantar(); let teto = p.barras.iter().find(|t| t.papel == Papel::Topo && t.monitor == b.monitor).map_or(b.monitor.top, |t| t.base); let o = inicio::Origem { x: b.monitor.left + ((b.m.orbe.x - 6.) * b.e) as i32, topo: b.topo(&p.tema), teto, solta: b.papel == Papel::Dock || b.flutua && !b.encher, acima: b.vidros.first().map_or(0, |v| v.hwnd.0 as isize), mon: b.monitor, e: b.e / b.porte, entra: p.cfg.menu_entra, sai: p.cfg.menu_sai, agrupa: p.cfg.grupos }; let fixos = p.modelo.apps.iter().filter(|a| a.fixo).map(|a| (a.nome.clone(), a.alvo())).collect(); Some(Some((o, p.cfg.menu_inicio, fixos, p.tema.clone(), b.tipo_iniciar, p.iniciar.clone()))) }).flatten();
            match d { Some(Some((o, q, f, t, i, g))) => inicio::alternar(o, q, f, &t, i, &g), Some(None) => win::tecla_windows(None), None => {} }
        }
        Acao::Teclas(l) => win::tecla_windows(l),
        Acao::Desktop => win::alternar_desktop(),
        Acao::Abrir(p, f) => { win::abrir(p, f); }
        Acao::Admin(p) => win::abrir_como_admin(p),
        Acao::Ativar(j) => efeito::ativar(j),
        Acao::Bandeja(d, u, m, v, dir) => bandeja::clicar(d, u, m, v, dir),
        Acao::Minimizar(j) => efeito::minimizar(j),
        Acao::Fechar(j) => win::fechar(win::h(j)),
    }
}

thread_local! { static PROG: RefCell<Option<Prog>> = const { RefCell::new(None) }; }
fn com<R>(f: impl FnOnce(&mut Prog) -> R) -> Option<R> { PROG.with(|p| p.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f))) }

fn agora() -> (String, String) { let t = unsafe { GetLocalTime() }; (format!("{:02}:{:02}", t.wHour, t.wMinute), format!("{:02}/{:02}/{}", t.wDay, t.wMonth, t.wYear)) }
/// Como na barra de menus do Mac: "seg. 28 de dez.  12:00".
fn agora_mac() -> (String, String) { let t = unsafe { GetLocalTime() }; let (d, m) = (["dom.", "seg.", "ter.", "qua.", "qui.", "sex.", "sáb."], ["jan.", "fev.", "mar.", "abr.", "mai.", "jun.", "jul.", "ago.", "set.", "out.", "nov.", "dez."]); (String::new(), format!("{} {} de {}  {:02}:{:02}", d[t.wDayOfWeek as usize % 7], t.wDay, m[(t.wMonth as usize + 11) % 12], t.wHour, t.wMinute)) }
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
        let cfg = Config::ler(); let ts = Tema::todos(); let tema = ts.iter().find(|t| t.nome == cfg.tema).unwrap_or(&ts[0]).clone(); let base = tema; let mut cfg = cfg; if base.fiel && cfg.guardado.is_none() { cfg.trocar_tema(&base); cfg.salvar() } let tema = base.ajustado(&cfg);
        let mut p = Prog { cfg, encaixe: (0., 0., 0.), base, tema, espiando: false, modelo: Modelo::novo(), barras: vec![], previa: None, iniciar: win::imagem(&arq_icone()).ok(), hora: agora(), ciclo, telas: vec![], estado: win::estado_da_barra(), espera: 0, frente: Default::default() }; p.modelo.atualizar(&p.hora.0); p
    }
    /// Fecha as nossas janelas e devolve a barra do Windows.
    fn desligar(&mut self) { troca::desligar(); self.desmontar(); titulos::ligar(false, &self.tema); inicio::tecla(false, self.ciclo); bandeja::desligar(); self.modelo.atualizar_bandeja(); win::devolver_barra_do_windows(self.estado) }
    /// Monitores e onde fica a base da barra em cada um.
    fn medir_telas(&self) -> Vec<(RECT, i32, f32)> { let k = self.cfg.escala() * self.tema.estilo.porte(); monitores().into_iter().map(|(m, util, e)| (m, if self.cfg.substituir { m.bottom } else { util }, e * k)).collect() }
    fn desmontar(&mut self) {
        self.previa = None; self.parar_espiada();
        for b in self.barras.drain(..) { unsafe { for l in &b.lados { win::liberar(*l); let _ = DestroyWindow(*l); } win::liberar(b.hwnd); let _ = RevokeDragDrop(b.hwnd); for j in [b.hwnd, b.cena] { let _ = DestroyWindow(j); } } }
    }
    fn montar(&mut self) {
        self.desmontar(); if self.cfg.substituir { bandeja::ligar(self.ciclo); win::esconder_barra_do_windows() } else { bandeja::desligar(); win::devolver_barra_do_windows(self.estado) } self.modelo.atualizar_bandeja();
        self.telas = self.medir_telas(); inicio::tecla(self.cfg.inicio, self.ciclo); troca::ligar(self.cfg.troca, self.ciclo);
        let enc = self.cfg.encaixe.medidas(self.tema.estilo); self.encaixe = enc;
        for (m, base, e) in self.telas.clone() {
            let base = if self.cfg.substituir { base - (enc.0 * e).round() as i32 } else { base };
            let r = (|| -> Result<Barra> {
                let (re, r) = (self.tema.receita(), self.tema.estilo.redondo()); let v0 = Vidro::novo(None, true, r, re)?; let v1 = Vidro::novo(Some(v0.hwnd), true, r, re)?; let ce = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT | WS_EX_LAYERED, Some(v1.hwnd))?; let hw = janela(w!("LumaeroBarra"), WS_EX_LAYERED, Some(ce))?;
                let mut b = Barra::nova(hw, vec![v0, v1], m, base, e)?; b.cena = ce; for j in [hw, ce] { win::fora_da_espiada(j) } b.porte = self.tema.estilo.porte(); if self.tema.estilo == Estilo::Mac { b.papel = Papel::Dock; b.lixeira() } b.flutua = self.cfg.substituir && self.cfg.encaixe == tema::Encaixe::Cheia && self.tema.estilo != Estilo::Mac; b.icone_iniciar(&self.iniciar); b.tipo_iniciar = self.cfg.icone(self.iniciar.is_some(), self.tema.estilo); b.aplicar_tema(&self.tema);
                let alvo: IDropTarget = Solto(hw).into(); unsafe { RegisterDragDrop(hw, &alvo)?; } if self.cfg.substituir && enc.1 > 0. {
                    win::reservar(hw, RECT { top: m.bottom - (enc.1 * e) as i32, ..m }); let f = (enc.2 * e) as i32;
                    if f > 0 { for (q, r) in [(windows::Win32::UI::Shell::ABE_LEFT, RECT { right: m.left + f, ..m }), (windows::Win32::UI::Shell::ABE_TOP, RECT { bottom: m.top + f, ..m }), (windows::Win32::UI::Shell::ABE_RIGHT, RECT { left: m.right - f, ..m })] { let l = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT, None)?; win::reservar_em(l, r, q); b.lados.push(l) } }
                } Ok(b)
            })();
            if let Ok(mut b) = r { if b.flutua { b.encher = win::encosta(&b.monitor, m.bottom - (enc.1 * e) as i32); b.acordar() } b.pintar(&self.modelo, &self.tema, &self.cfg, &self.hora, false, false); unsafe { let _ = ShowWindow(b.hwnd, SW_SHOWNOACTIVATE); } self.barras.push(b) }
        }
        // depois dos docks, para quem procura a barra de um monitor achar o dock primeiro
        if self.tema.estilo == Estilo::Mac { for (m, _, e) in self.telas.clone() { if let Ok(mut b) = self.barra_de_menus(m, e / self.tema.estilo.porte() * 0.875) { let mac = agora_mac(); b.pintar(&self.modelo, &self.tema, &self.cfg, &mac, false, false); unsafe { let _ = ShowWindow(b.hwnd, SW_SHOWNOACTIVATE); } self.barras.push(b) } } }
        self.aquecer();
    }
    /// A barra de menus do Mac: maca, nome do app da frente, icones de segundo plano e relogio.
    fn barra_de_menus(&self, m: RECT, e: f32) -> Result<Barra> {
        let v = Vidro::novo(None, true, false, self.tema.receita())?; let hw = janela(w!("LumaeroBarra"), WS_EX_LAYERED, Some(v.hwnd))?; let alt = (ALT * e).round() as i32;
        let mut b = Barra::nova(hw, vec![v], m, m.top + alt, e)?; b.papel = Papel::Topo; b.tipo_iniciar = maca(); win::fora_da_espiada(hw); b.aplicar_tema(&self.tema); if self.cfg.substituir { win::reservar_em(hw, RECT { bottom: m.top + alt, ..m }, windows::Win32::UI::Shell::ABE_TOP) } Ok(b)
    }
    fn i(&self, hw: HWND) -> Option<usize> { self.barras.iter().position(|b| b.hwnd == hw) }
    fn pintar(&mut self, i: usize) { self.pintar_parte(i, false) }
    fn pintar_parte(&mut self, i: usize, parte: bool) { let pv = self.previa.is_some(); let mac; let h = if self.barras[i].papel == Papel::Topo { mac = agora_mac(); &mac } else { &self.hora }; self.barras[i].pintar(&self.modelo, &self.tema, &self.cfg, h, pv, parte) }
    fn fechar_previa(&mut self) { if let Some(v) = &mut self.previa { v.fechar() } }
    fn mudou(&mut self) { self.cfg.salvar(); self.refazer(); self.aquecer(); if !self.barras.is_empty() && (self.encaixe != self.cfg.encaixe.medidas(self.tema.estilo) || (self.barras[0].papel == Papel::Dock) != (self.tema.estilo == Estilo::Mac)) { self.montar() } if !self.barras.is_empty() { titulos::ligar(self.cfg.titulos, &self.tema) } }
    fn refazer(&mut self) { self.tema = self.base.ajustado(&self.cfg); let ic = self.cfg.icone(self.iniciar.is_some(), self.tema.estilo); for i in 0..self.barras.len() { self.barras[i].tipo_iniciar = if self.barras[i].papel == Papel::Topo { maca() } else { ic }; self.barras[i].aplicar_tema(&self.tema); self.pintar(i) } }
    /// Alt+Tab: junta as janelas abertas com o nome e o icone que a barra ja conhece.
    fn trocar_janela(&mut self, volta: bool, real: bool) {
        self.previa = None; self.parar_espiada(); let f = self.cfg.troca_formato.no(self.tema.estilo);
        let itens = troca::em_ordem().into_iter().map(|j| { let a = self.modelo.apps.iter().find(|a| a.janelas.contains(&j)); let nome = a.map_or_else(|| win::titulo(win::h(j)), |a| a.nome.clone()); let grande = a.and_then(|a| [if a.aumid.is_empty() { String::new() } else { format!("shell:AppsFolder\\{}", a.aumid) }, a.exe.clone()].iter().filter(|s| !s.is_empty()).find_map(|s| inicio::figura_de(s, 96)));
            let (icone, lado) = match (grande, a) { (Some(g), _) => (g.to_vec(), 96), (_, Some(a)) => (a.g.clone(), modelo::GRD as u32), _ => (vec![0; 4], 1) }; troca::Item { j, nome, icone, lado } }).collect();
        let r = win::lugar_real(unsafe { GetForegroundWindow() }).filter(|r| r.right > r.left).unwrap_or_default(); let mon = win::monitor_de(&r).0; let e = self.barras.iter().find(|b| b.monitor == mon).map_or(1., |b| b.e / b.porte / self.cfg.escala()); troca::comecar(itens, volta, real, f, self.cfg.troca_entra, self.tema.clone(), mon, e)
    }
    fn dados(&self) -> ajustes::Dados { ajustes::Dados { cfg: self.cfg.clone(), tema: self.tema.clone(), temas: Tema::todos(), icone: self.cfg.icone(self.iniciar.is_some(), self.tema.estilo) } }
    fn parar_espiada(&mut self) { if std::mem::take(&mut self.espiando) { win::espiar_desktop(false, HWND::default()); } }

    /// A barra solta encosta quando uma janela chega nela. `sempre` = confere mesmo se a janela da frente nao mudou.
    fn encostar(&mut self, sempre: bool) {
        if !self.barras.iter().any(|b| b.flutua) { return; } let f = win::marca_da_frente(); if !sempre && f == self.frente { return; } self.frente = f;
        for b in &mut self.barras { let q = win::encosta(&b.monitor, b.base - (ALT * b.e) as i32); if q != b.encher { b.encher = q; b.acordar() } }
    }
    /// Barras na frente das janelas. O Launchpad cobre a barra de menus e fica atras do dock.
    fn levantar(&self) { for b in self.barras.iter().filter(|b| !b.oculta && !(b.papel == Papel::Topo && inicio::cobre(&b.monitor))) { b.levantar() } }
    /// A janela mais baixa entre as das barras.
    fn chao_das_barras(&self) -> isize {
        let nossas: Vec<isize> = self.barras.iter().filter(|b| !b.oculta).flat_map(|b| b.janelas()).map(|h| h.0 as isize).collect(); let mut ultima = 0; let mut j = unsafe { GetTopWindow(None) }; let mut n = 0;
        while let Ok(h) = j { if nossas.contains(&(h.0 as isize)) { ultima = h.0 as isize; n += 1; if n == nossas.len() { break } } j = unsafe { GetWindow(h, GW_HWNDNEXT) } } ultima
    }
    /// Deixa prontos os icones do menu escolhido, no tamanho de cada tela.
    fn aquecer(&self) { if !self.cfg.inicio || self.barras.is_empty() { return; } inicio::aquecer(self.cfg.menu_inicio.no(self.tema.estilo), self.barras.iter().filter(|b| b.papel != Papel::Topo).map(|b| b.e / b.porte).collect(), self.modelo.apps.iter().filter(|a| a.fixo).map(|a| a.alvo()).collect()) }
    fn chamou(&mut self, j: isize) { if !self.modelo.chamar(j) { return; } self.meio_segundo(); for b in &mut self.barras { b.acordar() } }
    fn meio_segundo(&mut self) {
        self.modelo.com_nome = self.cfg.etiquetas; self.encostar(true);
        if self.cfg.substituir { win::esconder_barra_do_windows(); bandeja::cuidar() } // o Windows tenta mostrar de novo
        self.espera += 1; if self.cfg.substituir && self.espera % 4 == 0 { self.garantir_espaco() } if self.espera % 40 == 0 { for b in self.barras.iter_mut().filter(|b| b.papel == Papel::Dock) { b.lixeira() } } // cheia ou vazia
        let antes = self.modelo.ativa; self.hora = agora(); let m = self.modelo.atualizar(&self.hora.0); efeito::lembrar(&self.modelo.apps.iter().flat_map(|a| a.janelas.iter().copied()).collect::<Vec<_>>()); if self.modelo.ativa != antes { self.levantar() } let desliza = self.modelo.deslizando();
        self.conferir_telas(); if m { for i in 0..self.barras.len() { if desliza { self.barras[i].acordar() } self.pintar(i) } }
    }
    /// Some na frente de jogos e videos em tela cheia e volta na hora em que eles saem.
    fn conferir_telas(&mut self) { for i in 0..self.barras.len() { let cheia = win::tela_cheia(&self.barras[i].monitor); if cheia != self.barras[i].oculta { self.mostrar_barra(i, !cheia) } } }
    fn mostrar_barra(&mut self, i: usize, sim: bool) { self.barras[i].esconder(!sim); if sim { self.pintar(i); self.barras[i].pintar_cena(&self.tema); self.barras[i].levantar(); self.barras[i].acordar() } else { self.previa = None } }
    /// Outra janela veio para a frente: a barra acompanha sem esperar a proxima conferida.
    fn frente_mudou(&mut self, nossa: bool) { if self.barras.is_empty() { return; } if nossa { return self.conferir_telas(); } self.meio_segundo(); self.levantar() }
    /// So redesenha quando muda algo que aparece: ha programas que atualizam o icone o tempo todo.
    fn bandeja_mudou(&mut self) {
        let ver = |m: &Modelo| (m.seta, m.aberta, m.band.iter().map(|i| i.chave).collect::<Vec<_>>()); let antes = ver(&self.modelo); self.modelo.atualizar_bandeja(); let depois = ver(&self.modelo); if antes == depois { return; }
        for i in 0..self.barras.len() { self.pintar(i); if antes.2.len() != depois.2.len() || antes.0 != depois.0 { self.barras[i].acordar() } }
    }
    /// Guarda onde esta o icone, para a janela ser sugada para ele.
    fn mirar(&self, i: usize, n: usize) {
        let b = &self.barras[i]; if let Some(c) = b.m.cel.get(n) { let x = |v: f32| b.monitor.left + (v * b.e) as i32; let meio = c.x + c.w / 2.; let l = if b.papel == Papel::Dock { 9. } else { 14. }; efeito::DESTINO.set(Some(efeito::Destino { barra: self.chao_das_barras(), icone: RECT { left: x(meio - l), top: b.base - ((ALT - 4.) * b.e) as i32, right: x(meio + l), bottom: b.base - (6. * b.e) as i32 }, monitor: b.monitor, tipo: self.cfg.animacao(self.tema.estilo).0, volta: self.cfg.animacao(self.tema.estilo).1 })) }
    }
    /// O mesmo, para uma janela minimizada pelo botao dela.
    fn mirar_janela(&self, j: isize) -> bool {
        let Some(n) = self.modelo.apps.iter().position(|a| a.janelas.contains(&j)) else { return false }; let Some(m) = efeito::lugar(j).map(|r| win::monitor_de(&r).0) else { return false };
        let Some(i) = self.barras.iter().position(|b| b.monitor == m && !b.oculta) else { return false }; self.mirar(i, n); true
    }
    /// Confere se o Windows guardou o espaco da barra em cada monitor.
    fn garantir_espaco(&self) {
        for (m, util, _) in monitores() { if let Some(b) = self.barras.iter().find(|b| b.monitor == m) { let topo = m.bottom - (self.encaixe.1 * b.e) as i32; if util > topo { win::liberar(b.hwnd); win::reservar(b.hwnd, RECT { top: topo, ..m }) } } }
    }
    fn quadro(&mut self, i: usize) {
        let abre = match self.barras[i].sobre { Alvo::App(a) => (self.cfg.previa_dock || self.barras[i].papel != Papel::Dock) && !menu::aberto() && self.barras[i].dentro && self.previa.as_ref().is_none_or(Previa::saindo) && self.barras[i].parado.is_some() && self.modelo.apps.get(a).is_some_and(|a| !a.janelas.is_empty()), Alvo::Desktop => !menu::aberto() && self.cfg.espiar && self.barras[i].dentro && self.barras[i].arrasto.is_none() && self.barras[i].parado.is_some(), _ => false };
        if abre && self.barras[i].sobre == Alvo::Desktop { if self.barras[i].parado.is_some_and(|t| t.elapsed() > Duration::from_millis(500)) { self.barras[i].parado = None; self.espiando = win::espiar_desktop(true, self.barras[i].hwnd) } } else
        if abre && self.barras[i].parado.is_some_and(|t| t.elapsed() > Duration::from_millis(380)) { self.abrir_previa(i) }
        let desliza = self.modelo.deslizando(); if !desliza { self.modelo.limpar() } if self.barras[i].pulando().is_some_and(|n| self.modelo.apps.get(n).is_none_or(|a| !a.janelas.is_empty())) { self.barras[i].pousar() }
        if !self.barras[i].passo(abre || desliza || self.modelo.piscando()) { self.barras[i].dormir() } self.pintar_parte(i, true);
    }
    fn abrir_previa(&mut self, i: usize) {
        if menu::aberto() { self.barras[i].parado = None; return; } // a miniatura cobriria o menu e roubaria o clique
        self.barras[i].parado = None; let b = &self.barras[i]; let Alvo::App(n) = b.sobre else { return }; self.mirar(i, n);
        if self.previa.as_ref().zip(self.modelo.apps.get(n)).is_some_and(|(v, a)| !v.saindo() && !v.janelas.is_empty() && a.janelas.starts_with(&v.janelas)) { return; }
        // a mesma janela desliza para o app novo, se for no mesmo monitor
        let acima = self.chao_das_barras(); let velha = self.previa.take().and_then(Previa::passar_adiante).filter(|(c, r)| { let ok = win::monitor_de(r).0 == b.monitor; if !ok { unsafe { let _ = DestroyWindow(c.hwnd); } } ok }); let (Some(a), Some(c)) = (self.modelo.apps.get(n), b.m.cel.get(n)) else { return };
        let topo = b.base - ((ALT + if b.papel == Papel::Dock { 20. } else { 0. }) * b.e) as i32; let x = |v: f32| b.monitor.left + (v * b.e) as i32; let org = RECT { left: x(c.x), top: topo, right: x(c.dir()), bottom: b.base };
        self.previa = match velha { Some((hw, r)) => Previa::nova(hw, a, &self.tema, org, b.monitor, b.e / b.porte, Some(r), acima), None => Vidro::novo(None, true, true, self.tema.receita_painel()).and_then(|v| Ok((janela(w!("LumaeroPrevia"), WINDOW_EX_STYLE(0), Some(v.hwnd))?, v))).and_then(|(hw, vidro)| { let alvo: IDropTarget = Solto(hw).into(); unsafe { let _ = RegisterDragDrop(hw, &alvo); } Previa::nova(previa::Casa { hwnd: hw, vidro }, a, &self.tema, org, b.monitor, b.e / b.porte, None, acima) }) }.ok();
    }
    fn mexer(&mut self, i: usize, x: i32) {
        let e = self.barras[i].e; let mudou = self.barras[i].mexer(x as f32 / e, &self.tema); if mudou {
            self.parar_espiada();
            let tem = matches!(self.barras[i].sobre, Alvo::App(n) if self.modelo.apps.get(n).is_some_and(|a| !a.janelas.is_empty()));
            if tem && self.previa.as_ref().is_some_and(|v| !v.saindo()) { self.abrir_previa(i) } else { self.fechar_previa(); self.barras[i].parado = Some(Instant::now()) }
        }
    }
    /// Leva o icone apertado para outro lugar da barra. true = o arrasto cuidou deste movimento.
    fn levar(&mut self, i: usize, x: i32) -> bool {
        let e = self.barras[i].e; let antes = self.barras[i].levando(); let trocas = self.barras[i].levar(x as f32 / e, &mut self.modelo.apps); if !self.barras[i].levando() { return false; }
        if !antes { self.parar_espiada(); self.previa = None } if !trocas.is_empty() { for j in (0..self.barras.len()).filter(|j| *j != i) { for (a, b) in &trocas { self.barras[j].trocar(*a, *b) } self.pintar(j) } } true
    }
    /// true = era um arrasto, entao nao conta como clique.
    fn largar_icone(&mut self, i: usize) -> bool { let foi = self.barras[i].pousar_icone(); if foi { self.modelo.guardar_ordem(); } foi }
    fn soltar_botao(&mut self, i: usize, x: i32, meio: bool) -> Acao {
        self.parar_espiada(); self.barras[i].largar(); let alvo = self.barras[i].alvo(x as f32 / self.barras[i].e, &self.tema); if !matches!(alvo, Alvo::App(n) if !meio && self.modelo.apps[n].janelas.len() > 1) { self.fechar_previa() } if let Alvo::App(n) = alvo { self.mirar(i, n) } let b = &mut self.barras[i]; b.parado = None;
        match alvo {
            Alvo::Seta => { self.modelo.aberta ^= true; self.bandeja_mudou(); Acao::Nada }
            Alvo::Bandeja(n) => self.icone_bandeja(n, false),
            Alvo::Lixo => Acao::Abrir("shell:RecycleBinFolder".into(), vec![]), Alvo::Iniciar if !meio => Acao::Inicio(Some(i)), Alvo::Sistema if !meio => Acao::Teclas(Some(b'A')), Alvo::Relogio if !meio => Acao::Teclas(Some(b'N')), Alvo::Desktop if !meio => Acao::Desktop,
            Alvo::App(n) => {
                let a = &self.modelo.apps[n]; let seg = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0; let (shift, ctrl) = (seg(VK_SHIFT), seg(VK_CONTROL));
                // como no 7: Shift abre outra janela, Ctrl+Shift abre como administrador, Ctrl passa de uma janela para a outra
                if shift && ctrl { return Acao::Admin(a.alvo()); } if shift { b.clicar(alvo, true); return Acao::Abrir(a.alvo(), vec![]); }
                if ctrl && a.janelas.len() > 1 { let fg = unsafe { GetForegroundWindow() }.0 as isize; let k = a.janelas.iter().position(|j| *j == fg).map_or(0, |k| (k + 1) % a.janelas.len()); return Acao::Ativar(a.janelas[k]); }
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
    let (mut onde, mut dados) = (Alvo::Nada, None); let Some((apps, atual, (area, e))) = com(|p| { p.previa = None; let i = p.i(hw)?; p.barras[i].parado = None; let b = &p.barras[i]; let a = if let Alvo::App(n) = b.alvo(x as f32 / b.e, &p.tema) { p.modelo.apps.get(n).map(|a| (a.nome.clone(), a.alvo(), a.janelas.clone(), a.fixo, (a.exe.clone(), a.aumid.clone(), a.loja()), a.pode_finalizar(), a.g.clone())) } else { None }; p.parar_espiada(); let b = &p.barras[i]; onde = b.alvo(x as f32 / b.e, &p.tema); dados = Some(p.dados()); Some((a, p.tema.clone(), (RECT { left: b.monitor.left + 4, top: b.monitor.top + 4, right: b.monitor.right - 4, bottom: b.base - ((ALT + 5.) * b.e) as i32 }, b.e / b.porte))) }).flatten() else { return };
    let desce = com(|p| p.i(hw).filter(|i| p.barras[*i].papel == Papel::Topo).map(|i| (p.barras[i].base, p.barras[i].monitor))).flatten(); let area = desce.map_or(area, |(b, m)| RECT { left: m.left + 4, top: b + 3, right: m.right - 4, bottom: m.bottom - 4 });
    let lista = apps.as_ref().map(|a| { let mut ids: Vec<String> = a.2.iter().take(1).map(|j| win::id_da_janela(win::h(*j))).collect(); ids.extend([a.4.1.clone(), tarefas::id_do_caminho(&a.4.0), a.4.0.clone()]); tarefas::do_app(&ids) }).unwrap_or_default();
    let mut m: Vec<Item> = vec![];
    if let Some((nome, _, js, fixo, _, fim, g)) = &apps {
        for (i, t) in lista.iter().enumerate() { match t { tarefas::Item::Titulo(s) => { if i > 0 { m.push(Item::linha()) } m.push(Item::titulo(s)) } tarefas::Item::Linha => m.push(Item::linha()), tarefas::Item::Atalho(s, _) => m.push(Item::novo(1000 + i, s).simb("\u{E8A7}")), tarefas::Item::Arquivo(s, _) => m.push(Item::novo(1000 + i, s).simb("\u{E8A5}")) } }
        if !m.is_empty() { m.push(Item::linha()) } m.push(Item::novo(1, nome).imagem(g, modelo::GRD as u32));
        m.push(if *fixo { Item::novo(10, "Desafixar da barra de tarefas").simb("\u{E77A}") } else { Item::novo(10, "Fixar na barra de tarefas").simb("\u{E718}") });
        if *fim { m.push(Item::novo(11, "Finalizar tarefa").simb("\u{E71A}")) } if !js.is_empty() { m.push(Item::novo(2, if js.len() > 1 { "Fechar todas as janelas" } else { "Fechar janela" }).simb("\u{E8BB}")) }
    } else if onde == Alvo::Iniciar {
        m = SISTEMA.iter().enumerate().flat_map(|(i, (n, s, _))| { let x = Item::novo(900 + i, n).simb(s); if matches!(i, 4 | 7) { vec![Item::linha(), x] } else { vec![x] } }).collect();
        m.extend([Item::com("Desligar ou sair", "\u{E7E8}", ENERGIA.iter().enumerate().map(|(i, (n, s))| Item::novo(951 + i, n).simb(s)).collect()), Item::linha(), Item::com("Ícone do Iniciar", "\u{E8B9}", itens_icone(&dados.unwrap())), Item::novo(18, "Personalizar...").simb("\u{E771}")]);
    } else if onde == Alvo::Desktop {
        let d = dados.unwrap(); m = vec![Item::novo(15, "Mostrar a área de trabalho").simb("\u{E7F4}"), Item::novo(17, "Espiar a área de trabalho ao parar o mouse").marca(d.cfg.espiar)];
    } else {
        let d = dados.unwrap(); m = vec![Item::novo(18, "Personalizar...").simb("\u{E771}"), Item::com("Ajustes rápidos", "\u{E713}", itens_rapidos(&d)), Item::linha(), Item::novo(15, "Mostrar a área de trabalho").simb("\u{E7F4}"), Item::novo(12, "Gerenciador de Tarefas").simb("\u{E9D9}"), Item::novo(13, "Configurações da barra de tarefas").simb("\u{E713}"), Item::linha(), Item::novo(7, "Desligar a barra").atalho("Ctrl+Alt+B").simb("\u{E7E8}"), Item::novo(8, "Fechar o Lumaero").simb("\u{E711}")];
    }
    let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } let id = menu::mostrar(p.x - 20, if desce.is_some() { area.top } else { area.bottom }, area, e, &atual, m); if id == 0 { return; }
    match id {
        1 => executar(Acao::Abrir(apps.unwrap().1, vec![])),
        2 => for j in apps.unwrap().2 { executar(Acao::Fechar(j)) },
        11 => win::finalizar(&apps.unwrap().2),
        n if n >= 1000 => tarefas::executar(&lista[n - 1000]),
        10 => { let (nome, alvo, _, fixo, (exe, id, loja), _, _) = apps.unwrap(); let ok = if fixo { let _ = registro::desafixar(&alvo); com(|p| p.modelo.fixar(|n| n.tirar(&alvo))) } else { let _ = registro::fixar(&nome, &exe, &id, loja, &tema::pasta().join("atalhos")); let (exe, alvo) = registro::estavel(&exe).unwrap_or((exe, alvo)); com(|p| p.modelo.fixar(|n| n.por(registro::Extra { nome, exe, aumid: id, alvo }))) } == Some(true); com(|p| p.meio_segundo()); if !ok { unsafe { MessageBoxW(None, w!("Não consegui salvar esse app fixado."), w!("Lumaero"), MB_ICONWARNING); } } }
        id => aplicar(id, hw),
    }
}
/// Botao direito no Iniciar: (nome, simbolo, o que abre).
const SISTEMA: [(&str, &str, &str); 10] = [("Aplicativos instalados", "\u{E71D}", "ms-settings:appsfeatures"), ("Opções de energia", "\u{E945}", "ms-settings:powersleep"), ("Sistema", "\u{E770}", "ms-settings:about"), ("Rede", "\u{E701}", "ms-settings:network"), ("Gerenciador de Dispositivos", "\u{E772}", "devmgmt.msc"), ("Gerenciamento de Disco", "\u{EDA2}", "diskmgmt.msc"), ("Terminal", "\u{E756}", "powershell.exe"), ("Gerenciador de Tarefas", "\u{E9D9}", "taskmgr.exe"), ("Configurações", "\u{E713}", "ms-settings:"), ("Explorador de Arquivos", "\u{EC50}", "explorer.exe")];
const ENERGIA: [(&str, &str); 4] = [("Bloquear", "\u{E72E}"), ("Sair da conta", "\u{F3B1}"), ("Reiniciar", "\u{E777}"), ("Desligar", "\u{E7E8}")];
fn itens_icone(d: &ajustes::Dados) -> Vec<Item> {
    let mut v: Vec<Item> = icones::Icone::TODOS.iter().enumerate().map(|(i, (k, n))| Item::novo(icones::ID + i, n).imagem(&icones::pixels(*k, 48, &d.tema), 48).marca(d.icone == *k)).collect();
    v.extend([Item::linha(), Item::novo(3, "Escolher uma imagem minha...").simb("\u{E8B9}").marca(d.icone == icones::Icone::Imagem), Item::novo(4, "Combinar com o tema").marca(d.cfg.icone_inicio.is_none())]); v
}
fn itens_rapidos(d: &ajustes::Dados) -> Vec<Item> {
    let (cfg, atual, temas) = (&d.cfg, &d.tema, &d.temas);
    let mut mt: Vec<Item> = Estilo::TODOS.iter().map(|(e, nome)| { let l = temas.iter().enumerate().filter(|(_, t)| t.estilo == *e).map(|(i, t)| Item::novo(300 + i, &t.nome).marca(t.nome == atual.nome).cores(t.orbe_claro, t.orbe_escuro)).collect(); let c = temas.iter().find(|t| t.estilo == *e).unwrap_or(atual); Item::com(nome, "", l).marca(*e == atual.estilo).cores(c.orbe_claro, c.orbe_escuro) }).collect();
    mt.extend([Item::linha(), Item::novo(16, "Mais temas na internet...").simb("\u{E774}")]);
    let clicar = AoClicar::TODOS.iter().enumerate().map(|(i, (v, n))| Item::novo(20 + i, n).marca(cfg.ao_clicar == *v)).collect(); let abrir = AoAbrir::TODOS.iter().enumerate().map(|(i, (v, n))| Item::novo(30 + i, n).marca(cfg.ao_abrir == *v)).collect();
    let minim = AoMinimizar::TODOS.iter().enumerate().map(|(i, (v, n))| Item::novo(50 + i, n).marca(cfg.ao_minimizar == *v)).collect(); let mut volta = vec![Item::novo(200, "Igual à de minimizar").marca(cfg.ao_mostrar.is_none()), Item::linha()]; volta.extend(AoMinimizar::TODOS.iter().enumerate().map(|(i, (v, n))| Item::novo(201 + i, n).marca(cfg.ao_mostrar == Some(*v))));
    vec![Item::com("Temas", "\u{E790}", mt), Item::novo(19, "Borrão e transparência...").simb("\u{EB42}"), Item::com("Ícone do Iniciar", "\u{E8B9}", itens_icone(d)), Item::com("Menu Iniciar", "\u{E8FC}", plantas::MenuIni::TODOS.iter().enumerate().map(|(i, (q, n))| Item::novo(100 + i, n).marca(cfg.menu_inicio == *q)).collect()), Item::linha(), Item::com("Ao clicar", "\u{E7C9}", clicar), Item::com("Ícone, ao abrir um app", "\u{E8A7}", abrir), Item::com("Janela, ao minimizar", "\u{E921}", minim), Item::com("Janela, ao voltar", "\u{E923}", volta)]
}
/// Muda uma opcao. Os numeros sao os mesmos no menu e na janela de personalizacao.
pub fn aplicar(id: usize, hw: HWND) {
    let salvo = |f: &dyn Fn(&mut Config, Estilo)| { com(|p| { f(&mut p.cfg, p.tema.estilo); p.mudou() }); };
    match id {
        3 => if let Some(a) = escolher(hw) { if win::imagem(&a).is_ok() && std::fs::copy(&a, arq_icone()).is_ok() { com(|p| p.cfg.icone_inicio = Some(icones::Icone::Imagem)); recarregar_icone() } else { unsafe { MessageBoxW(None, w!("Não consegui abrir essa imagem."), w!("Lumaero"), MB_ICONWARNING); } } },
        4 => { let _ = std::fs::remove_file(arq_icone()); com(|p| p.cfg.icone_inicio = None); recarregar_icone() }
        5 => salvo(&|c, e| c.ampliar = Some(!c.ampliar.unwrap_or(e.ampliar()))), 6 => salvo(&|c, e| c.centralizado = Some(!c.centralizado.unwrap_or(e.centro()))),
        7 => { com(|p| p.desligar()); } 8 => { com(|p| p.desligar()); unsafe { PostQuitMessage(0) } }
        9 => { com(|p| { p.cfg.substituir ^= true; p.cfg.salvar(); p.montar() }); }
        12 => executar(Acao::Abrir(modelo::sistema("taskmgr.exe"), vec![])), 13 => executar(Acao::Abrir("ms-settings:taskbar".into(), vec![])),
        14 => { com(|p| { p.cfg.inicio ^= true; p.cfg.salvar(); inicio::tecla(p.cfg.inicio, p.ciclo) }); }
        15 => executar(Acao::Desktop), 16 => executar(Acao::Abrir("https://github.com/VictorKretschmer/lumaero-temas".into(), vec![])),
        17 => salvo(&|c, _| c.espiar ^= true), 71 => salvo(&|c, _| (c.borrao, c.transparencia) = (None, None)), 72 => salvo(&|c, _| c.titulos ^= true),
        18 | 19 => { let Some((d, area, e)) = com(|p| { let mut q = POINT::default(); unsafe { let _ = GetCursorPos(&mut q); } let area = win::monitor_de(&RECT { left: q.x, top: q.y, right: q.x + 1, bottom: q.y + 1 }).1; let e = p.barras.iter().find(|b| b.monitor.left <= q.x && q.x < b.monitor.right).map_or(1., |b| b.e / b.porte / p.cfg.escala()); (p.dados(), area, e) }) else { return }; return ajustes::abrir(d, id - 18, area, e); }
        n @ 20..=29 => salvo(&|c, _| c.ao_clicar = AoClicar::TODOS[n - 20].0), n @ 30..=38 => salvo(&|c, _| c.ao_abrir = AoAbrir::TODOS[n - 30].0),
        n @ 40..=42 => { com(|p| { p.cfg.altura = 32 + (n as u32 - 40) * 8; p.cfg.salvar(); p.montar() }); }
        n @ 50..=62 => salvo(&|c, _| c.ao_minimizar = AoMinimizar::TODOS[n - 50].0), 200 => salvo(&|c, _| c.ao_mostrar = None), n @ 201..=213 => salvo(&|c, _| c.ao_mostrar = Some(AoMinimizar::TODOS[n - 201].0)),
        n @ 64..=68 => { com(|p| { p.cfg.encaixe = tema::Encaixe::TODOS[n - 64].0; p.cfg.salvar(); p.montar() }); }
        icones::ID_TODOS => { if let Some(a) = com(|p| p.ciclo) { originais::baixar(hw, a, None) } return; }
        n @ icones::ID..icones::ID_TODOS if n - icones::ID < icones::Icone::TODOS.len() => { MACA.set(false); let i = icones::Icone::TODOS[n - icones::ID].0; if i.original() && !originais::tem(i) { if let Some(a) = com(|p| p.ciclo) { originais::baixar(hw, a, Some(i)) } return; } salvo(&|c, _| c.icone_inicio = Some(i)) }
        182 => { com(|p| { p.cfg.etiquetas ^= true; p.cfg.salvar(); p.meio_segundo(); for i in 0..p.barras.len() { p.pintar(i) } }); }
        187 => salvo(&|c, _| c.previa_dock ^= true),
        189 => { com(|p| { p.cfg.troca ^= true; p.cfg.salvar(); troca::ligar(p.cfg.troca, p.ciclo) }); } n @ 214..=221 => { com(|p| { p.cfg.troca_formato = tema::Formato::TODOS[n - 214].0; p.cfg.troca = true; p.cfg.salvar(); troca::ligar(true, p.ciclo) }); } n @ 222..=226 => salvo(&|c, _| c.troca_entra = tema::Chegada::TODOS[n - 222].0), 188 => salvo(&|c, _| c.grupos ^= true),
        186 => executar(Acao::Abrir("https://github.com/VictorKretschmer/lumaero".into(), vec![])),
        183 => { if unsafe { MessageBoxW(Some(hw), w!("Voltar tema, efeitos, menu e botão ao padrão? Os apps fixados continuam."), w!("Lumaero"), MB_YESNO | MB_ICONQUESTION) } != IDYES { return; } com(|p| { p.cfg = Config::default(); if let Some(t) = Tema::todos().into_iter().find(|t| t.nome == p.cfg.tema) { p.base = t } p.cfg.salvar(); p.refazer(); p.montar() }); }
        113 => salvo(&|c, _| c.menu_entra = None), n @ 114..=119 => salvo(&|c, _| c.menu_entra = Some(tema::Movimento::TODOS[n - 114].0)), n @ 184..=185 => salvo(&|c, _| c.menu_entra = Some(tema::Movimento::TODOS[n - 178].0)),
        190 => salvo(&|c, _| c.menu_sai = None), n @ 191..=198 => salvo(&|c, _| c.menu_sai = Some(tema::Movimento::TODOS[n - 191].0)),
        n @ 100..=112 => { com(|p| { p.cfg.menu_inicio = plantas::MenuIni::TODOS[n - 100].0; p.cfg.inicio = true; p.cfg.salvar(); p.aquecer(); inicio::tecla(true, p.ciclo) }); }
        n @ 300..=899 => {
            // o Raiz (e a saida dele) mexe tambem na altura, entao a barra e montada de novo
            let raiz = com(|p| if let Some(t) = Tema::todos().into_iter().nth(n - 300) { let antes = p.cfg.altura; let raiz = t.fiel; p.cfg.trocar_tema(&t); p.base = t; p.mudou(); if p.cfg.altura != antes { p.montar() } inicio::tecla(p.cfg.inicio, p.ciclo); raiz } else { false }) == Some(true);
            // o Raiz usa a bola original; o Mac, a maca na barra de menus (sem mexer no botao do dock)
            let falta = if !raiz { None } else if com(|p| p.tema.estilo == Estilo::Mac) == Some(true) { Some(icones::Icone::Apple) } else { Some(icones::Icone::Win7Original) }.filter(|i| !originais::tem(*i));
            if let Some(f) = falta { MACA.set(f == icones::Icone::Apple); if let Some(d) = com(|p| p.dados()) { ajustes::atualizar(d) } if let Some(a) = com(|p| p.ciclo) { originais::baixar(hw, a, Some(f)) } return; }
        }
        n @ 900..=909 => executar(Acao::Abrir(SISTEMA[n - 900].2.into(), vec![])), n @ 951..=954 => inicio::energizar(n - 950),
        _ => {}
    }
    if let Some(d) = com(|p| p.dados()) { ajustes::atualizar(d) }
}
/// Uma das reguas da janela de personalizacao andou; so grava quando a pessoa solta.
pub fn ajustar_vidro(id: usize, v: u8, fim: bool) { let d = com(|p| { if id == ajustes::BORRAO { p.cfg.borrao = Some(v) } else { p.cfg.transparencia = Some(v) } if fim { p.mudou() } else { p.refazer() } p.dados() }); if let Some(d) = d { ajustes::atualizar(d) } }
fn recarregar_icone() { com(|p| { p.iniciar = win::imagem(&arq_icone()).ok(); for b in &mut p.barras { b.icone_iniciar(&p.iniciar) } p.mudou() }); }
fn escolher(dono: HWND) -> Option<PathBuf> {
    let mut b = [0u16; 1024]; let filtro: Vec<u16> = "Imagens\0*.png;*.jpg;*.jpeg;*.ico;*.bmp;*.gif\0\0".encode_utf16().collect();
    let mut o = OPENFILENAMEW { lStructSize: size_of::<OPENFILENAMEW>() as u32, hwndOwner: dono, lpstrFilter: PCWSTR(filtro.as_ptr()), lpstrFile: PWSTR(b.as_mut_ptr()), nMaxFile: 1024, lpstrTitle: w!("Imagem do botão Iniciar"), Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR, ..Default::default() };
    unsafe { GetOpenFileNameW(&mut o).as_bool().then(|| PathBuf::from(String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]))) }
}

// ---------- mensagens do Windows ----------
fn xy(l: LPARAM) -> (i32, i32) { ((l.0 & 0xffff) as i16 as i32, (l.0 >> 16 & 0xffff) as i16 as i32) }

unsafe extern "system" fn proc_barra(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (x, y) = xy(l);
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE => { com(|p| if let Some(i) = p.i(hw) {
            if !p.barras[i].rastreia { p.barras[i].rastreia = true; let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 }); }
            if wp.0 & 1 == 0 { p.largar_icone(i); } if !p.levar(i, x) { p.mexer(i, x) }
        }); }
        WM_MOUSELEAVE => { com(|p| if let Some(i) = p.i(hw).filter(|i| !p.barras[*i].levando()) { p.parar_espiada(); p.barras[i].rastreia = false; p.barras[i].sair() }); }
        WM_TIMER if wp.0 == CENA => { com(|p| if let Some(i) = p.i(hw) { p.barras[i].pintar_cena(&p.tema) }); }
        WM_TIMER => { com(|p| if let Some(i) = p.i(hw) { p.quadro(i) }); }
        WM_LBUTTONDOWN | WM_MBUTTONDOWN => { com(|p| if let Some(i) = p.i(hw) { let a = p.barras[i].alvo(x as f32 / p.barras[i].e, &p.tema); p.barras[i].apertar(a) });
            if m == WM_LBUTTONDOWN && com(|p| p.i(hw).is_some_and(|i| { let b = &mut p.barras[i]; b.pegar(x as f32 / b.e, &p.modelo.apps) })) == Some(true) { SetCapture(hw); } }
        WM_CAPTURECHANGED => { com(|p| if let Some(i) = p.i(hw) { p.largar_icone(i); }); }
        WM_LBUTTONUP | WM_MBUTTONUP => {
            let mut r = RECT::default(); let _ = GetClientRect(hw, &mut r); let fora = x < 0 || y < 0 || x >= r.right || y >= r.bottom;
            let foi = com(|p| p.i(hw).is_some_and(|i| { let foi = p.largar_icone(i); if fora { p.barras[i].rastreia = false; p.barras[i].sair() } foi })) == Some(true); if GetCapture() == hw { let _ = ReleaseCapture(); } if foi || fora { return LRESULT(0); }
            // a maca abre o menu do sistema
            if com(|p| p.i(hw).is_some_and(|i| { let b = &mut p.barras[i]; let sim = b.papel == Papel::Topo && b.alvo(x as f32 / b.e, &p.tema) == Alvo::Iniciar; if sim { b.largar() } sim })) == Some(true) { menu(hw, x); return LRESULT(0); }
            let a = com(|p| p.i(hw).map(|i| p.soltar_botao(i, x, m == WM_MBUTTONUP))).flatten(); executar(a.unwrap_or(Acao::Nada)) }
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

unsafe extern "system" fn veio_para_frente(_: HWINEVENTHOOK, _: u32, hw: HWND, _: i32, _: i32, _: u32, _: u32) { let n = win::nossa(hw); if !n { troca::usada(hw) } com(|p| p.frente_mudou(n)); }

fn maca() -> icones::Icone { if originais::tem(icones::Icone::Apple) { icones::Icone::Apple } else { icones::Icone::Folha } }
thread_local! { static MACA: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
thread_local! { static CASCA: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
unsafe extern "system" fn proc_ciclo(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_TIMER if wp.0 == 2 => { let _ = KillTimer(Some(hw), 2); com(|p| if !p.barras.is_empty() && p.medir_telas() != p.telas { p.montar() }); }
        WM_TIMER if wp.0 == 3 => { com(|p| { p.encostar(false); p.conferir_telas() }); }
        WM_TIMER if wp.0 == 4 => { let _ = KillTimer(Some(hw), 4); troca::mostrar() }
        WM_TIMER => { com(|p| if !p.barras.is_empty() { p.meio_segundo() }); }
        troca::AVISO if matches!(wp.0, troca::PROXIMA | troca::ANTERIOR) && !troca::aberta() => { com(|p| p.trocar_janela(wp.0 == troca::ANTERIOR, l.0 != 0)); SetTimer(Some(hw), 4, troca::ESPERA, None); }
        troca::AVISO => troca::pedir(wp.0),
        inicio::TECLA => executar(Acao::Inicio(None)),
        originais::AVISO => {
            originais::esquecer(); let (falhas, qual) = (wp.0, l.0 as usize); com(|p| { if falhas == 0 && qual > 0 && !MACA.take() { p.cfg.icone_inicio = Some(icones::Icone::TODOS[qual - 1].0) } p.mudou() }); if let Some(d) = com(|p| p.dados()) { ajustes::atualizar(d) }
            if falhas > 0 { std::thread::spawn(move || { let s = if qual > 0 { "Não consegui baixar o ícone, ou o arquivo não era o esperado. Nada foi trocado.".to_string() } else { format!("{falhas} ícones não vieram, ou o arquivo não era o esperado. Os outros já estão prontos.") }; MessageBoxW(None, &windows::core::HSTRING::from(s), w!("Lumaero"), MB_ICONWARNING | MB_SETFOREGROUND); }); }
        }
        inicio::MUDOU => { com(|p| { p.conferir_telas(); for b in &mut p.barras { b.acordar() } }); }
        m if m == CASCA.get() && m != 0 => if wp.0 == 0x8006 { com(|p| p.chamou(l.0)); }, // uma janela piscou
        bandeja::AVISO => { com(|p| p.bandeja_mudou()); }
        WM_HOTKEY => { com(|p| if p.barras.is_empty() { p.meio_segundo(); p.montar(); if p.cfg.titulos { titulos::ligar(true, &p.tema) } } else { p.desligar() }); }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => { SetTimer(Some(hw), 2, 700, None); } // espera o Windows acabar de arrumar os monitores
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}

fn classe(nome: PCWSTR, f: WNDPROC) { unsafe { RegisterClassW(&WNDCLASSW { lpfnWndProc: f, hInstance: GetModuleHandleW(None).unwrap().into(), lpszClassName: nome, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0), ..Default::default() }); } }
#[cfg(test)] pub use proc_vidro as vidro_de_teste;
pub unsafe extern "system" fn proc_vidro(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(hw, m, wp, l) }

/// Imagem com todos os temas, usando apps comuns do Windows.
fn folha(arq: &Path) -> Result<()> {
    let windir = std::env::var("WINDIR").unwrap_or_default();
    let mut m = Modelo::com_apps([("Explorador", format!("{windir}\\explorer.exe")), ("Bloco de Notas", modelo::sistema("notepad.exe")), ("Terminal", modelo::sistema("cmd.exe")), ("Tarefas", modelo::sistema("taskmgr.exe")), ("Painel", modelo::sistema("control.exe")), ("Registro", format!("{windir}\\regedit.exe")), ("Lupa", modelo::sistema("magnify.exe"))].iter().map(|(n, e)| App::de_programa(n, e)).collect());
    for (i, a) in m.apps.iter_mut().enumerate() { if i % 2 == 0 { a.janelas = vec![i as isize + 1; 1 + i / 4] } } m.ativa = 1;
    let (w, a, vao, col) = (560usize, 180usize, 10usize, 2usize); let ts = Tema::todos(); let (larg, alt) = (col * (w + vao) + vao, ts.len().div_ceil(col) * (a + vao) + vao); let mut out = vec![255u8; larg * alt * 4]; let cfg = Config { icone_inicio: None, ..Default::default() };
    for (k, t) in ts.iter().enumerate() {
        let Some(px) = barra::retrato(t, &cfg, &m, w as i32, a as i32, 1., &("12:00".into(), "01/01/2027".into()), &(String::new(), "sex. 1 de jan.  12:00".into())) else { continue }; let (x0, y0) = (vao + (k % col) * (w + vao), vao + (k / col) * (a + vao));
        for y in 0..a { let d = ((y0 + y) * larg + x0) * 4; out[d..d + w * 4].copy_from_slice(&px[y * w * 4..][..w * 4]) }
    }
    win::salvar_png(arq, &out, larg as u32, alt as u32)
}

fn main() -> Result<()> {
    unsafe {
        let args: Vec<String> = std::env::args().collect(); let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); OleInitialize(None)?;
        if args.len() == 3 && args[1] == "--folha" { return folha(Path::new(&args[2])); }
        if args.len() == 4 && args[1] == "--vigia" { win::vigiar(args[2].parse().unwrap_or(0), args[3].parse().unwrap_or(0)); return Ok(()); }
        let _unica = CreateMutexW(None, true, w!("Lumaero-unica"))?; if GetLastError() == ERROR_ALREADY_EXISTS { return Ok(()); }
        win::menus_escuros(); classe(w!("LumaeroVidro"), Some(proc_vidro)); classe(w!("LumaeroBarra"), Some(proc_barra)); classe(w!("LumaeroPrevia"), Some(proc_previa)); classe(w!("LumaeroTroca"), Some(troca::procedimento)); classe(w!("LumaeroAjustes"), Some(ajustes::procedimento)); classe(w!("LumaeroTitulo"), Some(titulos::procedimento)); classe(w!("LumaeroCiclo"), Some(proc_ciclo)); classe(w!("LumaeroInicio"), Some(inicio::procedimento)); inicio::atualizar_lista(); classe(w!("LumaeroMenu"), Some(menu::procedimento)); classe(w!("LumaeroEfeito"), Some(efeito::procedimento)); classe(w!("Shell_TrayWnd"), Some(bandeja::procedimento));
        let ciclo = janela(w!("LumaeroCiclo"), WINDOW_EX_STYLE(0), None)?; let mut p = Prog::novo(ciclo); win::criar_vigia(p.estado); p.montar(); if p.cfg.titulos { titulos::ligar(true, &p.tema) } let ciclo = p.ciclo; PROG.set(Some(p));
        let _ = RegisterHotKey(Some(ciclo), 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'B' as u32); SetTimer(Some(ciclo), 1, 500, None); SetTimer(Some(ciclo), 3, 140, None); CASCA.set(RegisterWindowMessageW(w!("SHELLHOOK"))); let _ = RegisterShellHookWindow(ciclo);
        let _gancho = SetWinEventHook(EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZESTART, None, Some(minimizou), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        let _frente = SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(veio_para_frente), 0, 0, WINEVENT_OUTOFCONTEXT);
        let mut m = MSG::default(); while GetMessageW(&mut m, None, 0, 0).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
        PROG.set(None); Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    /// Abrir e fechar menus muitas vezes nao pode acumular memoria: cargo test menu_memoria -- --ignored --nocapture
    #[test] #[ignore] fn menu_memoria() {
        unsafe {
            let _ = OleInitialize(None); classe(w!("LumaeroInicio"), Some(inicio::procedimento)); classe(w!("LumaeroVidro"), Some(proc_vidro)); classe(w!("LumaeroAjustes"), Some(ajustes::procedimento)); inicio::atualizar_lista(); let temas = Tema::todos();
            let bomba = |ms: u128| { let i = Instant::now(); let mut m = MSG::default(); while i.elapsed().as_millis() < ms { while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); } std::thread::sleep(Duration::from_millis(2)) } }; bomba(1500);
            let mem = || { let s = std::process::Command::new("powershell").args(["-NoProfile", "-Command", &format!("(Get-Process -Id {}).PrivateMemorySize64", std::process::id())]).output().unwrap(); String::from_utf8_lossy(&s.stdout).trim().parse::<f64>().unwrap_or(0.) / 1048576. }; println!("inicio {:.0} MB", mem());
            let tela = RECT { left: -9000, top: 0, right: -7080, bottom: 1080 }; let area = RECT { left: -9000, top: 0, right: -8000, bottom: 900 };
            for v in 0..4 { for (n, q) in [("metro", plantas::MenuIni::Metro), ("launchpad", plantas::MenuIni::Launchpad), ("win7", plantas::MenuIni::Win7)] { for _ in 0..4 { inicio::alternar(inicio::Origem { x: -8900, topo: 1048, teto: tela.top, solta: false, acima: 0, mon: tela, e: 1., entra: None, sai: None, agrupa: true }, q, vec![], &temas[0], icones::Icone::Win7, &None); bomba(450); inicio::fechar(); bomba(270) } println!("volta {v} {n}: {:.0} MB", mem()) }
                for k in 0..4 { ajustes::abrir(ajustes::Dados { cfg: Config::default(), tema: temas[k].clone(), temas: temas.clone(), icone: icones::Icone::Win7 }, 6, area, 1.); bomba(300); ajustes::fechar(); bomba(200) } println!("volta {v} ajustes: {:.0} MB", mem()) }
        }
    }
    /// Gasto de cada menu Iniciar aberto e parado, fora da tela: cargo test menu_parado -- --ignored --nocapture
    #[test] #[ignore] fn menu_parado() {
        unsafe {
            use windows::Win32::System::Threading::{GetCurrentThread, GetThreadTimes}; let _ = OleInitialize(None); classe(w!("LumaeroInicio"), Some(inicio::procedimento)); classe(w!("LumaeroVidro"), Some(proc_vidro)); inicio::atualizar_lista();
            let cpu = || { let mut f = [FILETIME::default(); 4]; let [a, b, c, d] = &mut f; let _ = GetThreadTimes(GetCurrentThread(), a, b, c, d); (f[2].dwLowDateTime as f64 + f[3].dwLowDateTime as f64) / 1e4 };
            let bomba = |ms: u128| { let i = Instant::now(); let mut m = MSG::default(); while i.elapsed().as_millis() < ms { while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); } std::thread::sleep(Duration::from_millis(2)) } }; bomba(1500);
            for (q, _) in &plantas::MenuIni::TODOS[1..] { inicio::alternar(inicio::Origem { x: -8900, topo: 1048, teto: 0, solta: false, acima: 0, mon: RECT { left: -9000, top: 0, right: -7080, bottom: 1080 }, e: 1., entra: None, sai: None, agrupa: true }, *q, vec![], &Tema::todos()[0], icones::Icone::Win7, &None); let a = cpu(); bomba(900); let b = cpu(); bomba(1200); println!("{q:?}: abrir {:.0} ms, parado {:.1}% de um nucleo", b - a, (cpu() - b) / 12.); inicio::fechar(); bomba(280) }
        }
    }
    /// Mensagens de mouse de verdade em duas barras escondidas: arrastar troca a ordem nas duas e grava; soltar fora nao clica.
    #[test] fn arrastar_pela_janela() {
        unsafe {
            let _ = OleInitialize(None); classe(w!("LumaeroBarraTeste"), Some(proc_barra)); let arq = tema::pasta().join("fixados.json"); let _ = std::fs::remove_file(&arq);
            let apps = (0..6).map(|i| { let mut a = App::de_programa(&i.to_string(), &modelo::sistema("notepad.exe")); a.id = i.to_string(); a.fixo = i != 5; a }).collect(); let base = Tema::todos()[0].clone(); let cfg = Config::default();
            let telas = [RECT { left: -9000, top: 0, right: -7080, bottom: 1080 }, RECT { left: -7080, top: 0, right: -5714, bottom: 768 }]; let hs: Vec<HWND> = telas.iter().map(|r| CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED, w!("LumaeroBarraTeste"), w!(""), WS_POPUP, r.left, r.bottom - crate::barra::TELA as i32, r.right - r.left, crate::barra::TELA as i32, None, None, None, None).unwrap()).collect();
            let mut p = Prog { cfg, frente: Default::default(), encaixe: (0., 0., 0.), tema: base.clone(), base, espiando: false, modelo: Modelo::com_apps(apps), barras: telas.iter().zip(&hs).map(|(r, h)| Barra::nova(*h, vec![], *r, r.bottom, 1.).unwrap()).collect(), previa: None, iniciar: None, hora: agora(), ciclo: HWND::default(), telas: vec![], estado: 0, espera: 0 }; for i in 0..2 { p.pintar(i) } PROG.set(Some(p));
            let meio = |i: usize, n: usize| com(|p| (p.barras[i].m.cel[n].x + p.barras[i].m.cel[n].w / 2.) as i32).unwrap(); let ordem = || com(|p| p.modelo.apps.iter().map(|a| a.id.clone()).collect::<String>()).unwrap(); let manda = |h: HWND, m: u32, x: i32, y: i32, b: usize| { SendMessageW(h, m, Some(WPARAM(b)), Some(LPARAM((y as isize) << 16 | (x as isize & 0xffff)))); };
            let arrasta = |i: usize, de: i32, ate: i32, y: i32| { manda(hs[i], WM_MOUSEMOVE, de, 90, 0); manda(hs[i], WM_LBUTTONDOWN, de, 90, 1); for k in 1..=12 { manda(hs[i], WM_MOUSEMOVE, de + (ate - de) * k / 12, 90, 1); com(|p| p.quadro(i)); } if let Ok(d) = std::env::var("SAIDA") { com(|p| { let s = &p.barras[i].pincel.sup; let mut px = s.pixels().to_vec(); for q in px.chunks_exact_mut(4) { let a = 1. - q[3] as f32 / 255.; for (c, f) in [150., 110., 60.].iter().enumerate() { q[c] = (q[c] as f32 + f * a).min(255.) as u8 } q[3] = 255 } win::salvar_png(Path::new(&format!("{d}/arrasto{i}.png")), &px, s.w as u32, s.a as u32).unwrap() }); } manda(hs[i], WM_LBUTTONUP, ate, y, 0); };
            arrasta(0, meio(0, 0), meio(0, 3) + 4, 90); assert_eq!(ordem(), "123045"); let n = registro::Nossos::ler(); assert_eq!(n.ordem, ["1", "2", "3", "0", "4"]); // so os fixados ficam gravados
            arrasta(1, meio(1, 4), meio(1, 1) - 4, -300); assert_eq!(ordem(), "142305"); assert!(com(|p| !p.barras[1].levando() && !p.barras[1].dentro).unwrap()); assert!(GetCapture() != hs[1]);
            // botao solto sem a barra saber (outro programa roubou o mouse): o arrasto termina sozinho
            manda(hs[0], WM_LBUTTONDOWN, meio(0, 2), 90, 1); manda(hs[0], WM_MOUSEMOVE, meio(0, 2) + 20, 90, 1); assert!(com(|p| p.barras[0].levando()).unwrap()); manda(hs[0], WM_MOUSEMOVE, meio(0, 2), 90, 0); assert!(!com(|p| p.barras[0].levando()).unwrap());
            PROG.set(None); for h in hs { let _ = DestroyWindow(h); } let _ = std::fs::remove_file(arq);
        }
    }
    #[test] fn nome_bonito() { assert!(win::nome_do_programa(&modelo::sistema("notepad.exe")).is_some()); }
    /// Quanto custa cada quadro, por tema: cargo test --release custo -- --ignored --nocapture
    #[test] #[ignore] fn custo_por_quadro() {
        unsafe { let _ = OleInitialize(None); } let m = Modelo::com_apps((0..14).map(|i| { let mut a = App::de_programa(&i.to_string(), &modelo::sistema("notepad.exe")); a.id = i.to_string(); a.janelas = vec![i + 1]; a }).collect());
        let mut b = Barra::nova(HWND::default(), vec![], RECT { right: 1920, bottom: 1080, ..Default::default() }, 1080, 1.).unwrap(); b.entrada = 1.; b.luz = 900.; b.sobre = Alvo::App(6); let h = agora();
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
        unsafe { let _ = OleInitialize(None); let ex = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT; let mut b = Barra::nova(HWND::default(), vec![], RECT { right: 1920, bottom: 1080, ..Default::default() }, 1080, 1.).unwrap(); b.cena = CreateWindowExW(ex, w!("STATIC"), None, WS_POPUP, 0, -500, 1, 1, None, None, None, None).unwrap(); b.monitor.top = -5000; b.base = -3000;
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
    /// Menu, Iniciar e personalizacao com vidro de verdade, sobre um fundo listrado nosso. Depois mede o mouse andando na janela. SAIDA=pasta cargo test telas_ao_vivo -- --ignored
    #[test] #[ignore] fn telas_ao_vivo() { unsafe {
        use composto::prova::{bombear, cria, foto}; use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes}; let _ = OleInitialize(None);
        for (n, f) in [(w!("LumaeroVidro"), proc_vidro as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT), (w!("LumaeroMenu"), menu::procedimento), (w!("LumaeroInicio"), inicio::procedimento), (w!("LumaeroAjustes"), ajustes::procedimento)] { classe(n, Some(f)) } inicio::atualizar_lista(); bombear(1500);
        thread_local! { static N: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; } unsafe extern "system" fn tirar(_: HWND, _: u32, id: usize, _: u32) { let _ = KillTimer(None, id); foto(100, 100, 780, 620, &format!("menu{}", N.get())); menu::cancelar() }
        let temas = Tema::todos(); let area = RECT { left: 100, top: 100, right: 880, bottom: 720 }; let fundo = cria(WINDOW_EX_STYLE(0), 100, 100, 780, 620, 1);
        for t in [0, 3, 7, 11] {
            let d = ajustes::Dados { cfg: Config::default(), tema: temas[t].clone(), temas: temas.clone(), icone: icones::Icone::Win7 }; let mut m = itens_rapidos(&d); m.push(Item::novo(12, "Gerenciador de Tarefas").simb("\u{E9D9}")); m.extend(itens_icone(&d)); N.set(t); SetTimer(None, 0, 500, Some(tirar)); menu::mostrar(300, 700, area, 1., &temas[t], m); bombear(80);
            inicio::alternar(inicio::Origem { x: 110, topo: 710, teto: area.top, solta: false, acima: 0, mon: area, e: 1., entra: None, sai: None, agrupa: true }, plantas::MenuIni::Original, vec![], &temas[t], icones::Icone::Win7, &None); bombear(700); foto(100, 100, 780, 620, &format!("inicio{t}")); inicio::fechar(); bombear(500);
        }
        for (q, t) in [(plantas::MenuIni::Metro, 0), (plantas::MenuIni::Launchpad, 9), (plantas::MenuIni::Spotlight, 8), (plantas::MenuIni::Xp, 0)] {
            let i = Instant::now(); inicio::alternar(inicio::Origem { x: 110, topo: 710, teto: area.top, solta: false, acima: 0, mon: area, e: 1., entra: None, sai: None, agrupa: true }, q, vec![("Bloco de notas".into(), modelo::sistema("notepad.exe")), ("Terminal".into(), modelo::sistema("cmd.exe"))], &temas[t], icones::Icone::Win7, &None); let abriu = i.elapsed().as_millis(); let hw = FindWindowW(w!("LumaeroInicio"), None).unwrap(); if q == plantas::MenuIni::Spotlight { bombear(60); for c in "pain".encode_utf16() { let _ = PostMessageW(Some(hw), WM_CHAR, WPARAM(c as usize), LPARAM(0)); } }
            bombear(900); println!("{q:?}: abriu em {abriu} ms"); foto(100, 100, 780, 620, &format!("vivo_{q:?}")); let _ = PostMessageW(Some(hw), WM_MOUSEWHEEL, WPARAM((-120i16 as u16 as usize) << 16), LPARAM(0)); bombear(400); if q == plantas::MenuIni::Launchpad { foto(100, 100, 780, 620, "vivo_pagina2") } inicio::fechar(); bombear(400);
        }
        let d = ajustes::Dados { cfg: Config::default(), tema: temas[0].clone(), temas: temas.clone(), icone: icones::Icone::Win7 }; ajustes::abrir(d, 6, area, 1.); let hw = FindWindowW(w!("LumaeroAjustes"), None).unwrap(); let _ = SetWindowPos(hw, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); bombear(300);
        let cpu = || { let mut f = [FILETIME::default(); 4]; let [a, b, c, d] = &mut f; let _ = GetProcessTimes(GetCurrentProcess(), a, b, c, d); (f[2].dwLowDateTime as f64 + f[3].dwLowDateTime as f64) / 1e4 }; let (i, c) = (Instant::now(), cpu()); let mut q = 0; while i.elapsed().as_secs() < 3 { q += 1; let (x, y) = (200 + (q * 3) % 520, 60 + (q / 40 * 7) % 400); let _ = PostMessageW(Some(hw), WM_MOUSEMOVE, WPARAM(0), LPARAM((y << 16 | x) as isize)); bombear(1) }
        println!("mouse andando na janela: {:.0}% de um nucleo ({q} movimentos)", (cpu() - c) / 30.); bombear(200); foto(100, 100, 780, 620, "ajustes_vivo"); let _ = PostMessageW(Some(hw), WM_CLOSE, WPARAM(0), LPARAM(0)); bombear(100); let _ = DestroyWindow(fundo);
    } }
    /// O menu, mesmo ativado de novo, fica entre a barra e o resto. Fora da tela.
    #[test] fn menu_fica_atras_da_barra() { unsafe {
        let _ = OleInitialize(None); classe(w!("LumaeroInicio"), Some(inicio::procedimento)); classe(w!("LumaeroVidro"), Some(proc_vidro)); let mon = RECT { left: -9000, top: 0, right: -7080, bottom: 1080 }; let nova = || { let h = janela(w!("LumaeroVidro"), WINDOW_EX_STYLE(0), None).unwrap(); let _ = SetWindowPos(h, None, -9000, 1040, 1920, 40, SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_NOZORDER); h }; let topo = nova(); let barra = nova();
        inicio::alternar(inicio::Origem { x: -8900, topo: 1040, teto: 28, solta: true, acima: barra.0 as isize, mon, e: 1., entra: None, sai: None, agrupa: true }, plantas::MenuIni::Launchpad, vec![], &Tema::todos()[0], icones::Icone::Win7, &None);
        let ordem = || { let mut v = vec![]; let mut j = GetTopWindow(None); while let Ok(h) = j { let mut n = [0u16; 40]; let k = GetClassNameW(h, &mut n) as usize; let mut p = 0; GetWindowThreadProcessId(h, Some(&mut p)); if p == std::process::id() && String::from_utf16_lossy(&n[..k]) == "LumaeroInicio" { v.push(0) } else if h == barra { v.push(1) } else if h == topo { v.push(2) } else if p == std::process::id() && GetWindow(inicio::mao(), GW_OWNER).is_ok_and(|d| d == h) { v.push(3) } j = GetWindow(h, GW_HWNDNEXT) } v };
        assert_eq!(ordem(), [1, 0, 3, 2]); win::por_cima(inicio::mao()); assert_eq!(ordem(), [1, 0, 3, 2]); let _ = SetForegroundWindow(inicio::mao()); assert_eq!(ordem(), [1, 0, 3, 2]); assert!(inicio::cobre(&mon)); let mut r = RECT::default(); let _ = GetWindowRect(inicio::mao(), &mut r); assert_eq!(r, mon);
        let h = inicio::mao(); let _ = SendMessageW(h, WM_CLOSE, None, None); let i = Instant::now(); let mut m = MSG::default(); while i.elapsed().as_millis() < 500 { while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); } std::thread::sleep(Duration::from_millis(3)) } assert!(!IsWindow(Some(h)).as_bool() && !inicio::cobre(&mon)); for j in [topo, barra] { let _ = DestroyWindow(j); }
    } }
    /// Botoes do 7 (fechado, aberto, ativo; sem e com o mouse) e o Iniciar normal, aceso e apertado, em tamanho dobrado. SAIDA=pasta cargo test brilho_do_7 -- --ignored
    #[test] #[ignore] fn brilho_do_7() {
        unsafe { let _ = OleInitialize(None); } let (w, a) = (640usize, 200usize); let mut out = vec![0u8; w * a * 7 * 4]; let t = &Tema::todos()[0]; let cfg = Config::default(); let h = ("12:00".to_string(), "28/12/2026".to_string());
        let m = Modelo::com_apps(["explorer.exe", "notepad.exe", "cmd.exe"].iter().enumerate().map(|(i, n)| { let mut a = App::de_programa(&i.to_string(), &if i == 0 { format!("{}\\explorer.exe", std::env::var("WINDIR").unwrap()) } else { modelo::sistema(n) }); a.id = i.to_string(); if i > 0 { a.janelas = vec![i as isize] } a }).collect());
        for (k, (alvo, aperta)) in [(Alvo::Nada, 0.), (Alvo::App(0), 0.), (Alvo::App(1), 0.), (Alvo::App(2), 0.), (Alvo::App(0), 1.), (Alvo::Iniciar, 0.), (Alvo::Iniciar, 1.)].into_iter().enumerate() {
            let mut b = Barra::nova(HWND::default(), vec![], RECT { right: w as i32, bottom: 700, ..Default::default() }, 700, 2.).unwrap(); b.tipo_iniciar = icones::Icone::Win7Original; b.testar(alvo, aperta, &m, t, &cfg, &h); let px = b.pincel.sup.pixels(); let y0 = b.pincel.sup.a as usize - a;
            for y in 0..a { for x in 0..w { let s = &px[((y0 + y) * w + x) * 4..][..4]; let o = ((k * a + y) * w + x) * 4; let f = [t.vidro.b, t.vidro.g, t.vidro.r]; for c in 0..3 { let base = 120. * 0.6 + f[c] * 255. * 0.4; out[o + c] = (s[c] as f32 + base * (1. - s[3] as f32 / 255.)).min(255.) as u8 } out[o + 3] = 255 } }
        }
        win::salvar_png(Path::new(&format!("{}/brilho.png", std::env::var("SAIDA").unwrap())), &out, w as u32, a as u32 * 7).unwrap();
    }
}
