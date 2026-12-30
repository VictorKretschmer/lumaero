//! Botoes Iniciar e simbolos originais. Pertencem aos donos de cada um: nao vem no programa e so sao baixados se a pessoa pedir.
use crate::{diario, icones::Icone, rede, tema, win};
use std::{cell::RefCell, collections::HashMap, path::PathBuf, rc::Rc, time::Duration};
use windows::{core::{w, HSTRING}, Win32::{Foundation::*, Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE}, UI::WindowsAndMessaging::*}};

/// De onde vem cada imagem. O conteudo e sempre conferido com o SHA-256 antes de usar.
pub struct Fonte {
    pub icone: Icone, arq: &'static str, de: &'static str, sha: &'static str, bytes: u32, pub dono: &'static str,
    /// Quantos quadros ha no arquivo, um embaixo do outro: normal, mouse em cima e apertado.
    quadros: u32,
    /// Ate onde vai o desenho (o resto e letreiro).
    fim: f32,
    /// Simbolo de uma cor so: usa a cor da letra do tema, para aparecer em barra clara ou escura.
    uma_cor: bool,
}
macro_rules! retro { ($a:literal) => { concat!("https://raw.githubusercontent.com/dremin/RetroBar/cff7a787c35c5f3e1db67a22a93721b911313fae/RetroBar/Resources/", $a) } }
macro_rules! wiki { ($a:literal) => { concat!("https://thumb.wikimedia.org/wikipedia/commons/thumb/", $a) } }
const fn f(icone: Icone, arq: &'static str, de: &'static str, sha: &'static str, bytes: u32, dono: &'static str) -> Fonte { Fonte { icone, arq, de, sha, bytes, dono, quadros: 1, fim: 1., uma_cor: false } }
const MS: &str = "Microsoft";
pub const FONTES: [Fonte; 20] = [
    Fonte { quadros: 3, ..f(Icone::Win7Original, "windows7", "https://raw.githubusercontent.com/DimonByte/RetroBar_Windows7_Theme/3152bb83bd8995d6d6d2cc73c9247e11c0e56897/Resources/win7button.png", "f46cb7bf42957df95b1f60eef7fb9809a8a5421db615cfe1f357457445cd7e5e", 37_000, MS) },
    Fonte { quadros: 3, ..f(Icone::VistaOriginal, "vista", retro!("startvistabuttonlgscaled.png"), "5bff4bbf29bb3a1664716257648528d85ae536e37291a3d3982d56bda549c240", 30_000, MS) },
    Fonte { quadros: 3, ..f(Icone::XpOriginal, "xp-botao", retro!("startxpbluebutton.png"), "91f62425dd043ca89d77f2de249630b4d19307890e26a9e272801b83a8dbdbec", 12_000, MS) },
    Fonte { quadros: 3, ..f(Icone::Longhorn, "longhorn", retro!("startlhaerobutton.png"), "bf3f1846ef4cebb08fe9f367ab8b5f0f7cb1027ed565c9192ae5a8976691af1d", 15_000, MS) },
    f(Icone::Win95Original, "windows95", wiki!("6/6d/Windows_Logo_%281992-2001%29.svg/330px-Windows_Logo_%281992-2001%29.svg.png"), "c8bdf5bd56e94e6c68cfd918cb66f169c02fc7826c06520dfa393de0aae7ca74", 20_000, MS),
    f(Icone::Win8Original, "windows8", wiki!("5/5f/Windows_logo_-_2012.svg/330px-Windows_logo_-_2012.svg.png"), "260b5f04b50668e1ad85e4a8c5f86099d08c6b38859c993ab20f6b438af950eb", 3_000, MS),
    Fonte { uma_cor: true, ..f(Icone::Win10Original, "windows10", wiki!("3/34/Windows_logo_-_2012_derivative.svg/250px-Windows_logo_-_2012_derivative.svg.png"), "85b19a4b5b0e95ca4c2b30a7e491ee51ffb5d7bdea4c69affc181f5914c988c7", 2_701, MS) },
    f(Icone::Win11Original, "windows11", wiki!("8/87/Windows_logo_-_2021.svg/250px-Windows_logo_-_2021.svg.png"), "fffcde2be17a086d57ca3edadc8cd0204c6800fc0d60cda2024e815b3939d34e", 465, MS),
    Fonte { uma_cor: true, ..f(Icone::Apple, "apple", wiki!("f/fa/Apple_logo_black.svg/250px-Apple_logo_black.svg.png"), "c08b7f5bc44aff8fdff8886953cc6892721e800bdc432e517202cf82a2166ca6", 4_594, "Apple") },
    f(Icone::Finder, "finder", wiki!("c/c9/Finder_Icon_macOS_Big_Sur.png/330px-Finder_Icon_macOS_Big_Sur.png"), "a88d2863966d1ed0b5f3e1f986132bd602d42b4f09b0f52d4a4104bba4ff25a0", 30_000, "Apple"),
    f(Icone::Ubuntu, "ubuntu", wiki!("a/ab/Logo-ubuntu_cof-orange-hex.svg/250px-Logo-ubuntu_cof-orange-hex.svg.png"), "06d549198a0ce09dee522041a345c14540cd23f6af2602d3997fd7524fdca8c9", 13_192, "Canonical"),
    f(Icone::Kde, "kde", wiki!("8/8d/KDE_logo.svg/250px-KDE_logo.svg.png"), "fe79e0e28852d25baa162f0bcdfca8155e1dfb56482b11b089b62bb6476548ec", 55_904, "KDE (LGPL)"),
    Fonte { uma_cor: true, fim: 0.78, ..f(Icone::Gnome, "gnome", wiki!("6/68/Gnomelogo.svg/250px-Gnomelogo.svg.png"), "cd9f5f0349c2080fc75a3857f8ecce6cb9384e192a7bb8f6a577b0e939554429", 6_872, "GNOME (LGPL)") },
    f(Icone::Tux, "tux", wiki!("3/35/Tux.svg/330px-Tux.svg.png"), "0027b6ad87977ce485278d073050847916841ea28e8a16fc830f6d8746faf0d1", 45_000, "Larry Ewing"),
    f(Icone::Android, "android", wiki!("d/d7/Android_robot.svg/250px-Android_robot.svg.png"), "ac96143ec82392190a551caebf2e2fbb53699a6843f982f0c16971c51169d69b", 10_508, "Google (CC BY 3.0)"),
    f(Icone::Arch, "arch", wiki!("1/13/Arch_Linux_%22Crystal%22_icon.svg/250px-Arch_Linux_%22Crystal%22_icon.svg.png"), "42d73d5b5939faef3589eb2ac5ca15389a61297aa278dfe427b89c26922128eb", 10939, "Arch Linux (GPL)"),
    f(Icone::Mint, "mint", wiki!("3/3f/Linux_Mint_logo_without_wordmark.svg/250px-Linux_Mint_logo_without_wordmark.svg.png"), "e9eee0986234775daa740ae7912dd85694585935ee05c48639be9833586ce0a8", 11259, "Clement Lefebvre (CC BY 3.0)"),
    f(Icone::Cachy, "cachyos", wiki!("b/b8/CachyOS_Logo.svg/250px-CachyOS_Logo.svg.png"), "39bcb15fdc5a3db17ad0e995b53499029cd0a90f04593ccf97c9a02edf0cb969", 14311, "ptr1337 (GPL)"),
    f(Icone::Fedora, "fedora", wiki!("4/41/Fedora_icon_%282021%29.svg/250px-Fedora_icon_%282021%29.svg.png"), "0c29a8cf199d95ed0e94f11a24bd1dd5f11add1a146c98eba3401bd6f01f2b8c", 8954, "Red Hat"),
    f(Icone::Zorin, "zorin", wiki!("1/14/Zorin_Logomark.svg/250px-Zorin_Logomark.svg.png"), "8725373772f3416ce3aa6603a4ff331a9d448551fe21e5bc3f1e9e9e2f832bb7", 2960, "Artyom Zorin (CC BY-SA 4.0)"),
];
/// A bandeirinha que vai em cima do botao do XP.
const BANDEIRA: (&str, &str, &str) = ("xp-bandeira", retro!("startxpblue.png"), "2c8581c9e67987a340e09383820c823f479c41bd8753bc977ecde2bce4d596aa");
pub const AVISO: u32 = WM_APP + 11;

