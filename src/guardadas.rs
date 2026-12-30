//! Configuracoes guardadas com nome: tudo o que a pessoa escolheu, junto com a imagem do botao Iniciar. Cada uma e um arquivo.
use crate::{icones::Icone, tema::Config};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::{Path, PathBuf}};

pub const MAX: u32 = 99;
pub const LETRAS: usize = 32;
/// Numero reservado para o que estava em uso, sem ter sido guardado, quando outra foi escolhida.
pub const ANTES: u32 = 0;
#[derive(Clone, Debug)]
pub struct Guardada { pub id: u32, pub nome: String, pub cfg: Config, pub imagem: Option<PathBuf>, /// E igual ao que esta em uso.
    pub atual: bool }
#[derive(Serialize, Deserialize)]
struct Folha { nome: String, cfg: Config }

fn arq(dir: &Path, id: u32) -> PathBuf { dir.join(format!("{id}.json")) }
fn img(dir: &Path, id: u32) -> PathBuf { dir.join(format!("{id}.img")) }
fn sumir(a: &Path) -> io::Result<()> { match fs::remove_file(a) { Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e), _ => Ok(()) } }
/// Sem escolha feita, a imagem da pessoa vale mais que o desenho do tema.
fn usa_imagem(c: &Config) -> bool { matches!(c.icone_inicio, None | Some(Icone::Imagem)) }
pub fn uma(dir: &Path, id: u32) -> Option<Guardada> { let f: Folha = serde_json::from_str(&fs::read_to_string(arq(dir, id)).ok()?).ok()?; let i = img(dir, id); Some(Guardada { id, nome: crate::idioma::alheio(f.nome), cfg: f.cfg.em_dia(), imagem: i.is_file().then_some(i), atual: false }) }
fn igual(g: &Guardada, c: &Config, icone: &Path) -> bool {
    // a lingua e as boas-vindas sao do programa, nao do visual
    let g_cfg = Config { versao_vista: c.versao_vista.clone(), idioma: c.idioma, apresentado: c.apresentado, ..g.cfg.clone() }; if serde_json::to_string(&g_cfg).ok() != serde_json::to_string(c).ok() { return false; } !usa_imagem(c) || match &g.imagem { Some(i) => fs::read(i).ok() == fs::read(icone).ok(), None => !icone.is_file() }
}
/// Todas, na ordem em que foram criadas.
pub fn todas(dir: &Path, agora: &Config, icone: &Path) -> Vec<Guardada> {
    let mut ids: Vec<u32> = fs::read_dir(dir).map(|d| d.flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".json")?.parse().ok()).filter(|i| (1..=MAX).contains(i)).collect()).unwrap_or_default(); ids.sort(); ids.dedup();
    ids.into_iter().filter_map(|i| uma(dir, i)).map(|mut g| { g.atual = igual(&g, agora, icone); g }).collect()
}
pub fn guardar(dir: &Path, id: u32, nome: &str, c: &Config, icone: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?; if usa_imagem(c) && icone.is_file() { fs::copy(icone, img(dir, id))?; } else { sumir(&img(dir, id))? } fs::write(arq(dir, id), serde_json::to_string_pretty(&Folha { nome: nome.into(), cfg: c.clone() })?)
}
/// Um numero que nenhum arquivo usa, nem um que nao abre mais.
pub fn livre(dir: &Path) -> Option<u32> { (1..=MAX).find(|i| !arq(dir, *i).exists()) }
pub fn renomear(dir: &Path, g: &Guardada, nome: &str) -> io::Result<()> { fs::write(arq(dir, g.id), serde_json::to_string_pretty(&Folha { nome: nome.into(), cfg: g.cfg.clone() })?) }
pub fn apagar(dir: &Path, id: u32) -> io::Result<()> { sumir(&arq(dir, id))?; sumir(&img(dir, id)) }
/// Prepara a troca: se o que esta em uso nao foi guardado, fica em ANTES; depois poe a imagem da escolhida no lugar.
pub fn trocar(dir: &Path, agora: &Config, icone: &Path, g: &Guardada) -> io::Result<()> {
    let nova = g.imagem.as_ref().map(fs::read).transpose()?; if !todas(dir, agora, icone).iter().any(|x| x.atual) { guardar(dir, ANTES, "", agora, icone)? }
    match nova { Some(b) => fs::write(icone, b), None if usa_imagem(&g.cfg) => sumir(icone), None => Ok(()) }
}
/// Prepara a volta ao padrao: o que esta em uso fica em ANTES e a imagem do Iniciar sai. As guardadas nao mudam.
pub fn resetar(dir: &Path, agora: &Config, icone: &Path) -> io::Result<()> { guardar(dir, ANTES, "", agora, icone)?; sumir(icone) }
/// Nome livre a partir do que a pessoa digitou ou, sem nada, do tema.
pub fn nome_novo(lista: &[Guardada], tema: &str) -> String { (1..).map(|i| if i == 1 { tema.to_string() } else { format!("{tema} {i}") }).find(|n| com_nome(lista, n).is_none()).unwrap_or_default() }
pub fn com_nome<'a>(lista: &'a [Guardada], nome: &str) -> Option<&'a Guardada> { let so = |s: &str| s.trim_end_matches('\u{200b}').trim().to_lowercase(); let n = so(nome); lista.iter().find(|g| so(&g.nome) == n) }

