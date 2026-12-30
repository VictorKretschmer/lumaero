//! Atualizacao automatica: pergunta ao GitHub qual e a ultima versao publicada, baixa, confere o SHA-256 que o GitHub informa e troca o programa.
use crate::{diario::anotar, instalar, originais::confere, rede::baixar, tema, win};
use std::{sync::{atomic::{AtomicBool, Ordering::Relaxed}, Mutex}, time::Duration};
use windows::Win32::{Foundation::*, UI::WindowsAndMessaging::*};

/// A situacao mudou: a janela Personalizar se atualiza.
pub const AVISO: u32 = WM_APP + 62;
const ONDE: &str = "https://api.github.com/repos/VictorKretschmer/lumaero/releases/latest";
const ORIGEM: &str = "https://github.com/VictorKretschmer/lumaero/releases/download/";
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Estado { #[default] Nada, Procurando, EmDia, Baixando(String), Pronta(String), Falhou }
static ESTADO: Mutex<Estado> = Mutex::new(Estado::Nada); static LIGADA: AtomicBool = AtomicBool::new(false); static AVISADO: AtomicBool = AtomicBool::new(false); static OCUPADA: AtomicBool = AtomicBool::new(false);
pub fn estado() -> Estado { ESTADO.lock().map(|e| e.clone()).unwrap_or_default() }
/// Lidas a cada meio segundo pela barra: so olham um sinal, sem copiar nada.
pub fn pronta() -> bool { ESTADO.try_lock().is_ok_and(|e| matches!(*e, Estado::Pronta(_))) }
pub fn para_avisar() -> Option<String> { if AVISADO.load(Relaxed) { return None; } match &*ESTADO.try_lock().ok()? { Estado::Pronta(v) => Some(v.clone()), _ => None } }
pub fn avisado() { AVISADO.store(true, Relaxed) }
fn por(e: Estado, aviso: isize) { if let Ok(mut q) = ESTADO.lock() { *q = e } unsafe { let _ = PostMessageW(Some(win::h(aviso)), AVISO, WPARAM(0), LPARAM(0)); } }
fn numeros(v: &str) -> Option<[u32; 3]> { let l: Vec<u32> = v.trim_start_matches('v').split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?; <[u32; 3]>::try_from(l).ok() }
fn mais_nova(v: &str, que: &str) -> bool { matches!((numeros(v), numeros(que)), (Some(a), Some(b)) if a > b) }

#[derive(Debug, PartialEq)]
struct Achada { versao: String, url: String, sha: String, bytes: usize }
/// So aceita o arquivo do nosso repositorio, com o resumo que o GitHub calculou.
fn ler(json: &[u8]) -> Option<Achada> {
    let j: serde_json::Value = serde_json::from_slice(json).ok()?; if j["draft"].as_bool()? || j["prerelease"].as_bool()? { return None; } let versao = j["tag_name"].as_str()?.trim_start_matches('v').to_string(); numeros(&versao)?;
    let a = j["assets"].as_array()?.iter().find(|a| a["name"] == "lumaero.exe")?; let url = a["browser_download_url"].as_str()?; let sha = a["digest"].as_str()?.strip_prefix("sha256:")?; let bytes = a["size"].as_u64()? as usize; (url.starts_with(ORIGEM) && sha.len() == 64 && (100_000..60_000_000).contains(&bytes)).then(|| Achada { versao, url: url.into(), sha: sha.to_lowercase(), bytes })
}
fn trazer(a: &Achada) -> Result<Vec<u8>, String> { let b = baixar(&a.url, a.bytes)?; if b.len() != a.bytes || !b.starts_with(b"MZ") || !confere(&b, &a.sha) { return Err("o arquivo baixado não confere".into()); } Ok(b) }
fn procurar(aviso: isize) {
    if matches!(estado(), Estado::Pronta(_)) || OCUPADA.swap(true, Relaxed) { return; } por(Estado::Procurando, aviso);
    let r = baixar(ONDE, 1 << 20).and_then(|j| ler(&j).ok_or("não entendi a resposta do GitHub".into())).and_then(|a| {
        if !mais_nova(&a.versao, env!("CARGO_PKG_VERSION")) { return Ok(Estado::EmDia); } por(Estado::Baixando(a.versao.clone()), aviso); let b = trazer(&a)?; let exe = std::env::current_exe().map_err(|e| e.to_string())?; let novo = tema::pasta().join("lumaero-novo.exe");
        std::fs::write(&novo, b).and_then(|_| instalar::trocar(&novo, &exe)).map_err(|e| e.to_string())?; anotar(&format!("versao {} pronta; entra quando o Lumaero reiniciar", a.versao)); Ok(Estado::Pronta(a.versao))
    });
    OCUPADA.store(false, Relaxed); por(r.unwrap_or_else(|e| { anotar(&format!("atualizacao: {e}")); Estado::Falhou }), aviso)
}
/// A pessoa pediu para ver agora.
pub fn agora(aviso: HWND) { let j = aviso.0 as isize; std::thread::spawn(move || procurar(j)); }
pub fn ligar(sim: bool) { LIGADA.store(sim, Relaxed) }
/// Um minuto depois de abrir e a cada 6 horas.
pub fn vigiar(aviso: HWND) { let j = aviso.0 as isize; let _ = std::fs::remove_file(tema::pasta().join("lumaero-antigo.exe")); std::thread::spawn(move || { std::thread::sleep(Duration::from_secs(60)); loop { if LIGADA.load(Relaxed) { procurar(j) } std::thread::sleep(Duration::from_secs(6 * 3600)) } }); }
pub fn frase() -> String { match estado() { Estado::Nada => "Ainda não procurei uma versão nova.".into(), Estado::Procurando => "Procurando uma versão nova...".into(), Estado::EmDia => "Você já tem a versão mais nova.".into(), Estado::Baixando(v) => crate::idioma::f("Baixando a versão {}...", &[&v]), Estado::Pronta(v) => crate::idioma::f("A versão {} está pronta. Entra sozinha quando o PC ficar parado.", &[&v]), Estado::Falhou => "Não consegui procurar agora. O motivo está no registro.".into() } }

#[cfg(test)]
mod testes {
    use super::*;
    fn j(tag: &str, url: &str, dig: &str) -> String { format!(r#"{{"tag_name":"{tag}","draft":false,"prerelease":false,"assets":[{{"name":"lumaero.exe","size":1827840,"digest":"{dig}","browser_download_url":"{url}"}}]}}"#) }
    #[test] fn so_aceita_o_que_e_nosso() {
        let sha = "a".repeat(64); let u = format!("{ORIGEM}v0.9.0/lumaero.exe"); let a = ler(j("v0.9.0", &u, &format!("sha256:{sha}")).as_bytes()).unwrap(); assert_eq!((a.versao.as_str(), a.sha == sha), ("0.9.0", true));
        for q in [j("v0.9.0", "https://github.com/outro/lumaero/releases/download/x/lumaero.exe", &format!("sha256:{sha}")), j("v0.9.0", &u, "md5:1"), j("teste", &u, &format!("sha256:{sha}")), "{}".into(), "x".into()] { assert!(ler(q.as_bytes()).is_none()) }
        assert!(mais_nova("0.10.0", "0.9.9") && mais_nova("v1.0.0", "0.9.0") && !mais_nova("0.7.0", "0.7.0") && !mais_nova("0.6.9", "0.7.0") && !mais_nova("a.b.c", "0.7.0"))
    }
    /// Usa a internet; baixa a ultima versao so na memoria e confere.
    #[test] #[ignore] fn ultima_do_github() { let a = ler(&baixar(ONDE, 1 << 20).unwrap()).unwrap(); println!("{} {} bytes", a.versao, a.bytes); let mut b = trazer(&a).unwrap(); println!("confere"); b[5000] ^= 1; assert!(!confere(&b, &a.sha)); assert!(baixar(&a.url, 1000).is_err()) }
}
