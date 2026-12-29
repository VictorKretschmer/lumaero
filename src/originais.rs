//! O botao Iniciar original do Windows 7. Ele pertence a Microsoft: nao vem no programa e so e baixado se a pessoa pedir.
use crate::{tema, win};
use std::{cell::RefCell, path::PathBuf, rc::Rc};
use windows::{core::{w, HSTRING, PCWSTR}, Win32::{Foundation::*, Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE}, System::Com::Urlmon::URLDownloadToFileW, UI::WindowsAndMessaging::*}};

/// Sempre a mesma versao do arquivo, guardada em um projeto de tema publico. O conteudo e conferido antes de usar.
const DE: PCWSTR = w!("https://raw.githubusercontent.com/DimonByte/RetroBar_Windows7_Theme/3152bb83bd8995d6d6d2cc73c9247e11c0e56897/Resources/win7button.png");
const SHA256: &str = "f46cb7bf42957df95b1f60eef7fb9809a8a5421db615cfe1f357457445cd7e5e";
pub const LADO: u32 = 106;
/// Diametro da bola dentro do quadro, que tem espaco em volta para o brilho.
pub const BOLA: f32 = 64.;
pub const AVISO: u32 = WM_APP + 11;

/// Normal, com o mouse em cima e apertado.
pub type Quadros = Rc<[Vec<u8>; 3]>;
thread_local! { static Q: RefCell<Option<Quadros>> = const { RefCell::new(None) }; }
fn arq() -> PathBuf { tema::pasta().join("originais").join("windows7.png") }
fn confere(b: &[u8]) -> bool { let mut h = [0u8; 32]; unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut h) }.is_ok() && h.iter().map(|b| format!("{b:02x}")).collect::<String>() == SHA256 }
pub fn quadros() -> Option<Quadros> {
    if let Some(q) = Q.with_borrow(|q| q.clone()) { return Some(q); } let a = arq(); if !a.exists() { return None; }
    let (px, w, h) = win::imagem_ate(&a, 1024., false).ok().filter(|i| (i.1, i.2) == (LADO, LADO * 3))?; let _ = (w, h); let n = (LADO * LADO * 4) as usize;
    // no arquivo, so o primeiro quadro tem a cor pura; os dois com brilho ja vem multiplicados pela transparencia, e multiplicar de novo os escureceria
    let q: Quadros = Rc::new([0, 1, 2].map(|i| { let mut v = px[i * n..(i + 1) * n].to_vec(); for c in v.chunks_exact_mut(4) { let a = c[3]; for k in &mut c[..3] { *k = if i == 0 { (*k as u32 * a as u32 / 255) as u8 } else { (*k).min(a) } } } v })); Q.set(Some(q.clone())); Some(q)
}
fn baixar_agora() -> Option<()> {
    let a = arq(); std::fs::create_dir_all(a.parent()?).ok()?; let tmp = a.with_extension("baixando"); let ok = unsafe { URLDownloadToFileW(None, DE, &HSTRING::from(tmp.as_path()), 0, None) }.is_ok() && std::fs::read(&tmp).is_ok_and(|b| confere(&b));
    if ok { std::fs::rename(&tmp, &a).ok() } else { let _ = std::fs::remove_file(&tmp); None }
}
/// Pergunta e baixa em segundo plano. `aviso` recebe AVISO com 1 (deu certo) ou 0.
pub fn baixar(dono: HWND, aviso: HWND) {
    let r = unsafe { MessageBoxW(Some(dono), w!("Baixar o botão Iniciar original do Windows 7?\n\nSão 37 KB, vindos do GitHub (projeto RetroBar_Windows7_Theme). A imagem pertence à Microsoft e por isso não vem com o Lumaero."), w!("Lumaero"), MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND | MB_TOPMOST) }; if r != IDYES { return; }
    let j = aviso.0 as isize; std::thread::spawn(move || { let ok = baixar_agora().is_some(); unsafe { let _ = PostMessageW(Some(win::h(j)), AVISO, WPARAM(ok as usize), LPARAM(0)); } });
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn arquivo_trocado_e_recusado() { assert!(!confere(b"outra coisa")) }
    /// Usa a internet.
    #[test] #[ignore] fn baixa_o_original() { unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let _ = std::fs::remove_file(arq()); Q.set(None); assert!(quadros().is_none()); assert!(baixar_agora().is_some()); assert!(quadros().is_some()); println!("baixado e conferido") }
}
