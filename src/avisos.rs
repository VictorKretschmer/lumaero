//! O numero no icone (mensagens do Discord) e o progresso (downloads). Os programas mandam isso para a janela que estiver na propriedade
//! "TaskbandHWND" da barra; a nossa barra aponta para esta, que guarda uma copia e repassa tudo para a do Windows.
use crate::win;
use std::{cell::RefCell, collections::HashMap, sync::Arc};
use windows::{core::w, Win32::{Foundation::*, System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::*}};

pub const AVISO: u32 = WM_APP + 63;
const VALOR: u32 = WM_USER + 64;
const ESTADO: u32 = WM_USER + 65;
const SELO: u32 = WM_USER + 79;
pub const LADO: i32 = 32;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Jeito { Anda, Para, Erro, Sem }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Prog { pub quanto: f32, pub jeito: Jeito }
pub struct Selo { pub chave: u64, pub px: Vec<u8> }
#[derive(Default, Clone)]
struct Um { valor: u16, estado: u32, selo: Option<Arc<Selo>> }
#[derive(Default)]
struct Estado { jan: isize, avisa: isize, pendente: bool, seq: u64, l: HashMap<isize, Um> }
thread_local! { static E: RefCell<Estado> = RefCell::default(); }

impl Um {
    fn prog(&self) -> Option<Prog> { let quanto = self.valor as f32 / 65534.; Some(Prog { quanto: quanto.min(1.), jeito: match self.estado { 0 => return None, s if s & 4 != 0 => Jeito::Erro, s if s & 8 != 0 => Jeito::Para, s if s & 2 != 0 => Jeito::Anda, _ => Jeito::Sem } }) }
    /// true = muda algo que aparece. O valor chega muitas vezes por segundo: so conta de um em um por cento.
    fn mudar(&mut self, m: u32, v: isize) -> bool {
        match m {
            VALOR => { let v = v.clamp(0, 65534) as u16; let muda = self.estado & 14 == 0 || self.valor / 655 != v / 655; self.valor = v; if self.estado & 14 == 0 { self.estado = 2 } muda }
            ESTADO => { let v = v as u32 & 15; let muda = self.estado != v; self.estado = v; if v == 0 { self.valor = 0 } muda }
            _ => false,
        }
    }
}
/// `barra` e a nossa Shell_TrayWnd; `avisa` recebe AVISO quando algo muda.
pub fn ligar(barra: HWND, avisa: HWND) { unsafe {
    if E.with_borrow(|e| e.jan != 0) { return; } let Ok(m) = GetModuleHandleW(None) else { return };
    let Ok(j) = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("LumaeroAvisos"), None, WS_POPUP, 0, 0, 0, 0, None, None, Some(m.into()), None) else { return };
    E.with_borrow_mut(|e| { e.jan = j.0 as isize; e.avisa = avisa.0 as isize }); let _ = SetPropW(barra, w!("TaskbandHWND"), Some(HANDLE(j.0)));
} }
pub fn desligar() { let j = E.with_borrow_mut(|e| { let j = e.jan; *e = Estado { seq: e.seq, ..Default::default() }; j }); if j != 0 { unsafe { let _ = DestroyWindow(win::h(j)); } } }
/// O que mostrar para um app com estas janelas: o ultimo selo e o progresso de quem esta trabalhando.
pub fn de(js: &[isize]) -> (Option<Arc<Selo>>, Option<Prog>) { E.with_borrow(|e| { let v = || js.iter().filter_map(|j| e.l.get(j)); (v().filter_map(|u| u.selo.clone()).max_by_key(|s| s.chave), v().find_map(Um::prog)) }) }
/// "(3) Discord": quem nao manda selo costuma contar no titulo.
pub fn no_titulo(t: &str) -> u32 { t.strip_prefix('(').and_then(|r| r.split_once(')')).and_then(|(n, _)| n.trim_end_matches('+').parse().ok()).unwrap_or(0) }
/// Nos navegadores o numero e de um site qualquer, e nao do programa.
pub fn navegador(exe: &str) -> bool { let n = exe.rsplit('\\').next().unwrap_or("").to_lowercase(); ["chrome.exe", "msedge.exe", "firefox.exe", "brave.exe", "opera.exe", "vivaldi.exe", "zen.exe"].contains(&n.as_str()) }
/// Depois de desenhar, o proximo aviso volta a chamar.
pub fn visto() { E.with_borrow_mut(|e| { e.pendente = false; e.l.retain(|j, _| unsafe { IsWindow(Some(win::h(*j))) }.as_bool()) }) }

pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    if m < WM_USER || m >= WM_APP { return DefWindowProcW(hw, m, wp, l); }
    if matches!(m, VALOR | ESTADO | SELO) {
        // o icone so vale enquanto o programa espera a resposta: copia agora
        let px = if m == SELO && l.0 != 0 { win::desenhar_icone(l.0 as u32, LADO) } else { None };
        let chama = E.with_borrow_mut(|e| { e.seq += 1; let s = e.seq; let u = e.l.entry(wp.0 as i32 as isize).or_default(); let muda = if m == SELO { let tinha = u.selo.is_some(); if px.is_some() && u.selo.as_ref().map(|s| &s.px) == px.as_ref() { false } else { u.selo = px.map(|px| Arc::new(Selo { chave: s, px })); tinha || u.selo.is_some() } } else { u.mudar(m, l.0) }; let c = muda && !e.pendente; if c { e.pendente = true } c.then_some(e.avisa) });
        if let Some(a) = chama { let _ = PostMessageW(Some(win::h(a)), AVISO, WPARAM(0), LPARAM(0)); }
    }
    let real = win::barra_principal().map_or(HWND::default(), |b| HWND(GetPropW(b, w!("TaskbandHWND")).0)); let mut r = 0usize;
    if !real.is_invalid() && real != hw { SendMessageTimeoutW(real, m, wp, l, SMTO_ABORTIFHUNG, 800, Some(&mut r)); } LRESULT(r as isize)
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn titulo_e_progresso() {
        assert_eq!([no_titulo("(3) Discord | #geral"), no_titulo("(99+) WhatsApp"), no_titulo("Discord (3)"), no_titulo("(rascunho) texto"), no_titulo("")], [3, 99, 0, 0, 0]); assert!(navegador("C:\\x\\Chrome.exe") && !navegador("C:\\x\\Discord.exe"));
        let mut u = Um::default(); assert!(u.prog().is_none()); assert!(u.mudar(VALOR, 32767)); assert_eq!(u.prog().unwrap(), Prog { quanto: 0.5, jeito: Jeito::Anda }); assert!(!u.mudar(VALOR, 32800)); assert!(u.mudar(ESTADO, 8)); assert_eq!(u.prog().unwrap().jeito, Jeito::Para); assert!(u.mudar(ESTADO, 0)); assert!(u.prog().is_none()); assert!(u.mudar(ESTADO, 1)); assert_eq!(u.prog().unwrap().jeito, Jeito::Sem)
    }
    /// Um programa de verdade, pelo caminho oficial do Windows (ITaskbarList3). A barra em uso aponta para ca so durante o teste.
    #[test] #[ignore] fn pelo_caminho_oficial() { unsafe {
        use windows::Win32::{System::Com::*, UI::Shell::*}; let inst = GetModuleHandleW(None).unwrap(); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedimento), lpszClassName: w!("LumaeroAvisos"), hInstance: inst.into(), ..Default::default() });
        let barra = FindWindowW(w!("Shell_TrayWnd"), None).unwrap(); let antes = GetPropW(barra, w!("TaskbandHWND")); println!("barra {barra:?} da nossa: {}, antes {antes:?}", win::barra_principal() != Some(barra)); ligar(barra, HWND::default()); let eu = E.with_borrow(|e| e.jan); println!("agora {:?} eu {eu:x}", GetPropW(barra, w!("TaskbandHWND")));
        let dono = CreateWindowExW(WS_EX_TOOLWINDOW, w!("STATIC"), None, WS_POPUP, 2000, 300, 10, 10, None, None, None, None).unwrap(); let d = dono.0 as isize;
        let t = std::thread::spawn(move || { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); let b: ITaskbarList3 = CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER).unwrap(); let w = win::h(d); let r = (b.HrInit().is_ok(), b.SetProgressValue(w, 30, 100).is_ok(), b.SetProgressState(w, TBPF_PAUSED).is_ok(), b.SetOverlayIcon(w, LoadIconW(None, IDI_ERROR).unwrap(), w!("3 mensagens")).is_ok()); println!("{r:?}") });
        let i = std::time::Instant::now(); while i.elapsed().as_millis() < 1500 { let mut m = MSG::default(); while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); } std::thread::sleep(std::time::Duration::from_millis(5)) } t.join().unwrap();
        let (s, p) = de(&[d]); if antes.0.is_null() { let _ = RemovePropW(barra, w!("TaskbandHWND")); } else { let _ = SetPropW(barra, w!("TaskbandHWND"), Some(antes)); } desligar(); let _ = DestroyWindow(dono); println!("progresso {p:?}, selo {:?}", s.as_ref().map(|s| s.px.chunks_exact(4).filter(|c| c[3] > 0).count())); let p = p.unwrap(); assert!((p.quanto - 0.3).abs() < 0.01 && p.jeito == Jeito::Para); assert!(s.is_some())
    } }
}
