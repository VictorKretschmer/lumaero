//! Tarefas que cada app oferece no botao direito (as "listas de atalhos" do Windows).
use std::path::PathBuf;
use windows::{
    core::{Interface, GUID, HSTRING, PWSTR},
    Win32::{
        Storage::EnhancedStorage::{PKEY_AppUserModel_IsDestListSeparator, PKEY_Title},
        System::Com::{StructuredStorage::PropVariantToStringAlloc, *},
        UI::Shell::{Common::IObjectArray, PropertiesSystem::IPropertyStore, *},
    },
};

pub enum Item { Titulo(String), Linha, Atalho(String, IShellLinkW), Arquivo(String, String) }
const MAXIMO: usize = 10;

/// Nome do arquivo da lista: CRC-64 do identificador do app, em maiusculas.
fn codigo(id: &str) -> u64 {
    let mut c = u64::MAX;
    for b in id.to_uppercase().encode_utf16().flat_map(|u| u.to_le_bytes()) { c ^= b as u64; for _ in 0..8 { c = if c & 1 != 0 { (c >> 1) ^ 0x92C6_4265_D321_39A4 } else { c >> 1 } } } c
}
/// Sem identificador proprio, o Windows usa o caminho com as pastas conhecidas trocadas por codigos.
pub fn id_do_caminho(exe: &str) -> String {
    let v = |n: &str| std::env::var(n).unwrap_or_default(); let win = v("WINDIR");
    for (p, g) in [(v("ProgramW6432"), "{6D809377-6AF0-444B-8957-A3773F02200E}"), (v("ProgramFiles(x86)"), "{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}"), (format!("{win}\\System32"), "{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}"), (win.clone(), "{F38BF404-1D43-42F2-9305-67DE0B28FC23}")] {
        if p.len() > 3 { if let (Some(a), Some(r)) = (exe.get(..p.len()), exe.get(p.len()..)) { if a.eq_ignore_ascii_case(&p) && r.starts_with('\\') { return format!("{g}{r}"); } } }
    }
    exe.into()
}
fn arquivo(id: &str) -> PathBuf { PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join(format!("Microsoft\\Windows\\Recent\\CustomDestinations\\{:x}.customDestinations-ms", codigo(id))) }

struct Fita(IStream);
impl Fita {
    fn bytes(&self, n: usize) -> Option<Vec<u8>> { let mut b = vec![0u8; n]; let mut lidos = 0; unsafe { self.0.Read(b.as_mut_ptr() as *mut _, n as u32, Some(&mut lidos)) }.ok().ok()?; (lidos as usize == n).then_some(b) }
    fn u32(&self) -> Option<u32> { Some(u32::from_le_bytes(self.bytes(4)?.try_into().ok()?)) }
    fn texto(&self) -> Option<String> { let b = self.bytes(2)?; let n = u16::from_le_bytes([b[0], b[1]]) as usize; Some(String::from_utf16_lossy(&self.bytes(n * 2)?.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>())) }
    fn atalho(&self) -> Option<IShellLinkW> {
        let b = self.bytes(16)?; let g = GUID::from_values(u32::from_le_bytes(b[..4].try_into().ok()?), u16::from_le_bytes([b[4], b[5]]), u16::from_le_bytes([b[6], b[7]]), b[8..].try_into().ok()?);
        if g != ShellLink { return None; } unsafe { let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?; l.cast::<IPersistStream>().ok()?.Load(&self.0).ok()?; Some(l) }
    }
}

fn nome(l: &IShellLinkW) -> Option<Item> {
    unsafe {
        let s: IPropertyStore = l.cast().ok()?; let le = |k| { let v = s.GetValue(k).ok()?; if v.is_empty() { return None; } let p = PropVariantToStringAlloc(&v).ok()?; let t = p.to_string().ok(); CoTaskMemFree(Some(p.0 as *const _)); t };
        if le(&PKEY_AppUserModel_IsDestListSeparator).is_some_and(|v| v != "0" && !v.eq_ignore_ascii_case("false")) { return Some(Item::Linha); }
        let mut t = le(&PKEY_Title).unwrap_or_default(); let mut b = [0u16; 512]; let ler = |b: &[u16]| String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]);
        if t.starts_with('@') && SHLoadIndirectString(&HSTRING::from(t.as_str()), &mut b, None).is_ok() { t = ler(&b) }
        if t.is_empty() && l.GetDescription(&mut b).is_ok() { t = ler(&b) }
        if t.is_empty() && l.GetPath(&mut b, std::ptr::null_mut(), 0).is_ok() { t = PathBuf::from(ler(&b)).file_stem()?.to_string_lossy().into() }
        (!t.is_empty()).then(|| Item::Atalho(t, l.clone()))
    }
}