pub fn fonte(i: Icone) -> Option<&'static Fonte> { FONTES.iter().find(|f| f.icone == i) }
fn arq(n: &str) -> PathBuf { tema::pasta().join("originais").join(format!("{n}.png")) }
/// Ja esta no computador?
pub fn tem(i: Icone) -> bool { fonte(i).is_some_and(|f| arq(f.arq).exists() && (i != Icone::XpOriginal || arq(BANDEIRA.0).exists())) }

/// Tres imagens do mesmo tamanho (normal, com o mouse em cima, apertado) e onde esta o desenho dentro delas.
pub struct Quadros { pub px: [Vec<u8>; 3], pub w: u32, pub a: u32, pub cx: f32, pub cy: f32, pub lado: f32, pub uma_cor: bool }
type Guardados = HashMap<(Icone, bool, u32), Option<Rc<Quadros>>>;
thread_local! { static Q: RefCell<Guardados> = RefCell::new(HashMap::new()); }

/// `px`: tamanho em que vai aparecer. Reduzir ja na leitura deixa o desenho nitido.
pub fn quadros(i: Icone, px: u32) -> Option<Rc<Quadros>> { pegar(i, false, px) }
pub fn bandeira_xp(px: u32) -> Option<Rc<Quadros>> { pegar(Icone::XpOriginal, true, px) }
fn pegar(i: Icone, bandeira: bool, px: u32) -> Option<Rc<Quadros>> {
    let f = fonte(i)?; let px = if f.quadros > 1 { 0 } else { px.next_multiple_of(8).clamp(16, 256) }; let k = (i, bandeira, px); if let Some(q) = Q.with_borrow(|q| q.get(&k).cloned()) { return q; }
    let q = ler(f, bandeira, px).map(Rc::new); Q.with_borrow_mut(|m| { if m.len() > 60 { m.clear() } m.insert(k, q.clone()) }); q
}
fn ler(f: &Fonte, bandeira: bool, px: u32) -> Option<Quadros> {
    let a = arq(if bandeira { BANDEIRA.0 } else { f.arq }); if !a.exists() { return None; } let sete = f.icone == Icone::Win7Original;
    if f.quadros == 3 && !bandeira {
        let (v, w, h) = win::imagem_ate(&a, 1024., !sete).ok().filter(|i| i.2 % 3 == 0)?; let h = h / 3; let n = (w * h * 4) as usize; let mut q = [0, 1, 2].map(|i| v[i * n..(i + 1) * n].to_vec());
        // no arquivo do 7, so o primeiro quadro tem a cor pura; os outros dois ja vem multiplicados pela transparencia, e multiplicar de novo os escureceria
        if sete { for (i, v) in q.iter_mut().enumerate() { for c in v.chunks_exact_mut(4) { let a = c[3]; for k in &mut c[..3] { *k = if i == 0 { (*k as u32 * a as u32 / 255) as u8 } else { (*k).min(a) } } } } }
        let (cx, cy, lado) = if sete { (w as f32 / 2., h as f32 / 2., 64.) } else { miolo(&q[0], w, h) }; return Some(Quadros { px: q, w, a: h, cx, cy, lado, uma_cor: false });
    }
    let (mut v, w, h) = win::imagem_ate(&a, if bandeira { 256. } else { px as f32 }, true).ok()?; let h = ((h as f32 * f.fim) as u32).max(1); v.truncate((w * h * 4) as usize); let (cx, cy, lado) = miolo(&v, w, h);
    let muda = |g: &dyn Fn(u8, u8) -> u8| { let mut q = v.clone(); for c in q.chunks_exact_mut(4) { let a = c[3]; for k in &mut c[..3] { *k = g(*k, a) } } q };
    Some(Quadros { px: [v.clone(), muda(&|k, a| k + ((a.saturating_sub(k)) as f32 * 0.3) as u8), muda(&|k, _| (k as f32 * 0.68) as u8)], w, a: h, cx, cy, lado, uma_cor: f.uma_cor })
}
/// Centro e maior lado da parte visivel: cada arquivo tem uma margem diferente.
fn miolo(px: &[u8], w: u32, a: u32) -> (f32, f32, f32) {
    let (mut x0, mut y0, mut x1, mut y1) = (w, a, 0, 0); for y in 0..a { for x in 0..w { if px[((y * w + x) * 4 + 3) as usize] > 110 { x0 = x0.min(x); x1 = x1.max(x + 1); y0 = y0.min(y); y1 = y1.max(y + 1) } } }
    if x1 <= x0 || y1 <= y0 { return (w as f32 / 2., a as f32 / 2., w.max(a) as f32); } ((x0 + x1) as f32 / 2., (y0 + y1) as f32 / 2., (x1 - x0).max(y1 - y0) as f32)
}

