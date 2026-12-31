//! Instala o Lumaero como um programa comum, so para esta pessoa: pasta em Programs, atalho no Iniciar (aparece nas pesquisas) e lugar em Aplicativos instalados.
use crate::{diario::anotar, idioma, registro, tema};
use std::{path::{Path, PathBuf}, process::Command};
use windows::{core::{w, HSTRING, PCWSTR}, Win32::{Foundation::*, System::{Registry::*, Threading::*}, UI::WindowsAndMessaging::*}};

/// Pedido para a copia aberta fechar direito, devolvendo a barra do Windows.
pub const SAIR: u32 = WM_APP + 61;
const CHAVE: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lumaero");
const ARQS: [&str; 7] = ["config.json", "fixados.json", "grupos.json", "launchpad.json", "inicio-fixos.json", "icone-iniciar.img", "icone-topo.img"];
const PASTAS: [&str; 4] = ["atalhos", "originais", "predefinicoes", "temas"];

fn casa() -> Option<PathBuf> { std::env::var_os("LOCALAPPDATA").map(|p| Path::new(&p).join("Programs").join("Lumaero")) }
fn atalho() -> Option<PathBuf> { std::env::var_os("APPDATA").map(|p| Path::new(&p).join("Microsoft\\Windows\\Start Menu\\Programs\\Lumaero.lnk")) }
fn mesmo(a: &Path, b: &Path) -> bool { let f = |p: &Path| p.canonicalize().unwrap_or(p.to_path_buf()); f(a) == f(b) }
/// Esta copia e a instalada?
pub fn aqui() -> bool { casa().is_some_and(|c| mesmo(&c, &tema::pasta())) }
fn copiar_pasta(de: &Path, para: &Path) -> std::io::Result<()> { std::fs::create_dir_all(para)?; for x in std::fs::read_dir(de)? { let x = x?; let p = para.join(x.file_name()); if x.file_type()?.is_dir() { copiar_pasta(&x.path(), &p)? } else { std::fs::copy(x.path(), p)?; } } Ok(()) }
/// Leva os ajustes da copia solta, so se a instalada ainda nao tem os dela.
fn levar(de: &Path, para: &Path) -> std::io::Result<()> {
    if para.join("config.json").exists() { return Ok(()); }
    for a in ARQS { if de.join(a).exists() { std::fs::copy(de.join(a), para.join(a))?; } } for p in PASTAS { if de.join(p).is_dir() { copiar_pasta(&de.join(p), &para.join(p))? } }
    // atalhos fixados apontam para a pasta antiga
    let f = para.join("fixados.json"); if let Ok(s) = std::fs::read_to_string(&f) { let e = |p: &Path| p.to_string_lossy().replace('\\', "\\\\"); let n = s.replace(&e(de), &e(para)); if n != s { std::fs::write(f, n)? } } Ok(())
}
fn gravar(nome: PCWSTR, v: &str) -> bool { let t: Vec<u16> = v.encode_utf16().chain([0]).collect(); unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, CHAVE, nome, REG_SZ.0, Some(t.as_ptr() as *const _), t.len() as u32 * 2) }.is_ok() }
fn numero(nome: PCWSTR, v: u32) { unsafe { let _ = RegSetKeyValueW(HKEY_CURRENT_USER, CHAVE, nome, REG_DWORD.0, Some(&v as *const _ as *const _), 4); } }
/// Atalho e registro. Tambem roda depois de uma atualizacao, para o numero da versao ficar certo.
pub fn registrar() {
    let Some(c) = casa() else { return }; let exe = c.join("lumaero.exe"); let e = exe.to_string_lossy().to_string();
    if !atalho().is_some_and(|a| registro::atalho(&e, &a)) { anotar("nao consegui criar o atalho no menu Iniciar") }
    let ok = [(w!("DisplayName"), "Lumaero"), (w!("DisplayVersion"), env!("CARGO_PKG_VERSION")), (w!("Publisher"), "Lumaero"), (w!("DisplayIcon"), &e), (w!("InstallLocation"), &c.to_string_lossy()), (w!("UninstallString"), &format!("\"{e}\" --remover")), (w!("URLInfoAbout"), "https://github.com/VictorKretschmer/lumaero")].iter().all(|(n, v)| gravar(*n, v));
    numero(w!("NoModify"), 1); numero(w!("NoRepair"), 1); numero(w!("EstimatedSize"), std::fs::metadata(&exe).map_or(0, |m| m.len() / 1024) as u32); if !ok { anotar("nao consegui registrar o programa no Windows") }
}
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// Abrir junto com o Windows. Se a pessoa desligar pelo Gerenciador de Tarefas, vale o que ela escolheu la.
pub fn com_o_windows(sim: bool) {
    if !aqui() { return; } let Some(c) = casa() else { return }; let v: Vec<u16> = format!("\"{}\"", c.join("lumaero.exe").display()).encode_utf16().chain([0]).collect();
    let r = unsafe { if sim { RegSetKeyValueW(HKEY_CURRENT_USER, RUN, w!("Lumaero"), REG_SZ.0, Some(v.as_ptr() as *const _), v.len() as u32 * 2) } else { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Lumaero")) } }; if r.is_err() && (sim || r != ERROR_FILE_NOT_FOUND) { anotar(&format!("abrir com o Windows: {}", r.0)) }
}
/// Fecha a copia aberta e espera ela terminar.
fn fechar_aberta() { unsafe { if let Ok(h) = FindWindowW(w!("LumaeroCiclo"), None) { let mut pid = 0; GetWindowThreadProcessId(h, Some(&mut pid)); let p = OpenProcess(PROCESS_SYNCHRONIZE, false, pid); let _ = PostMessageW(Some(h), SAIR, WPARAM(0), LPARAM(0)); if let Ok(p) = p { WaitForSingleObject(p, 9000); let _ = CloseHandle(p); } } } }
/// Espera outra copia terminar, para tomar o lugar dela.
pub fn depois_de(pid: u32) { unsafe { if let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) { WaitForSingleObject(p, 9000); let _ = CloseHandle(p); } } }
/// Troca o programa em uso: o Windows nao deixa apagar um aberto, mas deixa mudar o nome dele.
pub fn trocar(novo: &Path, exe: &Path) -> std::io::Result<()> {
    let velho = exe.with_file_name("lumaero-antigo.exe"); let _ = std::fs::remove_file(&velho); let tinha = exe.exists(); if tinha { std::fs::rename(exe, &velho)? }
    if let Err(e) = std::fs::rename(novo, exe) { if tinha { let _ = std::fs::rename(&velho, exe); } return Err(e); } Ok(())
}
/// `traz` = levar junto os ajustes que estao na pasta desta copia.
pub fn instalar(traz: bool) -> Result<PathBuf, String> {
    let c = casa().ok_or("não achei a pasta de programas")?; let eu = std::env::current_exe().map_err(|e| e.to_string())?; std::fs::create_dir_all(&c).map_err(|e| e.to_string())?; fechar_aberta();
    if !aqui() { let novo = c.join("lumaero-novo.exe"); std::fs::copy(&eu, &novo).and_then(|_| trocar(&novo, &c.join("lumaero.exe"))).and_then(|_| if traz { levar(&tema::pasta(), &c) } else { Ok(()) }).map_err(|e| e.to_string())? } registrar(); anotar("instalado"); Ok(c.join("lumaero.exe"))
}
pub fn abrir(exe: &Path) { if let Err(e) = Command::new(exe).args(["--depois", &std::process::id().to_string()]).spawn() { anotar(&format!("nao consegui abrir {}: {e}", exe.display())) } }
fn caixa(s: &str, t: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT { unsafe { MessageBoxW(None, &HSTRING::from(idioma::t(s)), w!("Lumaero"), t | MB_SETFOREGROUND | MB_TOPMOST) } }
/// Aberto de fora da pasta de programas. true = a copia instalada assume, e esta termina.
pub fn oferecer() -> bool {
    if aqui() || cfg!(debug_assertions) || tema::pasta().join("portatil.txt").exists() { return false; } let Some(exe) = casa().map(|c| c.join("lumaero.exe")) else { return false }; let ja = exe.exists();
    if ja && std::env::current_exe().and_then(std::fs::read).ok() == std::fs::read(&exe).ok() { abrir(&exe); return true; }
    let s = if ja { &idioma::f("Trocar o Lumaero instalado pela versão {}?\n\nSeus ajustes continuam.", &[&env!("CARGO_PKG_VERSION")]) } else { "Instalar o Lumaero neste PC?\n\nEle passa a abrir junto com o Windows, aparece no menu Iniciar e nas pesquisas, e pode ser removido em Aplicativos instalados. Não precisa de administrador.\n\nCom Não, ele abre daqui mesmo, sem instalar." };
    if caixa(s, MB_YESNO | MB_ICONQUESTION) != IDYES { if ja { return true; } let _ = std::fs::write(tema::pasta().join("portatil.txt"), "Este Lumaero roda sem instalar. Apague este arquivo para ele perguntar de novo."); return false; }
    // sobras de outra vez na mesma pasta nao podem entrar sem a pessoa saber
    let traz = !ja && !casa().is_some_and(|c| c.join("config.json").exists()) && tema::pasta().join("config.json").exists() && caixa("Achei nesta pasta os ajustes de um Lumaero usado antes. Quer continuar com eles?\n\nCom Não, ele começa do zero.", MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES;
    match instalar(traz) { Ok(e) => { abrir(&e); true } Err(e) => { anotar(&format!("a instalacao falhou: {e}")); caixa(&idioma::f("Não consegui instalar: {}\n\nVou abrir daqui mesmo.", &[&idioma::t(&e)]), MB_ICONWARNING); false } }
}
/// Chamado pelos Aplicativos instalados do Windows.
pub fn remover() {
    if !aqui() || caixa("Remover o Lumaero deste PC?\n\nA barra e o menu Iniciar do Windows voltam.", MB_YESNO | MB_ICONQUESTION) != IDYES { return; } let tudo = caixa("Apagar também os seus ajustes, configurações guardadas e ícones baixados?\n\nCom Não, eles ficam na pasta para uma próxima instalação.", MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES; fechar_aberta();
    // um programa aberto nao se apaga: uma copia temporaria termina o servico
    let t = std::env::temp_dir().join("lumaero-remover.exe"); if let Ok(eu) = std::env::current_exe() { if std::fs::copy(eu, &t).is_ok() { let _ = Command::new(&t).args(["--limpar", &std::process::id().to_string(), if tudo { "tudo" } else { "programa" }]).spawn(); } }
}
pub fn limpar(pid: u32, tudo: bool) {
    depois_de(pid); std::thread::sleep(std::time::Duration::from_millis(600)); let Some(c) = casa().filter(|c| c.ends_with("Programs\\Lumaero")) else { return }; if let Some(a) = atalho() { let _ = std::fs::remove_file(a); } unsafe { let _ = RegDeleteTreeW(HKEY_CURRENT_USER, CHAVE); let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Lumaero")); }
    for a in ["lumaero.exe", "lumaero-antigo.exe", "lumaero-novo.exe", "janelas-pintadas.txt"] { let _ = std::fs::remove_file(c.join(a)); } if tudo { for a in ARQS { let _ = std::fs::remove_file(c.join(a)); } for p in PASTAS.iter().chain(&["registros"]) { let _ = std::fs::remove_dir_all(c.join(p)); } let _ = std::fs::remove_dir(&c); }
    caixa("O Lumaero foi removido.", MB_ICONINFORMATION);
}
/// Ha quantos segundos ninguem mexe no mouse nem no teclado.
pub fn parado() -> u32 { use windows::Win32::{System::SystemInformation::GetTickCount, UI::Input::KeyboardAndMouse::*}; let mut i = LASTINPUTINFO { cbSize: 8, dwTime: 0 }; unsafe { if GetLastInputInfo(&mut i).as_bool() { GetTickCount().wrapping_sub(i.dwTime) / 1000 } else { 0 } } }

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn leva_ajustes_e_troca_o_programa() {
        let d = std::env::temp_dir().join(format!("lumaero-inst-{}", std::process::id())); let (a, b) = (d.join("a"), d.join("b")); std::fs::create_dir_all(a.join("atalhos")).unwrap(); std::fs::create_dir_all(&b).unwrap();
        std::fs::write(a.join("config.json"), "um").unwrap(); std::fs::write(a.join("atalhos/x.lnk"), "x").unwrap(); std::fs::write(a.join("fixados.json"), format!("\"{}\\\\atalhos\\\\x.lnk\"", a.to_string_lossy().replace('\\', "\\\\"))).unwrap(); levar(&a, &b).unwrap(); assert!(b.join("atalhos/x.lnk").exists()); let s: String = serde_json::from_str(&std::fs::read_to_string(b.join("fixados.json")).unwrap()).unwrap(); assert_eq!(Path::new(&s), b.join("atalhos\\x.lnk"));
        std::fs::write(b.join("config.json"), "dois").unwrap(); levar(&a, &b).unwrap(); assert_eq!(std::fs::read_to_string(b.join("config.json")).unwrap(), "dois");
        let (exe, novo) = (b.join("lumaero.exe"), b.join("lumaero-novo.exe")); std::fs::write(&exe, "v1").unwrap(); std::fs::write(&novo, "v2").unwrap(); trocar(&novo, &exe).unwrap(); assert_eq!((std::fs::read_to_string(&exe).unwrap(), std::fs::read_to_string(b.join("lumaero-antigo.exe")).unwrap()), ("v2".into(), "v1".into())); assert!(trocar(&novo, &exe).is_err()); assert_eq!(std::fs::read_to_string(&exe).unwrap(), "v2"); let _ = std::fs::remove_dir_all(d);
    }
}