/// Arquivos recentes (0) ou frequentes (1) do app.
fn documentos(id: &str, tipo: i32) -> Vec<Item> {
    let mut v = vec![];
    unsafe {
        let Ok(d) = CoCreateInstance::<_, IApplicationDocumentLists>(&ApplicationDocumentLists, None, CLSCTX_INPROC_SERVER) else { return v }; if d.SetAppID(&HSTRING::from(id)).is_err() { return v; }
        let Ok(l) = d.GetList::<IObjectArray>(APPDOCLISTTYPE(tipo), MAXIMO as u32) else { return v }; let como = |i: &IShellItem, s| -> Option<String> { let p: PWSTR = i.GetDisplayName(s).ok()?; let t = p.to_string().ok(); CoTaskMemFree(Some(p.0 as *const _)); t };
        for i in 0..l.GetCount().unwrap_or(0) { if let Ok(s) = l.GetAt::<IShellItem>(i) { if let (Some(n), Some(c)) = (como(&s, SIGDN_NORMALDISPLAY), como(&s, SIGDN_DESKTOPABSOLUTEPARSING)) { v.push(Item::Arquivo(n, c)) } } else if let Some(x) = l.GetAt::<IShellLinkW>(i).ok().and_then(|l| nome(&l)) { v.push(x) } }
    }
    v
}

fn ler(id: &str, b: &[u8]) -> Option<Vec<Item>> {
    let f = Fita(unsafe { SHCreateMemStream(Some(b)) }?); let _versao = f.u32()?; let n = f.u32()?.min(20); f.u32()?; let (mut grupos, mut fim) = (vec![], vec![]);
    for _ in 0..n {
        let tipo = f.u32()?;
        if tipo == 1 { let qual = f.u32()?; let (t, d) = match qual { 1 => ("Frequente", 1), 2 => ("Recente", 0), _ => ("", 9) }; let l = if d < 9 { documentos(id, d) } else { vec![] }; if !l.is_empty() { grupos.push(Item::Titulo(t.into())); grupos.extend(l) } }
        else {
            let titulo = if tipo == 0 { f.texto()? } else { "Tarefas".into() }; let q = f.u32()?.min(200); let mut l = vec![]; for _ in 0..q { if let Some(i) = nome(&f.atalho()?) { l.push(i) } } l.truncate(MAXIMO);
            let onde = if tipo == 2 { &mut fim } else { &mut grupos }; if !l.is_empty() { let mut b = [0u16; 256]; let t = if titulo.starts_with('@') && unsafe { SHLoadIndirectString(&HSTRING::from(titulo.as_str()), &mut b, None) }.is_ok() { String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]) } else { titulo }; onde.push(Item::Titulo(t)); onde.extend(l) }
        }
        if f.u32()? != 0xBABF_FBAB { break; }
    }
    grupos.extend(fim); Some(grupos)
}

/// Testa cada identificador possivel do app ate achar uma lista.
pub fn do_app(ids: &[String]) -> Vec<Item> {
    for id in ids.iter().filter(|i| !i.is_empty()) { if let Some(l) = std::fs::read(arquivo(id)).ok().and_then(|b| ler(id, &b)).filter(|l| !l.is_empty()) { return l; } }
    for id in ids.iter().filter(|i| !i.is_empty()) { let mut l = documentos(id, 0); if !l.is_empty() { l.insert(0, Item::Titulo("Recente".into())); return l; } } vec![]
}

pub fn executar(i: &Item) {
    match i {
        Item::Arquivo(_, c) => { crate::win::abrir(c.clone(), vec![]); }
        // guardado como atalho, o Windows abre com todos os detalhes que o app pediu
        Item::Atalho(_, l) => { let arq = std::env::temp_dir().join("lumaero-tarefa.lnk"); if unsafe { l.cast::<IPersistFile>().and_then(|p| p.Save(&HSTRING::from(arq.as_path()), false)) }.is_ok() { crate::win::abrir(arq.to_string_lossy().into(), vec![]); } }
        _ => {}
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn codigo_do_windows() { assert_eq!(format!("{:x}", codigo("Microsoft.Windows.Explorer")), "f01b4d95cf55d32a"); }
    #[test] fn listas_deste_pc_abrem() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } let Ok(d) = std::fs::read_dir(arquivo("x").parent().unwrap()) else { return }; let (mut n, mut boas) = (0, 0);
        for e in d.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "customDestinations-ms")) { let b = std::fs::read(e.path()).unwrap_or_default(); if b.len() > 40 { n += 1; if ler("x", &b).is_some() { boas += 1 } } }
        println!("listas lidas: {boas} de {n}"); assert!(boas * 10 >= n * 8, "{boas} de {n}");
    }
    #[test] fn lixo_nao_derruba() { unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } assert!(ler("x", &[2, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255]).is_none()); }
}
