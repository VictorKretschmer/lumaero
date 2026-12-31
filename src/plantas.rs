//! Plantas dos menus Iniciar: onde fica cada coisa em cada estilo. Aqui so ha contas, nenhum desenho.
use crate::{desenho::Ret, tema::{Estilo, Movimento}};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum MenuIni { Original, Lumaero, Win7, Vista, Xp, Win95, Metro, Win10, Win11, Launchpad, Spotlight, Bolhas, Lista, /// Paineis de pesquisa do 10 e do 11: abrem pelo botao de pesquisar, nao pelo Iniciar.
    #[serde(skip)] Busca10, #[serde(skip)] Busca11 }
/// O que o botao de pesquisar abre em cada tema: o painel do proprio sistema, ou o menu Iniciar onde a pesquisa sempre ficou nele.
pub fn busca_de(e: Estilo, menu: MenuIni) -> MenuIni { match e.base() { Estilo::Win10 => MenuIni::Busca10, Estilo::Win11 => MenuIni::Busca11, Estilo::Mac | Estilo::Liquid => MenuIni::Spotlight, _ => menu.no(e) } }
impl MenuIni {
    pub const TODOS: [(MenuIni, &'static str); 13] = [(MenuIni::Original, "Combinar com o tema"), (MenuIni::Lumaero, "Lumaero"), (MenuIni::Win7, "Windows 7"), (MenuIni::Vista, "Windows Vista"), (MenuIni::Xp, "Windows XP"), (MenuIni::Win95, "Windows 95"), (MenuIni::Metro, "Metro (Windows 8)"), (MenuIni::Win10, "Windows 10"), (MenuIni::Win11, "Windows 11"), (MenuIni::Launchpad, "Mac: Launchpad"), (MenuIni::Spotlight, "Mac: Spotlight"), (MenuIni::Bolhas, "Bolhas"), (MenuIni::Lista, "Lista simples")];
    pub fn no(self, e: Estilo) -> MenuIni { if self != MenuIni::Original { return self; } match e { Estilo::Win7 | Estilo::Novo7 => MenuIni::Win7, Estilo::Vista => MenuIni::Vista, Estilo::Xp => MenuIni::Xp, Estilo::Win8 => MenuIni::Metro, Estilo::Frutiger => MenuIni::Bolhas, Estilo::Liquid | Estilo::Win11 | Estilo::Novo11 => MenuIni::Win11, Estilo::Win10 | Estilo::Novo10 => MenuIni::Win10, Estilo::Mac => MenuIni::Launchpad, Estilo::Neon => MenuIni::Metro, Estilo::Metal => MenuIni::Lumaero } }
    /// Como o menu original entra e sai.
    pub fn movimento(self) -> (Movimento, Movimento) {
        use Movimento::*; match self { MenuIni::Win7 | MenuIni::Vista => (Subir, Surgir), MenuIni::Xp => (Desenrolar, Surgir), MenuIni::Win95 | MenuIni::Lista => (Desenrolar, Desenrolar), MenuIni::Metro => (Cascata, Cascata), MenuIni::Win10 => (Cascata, Subir), MenuIni::Win11 | MenuIni::Busca11 => (Subir, Subir), MenuIni::Busca10 => (Subir, Surgir), MenuIni::Launchpad => (Zoom, Zoom), MenuIni::Spotlight => (Surgir, Surgir), MenuIni::Bolhas => (Estouro, Estouro), _ => (Mola, Subir) }
    }
    /// Estilos que sempre tem as mesmas cores, seja qual for o tema.
    pub fn opaco(self) -> bool { matches!(self, MenuIni::Xp | MenuIni::Win95) }
    /// Painel de pesquisa: resultados de um lado, detalhes do outro.
    pub fn painel(self) -> bool { matches!(self, MenuIni::Busca10 | MenuIni::Busca11) }
    /// Ocupa a tela toda.
    pub fn inteiro(self) -> bool { matches!(self, MenuIni::Metro | MenuIni::Launchpad) }
    /// Cantos arredondados: Some(sim ou nao), ou None para seguir o tema.
    pub fn redondo(self) -> Option<bool> { match self { MenuIni::Lumaero | MenuIni::Lista => None, MenuIni::Win7 | MenuIni::Vista | MenuIni::Win11 | MenuIni::Spotlight | MenuIni::Bolhas | MenuIni::Busca11 => Some(true), _ => Some(false) } }
}

#[derive(Clone, Copy, PartialEq, Debug, Eq, Hash)]
pub enum Alvo { Nada, App(usize), Fixo(usize), Recente(usize), Grupo(usize), Lugar(usize), Energia, Sair, Todos, Aba(usize), Acao(usize) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Jeito { Linha, Grade, Azulejo, Bolha, Lugar, Simbolo, Botao, Pasta, Melhor, Aba, Acao }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Peca { pub r: Ret, pub a: Alvo, pub j: Jeito, pub rola: bool }
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Lado { #[default] Canto, Centro, Tela, Alto }

#[derive(Default, Debug)]
pub struct Planta {
    pub w: f32, pub a: f32, pub lado: Lado, pub pecas: Vec<Peca>,
    /// Parte que rola e o tamanho do que ha dentro dela.
    pub lista: Ret, pub conteudo: f32, pub deitado: bool, pub pagina: bool,
    pub busca: Option<Ret>, pub pessoa: Option<Ret>, pub titulos: Vec<(Ret, String, f32, bool)>,
    /// Quanto a selecao anda para o lado e para baixo.
    pub passo: (i32, i32), pub icone: i32, /// Onde o painel de pesquisa mostra o resultado escolhido.
    pub detalhe: Option<Ret>,
    /// Launchpad: colunas e lugares por pagina, onde comeca a grade, o tamanho de cada casa, e a casa de cada peca que rola.
    pub col: usize, pub por: usize, pub grade: (f32, f32, f32), pub casa: Vec<usize>,
}
/// Quantas linhas de programas cabem no Launchpad com esta altura de lista.
fn linhas_do_launchpad(a: f32) -> usize { ((a / 128.) as usize).clamp(2, 6) }
pub fn por_pagina(a: f32) -> usize { 7 * linhas_do_launchpad(a - 124.) }
/// `w` e `a`: espaco livre na tela, em pixels logicos. `busca`: ha texto digitado. `todos`: a pessoa pediu todos os programas.
#[derive(Clone, Copy)]
pub struct Dados<'a> { /// Onde comeca cada letra (ou cada grupo) na lista de programas.
    pub letras: &'a [(usize, String)], /// Quantos grupos ha (0 = sem grupos) e o nome do que esta aberto.
    pub grupos: usize, pub pasta: Option<&'a str>, pub apps: usize, pub fixos: usize, /// Arquivos usados ha pouco (so o menu do 11 mostra).
    pub recentes: usize, pub busca: bool, pub todos: bool, /// Tema igual ao original: medidas tiradas de capturas do 10 e do 11.
    pub fiel: bool, /// O texto da busca aparece na caixa da barra, e nao no painel.
    pub na_barra: bool, /// Launchpad arrumado pela pessoa: o que vai em cada lugar.
    pub casas: &'a [Alvo], pub w: f32, pub a: f32 }
pub const LUGARES: usize = 8;
/// A pasta da pessoa, com o nome dela.
pub const PESSOA: usize = 8;

impl Planta {
    fn nova(w: f32, a: f32, lado: Lado) -> Planta { Planta { w, a, lado, passo: (0, 1), icone: 32, ..Default::default() } }
    fn por(&mut self, r: Ret, a: Alvo, j: Jeito) { self.pecas.push(Peca { r, a, j, rola: false }) }
    fn linhas(&mut self, r: Ret, alt: f32, n: usize, f: fn(usize) -> Alvo) { self.lista = r; self.conteudo = n as f32 * alt; self.pecas.extend((0..n).map(|i| Peca { r: Ret::novo(r.x + 3., r.y + 1. + i as f32 * alt, r.w - 13., alt - 2.), a: f(i), j: Jeito::Linha, rola: true })) }
    /// Fixados ou todos os programas em linhas; com grupos, cada um ganha o seu titulo.
    fn lista(&mut self, r: Ret, alt: f32, tudo: bool, d: &Dados) { if tudo && d.grupos > 0 { self.letras(r, alt, d) } else if tudo { self.linhas(r, alt, d.apps, Alvo::App) } else { self.linhas(r, alt, d.fixos, Alvo::Fixo) } }
    /// Lista com uma letra antes de cada grupo, como no 10 e no 11.
    fn letras(&mut self, r: Ret, alt: f32, d: &Dados) {
        self.lista = r; let mut y = r.y; let mut l = d.letras.iter().peekable();
        for i in 0..d.apps { if let Some((_, c)) = l.next_if(|x| x.0 == i) { let h = alt.max(28.) - 4.; self.titulos.push((Ret::novo(r.x + 10., y, r.w - 30., h), c.clone(), 13., true)); y += h } self.pecas.push(Peca { r: Ret::novo(r.x + 3., y + 1., r.w - 13., alt - 2.), a: Alvo::App(i), j: Jeito::Linha, rola: true }); y += alt }
        self.conteudo = y - r.y
    }
    fn grade(&mut self, r: Ret, col: usize, alt: f32, j: Jeito, n: usize, f: fn(usize) -> Alvo) { self.lista = r; self.conteudo = n.div_ceil(col) as f32 * alt; self.passo = (1, col as i32); let w = (r.w - 10.) / col as f32; self.pecas.extend((0..n).map(|i| Peca { r: Ret::novo(r.x + (i % col) as f32 * w + 3., r.y + (i / col) as f32 * alt + 3., w - 6., alt - 6.), a: f(i), j, rola: true })) }
    fn lugares(&mut self, l: &[usize], x: f32, y: f32, w: f32, alt: f32) { for (k, i) in l.iter().enumerate() { self.por(Ret::novo(x, y + k as f32 * alt, w, alt - 2.), Alvo::Lugar(*i), Jeito::Lugar) } }
    /// O lugar `n` do Launchpad, ocupado ou nao.
    pub fn vaga(&self, n: usize) -> Ret { let (l, (m, cw, ch)) = (self.lista, self.grade); let (pg, k) = (n / self.por, n % self.por); Ret::novo(l.x + pg as f32 * l.w + m + (k % self.col) as f32 * cw + (cw - 116.).max(0.) / 2., l.y + (k / self.col) as f32 * ch + (ch - 112.).max(0.) / 2., cw.min(116.), ch.min(112.)) }
    pub fn max_rol(&self) -> f32 { (self.conteudo - if self.deitado { self.lista.w } else { self.lista.a }).max(0.) }
    /// O retangulo na tela, ja com a rolagem.
    pub fn onde(&self, p: &Peca, rol: f32) -> Ret { if !p.rola { p.r } else if self.deitado { Ret { x: p.r.x - rol, ..p.r } } else { Ret { y: p.r.y - rol, ..p.r } } }
    pub fn aparece(&self, p: &Peca, rol: f32) -> bool { if !p.rola { return true; } let (r, l) = (self.onde(p, rol), self.lista); r.dir() > l.x && r.x < l.dir() && r.base() > l.y && r.y < l.base() }
    pub fn alvo(&self, x: f32, y: f32, rol: f32) -> Option<usize> { let dentro = self.lista.tem(x, y); self.pecas.iter().position(|p| (!p.rola || dentro) && self.onde(p, rol).tem(x, y)) }
    /// Os itens que as setas do teclado percorrem.
    pub fn fila(&self) -> Vec<usize> { (0..self.pecas.len()).filter(|i| self.pecas[*i].rola && matches!(self.pecas[*i].a, Alvo::App(_) | Alvo::Fixo(_) | Alvo::Grupo(_))).collect() }
    /// Rolagem que deixa a peca inteira a vista, mexendo o minimo.
    pub fn mostrar(&self, i: usize, rol: f32) -> f32 { let (r, l) = (self.pecas[i].r, self.lista); if !self.pecas[i].rola { return rol; } let (ini, fim, a, b) = if self.deitado { (r.x - l.x, r.dir() - l.x, l.w, l.w) } else { (r.y - l.y, r.base() - l.y, l.a, l.a) }; if self.pagina { return ((ini / b).floor() * b).clamp(0., self.max_rol()); } rol.min(ini - 3.).max(fim + 3. - a).clamp(0., self.max_rol()) }
}

pub fn planta(m: MenuIni, d: &Dados) -> Planta {
    let tudo = d.busca || d.todos || d.fixos == 0; let em_pastas = tudo && d.grupos > 0; let n = if tudo { d.apps } else { d.fixos }; let f: fn(usize) -> Alvo = if tudo { Alvo::App } else { Alvo::Fixo }; let alto = |a: f32| a.min(d.a - 12.);
    match m {
        MenuIni::Win7 | MenuIni::Vista => {
            let a = alto(530.); let mut p = Planta::nova(440., a, Lado::Canto); p.lista(Ret::novo(12., 14., 252., a - 100.), if tudo { 26. } else { 40. }, tudo, d);
            p.por(Ret::novo(14., a - 82., 246., 26.), Alvo::Todos, Jeito::Botao); p.busca = Some(Ret::novo(16., a - 46., 242., 28.)); p.pessoa = Some(Ret::novo(326., 14., 56., 56.));
            p.lugares(&[PESSOA, 0, 1, 2, 3, 4, 5, 6, 7], 276., 82., 156., ((a - 82. - 62.) / 9.).min(37.)); p.por(Ret::novo(292., a - 46., 124., 28.), Alvo::Energia, Jeito::Botao); p
        }
        MenuIni::Xp => {
            let a = alto(500.); let mut p = Planta::nova(400., a, Lado::Canto); p.pessoa = Some(Ret::novo(10., 8., 46., 46.)); p.lista(Ret::novo(4., 68., 206., a - 68. - 80.), if tudo { 26. } else { 40. }, tudo, d);
            p.por(Ret::novo(8., a - 76., 198., 28.), Alvo::Todos, Jeito::Botao); p.lugares(&[0, 1, 2, 3, 4, 6, 5, 7], 216., 70., 178., ((a - 70. - 46.) / LUGARES as f32).min(36.)); p.por(Ret::novo(92., a - 37., 122., 30.), Alvo::Sair, Jeito::Botao); p.por(Ret::novo(222., a - 37., 172., 30.), Alvo::Energia, Jeito::Botao); p
        }
        MenuIni::Win95 => {
            let a = alto(if tudo { 520. } else { (n as f32 * 34.).min(272.) + 210. }); let mut p = Planta::nova(270., a, Lado::Canto); p.lista(Ret::novo(30., 5., 235., a - 206.), if tudo { 26. } else { 34. }, tudo, d);
            p.por(Ret::novo(32., a - 196., 231., 30.), Alvo::Todos, Jeito::Botao); p.lugares(&[0, 3, 5, 6], 32., a - 164., 231., 31.); p.por(Ret::novo(32., a - 35., 231., 30.), Alvo::Energia, Jeito::Botao); p
        }
        MenuIni::Metro => {
            // azulejos em colunas que andam para o lado: fixados, pastas e, por ultimo, todos os programas
            let mut p = Planta { deitado: true, icone: 48, ..Planta::nova(d.w, d.a, Lado::Tela) }; let (t, m) = ((d.a * 0.2).max(124.), 56f32.min(d.w * 0.05)); p.busca = Some(Ret::novo(d.w - m - 330., 40., 280., 34.)); p.por(Ret::novo(d.w - m - 38., 38., 38., 38.), Alvo::Energia, Jeito::Simbolo); p.titulos.push((Ret::novo(m, 24., 300., 60.), "Iniciar".into(), 40., false)); p.pessoa = Some(Ret::novo(d.w - m - 382., 36., 42., 42.));
            p.lista = Ret::novo(m, t - 34., d.w - 2. * m, d.a - t + 10.); let (l, y0) = (p.lista, t); let (q, v) = (124., 8.); let lin = (((l.base() - y0) / (q + v)) as usize).max(1); p.passo = (lin as i32, 1); let mut x = l.x;
            let mut grupo = |p: &mut Planta, nome: &str, itens: Vec<Alvo>, w: f32, h: f32, j: Jeito| { if itens.is_empty() { return; } let lin = (((l.base() - y0 + v) / (h + v)) as usize).max(1); p.titulos.push((Ret::novo(x, y0 - 34., 300., 26.), nome.into(), 15., true)); for (i, a) in itens.iter().enumerate() { p.pecas.push(Peca { r: Ret::novo(x + (i / lin) as f32 * (w + v), y0 + (i % lin) as f32 * (h + v), w, h), a: *a, j, rola: true }) } x += itens.len().div_ceil(lin) as f32 * (w + v) + 40. };
            if !d.busca { grupo(&mut p, "Fixados", (0..d.fixos).map(Alvo::Fixo).collect(), q, q, Jeito::Azulejo); grupo(&mut p, "Pastas e sistema", (0..LUGARES).map(Alvo::Lugar).collect(), q, q, Jeito::Azulejo) } else { p.passo.0 = (((l.base() - y0 + v) / 54.) as i32).max(1) }
            if d.grupos > 0 { for (k, (ini, nome)) in d.letras.iter().enumerate() { let fim = d.letras.get(k + 1).map_or(d.apps, |x| x.0); grupo(&mut p, nome, (*ini..fim).map(Alvo::App).collect(), 230., 46., Jeito::Linha) } } else { grupo(&mut p, if d.busca { "Resultados" } else { "Todos os aplicativos" }, (0..d.apps).map(Alvo::App).collect(), 230., 46., Jeito::Linha) } p.conteudo = x - 40. - l.x; p
        }
        // blocos de 100 com vao de 4, faixa de botoes de 48; a caixa de pesquisa so existe enquanto a pessoa digita
        MenuIni::Win10 if d.fiel => {
            let a = alto(640.); let mut p = Planta { icone: 48, ..Planta::nova(640., a, Lado::Canto) }; p.letras(Ret::novo(52., 4., 260., a - if d.busca { 58. } else { 8. }), 36., d); if d.busca { p.busca = Some(Ret::novo(56., a - 44., 250., 34.)) }
            for (k, i) in [PESSOA, 0, 1, 5].iter().enumerate() { p.por(Ret::novo(0., a - (5 - k) as f32 * 48., 48., 48.), Alvo::Lugar(*i), Jeito::Simbolo) } p.por(Ret::novo(0., a - 48., 48., 48.), Alvo::Energia, Jeito::Simbolo);
            p.titulos.push((Ret::novo(328., 14., 290., 32.), "Fixados".into(), 12.5, false)); for i in 0..d.fixos.min(3 * ((a - 54.) / 104.) as usize) { p.por(Ret::novo(320. + (i % 3) as f32 * 104., 50. + (i / 3) as f32 * 104., 100., 100.), Alvo::Fixo(i), Jeito::Azulejo) } p
        }
        MenuIni::Win10 => {
            let a = alto(560.); let mut p = Planta { icone: 48, ..Planta::nova(660., a, Lado::Canto) }; p.letras(Ret::novo(50., 8., 256., a - 62.), 38., d); p.busca = Some(Ret::novo(54., a - 44., 250., 34.));
            for (k, i) in [0, 1, 3, 4, 5].iter().enumerate() { p.por(Ret::novo(4., a - 48. - (5 - k) as f32 * 42., 40., 40.), Alvo::Lugar(*i), Jeito::Simbolo) } p.por(Ret::novo(4., a - 46., 40., 40.), Alvo::Energia, Jeito::Simbolo);
            p.titulos.push((Ret::novo(324., 10., 300., 26.), "Fixados".into(), 13., false)); let q = 104.; for i in 0..d.fixos.min(3 * ((a - 46.) / (q + 6.)) as usize) { p.por(Ret::novo(324. + (i % 3) as f32 * (q + 6.), 42. + (i / 3) as f32 * (q + 6.), q, q), Alvo::Fixo(i), Jeito::Azulejo) } p
        }
        MenuIni::Win11 => {
            let a = alto(660.); let mut p = Planta { icone: 48, ..Planta::nova(620., a, Lado::Centro) }; p.busca = Some(Ret::novo(28., 24., 564., 38.)); p.titulos.push((Ret::novo(40., 80., 260., 28.), if d.busca { "Resultados" } else if let Some(s) = d.pasta { s } else if tudo { "Todos os aplicativos" } else { "Fixados" }.into(), 14., false));
            p.por(Ret::novo(430., 80., 162., 28.), Alvo::Todos, Jeito::Botao); let baixo = a - 66.;
            if em_pastas { p.grade(Ret::novo(28., 116., 570., baixo - 124.), 3, 158., Jeito::Pasta, d.grupos, Alvo::Grupo) } else if d.pasta.is_some() { p.grade(Ret::novo(28., 116., 570., baixo - 124.), 6, 92., Jeito::Grade, n, f) } else if tudo { p.letras(Ret::novo(28., 116., 564., baixo - 124.), 44., d) } else if d.recentes > 0 {
                // como no original: arquivos recentes embaixo e as pastas viram botoes ao lado do de desligar
                let l = baixo - 116. - 176.; p.grade(Ret::novo(28., 116., 570., l), 6, 92., Jeito::Grade, n, f); p.titulos.push((Ret::novo(40., baixo - 166., 300., 26.), "Recomendados".into(), 14., false)); for i in 0..d.recentes.min(6) { p.por(Ret::novo(28. + (i % 2) as f32 * 284., baixo - 136. + (i / 2) as f32 * 43., 278., 41.), Alvo::Recente(i), Jeito::Linha) }
                for (k, i) in [1usize, 2, 0, 3, 4, 5].iter().enumerate() { p.por(Ret::novo(552. - (6 - k) as f32 * 42., a - 50., 40., 40.), Alvo::Lugar(*i), Jeito::Simbolo) }
            } else { let l = baixo - 116. - 172.; p.grade(Ret::novo(28., 116., 570., l), 6, 92., Jeito::Grade, n, f); p.titulos.push((Ret::novo(40., baixo - 162., 300., 26.), "Pastas e sistema".into(), 14., false)); for i in 0..LUGARES { p.por(Ret::novo(28. + (i % 2) as f32 * 284., baixo - 132. + (i / 2) as f32 * 31., 278., 29.), Alvo::Lugar(i), Jeito::Lugar) } }
            p.pessoa = Some(Ret::novo(36., a - 48., 34., 34.)); p.por(Ret::novo(552., a - 50., 40., 40.), Alvo::Energia, Jeito::Simbolo); p
        }
        MenuIni::Busca10 | MenuIni::Busca11 => {
            let onze = m == MenuIni::Busca11; let (w, a) = if onze { (720., alto(580.)) } else { (740., alto(600.)) }; let mut p = Planta { icone: 48, ..Planta::nova(w, a, if onze { Lado::Centro } else { Lado::Canto }) };
            let mut y = if onze { p.busca = Some(Ret::novo(20., 18., w - 40., 36.)); 64. } else { 8. }; let baixo = if onze || d.na_barra { a - 10. } else { p.busca = Some(Ret::novo(0., a - 42., w, 42.)); a - 50. };
            let mut x = 16.; for (k, l) in [64., 112., 128.].iter().enumerate() { p.por(Ret::novo(x, y, *l, 34.), Alvo::Aba(k), Jeito::Aba); x += l } y += 46.;
            if !d.busca {
                let n = d.fixos.min(6); if n > 0 { p.titulos.push((Ret::novo(24., y, 300., 26.), "Principais aplicativos".into(), 13., false)); p.grade(Ret::novo(16., y + 30., w - 22., 98.), 6, 96., Jeito::Grade, n, Alvo::Fixo); y += 142. }
                p.titulos.push((Ret::novo(24., y, 300., 26.), if d.recentes > 0 { "Recentes" } else { "Pastas e sistema" }.into(), 13., false)); y += 30.; let q = if d.recentes > 0 { d.recentes.min(8) } else { LUGARES }; let lin = ((baixo - y) / 46.) as usize;
                for i in 0..q.min(lin * 2) { let r = Ret::novo(20. + (i % 2) as f32 * (w / 2. - 16.), y + (i / 2) as f32 * 46., w / 2. - 24., 42.); if d.recentes > 0 { p.por(r, Alvo::Recente(i), Jeito::Linha) } else { p.por(r, Alvo::Lugar(i), Jeito::Lugar) } } return p;
            }
            let l = Ret::novo(12., y, w * 0.5, baixo - y); p.lista = l; let larga = l.w - 13.;
            if d.apps > 0 { p.titulos.push((Ret::novo(l.x + 12., y, 280., 26.), "Melhor correspondência".into(), 13., true)); p.pecas.push(Peca { r: Ret::novo(l.x + 3., y + 29., larga, 64.), a: Alvo::App(0), j: Jeito::Melhor, rola: true }); y += 100. }
            if d.apps > 1 { p.titulos.push((Ret::novo(l.x + 12., y, 280., 26.), "Outros resultados".into(), 13., true)); y += 29.; for i in 1..d.apps { p.pecas.push(Peca { r: Ret::novo(l.x + 3., y, larga, 36.), a: Alvo::App(i), j: Jeito::Linha, rola: true }); y += 38. } }
            p.conteudo = y - l.y; if d.apps > 0 { let r = Ret::novo(l.dir() + 12., l.y, w - l.dir() - 28., l.a - 6.); p.detalhe = Some(r); for k in 0..2 { p.por(Ret::novo(r.x + 12., r.y + 156. + k as f32 * 40., r.w - 24., 38.), Alvo::Acao(k), Jeito::Acao) } } p
        }
        MenuIni::Launchpad => {
            let mut p = Planta { deitado: true, pagina: true, icone: 72, ..Planta::nova(d.w, d.a, Lado::Tela) }; p.busca = Some(Ret::novo(d.w / 2. - 130., 30., 260., 30.)); p.por(Ret::novo(d.w - 64., 26., 38., 38.), Alvo::Energia, Jeito::Simbolo);
            let l = Ret::novo(0., 84., d.w, d.a - 124.); let casas = !d.busca && d.pasta.is_none() && !d.casas.is_empty(); let quantos = if casas { d.casas.len() } else if em_pastas { d.grupos } else { d.apps }; let qual = |i: usize| { let a = if casas { d.casas[i] } else if em_pastas { Alvo::Grupo(i) } else { Alvo::App(i) }; (a, if matches!(a, Alvo::Grupo(_)) { Jeito::Pasta } else { Jeito::Grade }) }; p.lista = l; let (col, lin) = (7usize, linhas_do_launchpad(l.a)); let m = d.w * 0.09; let (cw, ch) = ((l.w - 2. * m) / col as f32, l.a / lin as f32); 
            // a pasta abre em um quadro no meio, do tamanho do que ha nela, com o nome em cima
            let (l, col, lin, m) = if d.pasta.is_some() { let n = quantos.max(1); let livre = d.a - 200.; let col = ((n as f32 * 1.6).sqrt().ceil() as usize).clamp(3, 7); let lin = n.div_ceil(col).clamp(1, ((livre / ch) as usize).max(1)); let (w, a) = (col as f32 * cw + 56., lin as f32 * ch + 12.); let l = Ret::novo((d.w - w) / 2., 140. + (livre - a).max(0.) / 2., w, a); p.por(Ret::novo(d.w / 2. - 210., l.y - 54., 420., 42.), Alvo::Todos, Jeito::Botao); (l, col, lin, 28.) } else { (l, col, lin, m) }; p.lista = l; let por = col * lin; p.passo = (1, col as i32);
            (p.col, p.por, p.grade) = (col, por, (m, cw, ch)); for i in 0..quantos { let (a, j) = qual(i); if a == Alvo::Nada { continue; } p.casa.push(i); let r = p.vaga(i); p.pecas.push(Peca { r, a, j, rola: true }) }
            p.conteudo = quantos.div_ceil(por).max(1) as f32 * l.w; p
        }
        MenuIni::Spotlight => {
            let n = if d.busca { d.apps } else { 0 }; let h = (n as f32 * 44.).min(352.).min(d.a * 0.6); let mut p = Planta::nova(620., if d.busca { 74. + h.max(44.) } else { 58. }, Lado::Alto); p.busca = Some(Ret::novo(10., 8., 552., 42.)); p.por(Ret::novo(570., 9., 40., 40.), Alvo::Energia, Jeito::Simbolo);
            if d.busca { p.linhas(Ret::novo(8., 64., 604., h.max(44.)), 44., n, Alvo::App) } p
        }
        MenuIni::Bolhas => {
            let a = alto(600.); let mut p = Planta { icone: 48, ..Planta::nova(640., a, Lado::Centro) }; p.busca = Some(Ret::novo(20., 18., 420., 36.)); p.por(Ret::novo(452., 18., 168., 36.), Alvo::Todos, Jeito::Botao);
            if em_pastas { p.grade(Ret::novo(16., 66., 612., a - 66. - 100.), 5, 138., Jeito::Pasta, d.grupos, Alvo::Grupo) } else { p.grade(Ret::novo(16., 66., 612., a - 66. - 100.), 6, 114., Jeito::Bolha, n, f) } for (k, i) in [0, 1, 2, 3, 4, 5].iter().enumerate() { p.por(Ret::novo(92. + (k % 3) as f32 * 153., a - 88. + (k / 3) as f32 * 40., 146., 33.), Alvo::Lugar(*i), Jeito::Lugar) } p.pessoa = Some(Ret::novo(22., a - 80., 56., 56.)); p.por(Ret::novo(560., a - 82., 60., 60.), Alvo::Energia, Jeito::Botao); p
        }
        MenuIni::Lista => { let a = alto(520.); let mut p = Planta::nova(320., a, Lado::Canto); p.busca = Some(Ret::novo(10., 10., 254., 36.)); p.por(Ret::novo(272., 9., 38., 38.), Alvo::Energia, Jeito::Simbolo); p.lista(Ret::novo(8., 56., 304., a - 66.), 36., true, d); p }
        MenuIni::Lumaero | MenuIni::Original => {
            let a = alto(540.); let mut p = Planta::nova(540., a, Lado::Canto); p.lista(Ret::novo(10., 10., 324., a - 70.), 36., true, d); p.busca = Some(Ret::novo(10., a - 50., 324., 38.)); p.pessoa = Some(Ret::novo(409., 19., 58., 58.));
            p.lugares(&[0, 1, 2, 3, 4, 5, 6, 7], 346., 98., 182., ((a - 98. - 58.) / LUGARES as f32).min(40.)); p.por(Ret::novo(346., a - 50., 182., 38.), Alvo::Energia, Jeito::Botao); p
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn toca(a: Ret, b: Ret) -> bool { a.x < b.dir() - 0.1 && b.x < a.dir() - 0.1 && a.y < b.base() - 0.1 && b.y < a.base() - 0.1 }
    /// Em nenhum estilo, tamanho de tela ou situacao algo sai do menu, fica por cima de outra coisa ou deixa de poder ser alcancado.
    #[test] fn tudo_cabe_em_todos_os_menus() {
        let letras = [(0, "#".to_string()), (3, "Jogos".into()), (4, "B".into())];
        for m in MenuIni::TODOS[1..].iter().map(|x| x.0).chain([MenuIni::Busca10, MenuIni::Busca11]) { for (w, a) in [(1366., 736.), (1920., 1048.), (1093., 580.), (2560., 1400.)] { for (busca, todos, grupos, pasta) in [(false, false, 0, None), (true, false, 0, None), (false, true, 0, None), (false, false, 3, None), (false, true, 3, None), (false, true, 0, Some("Jogos"))] { for (apps, fixos, recentes, fiel) in [(140, 14, 0, false), (1, 0, 6, false), (0, 14, 6, false), (60, 40, 3, false), (140, 14, 0, true), (1, 0, 6, true), (0, 14, 6, true), (60, 40, 3, true)] {
            let p = planta(m, &Dados { grupos, pasta, letras: if busca || pasta.is_some() { &[] } else { &letras }, apps, fixos, recentes, busca, todos, fiel, na_barra: fiel, casas: &[], w, a }); let nome = format!("{m:?} {w}x{a} {busca} {todos} {grupos} {pasta:?} {apps} {fixos}"); assert!(p.w <= w && p.a <= a, "{nome}: menu maior que a tela");
            let mut parados: Vec<Ret> = p.pecas.iter().filter(|x| !x.rola).map(|x| x.r).collect(); parados.extend(p.busca); parados.extend(p.pessoa); parados.extend(p.titulos.iter().filter(|t| !t.3).map(|t| t.0)); if p.lista.a > 0. { parados.push(p.lista) }
            for (i, r) in parados.iter().enumerate() { assert!(r.x >= 0. && r.y >= 0. && r.dir() <= p.w + 0.1 && r.base() <= p.a + 0.1 && r.w > 8. && r.a > 8., "{nome}: fora {r:?}"); for q in &parados[i + 1..] { assert!(!toca(*r, *q), "{nome}: {r:?} em cima de {q:?}") } }
            let rolam: Vec<&Peca> = p.pecas.iter().filter(|x| x.rola).collect(); for (i, x) in rolam.iter().enumerate() { for y in &rolam[i + 1..(i + 60).min(rolam.len())] { assert!(!toca(x.r, y.r), "{nome}: {x:?} {y:?}") } }
            for i in p.fila() { let rol = p.mostrar(i, 0.); assert!((0. ..=p.max_rol()).contains(&rol)); let r = p.onde(&p.pecas[i], rol); assert!(!p.pecas[i].rola || (r.x >= p.lista.x - 1. && r.dir() <= p.lista.dir() + 1. && r.y >= p.lista.y - 1. && r.base() <= p.lista.base() + 1.), "{nome}: nao da para ver {:?}: {r:?} em {:?}", p.pecas[i], p.lista); assert_eq!(p.alvo(r.x + r.w / 2., r.y + r.a / 2., rol), Some(i), "{nome}") }
            assert!(m.painel() || p.pecas.iter().any(|x| x.a == Alvo::Energia), "{nome}: sem desligar"); if busca { assert_eq!(p.pecas.iter().filter(|x| matches!(x.a, Alvo::App(_))).count(), apps, "{nome}: falta resultado") }
        } } } }
    }
    /// O botao de pesquisar abre o painel de cada sistema; o Spotlight fica so com os temas da Apple.
    #[test] fn pesquisa_de_cada_sistema() { for (e, _) in Estilo::TODOS { let q = busca_de(e, MenuIni::Original); assert_eq!(q == MenuIni::Spotlight, matches!(e, Estilo::Mac | Estilo::Liquid)); assert_eq!(q == MenuIni::Busca10, matches!(e, Estilo::Win10 | Estilo::Novo10)); assert_eq!(q == MenuIni::Busca11, matches!(e, Estilo::Win11 | Estilo::Novo11)); assert!(q != MenuIni::Original) } assert_eq!(busca_de(Estilo::Win7, MenuIni::Original), MenuIni::Win7) }
    #[test] fn combinar_sempre_vira_um_menu() { for (e, _) in Estilo::TODOS { assert!(MenuIni::Original.no(e) != MenuIni::Original) } assert_eq!(MenuIni::Metro.no(Estilo::Mac), MenuIni::Metro); }
}
