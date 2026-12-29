//! O menu Iniciar do proprio Windows fica pausado enquanto o Lumaero esta no lugar dele: nao aparece, nao usa processador e devolve a memoria.
//! Nada e apagado nem trocado no Windows; ao desligar ou fechar, ele acorda. A pesquisa do Windows continua acordada:
//! e ela vindo para a frente que avisa da tecla quando o Windows nao deixa olhar o teclado (Gerenciador de Tarefas e outros programas de administrador).
use std::{cell::Cell, ffi::c_void, sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex}, time::Instant};
use windows::{core::w, Win32::{Foundation::*, System::{Diagnostics::ToolHelp::*, Threading::*}, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}}};
use crate::win;

#[link(name = "ntdll")] extern "system" { fn NtSuspendProcess(p: *mut c_void) -> i32; fn NtResumeProcess(p: *mut c_void) -> i32; }

const INICIAR: &str = "StartMenuExperienceHost.exe";
/// Recem-aberto ele ainda esta se arrumando com o Windows; pausar nessa hora faria o Windows abrir outro.
const IDADE: u64 = 8;
/// So o programa de verdade pausa algo; os testes nunca.
static VALENDO: AtomicBool = AtomicBool::new(false);
/// O Windows pediu o Iniciar enquanto ele dormia: acordado, ele atenderia o pedido velho.
static PEDIDO: AtomicBool = AtomicBool::new(false);
static PAUSADO: Mutex<Option<isize>> = Mutex::new(None);
thread_local! { static ABRIU: Cell<Option<Instant>> = const { Cell::new(None) }; static ESC: Cell<Option<Instant>> = const { Cell::new(None) }; static ESPERA: Cell<bool> = const { Cell::new(false) }; }

pub fn valer() { VALENDO.store(true, SeqCst) }
fn processos(nome: &str) -> Vec<u32> { unsafe {
    let mut v = vec![]; let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return v }; let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut ok = Process32FirstW(s, &mut e).is_ok(); while ok { let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(0); if String::from_utf16_lossy(&e.szExeFile[..n]).eq_ignore_ascii_case(nome) { v.push(e.th32ProcessID) } ok = Process32NextW(s, &mut e).is_ok() } let _ = CloseHandle(s); v
} }
fn abrir(pid: u32) -> Option<HANDLE> { unsafe { OpenProcess(PROCESS_SUSPEND_RESUME | PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, pid).ok() } }
fn segundos(p: HANDLE) -> u64 { unsafe {
    let (mut c, mut a, mut b, mut d) = Default::default(); if GetProcessTimes(p, &mut c, &mut a, &mut b, &mut d).is_err() { return 0; } let n = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
    n(windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime()).saturating_sub(n(c)) / 10_000_000
} }
/// Pausa e manda devolver a memoria.
fn pausar(p: HANDLE) -> bool { unsafe { if NtSuspendProcess(p.0) < 0 { return false; } let _ = SetProcessWorkingSetSize(p, usize::MAX, usize::MAX); true } }
/// Acordar a mais nao faz nada; a menos deixaria o Iniciar do Windows morto.
fn acordar(p: HANDLE) { for _ in 0..4 { unsafe { NtResumeProcess(p.0); } } }

