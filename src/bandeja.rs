//! Icones de segundo plano. Os programas avisam a janela "Shell_TrayWnd" que estiver por cima;
//! a nossa escuta, guarda uma copia e repassa tudo para a do Windows, que continua em dia.
use crate::{registro, win};
use std::cell::RefCell;
use windows::{
    core::w,
    Win32::{Foundation::*, System::{DataExchange::COPYDATASTRUCT, LibraryLoader::GetModuleHandleW}, UI::WindowsAndMessaging::*},
};

#[derive(Clone)]
pub struct Icone { pub dono: isize, pub uid: u32, guid: [u8; 16], pub msg: u32, pub versao: u32, pub dica: String, oculto: bool, pub fixo: bool, pub chave: u64, pub p: Vec<u8>, pub g: Vec<u8> }

#[derive(Default)]
struct Estado { jan: isize, real: isize, aviso: isize, seq: u64, l: Vec<Icone> }
thread_local! { static E: RefCell<Estado> = RefCell::default(); static ULTIMO: std::cell::Cell<(isize, u32, Option<std::time::Instant>)> = const { std::cell::Cell::new((0, 0, None)) }; }

pub const AVISO: u32 = WM_APP + 1;

/// Pedido de um programa, ja separado em campos.
#[derive(Debug, PartialEq)]
struct Pedido { tipo: u32, dono: isize, uid: u32, flags: u32, msg: u32, icone: u32, dica: String, estado: u32, mascara: u32, versao: u32, guid: [u8; 16] }

fn ler(b: &[u8]) -> Option<Pedido> {
    if b.len() < 8 + 952 { return None; }
    let n = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()); if n(0) != 0x3475_3423 { return None; }
    let tip: Vec<u16> = b[32..288].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect();
    let flags = n(20); let guid = if flags & 32 != 0 { b[944..960].try_into().unwrap() } else { [0; 16] };
    Some(Pedido { tipo: n(4), dono: n(12) as i32 as isize, uid: n(16), flags, msg: n(24), icone: n(28), dica: String::from_utf16_lossy(&tip), estado: n(288), mascara: n(292), versao: n(808), guid })
}
/// So uma mudanca (a dica, por exemplo) de um icone que nao vimos nascer: nao da para mostrar ainda.
fn falta(p: &Pedido) -> bool { p.tipo == 1 && p.flags & 3 != 3 }
/// Rede, volume e bateria: a barra ja tem os dela.
fn do_sistema(g: &[u8; 16]) -> bool { (0x7820_AE73..=0x7820_AE77).contains(&u32::from_le_bytes(g[..4].try_into().unwrap())) }

impl Estado {
    /// Respondemos que esse icone nao existe: os programas entao mandam ele inteiro de novo.
    fn pedir_inteiro(&self, p: &Pedido) -> bool { falta(p) && !do_sistema(&p.guid) && !self.l.iter().any(|x| if p.guid != [0; 16] { x.guid == p.guid } else { x.dono == p.dono && x.uid == p.uid }) }
    fn aplicar(&mut self, p: Pedido) -> bool {
        if do_sistema(&p.guid) { return false; }
        let mut i = self.l.iter().position(|x| if p.guid != [0; 16] { x.guid == p.guid } else { x.dono == p.dono && x.uid == p.uid });
        match p.tipo { 2 => { if let Some(i) = i { self.l.remove(i); } return i.is_some(); } 4 => { if let Some(i) = i { self.l[i].versao = p.versao } return false; } 0 | 1 => {} _ => return false }
        if i.is_none() {
            if falta(&p) { return false; }
            let fixo = registro::sempre_visivel(&win::exe_de(win::h(p.dono)), p.uid, &p.guid);
            self.l.push(Icone { dono: p.dono, uid: p.uid, guid: p.guid, msg: 0, versao: 0, dica: String::new(), oculto: false, fixo, chave: 0, p: vec![], g: vec![] }); i = Some(self.l.len() - 1);
        }
        let x = &mut self.l[i.unwrap()]; x.dono = p.dono; x.uid = p.uid;
        if p.flags & 1 != 0 { x.msg = p.msg } if p.flags & 4 != 0 { x.dica = p.dica } if p.flags & 8 != 0 && p.mascara & 1 != 0 { x.oculto = p.estado & 1 != 0 }
        if p.flags & 2 != 0 { let (a, b) = (win::desenhar_icone(p.icone, 16), win::desenhar_icone(p.icone, 32)); if let (Some(a), Some(b)) = (a, b) { if a != x.p { self.seq += 1; x.chave = self.seq; x.p = a; x.g = b } } }
        true
    }
}

