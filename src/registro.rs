//! O que ja estava configurado na barra do Windows: apps fixados e icones sempre visiveis.
use crate::win;
use std::path::Path;
use windows::{
    core::{w, Interface, GUID, HRESULT, HSTRING, IUnknown, PCWSTR, PWSTR},
    Win32::{
        Storage::EnhancedStorage::PKEY_AppUserModel_ID,
        System::{Com::{StructuredStorage::PROPVARIANT, *}, Registry::*},
        UI::Shell::{Common::ITEMIDLIST, PropertiesSystem::IPropertyStore, *},
    },
};

const FIXADOS: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Taskband");
const BANDEJA: PCWSTR = w!("Control Panel\\NotifyIconSettings");

fn valor(chave: &HSTRING, nome: PCWSTR) -> Vec<u8> {
    unsafe {
        let mut n = 0u32; if RegGetValueW(HKEY_CURRENT_USER, chave, nome, RRF_RT_ANY, None, None, Some(&mut n)).is_err() { return vec![]; }
        let mut b = vec![0u8; n as usize]; if RegGetValueW(HKEY_CURRENT_USER, chave, nome, RRF_RT_ANY, None, Some(b.as_mut_ptr() as *mut _), Some(&mut n)).is_err() { return vec![]; } b.truncate(n as usize); b
    }
}
fn texto(chave: &HSTRING, nome: PCWSTR) -> String { let b = valor(chave, nome); String::from_utf16_lossy(&b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect::<Vec<_>>()) }
fn numero(chave: &HSTRING, nome: PCWSTR) -> Option<u32> { valor(chave, nome).get(..4).map(|b| u32::from_le_bytes(b.try_into().unwrap())) }

/// O usuario marcou este icone como sempre visivel nas Configuracoes?
pub fn sempre_visivel(exe: &str, uid: u32, guid: &[u8; 16]) -> bool {
    let exe = exe.to_lowercase(); let g = GUID::from_u128(u128::from_be_bytes([guid[3], guid[2], guid[1], guid[0], guid[5], guid[4], guid[7], guid[6], guid[8], guid[9], guid[10], guid[11], guid[12], guid[13], guid[14], guid[15]])); let g = format!("{{{g:?}}}").to_lowercase();
    unsafe {
        let mut k = HKEY::default(); if RegOpenKeyExW(HKEY_CURRENT_USER, BANDEJA, None, KEY_READ, &mut k).is_err() { return false; } let mut achou = false;
        for i in 0.. {
            let mut b = [0u16; 128]; let mut n = 128; if RegEnumKeyExW(k, i, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None).is_err() { break; }
            let c = HSTRING::from(format!("Control Panel\\NotifyIconSettings\\{}", String::from_utf16_lossy(&b[..n as usize]))); if numero(&c, w!("IsPromoted")) != Some(1) { continue; }
            // caminhos comecam com o codigo de uma pasta conhecida: "{...}\resto"
            let p = texto(&c, w!("ExecutablePath")).to_lowercase(); let fim = if p.starts_with('{') { p.split_once('}').map_or("", |x| x.1).to_string() } else { p };
            let id = if *guid != [0; 16] { texto(&c, w!("IconGuid")).to_lowercase() == g } else { numero(&c, w!("UID")).unwrap_or(0) == uid };
            if !fim.is_empty() && exe.ends_with(&fim) && id { achou = true; break; }
        }
        let _ = RegCloseKey(k); achou
    }
}

pub struct Fixado { pub nome: String, pub exe: String, pub aumid: String, pub alvo: String }

/// Fixados guardados por nos: o Windows 11 responde "ok" ao pedido de fixar, mas as vezes ignora.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Debug)]
pub struct Extra { pub nome: String, pub exe: String, pub aumid: String, pub alvo: String }
#[derive(serde::Serialize, serde::Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Nossos { pub mais: Vec<Extra>, pub fora: Vec<String>, /** Ordem escolhida arrastando os icones. */ pub ordem: Vec<String> }
impl Nossos {
    fn arq() -> std::path::PathBuf { crate::tema::pasta().join("fixados.json") }
    pub fn ler() -> Nossos { std::fs::read_to_string(Self::arq()).ok().and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok()).unwrap_or_default() }
    pub fn salvar(&self) -> bool { serde_json::to_string_pretty(self).is_ok_and(|s| std::fs::write(Self::arq(), s).is_ok()) }
    pub fn por(&mut self, x: Extra) { self.fora.retain(|f| *f != x.alvo); if !self.mais.iter().any(|m| m.alvo == x.alvo) { self.mais.push(x) } }
    pub fn tirar(&mut self, alvo: &str) { let n = self.mais.len(); self.mais.retain(|m| m.alvo != alvo); if self.mais.len() == n && !self.fora.iter().any(|f| f == alvo) { self.fora.push(alvo.into()) } }
}