/// Chamada de tempos em tempos: o Windows abre outro se este fechar.
pub fn cuidar() {
    if !VALENDO.load(SeqCst) { return; } let mut g = PAUSADO.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = *g { let p = HANDLE(p as *mut c_void); if unsafe { WaitForSingleObject(p, 0) } == WAIT_TIMEOUT { return; } unsafe { let _ = CloseHandle(p); } *g = None }
    for pid in processos(INICIAR) { let Some(p) = abrir(pid) else { continue }; if segundos(p) >= IDADE && pausar(p) { *g = Some(p.0 as isize); return; } unsafe { let _ = CloseHandle(p); } }
}
pub fn soltar() {
    let Some(p) = PAUSADO.lock().unwrap_or_else(|e| e.into_inner()).take() else { return }; let p = HANDLE(p as *mut c_void);
    // com pedido velho na fila ele abriria sozinho; fechado, o Windows abre um novo em seguida
    if PEDIDO.swap(false, SeqCst) { unsafe { let _ = TerminateProcess(p, 0); } } else { acordar(p) } unsafe { let _ = CloseHandle(p); }
}
/// Do processo vigia, quando o Lumaero cai. Se outro ja abriu, quem cuida e ele.
pub fn socorrer() { unsafe { if let Ok(m) = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, w!("Lumaero-unica")) { let _ = CloseHandle(m); return; } } crate::efeito::animar_janelas(false); for pid in processos(INICIAR) { if let Some(p) = abrir(pid) { acordar(p); unsafe { let _ = CloseHandle(p); } } } }

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Faz { Nada, Abre, Fecha }
/// A pesquisa do Windows veio para a frente: foi a tecla, ou so sobrou ela depois que o nosso menu abriu ou fechou?
fn decide(aberto: bool, abriu: Option<u128>, fechou: Option<u128>) -> Faz { let agora = |q: Option<u128>| q.is_some_and(|m| m < 500); if agora(abriu) || !aberto && agora(fechou) { Faz::Nada } else if aberto { Faz::Fecha } else { Faz::Abre } }
fn da_pesquisa(w: HWND) -> bool { win::classe(w) == "Windows.UI.Core.CoreWindow" && unsafe { let mut pid = 0; GetWindowThreadProcessId(w, Some(&mut pid)); processos("SearchHost.exe").contains(&pid) || processos(INICIAR).contains(&pid) } }
/// Cada janela que vem para a frente passa por aqui. `aberto`: o nosso menu; `fechou`: ha quantos milissegundos ele fechou.
pub fn frente(w: HWND, aberto: bool, fechou: Option<u128>) -> Faz {
    if !VALENDO.load(SeqCst) || PAUSADO.lock().unwrap_or_else(|e| e.into_inner()).is_none() { return Faz::Nada; } if !da_pesquisa(w) { return Faz::Nada; }
    PEDIDO.store(true, SeqCst); dispensar(); let f = decide(aberto, ABRIU.get().map(|i| i.elapsed().as_millis()), fechou); if f == Faz::Abre { ABRIU.set(Some(Instant::now())); ESPERA.set(true) } f
}
/// Enquanto a pesquisa espera o Iniciar pausado, o Windows nao deixa ninguem tomar o teclado dela. Esc solta, e a janela de antes volta.
fn dispensar() { unsafe {
    if !da_pesquisa(GetForegroundWindow()) || ESC.get().is_some_and(|i| i.elapsed().as_millis() < 250) { return; } ESC.set(Some(Instant::now()));
    let t = |f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_ESCAPE, dwFlags: f, ..Default::default() } } }; SendInput(&[t(KEYBD_EVENT_FLAGS(0)), t(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32);
} }
/// O nosso menu, aberto por aqui, recebe o teclado assim que a pesquisa larga. So uma vez: depois a pessoa pode ir para onde quiser.
pub fn tomar(w: HWND) { unsafe {
    if !ESPERA.get() { return; } let f = GetForegroundWindow(); if f == w { return ESPERA.set(false); } if da_pesquisa(f) { return dispensar(); } SwitchToThisWindow(w, true); let _ = SetFocus(Some(w));
} }

#[cfg(test)]
mod testes {
    use super::*;
    /// A tecla abre uma vez so; a sobra depois de fechar nao abre de novo.
    #[test] fn abre_uma_vez() { let d = decide; assert_eq!(d(false, None, None), Faz::Abre); assert_eq!(d(true, Some(20), None), Faz::Nada); assert_eq!(d(true, Some(3000), None), Faz::Fecha); assert_eq!(d(false, Some(3000), Some(90)), Faz::Nada); assert_eq!(d(false, Some(9000), Some(5000)), Faz::Abre) }
    /// Pausa e acorda um processo nosso: parado nao anda, acordado termina.
    #[test] fn pausa_e_acorda() {
        let mut c = std::process::Command::new("ping").args(["-n", "2", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap(); let p = abrir(c.id()).unwrap(); assert!(pausar(p) && pausar(p)); std::thread::sleep(std::time::Duration::from_millis(1800)); assert!(c.try_wait().unwrap().is_none(), "andou pausado");
        acordar(p); let i = Instant::now(); while c.try_wait().unwrap().is_none() { assert!(i.elapsed().as_secs() < 8, "nao acordou"); std::thread::sleep(std::time::Duration::from_millis(50)) } unsafe { let _ = CloseHandle(p); }
    }
    /// Nos testes nada do Windows e pausado.
    #[test] fn teste_nao_mexe_no_windows() { cuidar(); assert!(PAUSADO.lock().unwrap().is_none()) }
}