pub fn confere(b: &[u8], sha: &str) -> bool { let mut h = [0u8; 32]; unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut h) }.is_ok() && h.iter().map(|b| format!("{b:02x}")).collect::<String>() == sha }
/// O Wikimedia refaz as miniaturas de vez em quando, e o arquivo muda sem o desenho mudar. De la vale qualquer PNG do tamanho pedido no endereco;
/// dos outros, o arquivo e de uma versao fixa e tem que ser identico.
fn serve(b: &[u8], de: &str, sha: &str) -> bool { confere(b, sha) || de.contains("//thumb.wikimedia.org/") && largura_do_png(b).is_some_and(|w| Some(w) == largura_pedida(de)) }
fn largura_do_png(b: &[u8]) -> Option<u32> { let n = |i: usize| b.get(i..i + 4).map(|v| u32::from_be_bytes([v[0], v[1], v[2], v[3]])); (b.starts_with(b"\x89PNG\r\n\x1a\n") && b.get(12..16) == Some(b"IHDR") && b.ends_with(b"IEND\xaeB`\x82") && (1..=2048).contains(&n(20)?)).then(|| n(16)).flatten() }
fn largura_pedida(de: &str) -> Option<u32> { de.rsplit('/').next()?.split_once("px-")?.0.parse().ok() }
fn trazer(nome: &str, de: &str, sha: &str) -> bool {
    let a = arq(nome); if a.exists() { return true; } let Some(pasta) = a.parent() else { return false }; let tmp = a.with_extension("baixando");
    let r = std::fs::create_dir_all(pasta).map_err(|e| e.to_string()).and_then(|_| rede::baixar(de, 2 << 20)).and_then(|b| if serve(&b, de, sha) { Ok(b) } else { Err("o arquivo não era o esperado".into()) }).and_then(|b| std::fs::write(&tmp, b).map_err(|e| e.to_string())).and_then(|_| win::imagem_ate(&tmp, 64., true).map(|_| ()).map_err(|e| e.message())).and_then(|_| std::fs::rename(&tmp, &a).map_err(|e| e.to_string()));
    if let Err(e) = r { diario::anotar(&format!("icone {nome} nao baixou: {e}")); let _ = std::fs::remove_file(&tmp); return false; } true
}
fn baixar_um(f: &Fonte) -> bool { trazer(f.arq, f.de, f.sha) && (f.icone != Icone::XpOriginal || trazer(BANDEIRA.0, BANDEIRA.1, BANDEIRA.2)) }

