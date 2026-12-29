//! Os ganchos do teclado (tecla Windows e Alt+Tab) moram em uma linha so deles.
//! O Windows espera pouco pela resposta de um gancho: na linha que desenha, um quadro pesado bastava para ele desistir e abrir o Iniciar dele junto com o nosso.
use std::sync::{atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::SeqCst}, Mutex};
use windows::Win32::{Foundation::*, System::{LibraryLoader::GetModuleHandleW, Threading::*}, UI::WindowsAndMessaging::*};

pub struct Sinal(AtomicBool);
impl Sinal { pub const fn novo() -> Sinal { Sinal(AtomicBool::new(false)) } pub fn get(&self) -> bool { self.0.load(SeqCst) } pub fn set(&self, v: bool) { self.0.store(v, SeqCst) } pub fn replace(&self, v: bool) -> bool { self.0.swap(v, SeqCst) } }
pub struct Numero(AtomicIsize);
impl Numero { pub const fn novo() -> Numero { Numero(AtomicIsize::new(0)) } pub fn get(&self) -> isize { self.0.load(SeqCst) } pub fn set(&self, v: isize) { self.0.store(v, SeqCst) } pub fn replace(&self, v: isize) -> isize { self.0.swap(v, SeqCst) } }

type Gancho = unsafe extern "system" fn(i32, WPARAM, LPARAM) -> LRESULT;
const REVER: u32 = WM_APP + 1;
/// De quanto em quanto tempo os ganchos sao postos de novo: o Windows tira sem avisar um que tenha demorado.
const RENOVA: u32 = 20_000;
static QUERO: Mutex<[Option<Gancho>; 2]> = Mutex::new([None; 2]);
static LINHA: AtomicU32 = AtomicU32::new(0);

/// Liga ou desliga um dos ganchos: 0 = tecla Windows, 1 = Alt+Tab. Desligados, nada olha o teclado.
pub fn ligar(qual: usize, g: Option<Gancho>) {
    { let mut q = QUERO.lock().unwrap_or_else(|e| e.into_inner()); if q[qual].map(|f| f as usize) == g.map(|f| f as usize) { return; } q[qual] = g; }
    let id = LINHA.load(SeqCst); if id != 0 { unsafe { let _ = PostThreadMessageW(id, REVER, WPARAM(0), LPARAM(0)); } return; } if g.is_none() { return; }
    let (tx, rx) = std::sync::mpsc::channel(); std::thread::spawn(move || unsafe { linha(tx) }); if let Ok(id) = rx.recv() { LINHA.store(id, SeqCst) }
}
unsafe fn linha(tx: std::sync::mpsc::Sender<u32>) {
    let mut m = MSG::default(); let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE); let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
    let mut tem: [Option<HHOOK>; 2] = [None; 2]; por(&mut tem); let _ = tx.send(GetCurrentThreadId()); let _ = SetTimer(None, 0, RENOVA, None);
    while GetMessageW(&mut m, None, 0, 0).as_bool() { if m.message == REVER || m.message == WM_TIMER { por(&mut tem) } }
}
/// O novo entra antes de o velho sair, para nenhuma tecla escapar.
unsafe fn por(tem: &mut [Option<HHOOK>; 2]) {
    let q = *QUERO.lock().unwrap_or_else(|e| e.into_inner());
    for (t, g) in tem.iter_mut().zip(q) { let novo = g.and_then(|g| SetWindowsHookExW(WH_KEYBOARD_LL, Some(g), GetModuleHandleW(None).ok().map(|m| m.into()), 0).ok()); if g.is_none() || novo.is_some() { if let Some(v) = std::mem::replace(t, novo) { let _ = UnhookWindowsHookEx(v); } } }
}

#[cfg(test)]
mod testes {
    use super::*; use std::time::{Duration, Instant}; use windows::Win32::UI::Input::KeyboardAndMouse::*;
    static VISTAS: Numero = Numero::novo();
    unsafe extern "system" fn conta(n: i32, w: WPARAM, l: LPARAM) -> LRESULT { if n == 0 && (*(l.0 as *const KBDLLHOOKSTRUCT)).vkCode == 0xE8 { VISTAS.0.fetch_add(1, SeqCst); } CallNextHookEx(None, n, w, l) }
    /// Com a linha principal travada, a tecla continua sendo atendida na hora. Usa so uma tecla sem funcao.
    #[test] #[ignore] fn responde_com_tudo_travado() {
        ligar(0, Some(conta)); let mandar = || std::thread::spawn(|| { std::thread::sleep(Duration::from_millis(150)); let i = Instant::now(); let antes = VISTAS.get(); let t = |f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0xE8), dwFlags: f, ..Default::default() } } }; unsafe { SendInput(&[t(KEYBD_EVENT_FLAGS(0)), t(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32) }; while VISTAS.get() < antes + 2 && i.elapsed().as_millis() < 900 { std::thread::yield_now() } (VISTAS.get() - antes, i.elapsed()) });
        for _ in 0..4 { let v = mandar(); std::thread::sleep(Duration::from_millis(1100)); let (n, t) = v.join().unwrap(); println!("{n} em {t:?}"); assert!(n == 2 && t.as_millis() < 60, "{n} {t:?}"); }
        ligar(0, None); std::thread::sleep(Duration::from_millis(100)); let (n, _) = mandar().join().unwrap(); assert_eq!(n, 0);
    }
}