/// (icones para mostrar, existe algum escondido?)
pub fn lista(aberta: bool, todos: bool) -> (Vec<Icone>, bool) {
    if todos { return (E.with_borrow(|e| e.l.iter().filter(|i| !i.oculto && !i.p.is_empty()).cloned().collect()), false); }
    E.with_borrow(|e| { let v = |f: bool| e.l.iter().filter(move |i| i.fixo == f && !i.oculto && !i.p.is_empty()).cloned(); let esc: Vec<Icone> = v(false).collect(); let tem = !esc.is_empty(); (if aberta { esc.into_iter().chain(v(true)).collect() } else { v(true).collect() }, tem) })
}
/// Tira icones de programas que fecharam sem avisar e mantem a nossa janela por cima da do Windows.
pub fn cuidar() {
    let (jan, mudou, aviso) = E.with_borrow_mut(|e| { let n = e.l.len(); e.l.retain(|i| unsafe { IsWindow(Some(win::h(i.dono))) }.as_bool()); (e.jan, n != e.l.len(), e.aviso) });
    unsafe {
        if jan != 0 && FindWindowW(w!("Shell_TrayWnd"), None).is_ok_and(|w| w.0 as isize != jan) { let _ = SetWindowPos(win::h(jan), Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
        if mudou { let _ = PostMessageW(Some(win::h(aviso)), AVISO, WPARAM(0), LPARAM(0)); }
    }
}

/// Pedidos de espaco na tela precisam chegar direto a barra do Windows: a nossa sai da frente por um instante.
pub fn com_a_do_windows<R>(f: impl FnOnce() -> R) -> R {
    let jan = E.with_borrow(|e| e.jan); let mover = |onde| if jan != 0 { unsafe { let _ = SetWindowPos(win::h(jan), Some(onde), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } };
    mover(HWND_BOTTOM); let r = f(); mover(HWND_TOPMOST); r
}
pub fn ligar(aviso: HWND) {
    if E.with_borrow(|e| e.jan != 0) { return; } let real = win::barra_principal().map_or(0, |w| w.0 as isize);
    unsafe {
        let Ok(m) = GetModuleHandleW(None) else { return }; let Ok(jan) = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST, w!("Shell_TrayWnd"), None, WS_POPUP, 0, 0, 0, 0, None, None, Some(m.into()), None) else { return };
        E.with_borrow_mut(|e| { e.jan = jan.0 as isize; e.real = real; e.aviso = aviso.0 as isize });
        let _ = SetWindowPos(jan, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        // pede para todos mostrarem o icone de novo, para a nossa copia comecar completa
        let _ = SendNotifyMessageW(HWND_BROADCAST, RegisterWindowMessageW(w!("TaskbarCreated")), WPARAM(0), LPARAM(0));
    }
}
/// A nossa barra no lugar da do Windows, se ligada.
pub fn janela() -> Option<HWND> { E.with_borrow(|e| (e.jan != 0).then(|| win::h(e.jan))) }
pub fn desligar() { let jan = E.with_borrow_mut(|e| { e.l.clear(); std::mem::take(&mut e.jan) }); if jan != 0 { unsafe { let _ = DestroyWindow(win::h(jan)); } } }

pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    if m != WM_COPYDATA && m != WM_COMMAND && m < WM_USER { return DefWindowProcW(hw, m, wp, l); }
    let mut nosso = false;
    if m == WM_COPYDATA && l.0 != 0 {
        let c = &*(l.0 as *const COPYDATASTRUCT); let b = if c.lpData.is_null() { &[][..] } else { std::slice::from_raw_parts(c.lpData as *const u8, c.cbData as usize) };
        if c.dwData == 1 { if let Some(p) = ler(b) {
            if E.with_borrow(|e| e.pedir_inteiro(&p)) { return LRESULT(0); } nosso = p.tipo == 0 && !do_sistema(&p.guid); let (mudou, aviso) = E.with_borrow_mut(|e| (e.aplicar(p), e.aviso)); if mudou { let _ = PostMessageW(Some(win::h(aviso)), AVISO, WPARAM(0), LPARAM(0)); }
        } }
        // "onde esta o meu icone?": perto do mouse, que acabou de clicar nele
        if c.dwData == 3 && b.len() >= 8 { let mut p = POINT::default(); let _ = GetCursorPos(&mut p); let d = if b[4] == 2 { 8 } else { -8 }; return LRESULT((((p.y + d) as u16 as isize) << 16) | (p.x + d) as u16 as isize); }
    }
    let mut real = E.with_borrow(|e| e.real);
    if !IsWindow(Some(win::h(real))).as_bool() { real = win::barra_principal().map_or(0, |w| w.0 as isize); E.with_borrow_mut(|e| e.real = real) }
    let mut r = 0usize; if real != 0 { SendMessageTimeoutW(win::h(real), m, wp, l, SMTO_ABORTIFHUNG, 1500, Some(&mut r)); }
    LRESULT(if nosso { 1 } else { r as isize })
}

/// Repassa o clique ao programa, no formato que ele pediu.
pub fn clicar(dono: isize, uid: u32, msg: u32, versao: u32, direito: bool) {
    unsafe {
        let mut pid = 0; let w = win::h(dono); GetWindowThreadProcessId(w, Some(&mut pid)); let _ = AllowSetForegroundWindow(pid); let mut p = POINT::default(); let _ = GetCursorPos(&mut p);
        let manda = |ev: u32| { let (a, b) = if versao >= 4 { (((p.y as u16 as usize) << 16) | p.x as u16 as usize, ((uid as u16 as isize) << 16) | ev as isize) } else { (uid as usize, ev as isize) }; let _ = SendNotifyMessageW(w, msg, WPARAM(a), LPARAM(b)); };
        if direito { manda(WM_RBUTTONDOWN); manda(WM_RBUTTONUP); if versao >= 3 { manda(WM_CONTEXTMENU) } return; }
        let (d, u, q) = ULTIMO.get(); let duplo = d == dono && u == uid && q.is_some_and(|q| q.elapsed().as_millis() < windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime() as u128);
        ULTIMO.set((dono, uid, if duplo { None } else { Some(std::time::Instant::now()) }));
        manda(if duplo { WM_LBUTTONDBLCLK } else { WM_LBUTTONDOWN }); manda(WM_LBUTTONUP); if versao >= 3 && !duplo { manda(WM_USER) } // NIN_SELECT
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn bytes(tipo: u32, flags: u32, dica: &str) -> Vec<u8> {
        let mut b = vec![0u8; 964]; let mut p = |o: usize, v: u32| b[o..o + 4].copy_from_slice(&v.to_le_bytes());
        p(0, 0x3475_3423); p(4, tipo); p(8, 956); p(12, 77); p(16, 5); p(20, flags); p(24, 1025); p(808, 4); for (i, c) in dica.encode_utf16().enumerate() { b[32 + i * 2..34 + i * 2].copy_from_slice(&c.to_le_bytes()) } b
    }
    #[test] fn le_o_pedido() { let p = ler(&bytes(0, 5, "Olá")).unwrap(); assert_eq!((p.tipo, p.dono, p.uid, p.msg, p.versao, p.dica.as_str()), (0, 77, 5, 1025, 4, "Olá")); assert!(ler(&[0; 964]).is_none()); assert!(ler(&bytes(0, 5, "")[..500]).is_none()); }
    #[test] fn entra_muda_e_sai() {
        let mut e = Estado::default(); assert!(e.aplicar(ler(&bytes(0, 5, "a")).unwrap())); assert!(e.aplicar(ler(&bytes(1, 4, "b")).unwrap())); e.aplicar(ler(&bytes(4, 0, "")).unwrap());
        assert_eq!((e.l.len(), e.l[0].dica.as_str(), e.l[0].versao, e.l[0].msg), (1, "b", 4, 1025)); assert!(e.aplicar(ler(&bytes(2, 0, "")).unwrap())); assert!(e.l.is_empty()); assert!(!e.aplicar(ler(&bytes(1, 4, "x")).unwrap()) && e.pedir_inteiro(&ler(&bytes(1, 4, "x")).unwrap()));
    }
}