/// Pergunta e baixa em segundo plano. `aviso` recebe AVISO: (quantos falharam, posicao do icone pedido + 1, ou 0 quando foram todos).
pub fn baixar(dono: HWND, aviso: HWND, so: Option<Icone>) {
    let l: Vec<&'static Fonte> = FONTES.iter().filter(|f| so.map_or(!tem(f.icone), |i| i == f.icone)).collect(); if l.is_empty() { return; }
    let nome = |i: Icone| Icone::TODOS.iter().find(|t| t.0 == i).map_or("", |t| t.1); let kb = (l.iter().map(|f| f.bytes).sum::<u32>() / 1024).max(1); let mut donos: Vec<&str> = l.iter().map(|f| f.dono).collect(); donos.dedup(); let mut sites: Vec<&str> = l.iter().map(|f| if f.de.contains("wikimedia") { "Wikimedia Commons" } else { "GitHub" }).collect(); sites.sort(); sites.dedup();
    let s = if let Some(i) = so { crate::idioma::f("Baixar o ícone original: {}?", &[&nome(i)]) } else { crate::idioma::f("Baixar os {} ícones originais que faltam?", &[&l.len()]) }; let s = crate::idioma::f("{}\n\nTamanho: cerca de {} KB. Vem de: {}.\n\nAs imagens pertencem a {} e por isso não vêm com o Lumaero.", &[&s, &kb, &sites.join(" + "), &donos.join(", ")]);
    if unsafe { MessageBoxW(Some(dono), &HSTRING::from(s), w!("Lumaero"), MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND | MB_TOPMOST) } != IDYES { return; }
    let j = aviso.0 as isize; let pos = so.and_then(|i| Icone::TODOS.iter().position(|t| t.0 == i)).map_or(0, |p| p + 1);
    std::thread::spawn(move || { unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); } let mut falhas = 0; for (n, f) in l.iter().enumerate() { if n > 0 { std::thread::sleep(Duration::from_millis(1200)) } if !baixar_um(f) { falhas += 1 } } unsafe { let _ = PostMessageW(Some(win::h(j)), AVISO, WPARAM(falhas), LPARAM(pos as isize)); } });
}
/// Depois de baixar: o que estava guardado como "nao tem" precisa ser lido de novo.
pub fn esquecer() { Q.with_borrow_mut(|q| q.clear()) }

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn arquivo_trocado_e_recusado() { assert!(!confere(b"outra coisa", FONTES[0].sha)) }
    #[test] fn miniatura_refeita_vale() {
        let mut p = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\xfa\0\0\0\xfa".to_vec(); p.extend(b"xxIEND\xaeB`\x82"); let w = "https://thumb.wikimedia.org/x/250px-a.svg.png"; assert!(serve(&p, w, "0") && !serve(&p, "https://raw.githubusercontent.com/x/250px-a.png", "0") && !serve(&p, "https://thumb.wikimedia.org/x/330px-a.png", "0") && !serve(b"<html>", w, "0"));
        for f in &FONTES { if f.de.contains("wikimedia") { assert!(largura_pedida(f.de).is_some(), "{}", f.arq) } }
    }
    /// Usa a internet, mas nao guarda nada: cada endereco responde e o arquivo serve.
    #[test] #[ignore] fn fontes_respondem() { let mut ruins = vec![]; for (n, de, sha) in FONTES.iter().map(|f| (f.arq, f.de, f.sha)).chain([BANDEIRA]) { std::thread::sleep(Duration::from_millis(1200)); let r = rede::baixar(de, 2 << 20); println!("{n}: {:?}", r.as_ref().map(|b| (b.len(), confere(b, sha)))); if !r.is_ok_and(|b| serve(&b, de, sha)) { ruins.push(n) } } assert!(ruins.is_empty(), "{ruins:?}") }
    #[test] fn cada_original_esta_na_lista_uma_vez() { for (n, f) in FONTES.iter().enumerate() { assert!(Icone::TODOS.iter().any(|t| t.0 == f.icone) && f.sha.len() == 64 && f.de.starts_with("https://")); assert!(FONTES[n + 1..].iter().all(|g| g.arq != f.arq && g.icone != f.icone)) } }
    /// Usa a internet.
    #[test] #[ignore] fn baixa_os_originais() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let mut ruins = vec![];
        for f in &FONTES { let novo = !tem(f.icone); if novo { std::thread::sleep(Duration::from_millis(1500)) } let ok = baixar_um(f); let q = quadros(f.icone, 64); println!("{:?}: baixou {ok}, {:?}", f.icone, q.as_ref().map(|q| (q.w, q.a, q.cx, q.cy, q.lado))); if q.is_none() { ruins.push(f.arq) } } assert!(ruins.is_empty(), "{ruins:?}")
    }
}