#[cfg(test)]
mod testes {
    use super::*;
    use crate::tema::{AoMinimizar, Tema};
    #[test] fn guarda_troca_e_volta() {
        let d = std::env::temp_dir().join(format!("lumaero-teste-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); let (dir, ic) = (d.join("p"), d.join("i.img"));
        let a = Config { altura: 48, ao_minimizar: AoMinimizar::Tv, ..Default::default() }; assert!(todas(&dir, &a, &ic).is_empty()); fs::write(&ic, b"gota").unwrap(); let n = livre(&dir).unwrap(); assert_eq!(n, 1); guardar(&dir, n, "Jogo", &a, &ic).unwrap();
        // o Mac guarda junto os ajustes de antes dele
        let mac = Tema::todos().into_iter().find(|t| t.nome == "Mac Escuro").unwrap(); let mut b = a.clone(); b.trocar_tema(&mac); let _ = fs::remove_file(&ic); guardar(&dir, livre(&dir).unwrap(), "Trabalho", &b, &ic).unwrap();
        let l = todas(&dir, &b, &ic); assert_eq!(l.iter().map(|g| (g.nome.as_str(), g.atual, g.imagem.is_some())).collect::<Vec<_>>(), [("Jogo", false, true), ("Trabalho", true, false)]); assert!(l[1].cfg.guardado.as_ref().unwrap().altura == 48);
        // de uma guardada para outra nada se perde, e ANTES nem e criado
        trocar(&dir, &b, &ic, &l[0]).unwrap(); assert_eq!(fs::read(&ic).unwrap(), b"gota"); assert!(uma(&dir, ANTES).is_none() && todas(&dir, &a, &ic)[0].atual);
        // com algo solto em uso, ele fica guardado, com a imagem, e da para voltar
        fs::write(&ic, b"folha").unwrap(); assert!(!todas(&dir, &a, &ic)[0].atual); let solto = Config { altura: 40, ..a.clone() }; let sem = Guardada { cfg: Config::default(), imagem: None, ..l[0].clone() }; trocar(&dir, &solto, &ic, &sem).unwrap(); assert!(!ic.exists());
        let v = uma(&dir, ANTES).unwrap(); assert!(v.cfg.altura == 40); trocar(&dir, &sem.cfg, &ic, &v).unwrap(); assert_eq!(fs::read(&ic).unwrap(), b"folha"); assert!(uma(&dir, ANTES).unwrap().imagem.is_none());
        // nomes, arquivo estragado e apagar
        assert_eq!(com_nome(&l, " jogo ").unwrap().id, 1); assert_eq!(nome_novo(&l, "Trabalho"), "Trabalho 2"); assert_eq!(nome_novo(&l, "Aurora"), "Aurora"); renomear(&dir, &l[0], "Live").unwrap(); let g = uma(&dir, 1).unwrap(); assert!(g.nome == "Live" && g.imagem.is_some() && g.cfg.altura == 48);
        fs::write(dir.join("3.json"), "lixo").unwrap(); assert_eq!(todas(&dir, &a, &ic).len(), 2); assert_eq!(livre(&dir), Some(4)); apagar(&dir, 1).unwrap(); assert!(!dir.join("1.img").exists() && todas(&dir, &a, &ic).len() == 1); fs::remove_dir_all(&d).unwrap()
    }
    #[test] fn resetar_guarda_o_de_antes() {
        let dir = std::env::temp_dir().join(format!("lumaero-reset-{}", std::process::id())); let ic = dir.join("i.img"); fs::create_dir_all(&dir).unwrap(); fs::write(&ic, b"foto").unwrap();
        let c = Config { altura: 48, ..Config::default() }; guardar(&dir, 3, "Minha", &c, &ic).unwrap(); let solto = Config { altura: 40, ..c.clone() }; resetar(&dir, &solto, &ic).unwrap();
        assert!(!ic.exists()); let a = uma(&dir, ANTES).unwrap(); assert_eq!((a.cfg.altura, a.imagem.is_some()), (40, true)); let l = todas(&dir, &Config::default(), &ic); assert_eq!((l.len(), l[0].nome.as_str(), l[0].cfg.altura), (1, "Minha", 48));
        trocar(&dir, &Config::default(), &ic, &a).unwrap(); assert_eq!(fs::read(&ic).unwrap(), b"foto"); fs::remove_dir_all(&dir).unwrap();
    }
}
