//! Temas (arquivos .json) e preferencias.
use crate::flutuante::Forma;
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
    /// Escreve "#AARRGGBB".
    pub fn escrita(self) -> String { let q = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8; format!("#{:02X}{:02X}{:02X}{:02X}", q(self.a), q(self.r), q(self.g), q(self.b)) }
}

/// A cor do vidro como no "Cor e aparencia da janela" do Windows 7: matiz, saturacao, brilho e intensidade, de 0 a 1.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub struct Aero { pub h: f32, pub s: f32, pub v: f32, pub a: f32, pub vidro: bool, /// Desligada, vale o vidro do tema e a cor fica guardada.
    pub ligada: bool }
/// Um painel claro ou escuro continua assim em qualquer cor de vidro.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pintura { pub cor: Cor, pub vidro: bool, pub claro: bool }
impl Aero {
    /// As 16 cores do Windows 7, com a intensidade de cada uma.
    pub const CORES: [(&'static str, u32); 16] = [("Céu", 0x6B74B8FC), ("Crepúsculo", 0xA80046AD), ("Mar", 0x8032CDCD), ("Folha", 0x6614A600), ("Limão", 0x6697D937), ("Sol", 0x54FADC0E), ("Abóbora", 0x80FF9C00), ("Rubi", 0xA8CE0F0F), ("Fúcsia", 0x66FF0099), ("Rosa", 0x70FCC7F8), ("Violeta", 0x856E3BA1), ("Lavanda", 0x528D5A94), ("Castanho", 0x6698844C), ("Chocolate", 0xA84F1B1B), ("Ardósia", 0x80555555), ("Gelo", 0x54FCFCFC)];
    const MENOS: f32 = 0.05; const MAIS: f32 = 0.85;
    pub fn pronta(i: usize) -> Aero { let q = Aero::CORES[i].1; let c = |d: u32| ((q >> d) & 255) as f32 / 255.; Aero::de(Cor { r: c(16), g: c(8), b: c(0), a: c(24) }) }
    pub fn de(c: Cor) -> Aero {
        let (mx, mn) = (c.r.max(c.g).max(c.b), c.r.min(c.g).min(c.b)); let d = mx - mn; let h = if d <= 0. { 0. } else if mx == c.r { ((c.g - c.b) / d).rem_euclid(6.) } else if mx == c.g { (c.b - c.r) / d + 2. } else { (c.r - c.g) / d + 4. } / 6.;
        Aero { h, s: if mx > 0. { d / mx } else { 0. }, v: mx, a: ((c.a - Aero::MENOS) / (Aero::MAIS - Aero::MENOS)).clamp(0., 1.), vidro: true, ligada: true }
    }
    pub fn cor(&self) -> Cor { let f = |n: f32| { let k = (n + self.h * 6.).rem_euclid(6.); self.v - self.v * self.s * k.min(4. - k).clamp(0., 1.) }; Cor { r: f(5.), g: f(3.), b: f(1.), a: Aero::MENOS + self.a * (Aero::MAIS - Aero::MENOS) } }
    pub fn parece(&self, o: &Aero) -> bool { let (a, b) = (self.cor(), o.cor()); [a.r - b.r, a.g - b.g, a.b - b.b, a.a - b.a].iter().all(|d| d.abs() < 0.004) }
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
    #[serde(rename = "Windows 10")] Win10,
    #[serde(rename = "Windows 11")] Win11,
    /// O 10 com vidro, raios de luz e bordas que acendem perto do mouse.
    #[serde(rename = "Windows 10 Revitalizado")] Novo10,
    /// O 11 de vidro solto, com clarao em flor e tracinhos de luz.
    #[serde(rename = "Windows 11 Revitalizado")] Novo11,
    /// Luna: barra azul, botao verde e o nome de cada janela.
    #[serde(rename = "Windows XP")] Xp,
    /// Cor lisa e transparente, sem vidro.
    #[serde(rename = "Windows 8")] Win8,
}
impl Estilo {
    pub const TODOS: [(Estilo, &'static str); 14] = [(Estilo::Win7, "Windows 7"), (Estilo::Novo7, "Windows 7 Revitalizado"), (Estilo::Xp, "Windows XP"), (Estilo::Vista, "Vista"), (Estilo::Win8, "Windows 8"), (Estilo::Frutiger, "Frutiger Aero"), (Estilo::Liquid, "Liquid Glass"), (Estilo::Mac, "Mac"), (Estilo::Neon, "Neon"), (Estilo::Metal, "Metal"), (Estilo::Win10, "Windows 10"), (Estilo::Novo10, "Windows 10 Revitalizado"), (Estilo::Win11, "Windows 11"), (Estilo::Novo11, "Windows 11 Revitalizado")];
    pub fn borrao(self) -> f32 { match self { Estilo::Win7 => 0.55, Estilo::Vista => 0.5, Estilo::Frutiger => 0.4, Estilo::Liquid => 0.25, Estilo::Mac => 0.9, Estilo::Neon => 0.5, Estilo::Metal => 0.8, Estilo::Novo7 => 0.45, Estilo::Win10 => 0.7, Estilo::Novo10 => 0.6, Estilo::Win11 => 0.95, Estilo::Novo11 => 0.8, Estilo::Xp => 0., Estilo::Win8 => 0. } }
    pub fn capsula(self) -> bool { matches!(self, Estilo::Liquid | Estilo::Mac) }
    pub fn redondo(self) -> bool { self.capsula() || matches!(self, Estilo::Frutiger | Estilo::Novo7) }
    /// O Windows de que o revitalizado do 10 e do 11 herda medidas, menus e gestos.
    /// Os temas do Windows 7: so neles da para escolher a cor do vidro.
    pub fn do7(self) -> bool { matches!(self, Estilo::Win7 | Estilo::Novo7) }
    pub fn base(self) -> Estilo { match self { Estilo::Novo10 => Estilo::Win10, Estilo::Novo11 => Estilo::Win11, e => e } }
    /// A familia do 10 e do 11: barra reta, simbolos lisos.
    pub fn liso(self) -> bool { matches!(self.base(), Estilo::Win10 | Estilo::Win11) }
    /// Tem o tracinho embaixo do app, que cresce e encolhe.
    pub fn traco(self) -> bool { self.liso() }
    /// O dock do Mac e bem maior que uma barra do Windows.
    pub fn porte(self) -> f32 { if self == Estilo::Mac { 1.75 } else { 1. } }
    /// O player ja vem na barra: o XP e o Vista tinham o do Media Player ali, e no Mac ele e a ilha.
    pub fn player(self) -> bool { matches!(self, Estilo::Mac | Estilo::Xp | Estilo::Vista | Estilo::Frutiger) }
    pub fn centro(self) -> bool { !matches!(self, Estilo::Xp | Estilo::Win8 | Estilo::Win7 | Estilo::Vista | Estilo::Metal | Estilo::Win10 | Estilo::Novo10) }
    /// Botao de pesquisar: o Mac tem um no topo, e os modernos combinam. No 7 e no Vista a busca fica no menu.
    pub fn lupa(self) -> bool { matches!(self, Estilo::Mac | Estilo::Liquid | Estilo::Neon | Estilo::Win10 | Estilo::Win11 | Estilo::Novo10 | Estilo::Novo11) }
    pub fn ampliar(self) -> bool { self.centro() && !matches!(self, Estilo::Novo7 | Estilo::Win11 | Estilo::Novo11) }
    /// (largura do botao, largura do Iniciar, tamanho do Iniciar)
    pub fn medidas(self) -> (f32, f32, f32) { match self { Estilo::Xp => (30., 40., 26.), Estilo::Win7 | Estilo::Vista | Estilo::Win8 => (50., 52., 38.), Estilo::Metal => (46., 46., 27.), Estilo::Frutiger => (42., 48., 36.), Estilo::Novo7 => (46., 50., 36.), Estilo::Win10 | Estilo::Novo10 => (38.4, 38.4, 25.), Estilo::Win11 | Estilo::Novo11 => (36., 36., 25.), _ => (40., 40., 27.) } }
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize, Default)]
pub enum Cena { #[default] Nenhuma, Bolhas, Grama, Aurora }

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Arquivo { nome: String, estilo: Estilo, vidro: String, luz: String, orbe_claro: String, orbe_escuro: String, #[serde(default = "branco")] texto: String, #[serde(default)] brilho: u32, #[serde(default)] cena: Cena, #[serde(default)] fiel: bool }
fn branco() -> String { "#FFFFFFFF".into() }

#[derive(Clone, Debug, PartialEq)]
pub struct Tema { pub nome: String, pub estilo: Estilo, pub vidro: Cor, pub luz: Cor, pub orbe_claro: Cor, pub orbe_escuro: Cor, pub texto: Cor, pub brilho: f32, pub cena: Cena, /// Medidas exatas do Windows 7.
    pub fiel: bool,
    /// Quanto do fundo aparece borrado, quanto do material aparece (1 = o do tema) e se o borrao foi escolha da pessoa.
    pub borrao: f32, pub corpo: f32, pub borrao_seu: bool, /// Cor escolhida para o vidro do 7.
    pub aero: Option<Pintura> }

macro_rules! embutidos { ($($n:literal),*) => { [$(include_str!(concat!("../temas/", $n, ".json"))),*] } }

impl Tema {
    /// Usa as medidas do Windows original: os temas fieis e os revitalizados do 10 e do 11.
    pub fn medido(&self) -> bool { self.fiel || self.estilo.base() != self.estilo }
    /// None quando o arquivo esta errado: um tema ruim nunca derruba a barra.
    pub fn ler(json: &str) -> Option<Tema> {
        let a: Arquivo = serde_json::from_str(json.trim_start_matches('\u{feff}')).ok()?;
        if a.nome.trim().is_empty() || a.nome.chars().count() > 40 { return None; }
        Some(Tema { estilo: a.estilo, vidro: Cor::ler(&a.vidro)?, luz: Cor::ler(&a.luz)?, orbe_claro: Cor::ler(&a.orbe_claro)?, orbe_escuro: Cor::ler(&a.orbe_escuro)?, texto: Cor::ler(&a.texto)?, brilho: a.brilho.min(255) as f32 / 255., cena: a.cena, fiel: a.fiel, nome: a.nome, borrao: a.estilo.borrao(), corpo: 1., borrao_seu: false, aero: None })
    }
    /// O arquivo do tema, no mesmo formato do repositorio de temas.
    pub fn escrito(&self) -> String { serde_json::to_string_pretty(&serde_json::json!({ "Nome": self.nome, "Estilo": self.estilo, "Vidro": self.vidro.escrita(), "Luz": self.luz.escrita(), "OrbeClaro": self.orbe_claro.escrita(), "OrbeEscuro": self.orbe_escuro.escrita(), "Texto": self.texto.escrita(), "Brilho": (self.brilho * 255.).round() as u32, "Cena": self.cena })).unwrap_or_default() }
    /// Os da pessoa: arquivo e tema.
    pub fn dela() -> Vec<(PathBuf, Tema)> { Self::da_pasta(&pasta().join("temas")) }
    fn da_pasta(d: &std::path::Path) -> Vec<(PathBuf, Tema)> { let mut a: Vec<PathBuf> = std::fs::read_dir(d).map(|d| d.flatten().map(|e| e.path()).filter(|a| a.extension().is_some_and(|e| e == "json")).collect()).unwrap_or_default(); a.sort(); a.into_iter().filter_map(|a| { let t = Tema::ler(&std::fs::read_to_string(&a).ok()?)?; Some((a, t)) }).collect() }
    /// Le o tema que alguem mandou: arquivo pequeno, cores certas e nome sem sinais estranhos. So entram os campos conhecidos.
    pub fn recebido(a: &std::path::Path) -> Option<Tema> { if std::fs::metadata(a).ok()?.len() > 65536 { return None; } let mut t = Tema::ler(&std::fs::read_to_string(a).ok()?)?; t.nome = t.nome.chars().filter(|c| !c.is_control()).collect::<String>().trim().to_string(); t.fiel = false; if t.nome.is_empty() { None } else { Some(t) } }
    /// Guarda na pasta da pessoa, no arquivo do tema de mesmo nome se ele ja for dela.
    pub fn guardar(&self, d: &std::path::Path) -> std::io::Result<()> {
        std::fs::create_dir_all(d)?; let velho = Self::da_pasta(d).into_iter().find(|x| x.1.nome == self.nome).map(|x| x.0); let base: String = self.nome.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
        let a = velho.unwrap_or_else(|| (1..).map(|i| d.join(if i == 1 { format!("meu-{base}.json") } else { format!("meu-{base}-{i}.json") })).find(|a| !a.exists()).unwrap_or_default()); std::fs::write(a, self.escrito())
    }
    /// O tema com os ajustes de borrao e transparencia da pessoa.
    pub fn ajustado(&self, c: &Config) -> Tema {
        let mut t = self.clone(); if let Some(q) = c.aero.get(&self.nome).filter(|q| q.ligada && self.estilo.do7()) { let k = q.cor(); t.aero = Some(Pintura { cor: k, vidro: q.vidro, claro: self.claro7() }); t.vidro = if q.vidro { k } else { k.com(1.) } }
        if let Some(b) = c.borrao { t.borrao = b.min(100) as f32 / 100.; t.borrao_seu = true }
        if let Some(q) = c.transparencia.filter(|_| t.aero.is_none()) { let a = 1. - q.min(100) as f32 / 100.; t.corpo = (a / self.vidro.a.max(0.05)).clamp(0.12, 1.); t.vidro.a = a } t
    }
    /// Os que vem no programa, mais os da pasta "temas" ao lado dele.
    pub fn todos() -> Vec<Tema> {
        let mut l: Vec<Tema> = embutidos!("win7-raiz", "win7-revitalizado", "win7-revitalizado-noite", "win7-azul", "win7-escuro", "vista-preto", "frutiger-ceu-e-grama", "frutiger-aquario", "frutiger-aurora", "liquid-claro", "liquid-escuro", "mac-claro", "mac-escuro", "neon-roxo", "metal-cromado", "win10", "win10-claro", "win10-revitalizado", "win11-claro", "win11-escuro", "win11-revitalizado", "win11-revitalizado-noite", "winxp", "win8").iter().filter_map(|j| Tema::ler(j)).collect();
        for (_, t) in Self::dela() { if !l.iter().any(|x| x.nome == t.nome) { l.push(t) } }
        l
    }
}

pub fn pasta() -> PathBuf { std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())).unwrap_or_default() }

/// "Original" usa o efeito do sistema que inspirou o tema.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum AoClicar { Original, Win7, Vista, Mac, Win11, Liquid, Onda, Bolhas, Brilho, Nada, Win10 }
impl AoClicar {
    pub const TODOS: [(AoClicar, &'static str); 11] = [(AoClicar::Original, "Original do tema"), (AoClicar::Win7, "Windows 7"), (AoClicar::Vista, "Windows Vista"), (AoClicar::Mac, "Mac"), (AoClicar::Win10, "Windows 10"), (AoClicar::Win11, "Windows 11"), (AoClicar::Liquid, "Liquid Glass"), (AoClicar::Onda, "Onda de luz"), (AoClicar::Bolhas, "Bolhas"), (AoClicar::Brilho, "Clarão"), (AoClicar::Nada, "Nenhum")];
    pub fn no(self, e: Estilo) -> AoClicar { if self != AoClicar::Original { return self; } match e { Estilo::Win7 | Estilo::Novo7 => AoClicar::Win7, Estilo::Xp => AoClicar::Nada, Estilo::Win10 | Estilo::Novo10 | Estilo::Win8 => AoClicar::Win10, Estilo::Win11 | Estilo::Novo11 => AoClicar::Win11, Estilo::Vista => AoClicar::Vista, Estilo::Mac => AoClicar::Mac, Estilo::Liquid => AoClicar::Liquid, Estilo::Frutiger => AoClicar::Bolhas, Estilo::Neon => AoClicar::Onda, Estilo::Metal => AoClicar::Brilho } }
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum AoAbrir { Original, Win7, Mac, Win11, Tudo, Pulo, Zoom, Giro, Nada }
impl AoAbrir {
    pub const TODOS: [(AoAbrir, &'static str); 9] = [(AoAbrir::Original, "Original do tema"), (AoAbrir::Win7, "Windows 7: brilho no botão"), (AoAbrir::Mac, "Mac: pula até abrir"), (AoAbrir::Win11, "Windows 11"), (AoAbrir::Tudo, "Pulo com zoom"), (AoAbrir::Pulo, "Um pulo"), (AoAbrir::Zoom, "Zoom"), (AoAbrir::Giro, "Giro"), (AoAbrir::Nada, "Nenhum")];
    pub fn no(self, e: Estilo) -> AoAbrir { if self != AoAbrir::Original { return self; } match e { Estilo::Win7 | Estilo::Vista | Estilo::Novo7 => AoAbrir::Win7, Estilo::Win10 | Estilo::Win8 | Estilo::Xp => AoAbrir::Nada, Estilo::Mac | Estilo::Liquid => AoAbrir::Mac, Estilo::Frutiger => AoAbrir::Tudo, Estilo::Neon => AoAbrir::Zoom, Estilo::Metal | Estilo::Win11 | Estilo::Novo10 | Estilo::Novo11 => AoAbrir::Win11 } }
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
pub enum AoMinimizar { Original, Genio, Win7, Encolher, Elastico, Arco, Liquido, Tv, Persiana, Tiras, Queda, Dissolver, Nada, Win10, Win11, Xp }
impl AoMinimizar {
    pub const TODOS: [(AoMinimizar, &'static str); 16] = [(AoMinimizar::Original, "Original do tema"), (AoMinimizar::Genio, "Mac: sugada para o ícone"), (AoMinimizar::Win7, "Windows 7: encolhe e some"), (AoMinimizar::Win10, "Windows 10: desce e some"), (AoMinimizar::Win11, "Windows 11: vai até o ícone"), (AoMinimizar::Encolher, "Encolher até o ícone"), (AoMinimizar::Elastico, "Elástico"), (AoMinimizar::Arco, "Voar em arco"), (AoMinimizar::Liquido, "Líquido"), (AoMinimizar::Tv, "TV antiga"), (AoMinimizar::Persiana, "Persiana"), (AoMinimizar::Tiras, "Tiras"), (AoMinimizar::Queda, "Cair"), (AoMinimizar::Dissolver, "Dissolver"), (AoMinimizar::Nada, "A do Windows"), (AoMinimizar::Xp, "Windows XP: só o título voa")];
    pub fn no(self, e: Estilo) -> AoMinimizar { if self != AoMinimizar::Original { return self; } match e { Estilo::Win7 | Estilo::Vista => AoMinimizar::Win7, Estilo::Novo7 => AoMinimizar::Elastico, Estilo::Xp => AoMinimizar::Xp, Estilo::Win10 | Estilo::Novo10 | Estilo::Win8 => AoMinimizar::Win10, Estilo::Win11 | Estilo::Novo11 => AoMinimizar::Win11, Estilo::Neon | Estilo::Metal => AoMinimizar::Encolher, _ => AoMinimizar::Genio } }
}

/// Formatos do Alt+Tab.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Formato { Original, Roleta, Cartoes, Capas, Leque, Grade, Aero, Mac, Roda }
impl Formato {
    pub const TODOS: [(Formato, &'static str); 9] = [(Formato::Original, "Combinar com o tema"), (Formato::Roleta, "Roleta"), (Formato::Cartoes, "Cartões 3D (Windows 7)"), (Formato::Capas, "Capas em 3D"), (Formato::Leque, "Leque"), (Formato::Grade, "Grade (Windows 11)"), (Formato::Aero, "Miniaturas (Windows 7)"), (Formato::Mac, "Ícones (Mac)"), (Formato::Roda, "Roda no mouse")];
    pub fn no(self, e: Estilo) -> Formato { if self != Formato::Original { return self; } match e { Estilo::Win7 | Estilo::Vista | Estilo::Win8 => Formato::Aero, Estilo::Novo7 => Formato::Cartoes, Estilo::Frutiger => Formato::Roleta, Estilo::Liquid => Formato::Capas, Estilo::Mac | Estilo::Xp => Formato::Mac, Estilo::Neon => Formato::Leque, Estilo::Metal | Estilo::Win10 | Estilo::Win11 | Estilo::Novo10 | Estilo::Novo11 => Formato::Grade } }
}
/// Como o Alt+Tab aparece.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Chegada { Crescer, Voar, Girar, Surgir, Nada }
impl Chegada { pub const TODOS: [(Chegada, &'static str); 5] = [(Chegada::Crescer, "Crescer"), (Chegada::Voar, "Sair de onde a janela está"), (Chegada::Girar, "Girar"), (Chegada::Surgir, "Surgir aos poucos"), (Chegada::Nada, "Na hora")]; }

/// Como a musica acende a barra. Original = Aurora onde o player aparece, nada nos outros temas.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Luz { Original, Aurora, Onda, Barras, Fio, Palco, Clarao, Nada }
impl Luz { pub const TODOS: [(Luz, &'static str); 8] = [(Luz::Original, "Combinar com o tema"), (Luz::Aurora, "Aurora"), (Luz::Onda, "Onda"), (Luz::Barras, "Barras do som"), (Luz::Fio, "Fio de luz"), (Luz::Palco, "Luz sob os ícones"), (Luz::Clarao, "Clarão nas batidas"), (Luz::Nada, "Nenhuma")]; }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum CorLuz { Capa, Tema, Arco }
impl CorLuz { pub const TODOS: [(CorLuz, &'static str); 3] = [(CorLuz::Capa, "Da capa da música"), (CorLuz::Tema, "Do tema"), (CorLuz::Arco, "Arco-íris")]; }

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub tema: String, pub ao_clicar: AoClicar, pub ao_abrir: AoAbrir, pub ao_minimizar: AoMinimizar,
    /// Animacao da janela ao voltar. None = a mesma de minimizar.
    pub ao_mostrar: Option<AoMinimizar>,
    /// Em porcentagem. None = o que o tema pede.
    pub borrao: Option<u8>, pub transparencia: Option<u8>,
    /// A cor do vidro escolhida em cada tema do Windows 7, pelo nome dele.
    pub aero: std::collections::BTreeMap<String, Aero>,
    pub icone_inicio: Option<Icone>,
    /// O icone do canto da barra de cima do Mac. None = a maca, ou a folha enquanto ela nao foi baixada.
    pub icone_topo: Option<Icone>,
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
    /// As janelas aparecem e somem com suavidade ao abrir, fechar e maximizar.
    pub anima_janelas: bool,
    /// Miniaturas das janelas tambem no dock do Mac.
    pub previa_dock: bool,
    /// Programas separados por tipo no menu Iniciar.
    pub grupos: bool, /// No Launchpad do Mac comeca sem pastas prontas.
    pub grupos_mac: bool,
    /// O nosso Alt+Tab, o formato dele e como ele aparece.
    pub troca: bool, pub troca_formato: Formato, pub troca_entra: Chegada,
    /// A busca do menu acha as configuracoes do Windows; botao so de pesquisar na barra (None = so nos temas em que combina).
    pub busca_ajustes: bool, pub botao_busca: Option<bool>, /// Visao de tarefas e notificacoes: None = so nos temas em que o original tem.
    pub botao_tarefas: Option<bool>, pub botao_avisos: Option<bool>, pub recentes: bool,
    /// Player na barra (None = so nos temas em que combina), a versao pequena dele e a barra que acende com as batidas.
    pub musica: Option<bool>, pub musica_curta: bool, pub pulso: bool,
    /// Player solto na tela: formato, tamanho (0 a 2), lugar, se fica na frente das janelas, se apaga sem o mouse e se esta preso.
    pub flutua: bool, pub flutua_forma: Forma, pub flutua_tam: u8, pub flutua_em: Option<[i32; 2]>, pub flutua_frente: bool, pub flutua_apaga: bool, pub flutua_preso: bool,
    /// Ilha no alto da tela no tema do Mac, e se ela avisa do volume, da bateria e de apps que chamam.
    pub ilha: bool, pub ilha_avisos: bool,
    /// Capsula solta em vez de presa na borda; e guardar os arquivos que soltam nela.
    pub ilha_solta: bool, pub ilha_guarda: bool,
    /// Ilha tambem fora do Mac, e com as cores do tema (None: preta so no Mac).
    pub ilha_sempre: bool, pub ilha_cores: Option<bool>,
    /// Muda quando um padrao antigo precisa ser trocado.
    #[serde(default)] pub versao: u32,
    /// Lingua dos textos; se as boas-vindas ja apareceram; sons curtos e a altura deles.
    pub idioma: crate::idioma::Idioma, pub apresentado: bool, pub sons: bool, pub sons_forca: u8,
    /// Vidro com a conta de cada sistema, ao vivo; pode piscar em alguns monitores.
    pub vidro_vivo: bool,
    /// Estilo, forca (0 a 100) e cor da luz da musica (`pulso` liga e desliga).
    pub luz: Luz, pub luz_forca: u8, pub luz_cor: CorLuz,
    /// A barra desliza para fora quando o mouse sai e volta quando ele encosta na borda de baixo.
    /// Ultima versao que ja abriu aqui, para avisar da troca uma vez so.
    pub versao_vista: String, pub esconder: bool, /// Escondida, so a tecla Windows a traz: um toque mostra a barra e outro abre o menu.
    pub so_tecla: bool, /// Escondendo sozinha, ela continua a vista quando nao ha janela aberta naquela tela.
    pub fica_no_desktop: bool,
    /// Barra solta encostada na borda de baixo da tela; forca do zoom dos icones (67 = a do Mac); distancia da miniatura (0 a 2).
    pub rente: bool, pub zoom: u8, pub vao: u8,
    /// Todos os icones de segundo plano a vista, sem a setinha; luz com qualquer som, e nao so com musica.
    pub bandeja_toda: bool, pub luz_tudo: bool, /// Numero de mensagens e progresso nos icones; tocar, pular e adiantar pela miniatura.
    pub avisos: bool, pub mandos: bool, /// Procurar e instalar versoes novas sozinho.
    pub atualiza: bool, /// Abrir junto com o Windows (so a copia instalada).
    pub com_windows: bool,
}
/// O visual de quem acabou de instalar.
pub const PADRAO: &str = "Windows 7 Revitalizado";
impl Default for Config { fn default() -> Self { Config { tema: PADRAO.into(), ao_clicar: AoClicar::Original, ao_abrir: AoAbrir::Original, ao_minimizar: AoMinimizar::Original, ao_mostrar: None, borrao: None, transparencia: None, aero: Default::default(), icone_inicio: None, icone_topo: None, espiar: true, so_tecla: false, versao_vista: String::new(), titulos: false, ampliar: None, centralizado: None, altura: 32, substituir: true, inicio: true, menu_inicio: MenuIni::Original, encaixe: Encaixe::Cheia, etiquetas: false, guardado: None, menu_entra: None, menu_sai: None, anima_janelas: true, previa_dock: true, grupos: true, grupos_mac: false, troca: true, troca_formato: Formato::Original, troca_entra: Chegada::Crescer, busca_ajustes: true, botao_busca: None, botao_tarefas: None, botao_avisos: None, recentes: true, musica: None, musica_curta: false, pulso: true, flutua: false, flutua_forma: Forma::Original, flutua_tam: 1, flutua_em: None, flutua_frente: true, flutua_apaga: true, flutua_preso: false, ilha: true, ilha_avisos: true, ilha_solta: false, ilha_guarda: true, ilha_sempre: false, ilha_cores: None, versao: 8, idioma: Default::default(), apresentado: false, sons: false, sons_forca: 50, vidro_vivo: false, luz: Luz::Original, luz_forca: 60, luz_cor: CorLuz::Capa, esconder: false, fica_no_desktop: false, rente: false, zoom: 67, vao: 0, bandeja_toda: false, luz_tudo: true, avisos: true, mandos: true, atualiza: true, com_windows: true } } }
impl Config {
    fn arq() -> PathBuf { pasta().join("config.json") }
    pub fn ler() -> Config { std::fs::read_to_string(Self::arq()).ok().and_then(|s| serde_json::from_str(&s).ok()).map(Self::em_dia).unwrap_or_default() }
    /// Ate a 0.4 a barra solta deixava um vao embaixo das janelas maximizadas, e esse era o padrao.
    pub fn em_dia(mut self) -> Config { if self.versao < 5 { if self.encaixe == Encaixe::Folga { self.encaixe = Encaixe::Cheia } self.versao = 5 }
        // ate a 0.6 o player vinha ligado em todos; e os nomes do XP sobravam ligados no 7 Raiz
        if self.versao < 6 { if self.musica == Some(true) { self.musica = None } if self.guardado.is_some() && self.menu_inicio == MenuIni::Win7 && self.altura == 40 { self.etiquetas = false } self.guardado = self.guardado.map(|g| Box::new(g.em_dia())); self.versao = 6 }
        // quem ja usava antes das boas-vindas nao precisa delas
        if self.versao < 7 { self.versao_vista = "antiga".into(); self.apresentado = true; self.versao = 7 }
        // ate a 0.8 a bandeja mostrava tudo; agora, so o que a pessoa fixou
        if self.versao < 8 { self.bandeja_toda = false; self.guardado = self.guardado.map(|g| Box::new(g.em_dia())); self.versao = 8 } self }
    pub fn player(&self, e: Estilo) -> bool { self.musica.unwrap_or(e.player()) }
    /// Algum lugar mostra a musica: barra, ilha ou player solto.
    /// A lista do que toca tambem serve as miniaturas.
    pub fn escuta(&self, e: Estilo) -> bool { self.mandos || self.ouve(e) }
    pub fn ouve(&self, e: Estilo) -> bool { self.player(e) || self.flutua || self.com_ilha(e) || self.acende(e) != Luz::Nada }
    /// A luz que a barra mostra neste tema.
    pub fn acende(&self, e: Estilo) -> Luz { if !self.pulso { return Luz::Nada; } match self.luz { Luz::Original if !self.player(e) => Luz::Nada, Luz::Original => match e { Estilo::Xp => Luz::Barras, Estilo::Mac => Luz::Palco, _ => Luz::Aurora }, l => l } }
    /// Encaixe da barra: quem se esconde sozinha nao reserva espaco das janelas.
    /// A barra so aparece pela tecla Windows? Sem o nosso menu a tecla e do Windows, e ai a borda volta a valer.
    pub fn pela_tecla(&self) -> bool { self.esconder && self.so_tecla && self.inicio }
    pub fn folga(&self, e: Estilo) -> (f32, f32, f32) { let q = self.medidas(e); if self.esconder { (q.0, 0., 0.) } else { q } }
    /// Encaixe com a barra rente a borda: as soltas tem 3 pontos de folga embaixo, que ficam para fora da tela.
    pub fn medidas(&self, e: Estilo) -> (f32, f32, f32) { let q = self.encaixe.medidas(e); if !self.rente || !e.redondo() || e != Estilo::Mac && self.encaixe == Encaixe::Cheia { return q; } (-3., if q.1 > 0. { crate::barra::ALT - 3. } else { 0. }, q.2) }
    /// Quanto os icones crescem com o mouse em cima (0 = nada).
    pub fn cresce(&self, sim: bool) -> f32 { if !sim { 0. } else if self.zoom == 67 { 0.95 } else { 0.95 * 1.5 * self.zoom.min(100) as f32 / 100. } }
    /// Espaco entre a barra e a miniatura.
    pub fn folga_da_miniatura(&self) -> f32 { [4., 12., 24.][self.vao.min(2) as usize] }
    /// Quanto a barra e maior que o resto da tela. Nos originais, menus e miniaturas tem o tamanho de verdade, sem crescer com a barra.
    pub fn porte(&self, t: &Tema) -> f32 { t.estilo.porte() * if self.fiel(t) { self.escala() } else { 1. } }
    pub fn salvar(&self) { if let Ok(s) = serde_json::to_string_pretty(self) { let _ = std::fs::write(Self::arq(), s); } }
    pub fn animacao(&self, e: Estilo) -> (AoMinimizar, AoMinimizar) { let m = self.ao_minimizar.no(e); (m, self.ao_mostrar.map_or(m, |a| a.no(e))) }
    /// O desenho do botao Iniciar: o escolhido ou o que combina com o tema.
    /// Um original que nao foi baixado da lugar a folha. O do XP fica: sem o original, e um botao verde so com o nome.
    pub fn icone(&self, tem_imagem: bool, e: Estilo) -> Icone { match self.icone_pedido(tem_imagem, e) { i if i.original() && i != Icone::XpOriginal && !crate::originais::tem(i) => Icone::Folha, i => i } }
    pub fn icone_de_cima(&self, tem_imagem: bool) -> Icone { match self.icone_topo { Some(Icone::Imagem) if tem_imagem => Icone::Imagem, Some(i) if i != Icone::Imagem && (!i.original() || crate::originais::tem(i)) => i, _ => crate::maca() } }
    fn icone_pedido(&self, tem_imagem: bool, e: Estilo) -> Icone { match self.icone_inicio { Some(Icone::Imagem) | None if tem_imagem => Icone::Imagem, Some(i) if i != Icone::Imagem => i, _ => match e { Estilo::Win7 | Estilo::Novo7 => Icone::Win7Original, Estilo::Vista => Icone::VistaOriginal, Estilo::Win10 | Estilo::Novo10 => Icone::Win10Original, Estilo::Win11 | Estilo::Novo11 => Icone::Win11Original, Estilo::Win8 => Icone::Win8Original, Estilo::Xp => Icone::XpOriginal, _ => Icone::Folha } } }
    pub fn fiel(&self, t: &Tema) -> bool { t.medido() && match t.estilo.base() { Estilo::Win7 | Estilo::Win10 | Estilo::Win8 => self.altura == 40, Estilo::Xp => self.altura == 30, Estilo::Win11 => self.altura == 48, _ => false } }
    /// Troca de tema. O Raiz deixa tudo como no Windows 7 (medidas, efeitos, botao e menu); ao sair dele, volta o que a pessoa usava.
    pub fn trocar_tema(&mut self, t: &Tema) {
        if t.medido() {
            let g = self.guardado.take().or_else(|| Some(Box::new(self.clone())));
            if t.estilo == Estilo::Mac { *self = Config { tema: t.nome.clone(), altura: 32, ampliar: None, centralizado: None, ao_clicar: AoClicar::Mac, ao_abrir: AoAbrir::Mac, ao_minimizar: AoMinimizar::Genio, ao_mostrar: None, icone_inicio: Some(Icone::Launchpad), menu_inicio: MenuIni::Launchpad, menu_entra: None, menu_sai: None, borrao: None, transparencia: None, encaixe: Encaixe::Cheia, etiquetas: false, inicio: true, guardado: g, musica: None, ..self.clone() }; return; }
            // no 10 e no 11, tudo "Original" ja da o que cada um tinha
            if t.estilo.liso() { *self = Config { tema: t.nome.clone(), altura: if t.estilo.base() == Estilo::Win11 { 48 } else { 40 }, ampliar: None, centralizado: None, ao_clicar: AoClicar::Original, ao_abrir: AoAbrir::Original, ao_minimizar: AoMinimizar::Original, ao_mostrar: None, icone_inicio: Some(if t.estilo.base() == Estilo::Win11 { Icone::Win11Original } else { Icone::Win10Original }), menu_inicio: MenuIni::Original, menu_entra: None, menu_sai: None, borrao: None, transparencia: None, etiquetas: false, botao_busca: None, botao_tarefas: None, botao_avisos: None, espiar: true, inicio: true, guardado: g, musica: None, ..self.clone() }; return; }
            if matches!(t.estilo, Estilo::Xp | Estilo::Win8) { let xp = t.estilo == Estilo::Xp; *self = Config { tema: t.nome.clone(), altura: if xp { 30 } else { 40 }, ampliar: None, centralizado: None, ao_clicar: AoClicar::Original, ao_abrir: AoAbrir::Original, ao_minimizar: AoMinimizar::Original, ao_mostrar: None, icone_inicio: Some(if xp { Icone::XpOriginal } else { Icone::Win8Original }), menu_inicio: MenuIni::Original, menu_entra: None, menu_sai: None, borrao: None, transparencia: None, etiquetas: xp, botao_busca: None, botao_tarefas: None, botao_avisos: None, espiar: true, inicio: true, guardado: g, musica: None, ..self.clone() }; return; }
            *self = Config { tema: t.nome.clone(), altura: 40, ampliar: Some(false), centralizado: Some(false), ao_clicar: AoClicar::Win7, ao_abrir: AoAbrir::Win7, ao_minimizar: AoMinimizar::Win7, ao_mostrar: None, icone_inicio: Some(Icone::Win7Original), menu_inicio: MenuIni::Win7, menu_entra: None, menu_sai: None, borrao: None, transparencia: None, etiquetas: false, botao_busca: None, botao_tarefas: None, botao_avisos: None, espiar: true, inicio: true, guardado: g, musica: None, ..self.clone() }
        } else { if let Some(g) = self.guardado.take() { let aero = std::mem::take(&mut self.aero); *self = Config { guardado: None, aero, titulos: self.titulos, icone_topo: self.icone_topo, ..*g } } self.tema = t.nome.clone(); (self.ampliar, self.centralizado) = (None, None) }
    }
    /// A ilha vem com o Mac e com os temas parecidos com ele; nos outros, so se a pessoa quiser.
    pub fn com_ilha(&self, e: Estilo) -> bool { if e.capsula() { self.ilha } else { self.ilha_sempre } }
    pub fn flutua_escala(&self) -> f32 { [0.8, 1., 1.35][self.flutua_tam.min(2) as usize] }
    pub fn escala(&self) -> f32 { self.altura.clamp(30, 64) as f32 / 32. }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn rente_encosta_so_as_soltas() { let c = Config { rente: true, ..Default::default() }; assert_eq!(c.medidas(Estilo::Mac), (-3., crate::barra::ALT - 3., 0.)); assert_eq!(c.medidas(Estilo::Win10), Encaixe::Cheia.medidas(Estilo::Win10)); assert_eq!(Config::default().medidas(Estilo::Mac), Encaixe::Cheia.medidas(Estilo::Mac)); assert_eq!((Config::default().cresce(true), Config::default().cresce(false)), (0.95, 0.)) }
    #[test] fn ilha_so_no_mac_e_parecidos() {
        let mut c = Config::default(); let todos = [Estilo::Win7, Estilo::Vista, Estilo::Frutiger, Estilo::Liquid, Estilo::Mac, Estilo::Neon, Estilo::Metal, Estilo::Novo7, Estilo::Win10, Estilo::Novo10, Estilo::Win11, Estilo::Novo11];
        for e in todos { assert_eq!(c.com_ilha(e), matches!(e, Estilo::Mac | Estilo::Liquid)) } c.ilha_sempre = true; assert!(todos.iter().all(|e| c.com_ilha(*e))); c.ilha = false; assert!(!c.com_ilha(Estilo::Mac) && !c.com_ilha(Estilo::Liquid) && c.com_ilha(Estilo::Novo7));
    }
    #[test] fn cores() {
        assert_eq!(Cor::ler("#FF0000FF"), Some(Cor { r: 0., g: 0., b: 1., a: 1. }));
        for ruim in ["", "#FFF", "FF0000FF", "#GG0000FF", "#+F0000FF"] { assert!(Cor::ler(ruim).is_none(), "{ruim}"); }
    }
    #[test] fn temas_do_programa_carregam() { let t = Tema::todos(); assert!(t.len() >= 12); for (e, n) in Estilo::TODOS { assert!(t.iter().any(|t| t.estilo == e), "falta tema {n}"); } }
    #[test] fn original_sempre_vira_um_efeito() { for (e, _) in Estilo::TODOS { assert!(AoClicar::Original.no(e) != AoClicar::Original && AoAbrir::Original.no(e) != AoAbrir::Original && AoMinimizar::Original.no(e) != AoMinimizar::Original) } assert_eq!(AoClicar::Mac.no(Estilo::Win7), AoClicar::Mac); }
    #[test] fn abrir_pode_seguir_ou_nao_o_minimizar() { let mut c = Config { ao_minimizar: AoMinimizar::Liquido, ..Default::default() }; assert_eq!(c.animacao(Estilo::Win7), (AoMinimizar::Liquido, AoMinimizar::Liquido)); c.ao_mostrar = Some(AoMinimizar::Arco); assert_eq!(c.animacao(Estilo::Win7), (AoMinimizar::Liquido, AoMinimizar::Arco)); }
    #[test] fn cores_do_vidro_do_7() {
        for (i, (n, q)) in Aero::CORES.iter().enumerate() { let c = Aero::pronta(i).cor(); let v = [c.a, c.r, c.g, c.b].iter().fold(0u32, |s, x| s << 8 | (x * 255.).round() as u32); assert_eq!(v, *q, "{n}") }
        let ts = Tema::todos(); let raiz = ts.iter().find(|t| t.fiel && t.estilo == Estilo::Win7).unwrap(); let novo = ts.iter().find(|t| t.estilo == Estilo::Novo7).unwrap(); let mut c = Config::default(); c.trocar_tema(raiz); let antes = raiz.ajustado(&c).receita();
        // sem mexer, o vidro e o de sempre; e a cor "Ceu" e a mesma conta
        c.aero.insert(raiz.nome.clone(), Aero::pronta(0)); let (a, b) = (antes.lente.unwrap(), raiz.ajustado(&c).receita().lente.unwrap()); assert!(a.m.iter().flatten().zip(b.m.iter().flatten()).all(|(x, y)| (x - y).abs() < 0.001) && a.sigma == b.sigma);
        c.aero.insert(raiz.nome.clone(), Aero { vidro: false, ..Aero::pronta(7) }); let l = raiz.ajustado(&c).receita().lente.unwrap(); let (p, q) = (l.aplicar(Cor::PRETO), l.aplicar(Cor::BRANCO)); assert!((p.r - q.r).abs() < 0.001 && p.r > p.b + 0.2);
        assert_eq!(raiz.ajustado(&c).letra(), raiz.letra()); assert_eq!(novo.ajustado(&c), *novo); c.aero.insert(novo.nome.clone(), Aero::pronta(7)); assert!(novo.ajustado(&c).vidro.r > 0.7); c.aero.get_mut(&raiz.nome).unwrap().ligada = false; assert_eq!(raiz.ajustado(&c), *raiz); let mac = ts.iter().find(|t| t.estilo == Estilo::Mac).unwrap(); c.aero.insert(mac.nome.clone(), Aero::pronta(7)); assert_eq!(mac.ajustado(&c), *mac); c.trocar_tema(novo); assert!(c.aero.contains_key(&raiz.nome));
        let volta: Config = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap(); assert!(volta.aero[&raiz.nome].parece(&c.aero[&raiz.nome]));
    }
    #[test] fn ajuste_muda_so_o_vidro() { let t = &Tema::todos()[0]; let c = Config { borrao: Some(0), transparencia: Some(100), ..Default::default() }; let a = t.ajustado(&c); assert_eq!((a.borrao, a.vidro.a, a.nome == t.nome), (0., 0., true)); assert_eq!(t.ajustado(&Config::default()).vidro, t.vidro); }
    #[test] fn configuracao_antiga_ainda_abre() { let c: Config = serde_json::from_str(r#"{"tema":"X","ao_abrir":"Giro","cristal":false}"#).unwrap(); assert!(c.ao_abrir == AoAbrir::Giro && c.ao_mostrar.is_none() && c.espiar && !c.titulos); }
    #[test] fn raiz_guarda_e_devolve_os_ajustes() { let ts = Tema::todos(); let raiz = ts.iter().find(|t| t.fiel).unwrap(); let mut c = Config { tema: "Aquário".into(), altura: 48, ao_minimizar: AoMinimizar::Tv, ..Default::default() }; c.trocar_tema(raiz); c.trocar_tema(raiz); assert!(c.fiel(raiz) && c.menu_inicio == MenuIni::Win7); let c: Config = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap(); let mut c = c; let mac = ts.iter().find(|t| t.estilo == Estilo::Mac).unwrap(); c.trocar_tema(mac); assert!(c.menu_inicio == MenuIni::Launchpad && c.altura == 32); c.trocar_tema(ts.iter().find(|t| t.estilo == Estilo::Metal).unwrap()); assert!(c.altura == 48 && c.ao_minimizar == AoMinimizar::Tv && c.guardado.is_none() && c.icone_inicio.is_none()) }
    #[test] fn xp_e_oito_guardam_e_devolvem() { let ts = Tema::todos(); let acha = |e| ts.iter().find(|t| t.estilo == e).unwrap(); let mut c = Config { tema: "Aquário".into(), altura: 48, ..Default::default() }; c.trocar_tema(acha(Estilo::Xp)); assert!(c.fiel(acha(Estilo::Xp)) && c.altura == 30 && c.etiquetas && c.menu_inicio.no(Estilo::Xp) == MenuIni::Xp); c.trocar_tema(acha(Estilo::Win8)); assert!(c.fiel(acha(Estilo::Win8)) && c.altura == 40 && !c.etiquetas && c.menu_inicio.no(Estilo::Win8) == MenuIni::Metro); c.trocar_tema(acha(Estilo::Frutiger)); assert!(c.altura == 48 && !c.etiquetas && c.guardado.is_none()); }
    #[test] fn dez_e_onze_guardam_e_devolvem() { let ts = Tema::todos(); let acha = |e| ts.iter().find(|t| t.estilo == e).unwrap(); let mut c = Config { tema: "Aquário".into(), altura: 32, menu_inicio: MenuIni::Metro, ..Default::default() }; c.trocar_tema(acha(Estilo::Win10)); assert!(c.fiel(acha(Estilo::Win10)) && c.altura == 40 && c.menu_inicio.no(Estilo::Win10) == MenuIni::Win10); c.trocar_tema(acha(Estilo::Win11)); assert!(c.fiel(acha(Estilo::Win11)) && c.altura == 48); c.trocar_tema(acha(Estilo::Novo10)); assert!(c.fiel(acha(Estilo::Novo10)) && c.altura == 40); c.trocar_tema(acha(Estilo::Novo11)); assert!(c.fiel(acha(Estilo::Novo11)) && c.altura == 48); c.trocar_tema(acha(Estilo::Frutiger)); assert!(c.altura == 32 && c.menu_inicio == MenuIni::Metro && c.guardado.is_none()) }
    #[test] fn raiz_so_icones_e_player_so_onde_combina() {
        let ts = Tema::todos(); let acha = |n: &str| ts.iter().find(|t| t.nome == n).unwrap(); let mut c = Config::default(); c.trocar_tema(acha("Windows XP")); assert!(c.etiquetas && c.player(Estilo::Xp)); c.trocar_tema(acha("Windows 7 Raiz")); assert!(!c.etiquetas && !c.player(Estilo::Win7) && c.fiel(acha("Windows 7 Raiz")));
        for e in Estilo::TODOS.map(|e| e.0) { assert_eq!(Config::default().player(e), matches!(e, Estilo::Mac | Estilo::Xp | Estilo::Vista | Estilo::Frutiger)) } let ler = |s: &str| serde_json::from_str::<Config>(s).unwrap().em_dia(); assert_eq!(ler(r#"{"musica":true,"versao":5}"#).musica, None); assert_eq!(ler(r#"{"musica":false,"versao":5}"#).musica, Some(false)); assert_eq!(ler(r#"{"musica":true,"versao":6}"#).musica, Some(true));
        let w = acha("Windows 11 Claro"); c.trocar_tema(w); assert_eq!(c.escala() / c.porte(w), 1.);
    }
    #[test] fn vao_antigo_e_trocado_uma_vez_so() { let ler = |s: &str| serde_json::from_str::<Config>(s).unwrap().em_dia(); assert_eq!(ler(r#"{"encaixe":"Folga","versao":0}"#).encaixe, Encaixe::Cheia); assert_eq!(ler(r#"{"encaixe":"Folga","versao":5}"#).encaixe, Encaixe::Folga); assert_eq!(ler(r#"{"encaixe":"Moldura","versao":0}"#).encaixe, Encaixe::Moldura) }
    #[test] fn tema_criado_vai_e_volta() {
        let d = std::env::temp_dir().join(format!("lumaero-tema-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); let t = Tema { nome: "Mar / da Ana?".into(), cena: Cena::Bolhas, vidro: Cor::ler("#40123456").unwrap(), ..Tema::todos()[8].clone() }; t.guardar(&d).unwrap(); let l = Tema::da_pasta(&d); assert_eq!(l.len(), 1); assert_eq!(l[0].1, t);
        Tema { brilho: 0., ..t.clone() }.guardar(&d).unwrap(); assert_eq!(Tema::da_pasta(&d).len(), 1); assert_eq!(Tema::recebido(&l[0].0).unwrap().brilho, 0.); Tema { nome: "Mar - da Ana-".into(), ..t }.guardar(&d).unwrap(); assert_eq!(Tema::da_pasta(&d).len(), 2);
        let ruim = d.join("ruim.json"); std::fs::write(&ruim, "x".repeat(70000)).unwrap(); assert!(Tema::recebido(&ruim).is_none()); std::fs::write(&ruim, r##"{"Nome":"  ","Estilo":"Mac"}"##).unwrap(); assert!(Tema::recebido(&ruim).is_none()); let _ = std::fs::remove_dir_all(d);
    }
    #[test] fn bandeja_so_com_os_fixados() { let ler = |s: &str| serde_json::from_str::<Config>(s).unwrap().em_dia(); assert!(!Config::default().bandeja_toda); let c = ler(r#"{"versao":7,"bandeja_toda":true,"guardado":{"versao":7,"bandeja_toda":true}}"#); assert!(!c.bandeja_toda && !c.guardado.unwrap().bandeja_toda); assert!(ler(r#"{"versao":8,"bandeja_toda":true}"#).bandeja_toda, "quem religar continua") }
    #[test] fn quem_chega_ve_as_boas_vindas() { let c = Config::default(); assert!(!c.apresentado && !c.sons && Tema::todos().iter().any(|t| t.nome == c.tema && !t.medido())); assert!(serde_json::from_str::<Config>(r#"{"versao":6}"#).unwrap().em_dia().apresentado); assert!(!serde_json::from_str::<Config>(&serde_json::to_string(&c).unwrap()).unwrap().em_dia().apresentado) }
    #[test] fn tema_ruim_e_ignorado() { assert!(Tema::ler("{}").is_none()); assert!(Tema::ler("lixo").is_none()); }
}