/// Discord e parecidos mudam de pasta (app-1.2.3) a cada atualizacao: usa o atalho do menu Iniciar, que nao muda. Devolve (programa, o que abrir).
pub fn estavel(exe: &str) -> Option<(String, String)> {
    let pasta = Path::new(exe).parent()?; if !pasta.file_name()?.to_string_lossy().starts_with("app-") { return None; } let up = pasta.parent()?.join("Update.exe"); if !up.exists() { return None; }
    let nome = Path::new(exe).file_stem()?.to_string_lossy().to_lowercase(); let mut filas = vec![std::path::PathBuf::from(std::env::var("APPDATA").ok()?).join("Microsoft\\Windows\\Start Menu\\Programs")];
    while let Some(d) = filas.pop() { for a in std::fs::read_dir(d).into_iter().flatten().flatten().map(|a| a.path()) {
        if a.is_dir() { filas.push(a) } else if a.extension().is_some_and(|e| e == "lnk") && a.file_stem().is_some_and(|n| n.to_string_lossy().to_lowercase() == nome) && win::atalho(&a).0.eq_ignore_ascii_case(&up.to_string_lossy()) { return Some((up.to_string_lossy().into(), a.to_string_lossy().into())); }
    } } None
}

/// Lista crua, tambem usada para notar quando algo muda.
pub fn bruto() -> Vec<u8> { valor(&HSTRING::from(unsafe { FIXADOS.to_string() }.unwrap_or_default()), w!("Favorites")) }

/// Cada item e: 0, tamanho (4 bytes), endereco do atalho. Termina em 255.
fn separar(b: &[u8]) -> Vec<&[u8]> {
    let (mut v, mut i) = (vec![], 0);
    while i + 5 <= b.len() && b[i] == 0 { let n = u32::from_le_bytes(b[i + 1..i + 5].try_into().unwrap()) as usize; let Some(p) = i.checked_add(5 + n).and_then(|f| b.get(i + 5..f)) else { break }; if inteiro(p) { v.push(p) } i += 5 + n } v
}
/// O endereco e uma corrente de pedacos terminada em zero; conferimos antes de entregar ao Windows.
fn inteiro(p: &[u8]) -> bool { let mut i = 0; while let Some(c) = p.get(i..i + 2) { let n = u16::from_le_bytes([c[0], c[1]]) as usize; if n == 0 { return i > 0; } if n < 2 { return false; } i += n } false }

fn nome_de(p: *const ITEMIDLIST, como: SIGDN) -> String { unsafe { SHGetNameFromIDList(p, como).map(|s| { let t = s.to_string().unwrap_or_default(); CoTaskMemFree(Some(s.0 as *const _)); t }).unwrap_or_default() } }

pub fn fixados(b: &[u8]) -> Vec<Fixado> {
    separar(b).into_iter().filter_map(|p| {
        let id = p.as_ptr() as *const ITEMIDLIST; let arq = nome_de(id, SIGDN_FILESYSPATH); let mut nome = nome_de(id, SIGDN_NORMALDISPLAY);
        if !arq.is_empty() {
            if !Path::new(&arq).exists() { return None; } let (exe, aumid) = win::atalho(Path::new(&arq)); nome = Path::new(&arq).file_stem()?.to_string_lossy().to_string(); return Some(Fixado { nome, exe, aumid, alvo: arq });
        }
        let aumid = nome_de(id, SIGDN_PARENTRELATIVEPARSING).rsplit('\\').next().unwrap_or("").to_string(); if !aumid.contains('!') { return None; }
        Some(Fixado { nome, exe: String::new(), alvo: format!("shell:AppsFolder\\{aumid}"), aumid })
    }).collect()
}

