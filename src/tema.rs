//! Temas (arquivos .json) e preferencias.
use crate::{icones::Icone, plantas::MenuIni};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cor { pub r: f32, pub g: f32, pub b: f32, pub a: f32 }

impl Cor {
    pub const BRANCO: Cor = Cor { r: 1., g: 1., b: 1., a: 1. };
    pub const PRETO: Cor = Cor { r: 0., g: 0., b: 0., a: 1. };
    /// Le "#AARRGGBB".
    pub fn ler(s: &str) -> Option<Cor> {
        let h = s.strip_prefix('#').filter(|h| h.len() == 8 && h.bytes().all(|b| b.is_ascii_hexdigit()))?;
        let v = u32::from_str_radix(h, 16).ok()?;
        let c = |d: u32| ((v >> d) & 255) as f32 / 255.;
        Some(Cor { a: c(24), r: c(16), g: c(8), b: c(0) })
    }
    pub fn com(self, a: f32) -> Cor { Cor { a: a.clamp(0., 1.), ..self } }
}

/// Cada estilo muda o formato da barra e dos botoes, nao so a cor.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub enum Estilo {
    #[serde(rename = "Windows 7")] Win7,
    Vista,
    #[serde(rename = "Frutiger Aero")] Frutiger,
    #[serde(rename = "Liquid Glass")] Liquid,
    Mac,
    Neon,
    Metal,
    /// O 7 modernizado: vidro solto, cantos redondos e luzes mais vivas.
    #[serde(rename = "Windows 7 Revitalizado")] Novo7,
}
impl Estilo {
    pub const TODOS: [(Estilo, &'static str); 8] = [(Estilo::Win7, "Windows 7"), (Estilo::Novo7, "Windows 7 Revitalizado"), (Estilo::Vista, "Vista"), (Estilo::Frutiger, "Frutiger Aero"), (Estilo::Liquid, "Liquid Glass"), (Estilo::Mac, "Mac"), (Estilo::Neon, "Neon"), (Estilo::Metal, "Metal")];
    pub fn borrao(self) -> f32 { match self { Estilo::Win7 => 0.55, Estilo::Vista => 0.5, Estilo::Frutiger => 0.4, Estilo::Liquid => 0.25, Estilo::Mac => 0.9, Estilo::Neon => 0.5, Estilo::Metal => 0.8, Estilo::Novo7 => 0.45 } }
    pub fn capsula(self) -> bool { matches!(self, Estilo::Liquid | Estilo::Mac) }
    pub fn redondo(self) -> bool { self.capsula() || matches!(self, Estilo::Frutiger | Estilo::Novo7) }
    /// O dock do Mac e bem maior que uma barra do Windows.
    pub fn porte(self) -> f32 { if self == Estilo::Mac { 1.75 } else { 1. } }
    pub fn centro(self) -> bool { !matches!(self, Estilo::Win7 | Estilo::Vista | Estilo::Metal) }
    pub fn ampliar(self) -> bool { self.centro() && self != Estilo::Novo7 }
    /// (largura do botao, largura do Iniciar, tamanho do Iniciar)
    pub fn medidas(self) -> (f32, f32, f32) { match self { Estilo::Win7 | Estilo::Vista => (50., 52., 38.), Estilo::Metal => (46., 46., 27.), Estilo::Frutiger => (42., 48., 36.), Estilo::Novo7 => (46., 50., 36.), _ => (40., 40., 27.) } }
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Default)]
pub enum Cena { #[default] Nenhuma, Bolhas, Grama, Aurora }

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Arquivo { nome: String, estilo: Estilo, vidro: String, luz: String, orbe_claro: String, orbe_escuro: String, #[serde(default = "branco")] texto: String, #[serde(default)] brilho: u32, #[serde(default)] cena: Cena, #[serde(default)] fiel: bool }
fn branco() -> String { "#FFFFFFFF".into() }

#[derive(Clone)]
pub struct Tema { pub nome: String, pub estilo: Estilo, pub vidro: Cor, pub luz: Cor, pub orbe_claro: Cor, pub orbe_escuro: Cor, pub texto: Cor, pub brilho: f32, pub cena: Cena, /// Medidas exatas do Windows 7.
    pub fiel: bool,
    /// Quanto do fundo aparece borrado, quanto do material aparece (1 = o do tema) e se o borrao foi escolha da pessoa.
    pub borrao: f32, pub corpo: f32, pub borrao_seu: bool }

macro_rules! embutidos { ($($n:literal),*) => { [$(include_str!(concat!("../temas/", $n, ".json"))),*] } }

impl Tema {
    /// None quando o arquivo esta errado: um tema ruim nunca derruba a barra.
    pub fn ler(json: &str) -> Option<Tema> {
        let a: Arquivo = serde_json::from_str(json.trim_start_matches('\u{feff}')).ok()?;
        if a.nome.trim().is_empty() || a.nome.chars().count() > 40 { return None; }
        Some(Tema { estilo: a.estilo, vidro: Cor::ler(&a.vidro)?, luz: Cor::ler(&a.luz)?, orbe_claro: Cor::ler(&a.orbe_claro)?, orbe_escuro: Cor::ler(&a.orbe_escuro)?, texto: Cor::ler(&a.texto)?, brilho: a.brilho.min(255) as f32 / 255., cena: a.cena, fiel: a.fiel, nome: a.nome, borrao: a.estilo.borrao(), corpo: 1., borrao_seu: false })
    }
    /// O tema com os ajustes de borrao e transparencia da pessoa.
    pub fn ajustado(&self, c: &Config) -> Tema {
        let mut t = self.clone(); if let Some(b) = c.borrao { t.borrao = b.min(100) as f32 / 100.; t.borrao_seu = true }
        if let Some(q) = c.transparencia { let a = 1. - q.min(100) as f32 / 100.; t.corpo = (a / self.vidro.a.max(0.05)).clamp(0.12, 1.); t.vidro.a = a } t
    }
    /// Os que vem no programa, mais os da pasta "temas" ao lado dele.
    pub fn todos() -> Vec<Tema> {
        let mut l: Vec<Tema> = embutidos!("win7-raiz", "win7-revitalizado", "win7-revitalizado-noite", "win7-azul", "win7-escuro", "vista-preto", "frutiger-ceu-e-grama", "frutiger-aquario", "frutiger-aurora", "liquid-claro", "liquid-escuro", "mac-claro", "mac-escuro", "neon-roxo", "metal-cromado").iter().filter_map(|j| Tema::ler(j)).collect();
        let mut arqs: Vec<PathBuf> = std::fs::read_dir(pasta().join("temas")).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default();
        arqs.sort();
        for a in arqs.iter().filter(|a| a.extension().is_some_and(|e| e == "json")) {
            if let Some(t) = std::fs::read_to_string(a).ok().and_then(|j| Tema::ler(&j)) { if !l.iter().any(|x| x.nome == t.nome) { l.push(t) } }
        }
        l
    }
}

pub fn pasta() -> PathBuf { std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())).unwrap_or_default() }

/// "Original" usa o efeito do sistema que inspirou o tema.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum AoClicar { Original, Win7, Vista, Mac, Win11, Liquid, Onda, Bolhas, Brilho, Nada }
impl AoClicar {
    pub const TODOS: [(AoClicar, &'static str); 10] = [(AoClicar::Original, "Original do tema"), (AoClicar::Win7, "Windows 7"), (AoClicar::Vista, "Windows Vista"), (AoClicar::Mac, "Mac"), (AoClicar::Win11, "Windows 11"), (AoClicar::Liquid, "Liquid Glass"), (AoClicar::Onda, "Onda de luz"), (AoClicar::Bolhas, "Bolhas"), (AoClicar::Brilho, "Clarão"), (AoClicar::Nada, "Nenhum")];
    pub fn no(self, e: Estilo) -> AoClicar { if self != AoClicar::Original { return self; } match e { Estilo::Win7 | Estilo::Novo7 => AoClicar::Win7, Estilo::Vista => AoClicar::Vista, Estilo::Mac => AoClicar::Mac, Estilo::Liquid => AoClicar::Liquid, Estilo::Frutiger => AoClicar::Bolhas, Estilo::Neon => AoClicar::Onda, Estilo::Metal => AoClicar::Brilho } }
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum AoAbrir { Original, Win7, Mac, Win11, Tudo, Pulo, Zoom, Giro, Nada }
impl AoAbrir {
    pub const TODOS: [(AoAbrir, &'static str); 9] = [(AoAbrir::Original, "Original do tema"), (AoAbrir::Win7, "Windows 7: brilho no botão"), (AoAbrir::Mac, "Mac: pula até abrir"), (AoAbrir::Win11, "Windows 11"), (AoAbrir::Tudo, "Pulo com zoom"), (AoAbrir::Pulo, "Um pulo"), (AoAbrir::Zoom, "Zoom"), (AoAbrir::Giro, "Giro"), (AoAbrir::Nada, "Nenhum")];
    pub fn no(self, e: Estilo) -> AoAbrir { if self != AoAbrir::Original { return self; } match e { Estilo::Win7 | Estilo::Vista | Estilo::Novo7 => AoAbrir::Win7, Estilo::Mac | Estilo::Liquid => AoAbrir::Mac, Estilo::Frutiger => AoAbrir::Tudo, Estilo::Neon => AoAbrir::Zoom, Estilo::Metal => AoAbrir::Win11 } }
}
/// Como as janelas maximizadas ficam junto das barras arredondadas, que nao encostam na borda da tela.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Encaixe { Cheia, Folga, Moldura, Colada, Baixo }
impl Encaixe {
    pub const TODOS: [(Encaixe, &'static str); 5] = [(Encaixe::Cheia, "O jeito de cada tema"), (Encaixe::Folga, "Barra sempre solta, com respiro"), (Encaixe::Moldura, "Moldura em volta da janela"), (Encaixe::Colada, "Janela encostada na barra solta"), (Encaixe::Baixo, "Janela passa por baixo da barra")];
    /// (quanto a barra sobe, espaco guardado embaixo, espaco nos outros lados). A barra arredondada tem ALT - 3 de altura.
    pub fn medidas(self, e: Estilo) -> (f32, f32, f32) { // o dock do Mac nunca vira barra inteira: a tela aparece em volta dele
        if self == Encaixe::Baixo && e.redondo() { return (if e == Estilo::Mac { 2.5 } else { 3. }, 0., 0.); }
        if e == Estilo::Mac && self == Encaixe::Cheia { return (2.5, crate::barra::ALT - 3. + 5., 0.); }
        if !e.redondo() || matches!(self, Encaixe::Cheia | Encaixe::Colada) { return (0., crate::barra::ALT, 0.); } let f = 6.; (f - 3., crate::barra::ALT - 3. + 2. * f, if self == Encaixe::Moldura { f } else { 0. }) }
}

/// Jeitos de o menu Iniciar entrar e sair.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Movimento { Subir, Desenrolar, Surgir, Mola, Cascata, Zoom, Estouro, Nada }
impl Movimento { pub const TODOS: [(Movimento, &'static str); 8] = [(Movimento::Subir, "Subir com o vidro"), (Movimento::Desenrolar, "Desenrolar da barra"), (Movimento::Surgir, "Surgir aos poucos"), (Movimento::Mola, "Mola"), (Movimento::Cascata, "Cascata"), (Movimento::Zoom, "Zoom"), (Movimento::Estouro, "Estourar como bolhas"), (Movimento::Nada, "Na hora")]; }

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum AoMinimizar { Original, Genio, Win7, Encolher, Elastico, Arco, Liquido, Tv, Persiana, Tiras, Queda, Dissolver, Nada }
impl AoMinimizar {
    pub const TODOS: [(AoMinimizar, &'static str); 13] = [(AoMinimizar::Original, "Original do tema"), (AoMinimizar::Genio, "Mac: sugada para o ícone"), (AoMinimizar::Win7, "Windows 7: encolhe e some"), (AoMinimizar::Encolher, "Encolher até o ícone"), (AoMinimizar::Elastico, "Elástico"), (AoMinimizar::Arco, "Voar em arco"), (AoMinimizar::Liquido, "Líquido"), (AoMinimizar::Tv, "TV antiga"), (AoMinimizar::Persiana, "Persiana"), (AoMinimizar::Tiras, "Tiras"), (AoMinimizar::Queda, "Cair"), (AoMinimizar::Dissolver, "Dissolver"), (AoMinimizar::Nada, "A do Windows")];
    pub fn no(self, e: Estilo) -> AoMinimizar { if self != AoMinimizar::Original { return self; } match e { Estilo::Win7 | Estilo::Vista => AoMinimizar::Win7, Estilo::Novo7 => AoMinimizar::Elastico, Estilo::Neon | Estilo::Metal => AoMinimizar::Encolher, _ => AoMinimizar::Genio } }
}

/// Formatos do Alt+Tab.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Formato { Original, Roleta, Cartoes, Capas, Leque, Grade, Aero, Mac }
impl Formato {
    pub const TODOS: [(Formato, &'static str); 8] = [(Formato::Original, "Combinar com o tema"), (Formato::Roleta, "Roleta"), (Formato::Cartoes, "Cartões 3D (Windows 7)"), (Formato::Capas, "Capas em 3D"), (Formato::Leque, "Leque"), (Formato::Grade, "Grade (Windows 11)"), (Formato::Aero, "Miniaturas (Windows 7)"), (Formato::Mac, "Ícones (Mac)")];
    pub fn no(self, e: Estilo) -> Formato { if self != Formato::Original { return self; } match e { Estilo::Win7 | Estilo::Vista => Formato::Aero, Estilo::Novo7 => Formato::Cartoes, Estilo::Frutiger => Formato::Roleta, Estilo::Liquid => Formato::Capas, Estilo::Mac => Formato::Mac, Estilo::Neon => Formato::Leque, Estilo::Metal => Formato::Grade } }
}
/// Como o Alt+Tab aparece.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Chegada { Crescer, Voar, Girar, Surgir, Nada }
impl Chegada { pub const TODOS: [(Chegada, &'static str); 5] = [(Chegada::Crescer, "Crescer"), (Chegada::Voar, "Sair de onde a janela está"), (Chegada::Girar, "Girar"), (Chegada::Surgir, "Surgir aos poucos"), (Chegada::Nada, "Na hora")]; }

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    pub tema: String, pub ao_clicar: AoClicar, pub ao_abrir: AoAbrir, pub ao_minimizar: AoMinimizar,
    /// Animacao da janela ao voltar. None = a mesma de minimizar.
    pub ao_mostrar: Option<AoMinimizar>,
    /// Em porcentagem. None = o que o tema pede.
    pub borrao: Option<u8>, pub transparencia: Option<u8>,
    pub icone_inicio: Option<Icone>,
    /// Parar o mouse na barrinha do canto mostra a area de trabalho.
    pub espiar: bool,
    /// Experimental: botoes e cor do tema nas janelas dos programas.
    pub titulos: bool,
    /// None = o que o estilo do tema pede.
    pub ampliar: Option<bool>, pub centralizado: Option<bool>,
    /// 32 (igual a menor do Windows), 40 ou 48.
    pub altura: u32,
    /// Esconde a barra do Windows enquanto esta aberto.
    pub substituir: bool,
    /// Usa o nosso menu Iniciar no botao e na tecla Windows.
    pub inicio: bool,
    pub menu_inicio: MenuIni,
    pub encaixe: Encaixe,
    /// Nome ao lado dos apps abertos.
    pub etiquetas: bool,
    /// Os ajustes de antes do tema Raiz, que troca quase tudo.
    pub guardado: Option<Box<Config>>,
    /// Como o menu Iniciar aparece e some. None = o jeito do sistema de cada menu; na saida, None = igual a entrada.
    pub menu_entra: Option<Movimento>, pub menu_sai: Option<Movimento>,
    /// Miniaturas das janelas tambem no dock do Mac.
    pub previa_dock: bool,
    /// Programas separados por tipo no menu Iniciar.
    pub grupos: bool,
    /// O nosso Alt+Tab, o formato dele e como ele aparece.
    pub troca: bool, pub troca_formato: Formato, pub troca_entra: Chegada,
    /// Muda quando um padrao antigo precisa ser trocado.
    #[serde(default)] pub versao: u32,
}
impl Default for Config { fn default() -> Self { Config { tema: "Céu e Grama".into(), ao_clicar: AoClicar::Original, ao_abrir: AoAbrir::Original, ao_minimizar: AoMinimizar::Original, ao_mostrar: None, borrao: None, transparencia: None, icone_inicio: None, espiar: true, titulos: false, ampliar: None, centralizado: None, altura: 32, substituir: true, inicio: true, menu_inicio: MenuIni::Original, encaixe: Encaixe::Cheia, etiquetas: false, guardado: None, menu_entra: None, menu_sai: None, previa_dock: true, grupos: true, troca: true, troca_formato: Formato::Original, troca_entra: Chegada::Crescer, versao: 5 } } }
impl Config {
    fn arq() -> PathBuf { pasta().join("config.json") }
    pub fn ler() -> Config { std::fs::read_to_string(Self::arq()).ok().and_then(|s| serde_json::from_str(&s).ok()).map(Self::em_dia).unwrap_or_default() }
    /// Ate a 0.4 a barra solta deixava um vao embaixo das janelas maximizadas, e esse era o padrao.
    fn em_dia(mut self) -> Config { if self.versao < 5 { if self.encaixe == Encaixe::Folga { self.encaixe = Encaixe::Cheia } self.versao = 5 } self }
    pub fn salvar(&self) { if let Ok(s) = serde_json::to_string_pretty(self) { let _ = std::fs::write(Self::arq(), s); } }
    pub fn animacao(&self, e: Estilo) -> (AoMinimizar, AoMinimizar) { let m = self.ao_minimizar.no(e); (m, self.ao_mostrar.map_or(m, |a| a.no(e))) }
    /// O desenho do botao Iniciar: o escolhido ou o que combina com o tema.
    pub fn icone(&self, tem_imagem: bool, e: Estilo) -> Icone { match self.icone_inicio { Some(Icone::Imagem) | None if tem_imagem => Icone::Imagem, Some(i) if i != Icone::Imagem => i, _ => match e { Estilo::Win7 | Estilo::Novo7 => Icone::Win7, Estilo::Vista => Icone::Vista, _ => Icone::Folha } } }
    pub fn fiel(&self, t: &Tema) -> bool { t.fiel && t.estilo == Estilo::Win7 && self.altura == 40 }
    /// Troca de tema. O Raiz deixa tudo como no Windows 7 (medidas, efeitos, botao e menu); ao sair dele, volta o que a pessoa usava.
    pub fn trocar_tema(&mut self, t: &Tema) {
        if t.fiel {
            let g = self.guardado.take().or_else(|| Some(Box::new(self.clone())));
            if t.estilo == Estilo::Mac { *self = Config { tema: t.nome.clone(), altura: 32, ampliar: None, centralizado: None, ao_clicar: AoClicar::Mac, ao_abrir: AoAbrir::Mac, ao_minimizar: AoMinimizar::Genio, ao_mostrar: None, icone_inicio: Some(Icone::Launchpad), menu_inicio: MenuIni::Launchpad, menu_entra: None, menu_sai: None, borrao: None, transparencia: None, encaixe: Encaixe::Cheia, etiquetas: false, inicio: true, guardado: g, ..self.clone() }; return; }
            *self = Config { tema: t.nome.clone(), altura: 40, ampliar: Some(false), centralizado: Some(false), ao_clicar: AoClicar::Win7, ao_abrir: AoAbrir::Win7, ao_minimizar: AoMinimizar::Win7, ao_mostrar: None, icone_inicio: Some(Icone::Win7Original), menu_inicio: MenuIni::Win7, menu_entra: None, menu_sai: None, borrao: None, transparencia: None, espiar: true, inicio: true, guardado: g, ..self.clone() }
        } else { if let Some(g) = self.guardado.take() { *self = Config { guardado: None, ..*g } } self.tema = t.nome.clone(); (self.ampliar, self.centralizado) = (None, None) }
    }
    pub fn escala(&self) -> f32 { self.altura.clamp(32, 64) as f32 / 32. }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn cores() {
        assert_eq!(Cor::ler("#FF0000FF"), Some(Cor { r: 0., g: 0., b: 1., a: 1. }));
        for ruim in ["", "#FFF", "FF0000FF", "#GG0000FF", "#+F0000FF"] { assert!(Cor::ler(ruim).is_none(), "{ruim}"); }
    }
    #[test] fn temas_do_programa_carregam() { let t = Tema::todos(); assert!(t.len() >= 12); for (e, n) in Estilo::TODOS { assert!(t.iter().any(|t| t.estilo == e), "falta tema {n}"); } }
    #[test] fn original_sempre_vira_um_efeito() { for (e, _) in Estilo::TODOS { assert!(AoClicar::Original.no(e) != AoClicar::Original && AoAbrir::Original.no(e) != AoAbrir::Original && AoMinimizar::Original.no(e) != AoMinimizar::Original) } assert_eq!(AoClicar::Mac.no(Estilo::Win7), AoClicar::Mac); }
    #[test] fn abrir_pode_seguir_ou_nao_o_minimizar() { let mut c = Config { ao_minimizar: AoMinimizar::Liquido, ..Default::default() }; assert_eq!(c.animacao(Estilo::Win7), (AoMinimizar::Liquido, AoMinimizar::Liquido)); c.ao_mostrar = Some(AoMinimizar::Arco); assert_eq!(c.animacao(Estilo::Win7), (AoMinimizar::Liquido, AoMinimizar::Arco)); }
    #[test] fn ajuste_muda_so_o_vidro() { let t = &Tema::todos()[0]; let c = Config { borrao: Some(0), transparencia: Some(100), ..Default::default() }; let a = t.ajustado(&c); assert_eq!((a.borrao, a.vidro.a, a.nome == t.nome), (0., 0., true)); assert_eq!(t.ajustado(&Config::default()).vidro, t.vidro); }
    #[test] fn configuracao_antiga_ainda_abre() { let c: Config = serde_json::from_str(r#"{"tema":"X","ao_abrir":"Giro","cristal":false}"#).unwrap(); assert!(c.ao_abrir == AoAbrir::Giro && c.ao_mostrar.is_none() && c.espiar && !c.titulos); }
    #[test] fn raiz_guarda_e_devolve_os_ajustes() { let ts = Tema::todos(); let raiz = ts.iter().find(|t| t.fiel).unwrap(); let mut c = Config { tema: "Aquário".into(), altura: 48, ao_minimizar: AoMinimizar::Tv, ..Default::default() }; c.trocar_tema(raiz); c.trocar_tema(raiz); assert!(c.fiel(raiz) && c.menu_inicio == MenuIni::Win7); let c: Config = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap(); let mut c = c; let mac = ts.iter().find(|t| t.estilo == Estilo::Mac).unwrap(); c.trocar_tema(mac); assert!(c.menu_inicio == MenuIni::Launchpad && c.altura == 32); c.trocar_tema(ts.iter().find(|t| t.estilo == Estilo::Metal).unwrap()); assert!(c.altura == 48 && c.ao_minimizar == AoMinimizar::Tv && c.guardado.is_none() && c.icone_inicio.is_none()) }
    #[test] fn vao_antigo_e_trocado_uma_vez_so() { let ler = |s: &str| serde_json::from_str::<Config>(s).unwrap().em_dia(); assert_eq!(ler(r#"{"encaixe":"Folga","versao":0}"#).encaixe, Encaixe::Cheia); assert_eq!(ler(r#"{"encaixe":"Folga","versao":5}"#).encaixe, Encaixe::Folga); assert_eq!(ler(r#"{"encaixe":"Moldura","versao":0}"#).encaixe, Encaixe::Moldura) }
    #[test] fn tema_ruim_e_ignorado() { assert!(Tema::ler("{}").is_none()); assert!(Tema::ler("lixo").is_none()); }
}
