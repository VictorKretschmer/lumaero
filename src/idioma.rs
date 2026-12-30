//! Portugues e ingles. Os textos ficam em portugues no codigo; na hora de desenhar, os que estao em idiomas/en.txt saem traduzidos.
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fmt::Display, sync::{atomic::{AtomicBool, Ordering::Relaxed}, OnceLock}};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub enum Idioma { #[default] Auto, Pt, En }
impl Idioma { pub const TODOS: [(Idioma, &'static str); 3] = [(Idioma::Auto, "O mesmo do Windows"), (Idioma::Pt, "Português"), (Idioma::En, "English")]; }
static EN: AtomicBool = AtomicBool::new(false);
static MAPA: OnceLock<HashMap<String, String>> = OnceLock::new();

/// Portugues num Windows em portugues; ingles em qualquer outro.
fn do_windows() -> bool { unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() & 0x3ff != 0x16 } }
pub fn usar(i: Idioma) { EN.store(match i { Idioma::Auto => do_windows(), Idioma::Pt => false, Idioma::En => true }, Relaxed) }
pub fn ingles() -> bool { EN.load(Relaxed) }
/// Cada linha: portugues, tabulacao, ingles. \n vale por uma quebra.
fn mapa() -> &'static HashMap<String, String> { MAPA.get_or_init(|| include_str!("../idiomas/en.txt").lines().filter_map(|l| { let (a, b) = l.trim_end_matches('\r').split_once('\t')?; let q = |s: &str| s.replace("\\n", "\n"); Some((q(a), q(b))) }).collect()) }
pub fn t(s: &str) -> &str { if !ingles() { return s; } mapa().get(s).map_or(s, |x| x.as_str()) }
/// Frase com lacunas: cada {} recebe um valor, na ordem.
pub fn f(modelo: &str, v: &[&dyn Display]) -> String { let mut o = String::new(); let mut v = v.iter(); let mut p = t(modelo).split("{}"); o.push_str(p.next().unwrap_or("")); for q in p { if let Some(x) = v.next() { o.push_str(&x.to_string()) } o.push_str(q) } o }
/// Texto que nao e nosso (nome de musica, de configuracao...): um sinal invisivel no fim impede a traducao.
pub fn alheio(s: String) -> String { if mapa_tem(&s) { s + "\u{200b}" } else { s } }
fn mapa_tem(s: &str) -> bool { ingles() && mapa().contains_key(s) }

#[cfg(test)]
pub mod testes {
    use super::*;
    /// Os testes rodam juntos: quem troca o idioma nao pode atrapalhar os outros.
    pub static VEZ: std::sync::Mutex<()> = std::sync::Mutex::new(());
    pub fn em_ingles(f: impl FnOnce()) { let _v = VEZ.lock().unwrap_or_else(|e| e.into_inner()); usar(Idioma::En); let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)); usar(Idioma::Pt); if let Err(e) = r { std::panic::resume_unwind(e) } }
    #[test] fn frases_e_lacunas() {
        assert_eq!(super::f("Tem {} e {}.", &[&1, &"b"]), "Tem 1 e b."); em_ingles(|| { assert_eq!(t("Temas"), "Themes"); assert_eq!(t("nada disso"), "nada disso"); assert_eq!(t(&alheio("Temas".into())), "Temas\u{200b}"); });
        for (a, b) in mapa() { assert_eq!(a.matches("{}").count(), b.matches("{}").count(), "lacunas de {a}"); assert!(!b.trim().is_empty(), "sem traducao: {a}") }
    }
    /// Todo texto com acento que aparece para a pessoa precisa estar traduzido.
    #[test] fn nada_ficou_sem_traducao() {
        let fora = include_str!("../idiomas/so-em-portugues.txt"); let mut falta = vec![];
        for a in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap().flatten() {
            let s = std::fs::read_to_string(a.path()).unwrap(); let s = s.split("#[cfg(test)]\nmod testes").next().unwrap(); let nome = a.file_name().to_string_lossy().to_string(); if nome == "idioma.rs" { continue; }
            for l in s.lines().filter(|l| !l.trim_start().starts_with("//") && !l.contains("#[test]")) {
                let c: Vec<char> = l.chars().collect(); let mut i = 0; while i < c.len() {
                    if c[i] == '\'' { i += if c.get(i + 1) == Some(&'\\') { 4 } else if c.get(i + 2) == Some(&'\'') { 3 } else { 1 }; continue; } if c[i] != '"' { i += 1; continue; }
                    let mut q = String::new(); i += 1; while i < c.len() && c[i] != '"' { if c[i] == '\\' { match c.get(i + 1) { Some('n') => q.push('\n'), Some('0') => q.push('\0'), Some(x) => q.push(*x), None => {} } i += 2 } else { q.push(c[i]); i += 1 } } i += 1;
                    if q.chars().any(|c| "áàâãéêíóôõúçÁÀÂÃÉÊÍÓÔÕÚÇ".contains(c)) && !mapa().contains_key(&q) && !fora.lines().any(|l| l.replace("\\n", "\n") == q) { falta.push(format!("{nome}: {}", q.replace('\n', "\\n"))) }
                }
            }
        } assert!(falta.is_empty(), "sem traducao:\n{}", falta.join("\n"))
    }
}
