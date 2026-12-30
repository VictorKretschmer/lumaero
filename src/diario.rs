//! O registro do programa: erros e acontecimentos importantes, em registros/lumaero.log. Fica so neste PC e nunca e enviado.
use std::{io::Write, path::PathBuf};
use windows::Win32::System::SystemInformation::GetLocalTime;

const LIMITE: u64 = 512 * 1024;
pub fn arquivo() -> PathBuf { crate::tema::pasta().join("registros").join("lumaero.log") }
fn escrever(a: &std::path::Path, s: &str) {
    if let Some(p) = a.parent() { let _ = std::fs::create_dir_all(p); }
    // cheio, o registro vira o anterior e comeca outro
    if std::fs::metadata(a).is_ok_and(|m| m.len() > LIMITE) { let _ = std::fs::rename(a, a.with_extension("anterior.log")); }
    let t = unsafe { GetLocalTime() }; let linha = format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}  {}\r\n", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, s.replace(['\r', '\n'], " "));
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(a) { let _ = f.write_all(linha.as_bytes()); }
}
pub fn anotar(s: &str) { if cfg!(test) { return; } escrever(&arquivo(), s) }
/// Uma falha que derruba o programa tambem fica escrita, com o lugar dela.
pub fn vigiar() {
    std::panic::set_hook(Box::new(|p| { let o = p.payload(); let s = o.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| o.downcast_ref::<String>().cloned()).unwrap_or_default(); anotar(&format!("ERRO: o programa caiu: {s} em {}", p.location().map_or(String::new(), |l| format!("{}:{}", l.file(), l.line())))) }));
    anotar(&format!("Lumaero {} aberto", env!("CARGO_PKG_VERSION")))
}
#[cfg(test)] #[test] fn registro_guarda_e_troca_quando_enche() {
    let d = std::env::temp_dir().join(format!("lumaero-diario-{}", std::process::id())); let a = d.join("x.log"); escrever(&a, "um\ndois"); assert!(std::fs::read_to_string(&a).unwrap().ends_with("um dois\r\n"));
    std::fs::write(&a, vec![b'x'; LIMITE as usize + 1]).unwrap(); escrever(&a, "novo"); assert!(std::fs::metadata(&a).unwrap().len() < 200 && a.with_extension("anterior.log").exists()); let _ = std::fs::remove_dir_all(d);
}
