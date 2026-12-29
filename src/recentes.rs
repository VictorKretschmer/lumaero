//! Arquivos usados ha pouco (a pasta Recentes do Windows) e programas fixados so no menu Iniciar.
use std::{cell::Cell, collections::HashMap, os::windows::fs::MetadataExt, path::{Path, PathBuf}, sync::{LazyLock, Mutex}};
use windows::{core::*, Win32::{Storage::FileSystem::GetDriveTypeW, System::{Com::*, Registry::*}, UI::Shell::*}};

type Lista = Vec<(String, String)>;
/// Atalho e data dele -> o arquivo que ele aponta (None = nao serve).
static VISTOS: LazyLock<Mutex<HashMap<(PathBuf, u64), Option<String>>>> = LazyLock::new(Default::default);
thread_local! { static LIGADO: Cell<bool> = const { Cell::new(true) }; }
pub fn ligar(sim: bool) { LIGADO.set(sim) }

/// O Windows tambem tem uma chave para nao guardar arquivos recentes; ela vale aqui.
fn windows_deixa() -> bool { let (mut v, mut n) = (1u32, 4u32); unsafe { let _ = RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced"), w!("Start_TrackDocs"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut u32 as *mut _), Some(&mut n)); } v != 0 }
/// So discos deste PC: perguntar por um arquivo da rede pode travar o menu.
fn perto(s: &str) -> bool { let b = s.as_bytes(); b.len() > 3 && b[1] == b':' && matches!(unsafe { GetDriveTypeW(&HSTRING::from(&s[..3])) }, 2 | 3) }
fn alvo(arq: &Path) -> Option<String> {
    unsafe { let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?; l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(arq), STGM_READ).ok()?; let mut b = [0u16; 1024]; l.GetPath(&mut b, std::ptr::null_mut(), 0).ok()?; let s = String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0)?]); (perto(&s) && !s.to_lowercase().ends_with(".exe")).then_some(s) }
}
fn da_pasta(d: &Path, max: usize) -> Lista {
    let mut l: Vec<(u64, PathBuf)> = std::fs::read_dir(d).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk"))).filter_map(|e| Some((e.metadata().ok()?.last_write_time(), e.path()))).collect(); l.sort_by(|a, b| b.cmp(a));
    let Ok(mut vistos) = VISTOS.lock() else { return vec![] }; let mut v: Lista = vec![];
    for (t, p) in l.into_iter().take(60) {
        let Some(a) = vistos.entry((p.clone(), t)).or_insert_with(|| alvo(&p)).clone() else { continue }; let q = Path::new(&a); if !q.is_file() || v.iter().any(|x| x.1 == a) { continue }
        if let Some(n) = q.file_name() { v.push((n.to_string_lossy().into(), a)) } if v.len() == max { break }
    }
    v
}
pub fn lista() -> Lista { if !LIGADO.get() || !windows_deixa() { return vec![]; } std::env::var_os("APPDATA").map_or(vec![], |d| da_pasta(&Path::new(&d).join("Microsoft\\Windows\\Recent"), 6)) }
/// Mostra o arquivo na pasta dele.
pub fn mostrar(s: String) { std::thread::spawn(move || unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); let p = ILCreateFromPathW(&HSTRING::from(s)); if !p.is_null() { let _ = SHOpenFolderAndSelectItems(p, None, 0); ILFree(Some(p)) } CoUninitialize(); }); }

// ---------- fixados so no Iniciar ----------
fn arq() -> PathBuf { crate::tema::pasta().join("inicio-fixos.json") }
fn ler(a: &Path) -> Lista { std::fs::read(a).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
/// Os da barra e, depois, os que a pessoa pos so no Iniciar.
pub fn juntar(mut v: Lista) -> Lista { for x in ler(&arq()) { if !v.iter().any(|q| q.1.eq_ignore_ascii_case(&x.1)) { v.push(x) } } v }
pub fn tem(alvo: &str) -> bool { ler(&arq()).iter().any(|x| x.1.eq_ignore_ascii_case(alvo)) }
fn trocar_em(a: &Path, nome: &str, alvo: &str) -> bool { let mut l = ler(a); let n = l.len(); l.retain(|x| !x.1.eq_ignore_ascii_case(alvo)); if l.len() == n { l.push((nome.into(), alvo.into())) } if let Some(d) = a.parent() { let _ = std::fs::create_dir_all(d); } serde_json::to_vec_pretty(&l).is_ok_and(|b| std::fs::write(a, b).is_ok()) }
/// Fixa no Iniciar ou, se ja estava, tira.
pub fn trocar(nome: &str, alvo: &str) -> bool { trocar_em(&arq(), nome, alvo) }

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn fixa_e_tira_do_iniciar() { let d = std::env::temp_dir().join(format!("lumaero-fixos-{}", std::process::id())); let a = d.join("f.json"); assert!(ler(&a).is_empty()); assert!(trocar_em(&a, "Bloco", "x!A") && trocar_em(&a, "Calc", "y!A")); assert_eq!(ler(&a).len(), 2); assert!(trocar_em(&a, "Bloco", "X!a")); assert_eq!(ler(&a), [("Calc".to_string(), "y!A".to_string())]); let _ = std::fs::remove_dir_all(d); }
    #[test] fn acha_os_recentes_na_ordem() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } let d = std::env::temp_dir().join(format!("lumaero-recentes-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap();
        for n in ["velho.txt", "novo.txt", "sumiu.txt"] { let q = d.join(n); std::fs::write(&q, "a").unwrap(); unsafe { let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap(); l.SetPath(&HSTRING::from(q.as_path())).unwrap(); l.cast::<IPersistFile>().unwrap().Save(&HSTRING::from(d.join(format!("{n}.lnk")).as_path()), true).unwrap(); } std::thread::sleep(std::time::Duration::from_millis(30)); }
        std::fs::remove_file(d.join("sumiu.txt")).unwrap(); let nomes = |m| da_pasta(&d, m).into_iter().map(|x| x.0).collect::<Vec<_>>(); assert_eq!(nomes(6), ["novo.txt", "velho.txt"]); assert_eq!(nomes(1), ["novo.txt"]); assert!(!perto("\\\\servidor\\a.txt") && !perto("")); let _ = std::fs::remove_dir_all(d);
    }
}