/// Fixa ou desafixa na barra do Windows, do mesmo jeito que o Firefox faz ao se fixar.
fn modificar(alvo: &str, fixar: bool) -> windows::core::Result<()> {
    const CLASSE: GUID = GUID::from_u128(0x90aa3a4e_1cba_4233_b8bb_535773d48449); const LISTA: GUID = GUID::from_u128(0x0dd79ae2_d156_45d4_9eeb_3b549769e940);
    type F = unsafe extern "system" fn(*mut std::ffi::c_void, *const ITEMIDLIST, *const ITEMIDLIST, i32) -> HRESULT;
    unsafe {
        let mut p = std::ptr::null_mut(); SHParseDisplayName(&HSTRING::from(alvo), None::<&IBindCtx>, &mut p, 0, None)?;
        let r = (|| {
            let u: IUnknown = CoCreateInstance(&CLASSE, None, CLSCTX_INPROC_SERVER)?; let mut l = std::ptr::null_mut(); u.query(&LISTA, &mut l).ok()?; let _dono = IUnknown::from_raw(l);
            let tabela = *(l as *const *const usize); let f: F = std::mem::transmute(*tabela.add(16)); let nada = std::ptr::null(); f(l, if fixar { nada } else { p }, if fixar { p } else { nada }, i32::MAX).ok()
        })(); ILFree(Some(p)); r
    }
}
pub fn desafixar(alvo: &str) -> bool { modificar(alvo, false).is_ok() }
/// Cria um atalho comum para um programa.
pub fn atalho(exe: &str, lnk: &Path) -> bool { let r = || -> windows::core::Result<()> { unsafe { let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?; l.SetPath(&HSTRING::from(exe))?; if let Some(d) = Path::new(exe).parent() { l.SetWorkingDirectory(&HSTRING::from(d))? } l.cast::<IPersistFile>()?.Save(&HSTRING::from(lnk), true) } }; r().is_ok() }
pub fn fixar(nome: &str, exe: &str, aumid: &str, loja: bool, pasta: &Path) -> bool {
    if loja { return modificar(&format!("shell:AppsFolder\\{aumid}"), true).is_ok(); }
    let limpo: String = nome.chars().map(|c| if "\\/:*?\"<>|".contains(c) { ' ' } else { c }).collect(); let arq = pasta.join(format!("{}.lnk", limpo.trim()));
    let criar = || -> windows::core::Result<()> { unsafe {
        let _ = std::fs::create_dir_all(pasta); let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?; l.SetPath(&HSTRING::from(exe))?; if let Some(d) = Path::new(exe).parent() { l.SetWorkingDirectory(&HSTRING::from(d))? }
        if !aumid.is_empty() { let s: IPropertyStore = l.cast()?; s.SetValue(&PKEY_AppUserModel_ID, &PROPVARIANT::from(aumid))?; s.Commit()? } l.cast::<IPersistFile>()?.Save(&HSTRING::from(arq.as_path()), true)
    } };
    criar().and_then(|_| modificar(&arq.to_string_lossy(), true)).is_ok()
}

#[cfg(test)]
mod testes {
    use super::*;
    /// Mexe de verdade nos fixados: fixa um atalho de teste e tira de novo.
    #[test] fn nossos_fixados() { let x = |a: &str| Extra { nome: a.into(), exe: a.into(), aumid: String::new(), alvo: a.into() }; let mut n = Nossos::default(); n.por(x("a")); n.por(x("a")); assert_eq!(n.mais.len(), 1); n.tirar("a"); assert!(n.mais.is_empty() && n.fora.is_empty()); n.tirar("w"); assert_eq!(n.fora, ["w"]); n.por(x("w")); assert!(n.fora.is_empty()); }
    #[test] #[ignore] fn fixa_e_desafixa() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let d = std::env::temp_dir().join("lumaero-fixar"); std::fs::create_dir_all(&d).unwrap(); let arq = d.join("Lumaero Teste.lnk"); let exe = crate::modelo::sistema("charmap.exe");
        unsafe { let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap(); l.SetPath(&HSTRING::from(exe.as_str())).unwrap(); l.cast::<IPersistFile>().unwrap().Save(&HSTRING::from(arq.as_path()), true).unwrap(); }
        let tem = || fixados(&bruto()).iter().map(|f| f.nome.clone()).collect::<Vec<_>>(); println!("antes {:?}", tem()); let n = arq.to_string_lossy().to_string();
        println!("fixar {:?}", modificar(&n, true)); std::thread::sleep(std::time::Duration::from_secs(2)); println!("depois {:?}", tem()); for f in fixados(&bruto()).iter().filter(|f| f.nome.contains("Lumaero Teste")) { println!("alvo {} -> {:?}", f.alvo, modificar(&f.alvo, false)); }
        std::thread::sleep(std::time::Duration::from_secs(2)); println!("fim {:?}", tem()); let _ = std::fs::remove_dir_all(d);
    }
    #[test] fn separa_os_fixados() {
        let a = [4u8, 0, 1, 1, 0, 0]; let mut b = vec![]; for _ in 0..2 { b.push(0); b.extend((a.len() as u32).to_le_bytes()); b.extend(a) } b.push(255); assert_eq!(separar(&b), [&a[..], &a[..]]);
        assert!(separar(&[0, 255, 255, 255, 255, 1]).is_empty()); assert!(separar(&[]).is_empty()); assert!(!inteiro(&[9, 0, 1])); assert!(!inteiro(&[1, 0, 0, 0]));
    }
}
