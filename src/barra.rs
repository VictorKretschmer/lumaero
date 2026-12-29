//! Uma barra por monitor: posicoes, animacao e desenho.
use crate::{desenho::{Pincel, Ret}, icones::{self, Icone}, vidro::Vidro, modelo::{App, Modelo, GRD, MED, PEQ}, tema::{AoAbrir, AoClicar, Cena, Config, Cor, Estilo, Tema}};
pub const PISCA: f32 = 5.5; // segundos piscando antes de ficar aceso
const VARRE: f32 = 0.75; // reflexo que atravessa o botao Iniciar
const PULO: f32 = 0.62; // um pulo do Dock
/// O que estava desenhado no quadro anterior, para refazer so o que mudou.
struct Antes { solto: bool, cheia: f32, ini: bool, quentes: Vec<usize>, cel: Vec<Ret>, orbe: Ret, luz: f32, sobre: Alvo, band: f32 }
use std::{collections::HashMap, f32::consts::PI, time::Instant};
use windows::Win32::{Foundation::{HWND, RECT}, Graphics::Direct2D::ID2D1Bitmap, UI::WindowsAndMessaging::*};

pub const ALT: f32 = 32.;
pub const TELA: f32 = 104.; // sobra em cima para os icones crescerem
const Y: f32 = TELA - ALT;
const SISTEMA: f32 = 54.; // internet e volume
const RELOGIO: f32 = 78.;
const ICONE: f32 = 23.; // cada icone de segundo plano
const SETA: f32 = 18.;
const CANTO: f32 = 12.; // barrinha de mostrar a area de trabalho

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Alvo { Nada, Iniciar, Sistema, Relogio, Desktop, App(usize), Bandeja(usize), Seta, Lixo }
/// Normal: tudo em uma barra so. No Mac sao duas: o dock solto embaixo e a barra de menus no topo da tela.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Papel { Normal, Dock, Topo }
const LIXO: f32 = 28.;
const TOPO_REL: f32 = 176.; // "seg. 28 de dez.  12:00" em uma linha

/// Icone sendo levado pelo mouse. So vira arrasto depois de andar um pouco; antes disso e um clique.
struct Leva { id: String, n: usize, x0: f32, pega: f32, andou: bool }

#[derive(Default, Clone)]
pub struct Medidas { pub orbe: Ret, pub cel: Vec<Ret>, pub esc: Vec<f32> }

pub struct Espaco { pub larg: f32, pub fim: f32, pub cel: f32, pub lado: f32 }

/// Onde fica cada coisa. `pres` (0 a 1) e quanto cada icone ja entrou na barra,
/// `luz` a posicao do mouse e `e` (0 a 1) o quanto o mouse ja entrou.
pub fn medir(pres: &[f32], s: &Espaco, luz: f32, e: f32, ampliar: bool, centro: bool) -> Medidas {
    let (fim, lado) = (s.fim, s.lado); let soma: f32 = pres.iter().sum(); let cel = if soma <= 0. { s.cel } else { ((fim - lado - 24.) / (soma * 1.14)).clamp(4., s.cel) };
    let total = lado + soma * cel; let ini = if centro { ((s.larg - total) / 2.).min(fim - total - 8.).max(6.) } else { 6. };
    let mut x = ini + lado; let mut extra = 0.;
    let esc: Vec<f32> = pres.iter().map(|p| {
        let d = (luz - (x + p * cel / 2.)).abs(); x += p * cel; let f = if d < 110. { (1. + (PI * d / 110.).cos()) / 2. } else { 0. };
        let v = 1. + if ampliar { 0.95 } else { 0. } * f * e; extra += (v - 1.) * cel * 0.55 * p; v
    }).collect();
    let mut x = (ini - if centro { extra / 2. } else { 0. }).min(fim - total - extra - 4.).max(4.);
    let orbe = Ret::novo(x, Y, lado, ALT); x += lado;
    let cel = esc.iter().zip(pres).map(|(v, p)| { let w = cel * p * (1. + (v - 1.) * 0.55); let r = Ret::novo(x, Y, w, ALT); x += w; r }).collect();
    Medidas { orbe, cel, esc }
}

/// A barra de verdade de um tema em uma tela em miniatura, para escolher olhando. Devolve w x a pontos em BGRA.
pub fn retrato(base: &Tema, cfg: &Config, m: &Modelo, w: i32, a: i32, s: f32, hora: &(String, String), mac: &(String, String)) -> Option<Vec<u8>> {
    let mut c = cfg.clone(); c.trocar_tema(base); let t = base.ajustado(&c); let dock = t.estilo == Estilo::Mac; let mut px = Vec::with_capacity((w * a * 4) as usize);
    // paisagem lisa: ceu, um morro e a luz do sol
    for y in 0..a { for x in 0..w { let (u, v) = (x as f32 / w as f32, y as f32 / a as f32); let morro = 0.66 + 0.1 * (u * 5.).sin(); let sol = (1. - ((u - 0.78).powi(2) + ((v - 0.2) * 0.4).powi(2)).sqrt() * 2.4).max(0.) * 0.5; let g = if v > morro { let k = (v - morro) * 1.6; [70. - 30. * k, 176. - 70. * k, 104. - 50. * k] } else { [246. - 10. * v, 170. + 70. * v, 62. + 130. * v] }; for q in g { px.push((q + (255. - q) * sol) as u8) } px.push(255) } }
    let enc = c.encaixe.medidas(t.estilo); let e = s * c.escala() * t.estilo.porte(); let papeis: &[Papel] = if dock { &[Papel::Topo, Papel::Dock] } else { &[Papel::Normal] };
    for papel in papeis {
        let topo = *papel == Papel::Topo; let e = if topo { s * 0.875 } else { e }; let chao = if topo { (ALT * e).round() as i32 } else { a - (enc.0 * e).round() as i32 };
        let mut b = Barra::nova(HWND::default(), vec![], RECT { left: 0, top: 0, right: w, bottom: a }, chao, e).ok()?; b.papel = *papel; b.porte = t.estilo.porte(); b.flutua = !dock && c.encaixe == crate::tema::Encaixe::Cheia; b.fase = 3.; b.tipo_iniciar = if topo { crate::maca() } else { c.icone(false, t.estilo) }; if *papel == Papel::Dock { b.lixeira() }
        b.desenhar(m, &t, &c, if topo { mac } else { hora }, true, false); let (fs, r, mut cor) = (b.formas(&t), b.raio(&t) * e, t.receita().cor); if topo { cor.a = cor.a.max(0.5) } let sup = &b.pincel.sup; let img = sup.pixels(); let y0 = chao - sup.a - b.sobe(&t);
        for y in y0.max(0)..(y0 + sup.a).min(a) { for x in 0..w {
            let (fx, fy) = (x as f32 + 0.5, (y - y0) as f32 + 0.5); // quanto do ponto esta dentro do vidro, com os cantos redondos
            let vidro = fs.iter().map(|f| { let (mx, my) = ((f.x + f.w / 2.) * e, (f.y + f.a / 2.) * e); let (dx, dy) = ((fx - mx).abs() - f.w * e / 2. + r, (fy - my).abs() - f.a * e / 2. + r); let d = (dx.max(0.).powi(2) + dy.max(0.).powi(2)).sqrt() + dx.max(dy).min(0.) - r; (0.5 - d).clamp(0., 1.) }).fold(0., f32::max) * cor.a;
            let o = ((y * w + x) * 4) as usize; let i = (((y - y0) * w + x) * 4) as usize; let al = img[i + 3] as f32 / 255.; for (n, q) in [cor.b, cor.g, cor.r].iter().enumerate() { let f = px[o + n] as f32 * (1. - vidro) + q * 255. * vidro; px[o + n] = (img[i + n] as f32 + f * (1. - al)).min(255.) as u8 }
        } }
    }
    Some(px)
}

/// O zoom do Dock: cada icone cresce e empurra os vizinhos, e o ponto debaixo do mouse nao sai do lugar.
/// Devolve as medidas, o Lixo e o tamanho do Launchpad e do Lixo. Com icones demais, todos encolhem juntos.
pub fn medir_dock(pres: &[f32], larg: f32, luz: f32, e: f32, ampliar: bool) -> (Medidas, Ret, f32, f32) {
    const VAO: f32 = 9.; let n = pres.len(); let soma: f32 = pres.iter().sum::<f32>() + 2.; let k = ((larg - VAO - 130.) / (soma * LIXO)).clamp(0.2, 1.);
    let base: Vec<f32> = std::iter::once(1.).chain(pres.iter().copied()).chain([1.]).map(|p| p * LIXO * k).collect(); let total: f32 = base.iter().sum::<f32>() + VAO; let ini = (larg - total) / 2.; let foco = luz.clamp(ini, ini + total);
    let (mut x, mut novo, mut preso) = (ini, 0., None); let mut v = Vec::with_capacity(n + 2);
    for (i, w) in base.iter().enumerate() {
        if i == n + 1 { if preso.is_none() && foco < x + VAO { preso = Some(novo + foco - x) } x += VAO; novo += VAO }
        let d = (luz - (x + w / 2.)).abs(); let f = if ampliar && d < 110. { (1. + (PI * d / 110.).cos()) / 2. } else { 0. }; let z = 1. + 0.95 * f * e;
        if preso.is_none() && foco <= x + w && *w > 0. { preso = Some(novo + (foco - x) * z) } v.push((novo, w * z, z * k)); novo += w * z; x += w
    }
    let desl = (foco - preso.unwrap_or(novo)).min(larg - 4. - novo).max(4.); let r = |i: usize| Ret::novo(v[i].0 + desl, Y, v[i].1, ALT);
    (Medidas { orbe: r(0), cel: (1..=n).map(r).collect(), esc: v[1..=n].iter().map(|q| q.2).collect() }, r(n + 1), v[0].2, v[n + 1].2)
}

pub struct Barra {
    /// So guardam espaco dos outros lados da tela (encaixe em moldura).
    pub lados: Vec<HWND>, pub hwnd: HWND, pub vidros: Vec<Vidro>, pub tipo_iniciar: Icone,
    /// Cada botao acende e apaga no proprio tempo, como no Windows 7.
    pub calores: Vec<f32>,
    leva: Option<Leva>,
    /// Quanto cada icone ainda esta longe do lugar novo; vai a zero deslizando.
    desvio: Vec<f32>,
    /// Janela so da paisagem (bolhas, nuvens, aurora): ela se move sem redesenhar a barra.
    pub cena: HWND, cena_p: Option<Pincel>, bolhas: Vec<ID2D1Bitmap>, nasceu: Instant,
    pub monitor: RECT, pub base: i32, pub e: f32, pub w: f32, pub pincel: Pincel, bmps: HashMap<String, [ID2D1Bitmap; 3]>, orbe: Option<(ID2D1Bitmap, f32, f32)>,
    pub m: Medidas, pub mouse: f32, pub luz: f32, pub entrada: f32, pub fase: f32, pub dentro: bool, pub sobre: Alvo, pub parado: Option<Instant>, pub anima: bool, ultimo: Instant,
    /// Botao Iniciar: quanto esta aceso, a mola do tamanho (posicao, velocidade), quando o mouse chegou e se o menu esta aberto.
    ini: f32, mola: (f32, f32), chegou: Option<Instant>, menu: bool,
    /// Barra solta: ela flutua com a tela livre e, com uma janela encostada, desce e ocupa a largura toda (1 = cheia).
    pub papel: Papel, pub porte: f32, lixo: Ret, pontas: (f32, f32), lixo_img: Option<ID2D1Bitmap>,
    pub flutua: bool, pub encher: bool, cheia: f32, reta: bool,
    /// Medidas exatas do Windows 7.
    fiel: bool,
    clique: Option<(Alvo, Instant, bool, f32)>, segura: Alvo, press: f32, press_em: Alvo, escuro: Option<(String, ID2D1Bitmap)>, antes: Option<Antes>, faixa: Option<(i32, i32)>, forma: Vec<[i32; 4]>, pub oculta: bool, pub arrasto: Option<(Instant, bool)>, pub rastreia: bool,
    /// Largura atual e final da bandeja, quantos icones e se ha a setinha.
    band: f32, band_fim: f32, band_n: usize, seta: bool, tray: HashMap<u64, (ID2D1Bitmap, ID2D1Bitmap)>,
    /// Fundo ja desenhado: (tema, formas, momento da paisagem, imagem).
    fundo: Option<(String, Vec<Ret>, i32, ID2D1Bitmap)>,
}

impl Barra {
    pub fn nova(hwnd: HWND, vidros: Vec<Vidro>, monitor: RECT, base: i32, e: f32) -> windows::core::Result<Barra> {
        let px = monitor.right - monitor.left;
        Ok(Barra {
            ini: 0., mola: (1., 0.), chegou: None, menu: false, papel: Papel::Normal, porte: 1., lixo: Ret::default(), pontas: (1., 1.), lixo_img: None, flutua: false, encher: false, cheia: 0., reta: false, fiel: false, lados: vec![], tipo_iniciar: Icone::Folha, calores: vec![], leva: None, desvio: vec![], cena: HWND::default(), cena_p: None, bolhas: vec![], nasceu: Instant::now(), hwnd, vidros, monitor, base, e, w: px as f32 / e, pincel: Pincel::novo(px, (TELA * e) as i32, e)?, bmps: HashMap::new(), orbe: None, m: Medidas::default(), mouse: 0., luz: 0., entrada: 0., fase: 0., dentro: false, sobre: Alvo::Nada,
            parado: None, anima: false, ultimo: Instant::now(), clique: None, segura: Alvo::Nada, press: 0., press_em: Alvo::Nada, escuro: None, antes: None, faixa: None, forma: vec![], oculta: false, arrasto: None, rastreia: false, band: -1., band_fim: 0., band_n: 0, seta: false, tray: HashMap::new(), fundo: None,
        })
    }
    /// Quanto a barra ainda esta solta da borda da tela: 0 nas retas e nas que ja encostaram.
    fn solta(&self, t: &Tema) -> f32 { if t.estilo.redondo() && self.papel != Papel::Topo { 1. - self.cheia } else { 0. } }
    fn raio(&self, t: &Tema) -> f32 { let r = if self.papel == Papel::Dock { 10.5 } else { 8. }; r * self.solta(t) }
    fn sobe(&self, t: &Tema) -> i32 { if self.flutua { (4. * self.solta(t) * self.e).round() as i32 } else { 0 } }
    /// Topo da barra na tela.
    /// De baixo para cima.
    pub fn janelas(&self) -> Vec<HWND> { self.vidros.iter().map(|v| v.hwnd).chain([self.cena, self.hwnd]).filter(|h| !h.is_invalid()).collect() }
    pub fn levantar(&self) { for h in self.janelas() { crate::win::por_cima(h) } }
    pub fn topo(&self, t: &Tema) -> i32 { self.base - (ALT * self.e).round() as i32 - self.sobe(t) }
    fn margem(&self, t: &Tema) -> f32 { self.solta(t) * match t.estilo { s if s.capsula() => 12., Estilo::Frutiger | Estilo::Novo7 => 14., _ => 0. } }
    /// Inicio da parte direita: internet e volume, relogio, barrinha.
    fn fim(&self, t: &Tema) -> f32 { match self.papel { Papel::Dock => return self.w - 8., Papel::Topo => return self.w - SISTEMA - TOPO_REL - 8. - self.band.max(0.), _ => {} } self.w - SISTEMA - RELOGIO - CANTO - self.margem(t) - self.band.max(0.) }
    /// (botao, Iniciar, bola). No 7 de verdade, com a barra de 40 pixels: 62, 54 e 32.
    fn medidas(&self, t: &Tema) -> (f32, f32, f32) { if self.papel == Papel::Topo { (40., 34., 17.) } else if self.papel == Papel::Dock { (28., 30., 24.) } else if self.fiel { (49.6, 43.2, 25.6) } else { t.estilo.medidas() } }
    pub fn medir(&mut self, m: &Modelo, t: &Tema, c: &Config) {
        self.calores.resize(m.apps.len(), 0.); self.desvio.resize(m.apps.len(), 0.); if let Some(l) = &mut self.leva { if let Some(n) = m.apps.iter().position(|a| a.id == l.id) { l.n = n } else { self.leva = None } } (self.band_n, self.seta) = (m.band.len(), m.seta); self.band_fim = self.band_n as f32 * ICONE + if m.seta { SETA } else { 0. }; if self.band < 0. { self.band = self.band_fim }
        self.fiel = c.fiel(t); let (cel, lado, _) = self.medidas(t); let lado = if self.tipo_iniciar.largo() { 106. } else { lado }; let pres: Vec<f32> = m.apps.iter().map(|a| a.presenca() * if c.etiquetas && !a.janelas.is_empty() { 1. + 112. / cel } else { 1. }).collect();
        if self.papel == Papel::Topo { self.m = Medidas { orbe: Ret::novo(8., Y, lado, ALT), cel: vec![], esc: vec![] }; return; }
        if self.papel == Papel::Dock { let (m, l, a, z) = medir_dock(&pres, self.w, self.luz, self.entrada, c.ampliar.unwrap_or(true)); (self.m, self.lixo, self.pontas) = (m, l, (a, z)); return; }
        self.m = medir(&pres, &Espaco { larg: self.w, fim: self.fim(t), cel, lado }, self.luz, self.entrada, c.ampliar.unwrap_or(t.estilo.ampliar()), c.centralizado.unwrap_or(t.estilo.centro()));
    }

    pub fn alvo(&self, x: f32, t: &Tema) -> Alvo {
        if self.papel == Papel::Dock { return if self.lixo.tem(x, Y) { Alvo::Lixo } else if self.m.orbe.tem(x, Y) { Alvo::Iniciar } else { self.m.cel.iter().position(|c| c.tem(x, Y)).map_or(Alvo::Nada, Alvo::App) }; }
        let r = self.fim(t) + self.band; if self.papel == Papel::Topo && x >= r + SISTEMA { return Alvo::Relogio; }
        if x < r && x >= r - self.band { let i = ((r - x) / ICONE).ceil() as usize; return if i <= self.band_n { Alvo::Bandeja(self.band_n - i.max(1)) } else if self.seta { Alvo::Seta } else { Alvo::Nada }; }
        if x >= r + SISTEMA + RELOGIO { return Alvo::Desktop; } if x >= r + SISTEMA { return Alvo::Relogio; } if x >= r { return Alvo::Sistema; }
        if self.m.orbe.tem(x, Y) { return Alvo::Iniciar; }
        self.m.cel.iter().position(|c| c.tem(x, Y)).map_or(Alvo::Nada, Alvo::App)
    }

    // ---------- mudar os icones de lugar ----------
    /// Onde o icone aparece agora: na mao do mouse, deslizando ou no lugar.
    fn lugar(&self, i: usize) -> Ret {
        let c = self.m.cel[i]; if let Some(l) = self.leva.as_ref().filter(|l| l.andou && l.n == i) { let (a, z) = (self.m.cel[0].x, self.m.cel[self.m.cel.len() - 1].dir() - c.w); return Ret { x: (self.mouse - l.pega * c.w).min(z).max(a), ..c }; }
        Ret { x: c.x + self.desvio.get(i).copied().unwrap_or(0.), ..c }
    }
    pub fn pegar(&mut self, x: f32, apps: &[App]) -> bool { if let Alvo::App(n) = self.segura { if let (Some(a), Some(c)) = (apps.get(n), self.m.cel.get(n)) { self.leva = Some(Leva { id: a.id.clone(), n, x0: x, pega: ((x - c.x) / c.w.max(1.)).clamp(0., 1.), andou: false }); return true } } false }
    pub fn levando(&self) -> bool { self.leva.as_ref().is_some_and(|l| l.andou) }
    /// O mouse andou com o botao apertado. Devolve as trocas de lugar feitas, para a outra barra acompanhar.
    pub fn levar(&mut self, x: f32, apps: &mut [App]) -> Vec<(usize, usize)> {
        let mut trocas = vec![]; let Some(l) = &mut self.leva else { return trocas }; if !l.andou { if (x - l.x0).abs() < 6. { return trocas; } l.andou = true; self.segura = Alvo::Nada; self.clique = None; self.parado = None }
        let mut n = l.n; if n >= apps.len() || self.m.cel.len() != apps.len() { return trocas; } self.mouse = x; self.dentro = true; let r = self.lugar(n); let meio = r.x + r.w / 2.; let c = |i: usize| self.m.cel[i].x + self.m.cel[i].w / 2.;
        // troca depois de 60% do caminho: assim chega ate as pontas e nao fica indo e voltando na divisa
        let passa = |n: usize, v: usize| (meio - c(n)) / (c(v) - c(n)) > 0.6; let mut v = n; while v + 1 < apps.len() && passa(v, v + 1) { v += 1 } while v > 0 && passa(v, v - 1) { v -= 1 }
        let fim = v; while n != fim {
            let v = if fim > n { n + 1 } else { n - 1 };
            apps.swap(n, v); self.trocar(n, v); self.desvio[n] += self.m.cel[v].x - self.m.cel[n].x; trocas.push((n, v)); n = v
        }
        if let Some(l) = &mut self.leva { l.n = n } (self.sobre, self.press_em) = (Alvo::App(n), Alvo::App(n)); self.acordar(); trocas
    }
    pub fn trocar(&mut self, a: usize, b: usize) { if a.max(b) < self.calores.len().min(self.desvio.len()) { self.calores.swap(a, b); self.desvio.swap(a, b) } }
    /// Largou: o icone desliza ate o lugar. true = era mesmo um arrasto, e nao um clique.
    pub fn pousar_icone(&mut self) -> bool { let n = self.leva.as_ref().map(|l| l.n).filter(|n| self.levando() && *n < self.m.cel.len()); if let Some(n) = n { self.desvio[n] = self.lugar(n).x - self.m.cel[n].x } self.leva = None; self.acordar(); n.is_some() }
    fn mexido(&self) -> bool { self.levando() || self.desvio.iter().any(|d| *d != 0.) }

    // ---------- animacao ----------
    pub fn acordar(&mut self) { if !self.anima { self.anima = true; self.ultimo = Instant::now(); unsafe { SetTimer(Some(self.hwnd), 1, 15, None); } } }
    pub fn dormir(&mut self) { self.anima = false; unsafe { let _ = KillTimer(Some(self.hwnd), 1); } }
    pub fn clicar(&mut self, a: Alvo, abriu: bool) { self.clique = Some((a, Instant::now(), abriu, if abriu { 1.2 } else { 0.7 })); self.acordar() }
    pub fn apertar(&mut self, a: Alvo) { (self.segura, self.press_em, self.press) = (a, a, self.press.max(0.35)); self.clicar(a, false) }
    pub fn largar(&mut self) { self.segura = Alvo::Nada; self.acordar() }
    /// No Mac o icone pula ate a janela aparecer.
    pub fn pular_ate_abrir(&mut self) { if let Some(c) = &mut self.clique { c.3 = PULO * 16. } }
    pub fn pulando(&self) -> Option<usize> { self.clique.and_then(|c| if let (Alvo::App(n), true) = (c.0, c.3 >= PULO * 16.) { Some(n) } else { None }) }
    pub fn pousar(&mut self) { if let Some(c) = &mut self.clique { c.3 = (c.1.elapsed().as_secs_f32() / PULO).ceil().max(1.) * PULO } }
    pub fn mexer(&mut self, x: f32, t: &Tema) -> bool {
        if !self.dentro { self.dentro = true; if self.entrada < 0.05 { self.luz = x } }
        self.mouse = x; let a = self.alvo(x, t); let mudou = a != self.sobre; if mudou && a == Alvo::Iniciar { self.chegou = Some(Instant::now()) } self.sobre = a; self.acordar(); mudou
    }
    pub fn sair(&mut self) { self.dentro = false; self.segura = Alvo::Nada; self.arrasto = None; self.parado = None; self.acordar() }

    /// Um quadro. Devolve false quando nao ha mais nada se movendo.
    pub fn passo(&mut self, espera: bool) -> bool {
        let dt = self.ultimo.elapsed().as_secs_f32().min(0.05); self.ultimo = Instant::now(); self.fase += dt;
        let meta = if self.dentro { 1. } else { 0. }; self.entrada += (meta - self.entrada) * (1. - (-dt * 14.).exp()); self.luz += (self.mouse - self.luz) * (1. - (-dt * 20.).exp());
        if self.clique.is_some_and(|c| c.1.elapsed().as_secs_f32() > c.3) { self.clique = None }
        let mp = if self.segura != Alvo::Nada && self.segura == self.sobre { 1. } else { 0. }; self.press += (mp - self.press) * (1. - (-dt * if mp > 0. { 30. } else { 14. }).exp());
        let mut aceso = false; for i in 0..self.calores.len() { let alvo = if self.dentro && self.sobre == Alvo::App(i) { 1. } else { 0. }; let c = &mut self.calores[i]; *c += (alvo - *c) * (1. - (-dt * if alvo > 0. { 16. } else { 6.5 }).exp()); if (alvo - *c).abs() > 0.01 { aceso = true } else { *c = alvo } }
        self.band += (self.band_fim - self.band) * (1. - (-dt * 16.).exp()); let abre = (self.band_fim - self.band).abs() > 0.4; if !abre { self.band = self.band_fim }
        let mut desliza = false; for d in &mut self.desvio { *d *= (-dt * 15.).exp(); if d.abs() < 0.4 { *d = 0. } else { desliza = true } }
        self.menu = crate::inicio::aberto_em(&self.monitor); let em_cima = self.dentro && self.sobre == Alvo::Iniciar; let quer = if em_cima || self.menu { 1. } else { 0. }; self.ini += (quer - self.ini) * (1. - (-dt * if quer > self.ini { 13. } else { 5.5 }).exp()); if (quer - self.ini).abs() < 0.006 { self.ini = quer }
        let alvo = 1. + if em_cima { 0.09 } else { 0. } - if self.press_em == Alvo::Iniciar { 0.2 * self.press } else { 0. }; for _ in 0..4 { let h = dt / 4.; self.mola.1 += ((alvo - self.mola.0) * 420. - self.mola.1 * 15.) * h; self.mola.0 += self.mola.1 * h }
        let quieta = (alvo - self.mola.0).abs() < 0.002 && self.mola.1.abs() < 0.03; if quieta { self.mola = (alvo, 0.) } if self.chegou.is_some_and(|c| c.elapsed().as_secs_f32() > VARRE) { self.chegou = None }
        let ch = if self.encher && self.flutua { 1. } else { 0. }; self.cheia += (ch - self.cheia) * (1. - (-dt * 13.).exp()); if (ch - self.cheia).abs() < 0.006 { self.cheia = ch }
        let move_se = self.cheia != ch || self.ini != quer || !quieta || self.chegou.is_some() || abre || desliza || aceso || (mp - self.press).abs() > 0.01 || self.clique.is_some() || espera || (meta - self.entrada).abs() > 0.004 || (self.mouse - self.luz).abs() > 0.3;
        if !move_se { self.press = mp; self.entrada = meta; self.luz = self.mouse; if !self.dentro { self.sobre = Alvo::Nada } } move_se
    }

    // ---------- vidro ----------
    fn formas(&self, t: &Tema) -> Vec<Ret> {
        let k = self.solta(t); let a = ALT - 3. * k; if !t.estilo.redondo() || k < 0.001 { return vec![Ret::novo(0., Y, self.w, ALT)]; }
        if !t.estilo.capsula() { return vec![Ret::novo(5. * k, Y, self.w - 10. * k, a)]; }
        if self.papel == Papel::Dock { let x = self.m.orbe.x - 2.; return vec![Ret::novo(x, Y, self.lixo.dir() + 2. - x, a)]; }
        // as duas capsulas crescem ate se encontrar no meio
        let fim = self.m.cel.last().unwrap_or(&self.m.orbe).dir() + 7.; let (x, r) = (self.m.orbe.x - 5., self.fim(t) - 4.); let meio = (fim + r) / 2.; let v = |a: f32, b: f32| a + (b - a) * self.cheia; let (x0, x1, r0, r1) = (v(x, 0.), v(fim, meio), v(r, meio), v(self.w - 4., self.w));
        vec![Ret::novo(x0, Y, x1 - x0, a), Ret::novo(r0, Y, r1 - r0, a)]
    }
    pub fn aplicar_tema(&mut self, t: &Tema) {
        let mut r = t.receita(); if self.papel == Papel::Topo { r.cor.a = r.cor.a.max(0.5) } let red = t.estilo.redondo() && !self.reta && self.papel != Papel::Topo; for v in &self.vidros { v.ajustar(r, red); v.curvar(if self.papel == Papel::Dock { self.raio(t) * self.e } else { 0. }) } self.fundo = None; self.forma.clear(); if self.cena.is_invalid() { return; }
        unsafe { if t.cena == Cena::Nenhuma { let _ = KillTimer(Some(self.hwnd), CENA); let _ = ShowWindow(self.cena, SW_HIDE); self.cena_p = None; self.bolhas.clear() } else { SetTimer(Some(self.hwnd), CENA, 66, None); self.pintar_cena(t) } }
    }
    /// A paisagem anda sempre, com ou sem o mouse na barra.
    pub fn pintar_cena(&mut self, t: &Tema) {
        if self.oculta || self.cena.is_invalid() || t.cena == Cena::Nenhuma { return; } let alt = (ALT * self.e).round() as i32;
        if self.cena_p.is_none() { self.cena_p = Pincel::novo(self.pincel.sup.w, alt, self.e).ok(); self.bolhas = self.cena_p.as_ref().map(|p| self.carimbos(p)).unwrap_or_default() }
        let Some(p) = &self.cena_p else { return }; let q = self.nasceu.elapsed().as_secs_f32() + 40.; p.comecar();
        for f in self.formas(t) { let f = Ret { y: 0., ..f }; p.dentro(f, self.raio(t), || cena(p, f, t, q, &self.bolhas, self.e)) }
        p.terminar(); p.sup.mostrar(self.cena, self.monitor.left, self.base - alt - self.sobe(t), None); unsafe { if !IsWindowVisible(self.cena).as_bool() { let _ = ShowWindow(self.cena, SW_SHOWNOACTIVATE); } }
    }
    #[cfg(test)] pub fn cena_pixels(&self) -> Vec<u8> { self.cena_p.as_ref().unwrap().sup.pixels().to_vec() }
    /// Cada tamanho de bolha desenhado uma vez so; depois e copiar.
    fn carimbos(&self, p: &Pincel) -> Vec<ID2D1Bitmap> {
        let t = (BOLHA * self.e).ceil() as i32; (0..11).filter_map(|i| { let d = Pincel::novo(t, t, self.e).ok()?; d.comecar(); bolha(&d, BOLHA / 2., BOLHA / 2., raio_bolha(i)); d.terminar(); p.bitmap(d.sup.pixels(), t as u32, t as u32) }).collect()
    }
    fn posicionar(&mut self, t: &Tema) {
        let topo = self.base - self.pincel.sup.a - self.sobe(t); let q = |v: f32| (v * self.e).round() as i32; let f = self.formas(t); let id: Vec<[i32; 4]> = f.iter().map(|r| [q(r.x), topo + q(r.y), q(r.w), q(r.a)]).collect(); if id == self.forma { return; }
        // o Windows arredonda a janela do vidro: perto da borda ela fica reta
        let reta = self.cheia > 0.5; if reta != self.reta { self.reta = reta; for v in &self.vidros { crate::win::cantos(v.hwnd, t.estilo.redondo() && !reta) } }
        for (i, v) in self.vidros.iter().enumerate() { if let Some([x, y, w, a]) = id.get(i) { let x = self.monitor.left + x; v.mover(RECT { left: x, top: *y, right: x + w, bottom: y + a }) } else { v.esconder() } }
        self.forma = id;
    }
    pub fn esconder(&mut self, sim: bool) {
        self.oculta = sim; self.forma.clear();
        unsafe { if sim { for v in &self.vidros { v.esconder() } for j in [self.hwnd, self.cena] { let _ = ShowWindow(j, SW_HIDE); } } else { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); } }
    }
    pub fn icone_iniciar(&mut self, i: &Option<(Vec<u8>, u32, u32)>) { self.orbe = i.as_ref().and_then(|(p, w, a)| self.pincel.bitmap(p, *w, *a).map(|b| (b, *w as f32, *a as f32))) }

    // ---------- desenho ----------
    pub fn pintar(&mut self, m: &Modelo, t: &Tema, c: &Config, hora: &(String, String), previa: bool, parte: bool) {
        if self.oculta { return; }
        self.desenhar(m, t, c, hora, previa, parte); self.posicionar(t); self.pincel.sup.mostrar(self.hwnd, self.monitor.left, self.base - self.pincel.sup.a - self.sobe(t), self.faixa);
    }

    /// Faixa (em pixels) que cobre tudo o que pode ter mudado desde o quadro anterior; None = refazer tudo.
    fn mudou_onde(&self) -> Option<(i32, i32)> {
        let a = self.antes.as_ref()?; let meio = |a: &Alvo| matches!(a, Alvo::Nada | Alvo::App(_) | Alvo::Iniciar); if a.cheia != self.cheia || !meio(&a.sobre) || !meio(&self.sobre) || a.band != self.band || self.arrasto.is_some() || a.solto || self.mexido() { return None; }
        let (mut x0, mut x1) = (a.luz.min(self.luz) - 210., a.luz.max(self.luz) + 210.); let mut junta = |r: Ret, f: f32| { x0 = x0.min(r.x - f); x1 = x1.max(r.dir() + f) };
        if a.cel != self.m.cel || a.orbe != self.m.orbe { for (o, c) in [(a.orbe, &a.cel), (self.m.orbe, &self.m.cel)] { junta(o, 40.); if let Some(u) = c.last() { junta(*u, 110.) } } }
        for (al, f) in [(a.sobre, 200.), (self.sobre, 200.), (self.press_em, 70.), (self.clique.map_or(Alvo::Nada, |c| c.0), 70.)] { match al { Alvo::App(n) => for c in [&a.cel, &self.m.cel] { if let Some(r) = c.get(n) { junta(*r, f) } }, Alvo::Iniciar => junta(self.m.orbe, 70.), _ => {} } }
        if a.ini || self.ini_vivo() { junta(self.m.orbe, 70.) }
        for n in a.quentes.iter().copied().chain(self.quentes()) { for c in [&a.cel, &self.m.cel] { if let Some(r) = c.get(n) { junta(*r, 70.) } } }
        let q = |v: f32| (v * self.e) as i32; let (x0, x1) = ((q(x0).max(0) / 64) * 64, ((q(x1) / 64 + 1) * 64).min(self.pincel.sup.w)); (x1 > x0).then_some((x0, x1))
    }
    fn ini_vivo(&self) -> bool { self.ini > 0. || self.mola.0 != 1. || self.chegou.is_some() }
    fn quentes(&self) -> Vec<usize> { (0..self.calores.len()).filter(|i| self.calores[*i] > 0.) .collect() }
    pub fn desenhar(&mut self, m: &Modelo, t: &Tema, c: &Config, hora: &(String, String), previa: bool, parte: bool) {
        self.medir(m, t, c); self.bmps.retain(|k, _| m.apps.iter().any(|a| a.id == *k));
        for a in &m.apps { if !self.bmps.contains_key(&a.id) { let b = |px: &[u8], t: i32| self.pincel.bitmap(px, t as u32, t as u32); if let (Some(p), Some(q), Some(g)) = (b(&a.p, PEQ), b(&a.m, MED), b(&a.g, GRD)) { self.bmps.insert(a.id.clone(), [p, q, g]); } } }
        self.tray.retain(|k, _| m.band.iter().any(|i| i.chave == *k));
        for i in &m.band { if !self.tray.contains_key(&i.chave) { if let (Some(p), Some(g)) = (self.pincel.bitmap(&i.p, 16, 16), self.pincel.bitmap(&i.g, 32, 32)) { self.tray.insert(i.chave, (p, g)); } } }
        // no Mac o icone escurece enquanto o botao esta apertado
        if let (Alvo::App(n), true) = (self.press_em, self.press > 0.01 && c.ao_clicar.no(t.estilo) == AoClicar::Mac) { if let Some(a) = m.apps.get(n) { if self.escuro.as_ref().is_none_or(|x| x.0 != a.id) { let mut px = a.g.clone(); for q in px.chunks_exact_mut(4) { q[..3].fill(0) } self.escuro = self.pincel.bitmap(&px, GRD as u32, GRD as u32).map(|b| (a.id.clone(), b)) } } }
        let fs = self.formas(t); let quando = if t.cena == Cena::Nenhuma || !self.cena.is_invalid() { 0 } else { (self.fase * 15.) as i32 }; let direto = t.estilo.capsula(); let velho = !direto && !self.fundo.as_ref().is_some_and(|(n, f, q, _)| *n == t.nome && *f == fs && *q == quando);
        self.faixa = if parte && !velho { self.mudou_onde() } else { None }; let p = &self.pincel; let (e, w) = (self.entrada, self.w); let b = |a: f32| Cor::BRANCO.com(a); if let Some((x0, x1)) = self.faixa { p.comecar_em(x0, x1) } else { p.comecar() }
        self.antes = Some(Antes { solto: self.mexido(), cheia: self.cheia, ini: self.ini_vivo(), quentes: self.quentes(), cel: self.m.cel.clone(), orbe: self.m.orbe, luz: self.luz, sobre: self.sobre, band: self.band });
        if velho { let img = p.folha(|| for f in &fs { self.corpo(*f, t) }); self.fundo = img.map(|i| (t.nome.clone(), fs.clone(), quando, i)) }
        let p = &self.pincel;
        for f in &fs {
            p.cheio(*f, self.raio(t), Cor::PRETO.com(0.008), Cor::PRETO.com(0.008)); // recebe o mouse mesmo com o vidro todo transparente
            let (x0, x1) = (f.x.floor(), f.dir().ceil()); if direto { let r = Ret::novo(f.x - 4., f.y - 4., f.w + 8., f.a + 8.); p.camada(r, t.corpo, || self.corpo(*f, t)) } else if let Some((_, _, _, img)) = &self.fundo { let r = Ret::novo(x0, Y - 1., x1 - x0, ALT + 1.); p.recorte(img, r, t.corpo) }
            if e > 0.01 { p.dentro(*f, self.raio(t), || if t.estilo == Estilo::Neon { p.halo(self.luz, f.y, 260., 14., t.luz, 0.9 * e) } else if !matches!(t.estilo, Estilo::Mac | Estilo::Win7 | Estilo::Vista) { p.halo(self.luz, f.base(), 190., 40., t.luz, 0.55 * e); p.halo(self.luz, f.y, 90., 11., Cor::BRANCO, 0.6 * e) }) }
        }
        let ve = |x0: f32, x1: f32| self.faixa.is_none_or(|(a, b)| x1 * self.e > a as f32 && x0 * self.e < b as f32);
        if ve(self.m.orbe.x - 40., self.m.orbe.dir() + 40.) { self.iniciar(t, c) } let mao = self.leva.as_ref().filter(|l| l.andou).map(|l| l.n); // o icone levado passa por cima dos outros
        for i in (0..m.apps.len().min(self.m.cel.len())).filter(|i| Some(*i) != mao).chain(mao) { let r = self.lugar(i); if ve(r.x - 70., r.dir() + 70.) { self.botao(&m.apps[i], i, m.ativa, t, c) } }

        if self.papel == Papel::Dock {
            let z = self.lixo; let x = z.x - 4.5; p.linha(x, Y + 5., x, Y + ALT - 8., t.texto.com(0.3), 0.7);
            let s = 23. * self.pontas.1; let r = Ret::novo(z.x + (z.w - s) / 2., Y + ALT - 6.4 - s, s, s); if let Some(i) = &self.lixo_img { p.imagem(i, r, 1.) }
            if self.sobre == Alvo::Lixo && e > 0.3 { self.nome_em_cima("Lixeira", z.x + z.w / 2., r.y, e, t) }
            if self.sobre == Alvo::Iniciar && e > 0.3 { self.nome_em_cima("Launchpad", self.m.orbe.x + self.m.orbe.w / 2., Y + ALT - 6.4 - 23. * self.pontas.0, e, t) }
        }
        if self.papel == Papel::Topo {
            let s = m.apps.iter().find(|a| a.janelas.contains(&m.ativa)).map_or("Área de Trabalho", |a| a.nome.as_str()); p.texto(s, Ret::novo(self.m.orbe.dir() + 6., Y, 420., ALT), 15., true, false, t.texto);
            p.texto(&hora.1, Ret::novo(self.w - TOPO_REL - 8., Y, TOPO_REL, ALT), 14.5, false, true, t.texto)
        }
        let ini = self.fim(t); let r = ini + self.band; let topo = self.papel == Papel::Topo; if self.papel != Papel::Dock && ve(ini - 4., self.w) { let k = |a: Alvo| if self.sobre == a { e } else { 0. }; let baixo = -1.5 * self.solta(t);
        for (a, x, larg) in [(Alvo::Sistema, r, SISTEMA), (Alvo::Relogio, r + SISTEMA, if topo { TOPO_REL } else { RELOGIO })] { p.cheio(Ret::novo(x + 2., Y + 3. + baixo, larg - 4., ALT - 6.), 4., b(0.32 * k(a)), b(0.1 * k(a))) }
        p.dentro(Ret::novo(ini, Y - 4., self.band, ALT + 4.), 0., || {
            if m.seta { let a = Alvo::Seta; p.cheio(Ret::novo(ini, Y + 3. + baixo, SETA - 1., ALT - 6.), 4., b(0.32 * k(a)), b(0.1 * k(a))); p.simbolo(if m.aberta { "\u{E76C}" } else { "\u{E76B}" }, Ret::novo(ini, Y + baixo, SETA - 1., ALT), t.texto) }
            for (i, ic) in m.band.iter().enumerate() {
                let x = r - (m.band.len() - i) as f32 * ICONE; let q = k(Alvo::Bandeja(i)); p.halo(x + ICONE / 2., Y + ALT / 2. + baixo, 15., 15., t.luz, 0.9 * q); let s = if topo { 16. / self.e } else { 16. + 3. * q };
                if let Some((peq, grd)) = self.tray.get(&ic.chave) { p.imagem(if s * self.e <= 16.5 { peq } else { grd }, Ret::novo((x + (ICONE - s) / 2.).round(), (Y + (ALT - s) / 2. + baixo).round(), s, s), 1.) }
            }
        });
        p.simbolo("\u{E701}", Ret::novo(r + 4., Y + baixo, 23., ALT), t.texto); p.simbolo("\u{E767}", Ret::novo(r + 27., Y + baixo, 23., ALT), t.texto);
        if !topo { p.relogio(Ret::novo(r + SISTEMA, Y + baixo, RELOGIO, ALT), &hora.0, &hora.1, t.texto);
        let mg = 2. + 5. * self.solta(t); let d = Ret::novo(r + SISTEMA + RELOGIO + 1., Y + mg + baixo, CANTO - 2., ALT - mg * 2.); let kd = k(Alvo::Desktop);
        if matches!(t.estilo, Estilo::Win7 | Estilo::Vista) {
            // no 7 a barrinha vai ate o canto da tela, com um chanfro de vidro
            let d = Ret::novo(d.x - 2., Y + 1.5, self.w - d.x + 2., ALT - 1.5); p.cheio(Ret { a: d.a * 0.48, ..d }, 0., b(0.3 + 0.4 * kd), b(0.1 + 0.2 * kd)); p.cheio(Ret { y: d.y + d.a * 0.48, a: d.a * 0.52, ..d }, 0., b(0.02 + 0.1 * kd), t.luz.com(0.12 + 0.6 * kd)); p.linha(d.x + 0.5, d.y, d.x + 0.5, d.base(), Cor::PRETO.com(0.6), 1.); p.linha(d.x + 1.5, d.y, d.x + 1.5, d.base(), b(0.55), 1.)
        } else { p.cheio(d, 1.5, b(0.35 + 0.5 * kd), b(0.1 + 0.25 * kd)); p.borda(d, 1.5, b(0.47), b(0.47), 1.) } } }

        if let Alvo::App(i) = self.sobre { if let Some(a) = m.apps.get(i) { let arr = self.arrasto.is_some(); if !previa && e > 0.3 && (arr || a.janelas.is_empty() || self.papel == Papel::Dock) {
            let s = if arr && a.aceita_arquivo() { format!("Abrir com {}", a.nome) } else { a.nome.clone() }; if self.papel == Papel::Dock { self.nome_em_cima(&s, self.lugar(i).x + self.m.cel[i].w / 2., Y + ALT - 6.4 - 23. * self.m.esc[i], e, t) } else { p.etiqueta(&s, self.lugar(i).x + self.m.cel[i].w / 2., 14., w, e) }
        } } }
        if let (Alvo::Bandeja(i), true) = (self.sobre, e > 0.3 && !topo) { if let Some(ic) = m.band.get(i).filter(|i| !i.dica.is_empty()) { p.etiqueta(ic.dica.lines().next().unwrap_or(""), r - (m.band.len() - i) as f32 * ICONE + ICONE / 2., 44., w, e) } }
        p.terminar();
    }

    /// Nome do app acima do icone crescido, no tamanho normal do texto.
fn nome_em_cima(&self, s: &str, cx: f32, topo: f32, e: f32, t: &Tema) {
        // o balao do Dock: liso, com uma pontinha para o icone
        let p = &self.pincel; let k = 1. / self.porte; let y = topo - 3.; let claro = t.texto.r < 0.5; let f = if claro { Cor { r: 0.96, g: 0.96, b: 0.97, a: 0.94 * e } } else { Cor { r: 0.2, g: 0.2, b: 0.22, a: 0.94 * e } };
        let w = (p.largura(s) * 1.1 + 22.) * k; let r = Ret::novo((cx - w / 2.).clamp(4., self.w - w - 4.), y - 29. * k, w, 24. * k); p.cheio(r, 6. * k, f, f); p.poligono(&[(cx - 6. * k, r.base()), (cx + 6. * k, r.base()), (cx, r.base() + 6. * k)], f, f); p.texto(s, r, 13. * k, false, true, t.texto.com(e))
    }
    pub fn lixeira(&mut self) { self.lixo_img = crate::win::icone("shell:RecycleBinFolder", GRD).and_then(|px| self.pincel.bitmap(&px, GRD as u32, GRD as u32)) }
    /// O material da barra em cada estilo.
    fn corpo(&self, f: Ret, t: &Tema) {
        let p = &self.pincel; let (b, n) = (|a: f32| Cor::BRANCO.com(a), |a: f32| Cor::PRETO.com(a)); let raio = self.raio(t); let (meio, g) = (f.y + f.a * 0.46, t.brilho);
        p.cheio(f, raio, n(0.008), n(0.008)); // quase invisivel, mas recebe o mouse
        p.dentro(f, raio, || {
            if self.cena.is_invalid() { cena(p, f, t, self.fase, &[], self.e) }
            match t.estilo {
                Estilo::Win7 => {
                    // vidro quase liso: um brilho fraco em cima, que some antes do meio, e poucos reflexos largos
                    p.cheio(Ret::novo(f.x, f.y, f.w, f.a * 0.5), 0., b(g * 0.62), b(g * 0.12)); p.cheio(Ret::novo(f.x, f.y + f.a * 0.5, f.w, f.a * 0.5), 0., b(0.), b(g * 0.1));
                    for (x, l, a) in [(0.16, 90., 0.07), (0.2, 26., 0.06), (0.52, 130., 0.05), (0.8, 70., 0.07), (0.83, 20., 0.05)] { let x = f.x + f.w * x; p.linha(x + 24., f.y, x - 24., f.base(), b(a), l) }
                }
                Estilo::Novo7 => {
                    // o vidro do 7 com mais corpo: brilho curvo em cima, faixas de luz e um clarao azul no chao
                    p.cheio(f, 0., b(g * 0.34), b(g * 0.06)); p.halo(f.x + f.w * 0.5, f.y - 14., f.w * 0.62, 32., Cor::BRANCO, g * 0.75); p.cheio(Ret::novo(f.x, f.base() - 11., f.w, 11.), 0., t.luz.com(0.), t.luz.com(0.32));
                    for (x, l, a) in [(0.1, 60., 0.09), (0.135, 16., 0.1), (0.42, 150., 0.06), (0.71, 46., 0.1), (0.745, 12., 0.1), (0.92, 80., 0.06)] { let x = f.x + f.w * x; p.linha(x + 20., f.y, x - 20., f.base(), b(a), l) }
                }
                Estilo::Vista => { p.cheio(Ret::novo(f.x, f.y, f.w, f.a * 0.46), 0., b(g), b(g * 0.3)); p.cheio(Ret::novo(f.x, meio, f.w, f.a * 0.54), 0., n(0.62), n(0.3)); p.halo(f.x + f.w * 0.5, f.base() + 4., f.w * 0.55, 16., t.luz, 0.35) }
                Estilo::Frutiger => {
                    p.cheio(Ret::novo(f.x, f.base() - 9., f.w, 9.), 0., b(0.), b(g * 0.5));
                    p.cheio(Ret::novo(f.x + 3., f.y + 1.5, f.w - 6., f.a * 0.44), 6., b(g), b(g * 0.12)); // gel
                }
                Estilo::Liquid => {
                    p.cheio(f, 0., b(g * 0.5), b(g * 0.08));
                    for i in 0..4 { let c = b((34 - i * 7) as f32 / 255.); p.borda(f, raio, c, c, (2 + i * 3) as f32) }
                    let (c1, c2) = (Cor { r: 0.35, g: 0.92, b: 1., a: 0.4 }, Cor { r: 1., g: 0.47, b: 0.82, a: 0.34 }); p.borda(Ret { x: f.x - 1.2, y: f.y + 0.8, ..f }, raio, c1, c1, 1.6); p.borda(Ret { x: f.x + 1.2, y: f.y - 0.8, ..f }, raio, c2, c2, 1.6);
                }
                Estilo::Mac => p.cheio(f, 0., b(g * 0.7), b(g * 0.5)),
                Estilo::Neon => { p.cheio(f, 0., n(0.1), n(0.35)) }
                Estilo::Metal => { let c = |v: f32| Cor { r: v, g: v * 1.01, b: v * 1.03, a: 0.94 }; p.cheio(Ret::novo(f.x, f.y, f.w, f.a * 0.5), 0., c(0.97), c(0.78)); p.cheio(Ret::novo(f.x, f.y + f.a * 0.5, f.w, f.a * 0.5), 0., c(0.62), c(0.86)); for i in 0..5 { let y = f.y + 3. + i as f32 * 6.; p.linha(f.x, y, f.dir(), y, b(0.16), 1.) } }
            }
        });
        match t.estilo {
            Estilo::Liquid | Estilo::Frutiger | Estilo::Novo7 => p.borda(Ret::novo(f.x + 0.6, f.y + 0.6, f.w - 1.2, f.a - 1.2), raio, b(0.95), b(0.4), 1.2),
            Estilo::Mac if self.papel == Papel::Topo => p.linha(f.x, f.base() - 0.5, f.dir(), f.base() - 0.5, n(0.18), 1.),
            Estilo::Mac => p.borda(Ret::novo(f.x + 0.5, f.y + 0.5, f.w - 1., f.a - 1.), raio, b(0.38), b(0.2), 1.),
            Estilo::Neon => { p.halo(f.x + f.w / 2., f.y, f.w * 0.6, 7., t.luz, 0.8); p.linha(f.x, f.y + 0.5, f.dir(), f.y + 0.5, t.luz, 1.) }
            _ => { p.linha(f.x, f.y + 0.5, f.dir(), f.y + 0.5, n(0.55), 1.); p.linha(f.x, f.y + 1.5, f.dir(), f.y + 1.5, b(0.62), 1.) }
        }
    }

    fn tempo_clique(&self, a: Alvo) -> Option<(f32, bool)> { self.clique.filter(|c| c.0 == a).map(|c| (c.1.elapsed().as_secs_f32(), c.2)) }

    fn efeito(&self, tipo: AoClicar, cx: f32, cy: f32, q: f32, c: Cor) {
        if q >= 0.6 { return; } let p = &self.pincel; let k = q / 0.6; let a = 1. - k;
        match tipo {
            AoClicar::Onda => { let r = 6. + 34. * k.sqrt(); p.halo(cx, cy, r, r * 0.8, c, a * 0.72); p.elipse(cx, cy, r, r * 0.8, Cor::BRANCO.com(a * 0.9), 2.2 * a + 0.3) }
            AoClicar::Brilho => { let r = 20. + 40. * k; p.halo(cx, cy, r, r, Cor::BRANCO, a); p.halo(cx, cy, r * 1.6, 9. * a + 1., c, a); p.halo(cx, cy, 5. * a + 1., r, c, a) }
            AoClicar::Bolhas => for i in 0..11 { let g = i as f32 * 2.4; let d = (10. + (i * 7 % 5) as f32 * 7.) * k.sqrt(); let (x, y) = (cx + g.cos() * d, cy + g.sin() * d * 0.6 - 34. * k * k); let r = 2. + (i * 5 % 4) as f32; p.halo(x, y, r, r, c, a * 0.6); p.elipse(x, y, r, r, Cor::BRANCO.com(a), 0.9) },
            _ => {}
        }
    }

    #[cfg(test)] pub fn testar(&mut self, a: Alvo, k: f32, m: &Modelo, t: &Tema, c: &Config, h: &(String, String)) { self.medir(m, t, c); self.entrada = 1.; self.sobre = a; if let Alvo::App(n) = a { self.calores[n] = 1.; self.luz = self.m.cel[n].x + 12. } (self.press_em, self.press) = (a, k); self.desenhar(m, t, c, h, true, false) }
    fn apertado(&self, a: Alvo) -> f32 { if self.press_em == a { self.press } else { 0. } }
    /// O botao reagindo ao clique, do jeito de cada sistema. `k` e o quanto esta apertado.
    fn toque(&self, tipo: AoClicar, r: Ret, raio: f32, q: Option<f32>, k: f32, c: Cor, t: &Tema) {
        let p = &self.pincel; let (b, n) = (|a: f32| Cor::BRANCO.com(a), |a: f32| Cor::PRETO.com(a)); let volta = |dur: f32| q.map_or(0., |q| (1. - q / dur).max(0.)) * (1. - k);
        match tipo {
            // 7: o vidro afunda e escurece; ao soltar, a luz se espalha a partir do mouse
            AoClicar::Win7 => {
                let v = volta(0.5); if k > 0.01 || v > 0.01 { p.dentro(r, raio, || { p.cheio(r, 0., n(0.6 * k), n(0.16 * k)); p.halo(self.luz, r.base(), 34., 26., c, 0.75 * k); if v > 0. { let g = 30. + 70. * (1. - v); p.halo(self.luz, r.base(), g, g * 0.7, c, 0.8 * v); p.halo(self.luz, r.base(), g * 0.5, g * 0.4, Cor::BRANCO, 0.7 * v) } }) }
                if k > 0.01 { p.linha(r.x + 2., r.y + 1.5, r.dir() - 2., r.y + 1.5, n(0.55 * k), 2.); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), raio, n(0.75 * k), b(0.3 * k), 1.) }
            }
            // Vista: fica quase preto, com o brilho azulado subindo de baixo
            AoClicar::Vista => { let v = volta(0.35); if k > 0.01 { p.cheio(r, raio, n(0.72 * k), n(0.5 * k)); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), raio, n(0.8 * k), b(0.35 * k), 1.) } let a = k.max(v); if a > 0.01 { p.dentro(r, raio, || p.halo(r.x + r.w / 2., r.base(), r.w * 0.62, 17., t.luz, 0.85 * a)) } }
            AoClicar::Win11 => if k > 0.01 { p.cheio(r, 4., b(0.2 * k), b(0.12 * k)) },
            // Liquid Glass: o vidro incha, clareia e volta ondulando
            AoClicar::Liquid => {
                let v = volta(0.55); let onda = v * (1. - v) * 9.; let f = 2.5 * k + onda; let g = Ret::novo(r.x - f, r.y - f * 0.4, r.w + f * 2., r.a + f * 0.8); let a = k.max(v * 0.8);
                if a > 0.01 { p.cheio(g, 9., b(0.55 * a), b(0.12 * a)); p.borda(g, 9., b(a), b(0.4 * a), 1.4); p.dentro(g, 9., || p.halo(self.luz, g.y, 34., 16., Cor::BRANCO, 0.8 * a)) }
            }
            _ => {}
        }
    }

    fn iniciar(&self, t: &Tema, c: &Config) {
        let e = self.ini; let q = self.tempo_clique(Alvo::Iniciar); let o = self.m.orbe; let base = self.medidas(t).2; let p = &self.pincel; let k = self.apertado(Alvo::Iniciar); let solta = self.solta(t);
        if self.tipo_iniciar.largo() { let a = ALT - 3. * solta; return icones::botao_xp(p, Ret::novo(o.x + 3. * solta, Y, a * 3., a), if self.menu { 2. } else { e.max(k) + k }); }
        let (cx, cy) = (o.x + o.w / 2., if base > ALT { Y + ALT - base / 2. - 1. } else { Y + ALT / 2. - 1.5 * solta });
        if self.papel == Papel::Dock {
            let s = 23. * self.pontas.0; let cy = Y + ALT - 6.4 - s / 2.; if let (Icone::Imagem, Some((b, w, a))) = (self.tipo_iniciar, &self.orbe) { let z = s / w.max(*a); p.imagem(b, Ret::novo(cx - w * z / 2., cy - a * z / 2., w * z, a * z), 1.) } else { icones::desenhar(p, self.tipo_iniciar, cx, cy, s / 0.96, 0., t) }
            if k > 0.01 { let n = Cor::PRETO.com(0.35 * k); p.cheio(Ret::novo(cx - s / 2., cy - s / 2., s, s), s * 0.23, n, n) } return;
        }
        let (tipo, pronto) = (c.ao_clicar.no(t.estilo), self.tipo_iniciar.pronto()); if let Some(q) = q { self.efeito(tipo, cx, cy, q.0, t.luz) }
        let imagem = self.tipo_iniciar == Icone::Imagem; let bola = self.tipo_iniciar.bola() || (imagem && self.orbe.is_none()); let d = if pronto { base } else { base * self.mola.0 * if bola { 1. } else { 0.86 } };
        if bola { p.halo(cx, cy, base * 1.1, base * 1.1, t.luz, 0.85 * e) } else if !pronto && !imagem {
            // simbolos chapados ganham uma placa de vidro atras, como no 10 e no 11
            let l = (ALT - 5.).min(base + 8.); let z = Ret::novo(cx - l / 2., cy - l / 2., l, l); let v = e * (1. - 0.4 * k); p.cheio(z, 5., Cor::BRANCO.com(0.34 * v), Cor::BRANCO.com(0.12 * v)); p.dentro(z, 5., || p.halo(cx, z.base(), l * 0.7, l * 0.4, t.luz, 0.5 * v)); p.borda(z, 5., Cor::BRANCO.com(0.6 * v), Cor::BRANCO.com(0.22 * v), 1.)
        }
        if let (true, Some((b, w, a))) = (imagem, &self.orbe) { let k = d / w.max(*a); if e > 0.01 { p.halo(cx, cy, base * 0.9, base * 0.9, t.luz, 0.6 * e) } p.imagem(b, Ret::novo(cx - w * k / 2., cy - a * k / 2., w * k, a * k), 1.) } else if pronto {
            // o desenho original so existe em tamanhos prontos: cresce por cima dele. No tema Raiz fica parado, como no 7
            let v = if self.menu { 2. } else { e.max(k) + k }; if self.fiel || self.mola.0 == 1. { icones::desenhar(p, self.tipo_iniciar, cx, cy, d, v, t) } else { p.posto(0., 0., self.mola.0, cx, cy, || icones::desenhar(p, self.tipo_iniciar, cx, cy, d, v, t)) }
        } else { icones::desenhar(p, self.tipo_iniciar, cx, cy, d, e, t) }
        if bola {
            let z = Ret::novo(cx - d / 2., cy - d / 2., d, d);
            if let Some(v) = self.chegou.map(|c| (c.elapsed().as_secs_f32() / VARRE).min(1.)) { let s = 1. - (1. - v).powi(2); let x = z.x - d * 0.3 + d * 1.6 * s; let f = (PI * v).sin(); p.dentro(z, d / 2., || { p.linha(x + d * 0.25, z.y - 2., x - d * 0.25, z.base() + 2., Cor::BRANCO.com(0.42 * f), d * 0.2); p.linha(x + d * 0.42, z.y - 2., x - d * 0.08, z.base() + 2., Cor::BRANCO.com(0.3 * f), d * 0.06) }) }
            if k > 0.01 { let s = Cor::PRETO.com(0.38 * k); p.disco(cx, cy, d / 2., d / 2., s, s); p.halo(cx, cy + d * 0.3, d * 0.42, d * 0.26, t.luz, 0.8 * k) }
            if self.menu { let r = d / 2. + 1.2; p.elipse(cx, cy, r, r, t.luz.com(0.95 * e), 1.6); p.halo(cx, cy + d * 0.28, d * 0.42, d * 0.3, t.luz, 0.7 * e) }
        }
    }

    fn botao(&self, a: &App, i: usize, ativa: isize, t: &Tema, cfg: &Config) {
        let (p, c, pres) = (&self.pincel, self.lugar(i), a.presenca()); let esc = self.m.esc[i] * pres; let calor = self.calores[i]; let (aberto, ativo) = (!a.janelas.is_empty(), a.janelas.contains(&ativa));
        let red = t.estilo.redondo(); let (cx, chao) = (c.x + c.w / 2., Y + ALT - 3. * self.solta(t)); let nome = cfg.etiquetas && aberto && c.w > self.medidas(t).0 * 1.5; let ix = if nome { c.x + self.medidas(t).0 * 0.44 } else { cx }; let q = self.tempo_clique(Alvo::App(i)); let (b, n) = (|v: f32| Cor::BRANCO.com(v * pres), |v: f32| Cor::PRETO.com(v * pres));
        let mut r = Ret::novo(c.x + 1., Y + 1.5, (c.w - 2.).max(0.), chao - Y - 3.); let sete = matches!(t.estilo, Estilo::Win7 | Estilo::Vista); let pilha = if sete { a.janelas.len().clamp(1, 3) - 1 } else { 0 }; let forca = if ativo { 1. } else if aberto { 0.42 } else { 0. }; let alto = f32::max(forca, calor * 0.75);
        // varias janelas: as bordas de tras aparecem empilhadas a direita, como no 7
        for k in (0..pilha).rev() { let z = Ret::novo(r.x + 3. + k as f32 * 2.6, r.y, r.w - pilha as f32 * 2.6 + 0. - 3. + 2.6, r.a); let v = 0.55 + 0.45 * alto; p.cheio(z, 2.5, b(0.3 * v), b(0.12 * v)); p.borda(Ret::novo(z.x + 0.5, z.y + 0.5, z.w - 1., z.a - 1.), 3., n(0.6), n(0.6), 1.); p.borda(Ret::novo(z.x + 1.5, z.y + 1.5, z.w - 3., z.a - 3.), 2., b(0.5 * v), b(0.3 * v), 1.) } r.w -= pilha as f32 * 2.6;
        if alto > 0.02 && pres > 0.3 {
            // a luz com a cor do icone segue o mouse, como no Windows 7
            let lx = self.luz.clamp(r.x, r.dir().max(r.x)); let luz_viva = |raio: f32| if calor > 0. || ativo { p.dentro(r, raio, || { p.halo(cx, r.base(), 48., 36., a.cor, if ativo { 0.3 } else { 0. }); p.halo(lx, r.base() + 2., 52., 42., a.cor, calor); p.halo(lx, r.base(), 26., 20., Cor::BRANCO, 0.75 * calor) }) };
            match t.estilo {
                // no 7, app fechado nao ganha moldura: so dois filetes de vidro que somem nas pontas e uma luzinha embaixo, parada no meio
                Estilo::Win7 | Estilo::Vista if !aberto => {
                    let (v, meio) = (calor, r.a / 2.); let azul = Cor { r: 0.71, g: 0.84, b: 0.99, a: 1. };
                    let some = |x: f32, w: f32, c: Cor| { p.cheio(Ret::novo(x, r.y, w, meio), 0., c.com(0.), c); p.cheio(Ret::novo(x, r.y + meio, w, meio), 0., c, c.com(0.)) };
                    if self.apertado(Alvo::App(i)) > 0.01 { some(r.x + 2., r.w - 3., n(0.42 * self.apertado(Alvo::App(i)))) }
                    for x in [r.x, r.dir() - 2.] { some(x, 1., n(0.55 * v)); some(x + 1., 1., b(0.6 * v)) }
                    p.dentro(Ret { a: r.a + 0.5, ..r }, 0., || { p.halo(cx, r.base(), r.w * 0.3, r.a * 0.36, azul, 0.8 * v); p.halo(cx, r.base(), r.w * 0.16, r.a * 0.2, Cor::BRANCO, 0.75 * v) }); p.cheio(Ret::novo(r.x + 1., r.base() - 0.5, r.w - 2., 1.), 0., b(0.1 * v), b(0.1 * v)); p.halo(cx, r.base(), r.w * 0.45, 1.3, azul, v);
                }
                // app aberto: o vidro inteiro acende com a cor do icone, a luz segue o mouse e a borda fica quase branca
                Estilo::Win7 | Estilo::Vista => {
                    p.cheio(Ret { a: r.a * 0.48, ..r }, 2.5, b(0.62 * alto), b(0.26 * alto)); p.cheio(Ret { y: r.y + r.a * 0.48, a: r.a * 0.52, ..r }, 2.5, b(0.1 * alto), b(0.24 * alto));
                    let lx = self.luz.clamp(r.x, r.dir().max(r.x)); let claro = |k: f32| { let f = |v: f32| v + (0.95 - v) * k; Cor { r: f(a.cor.r), g: f(a.cor.g), b: f(a.cor.b), a: pres } };
                    if calor > 0. || ativo { p.dentro(r, 2.5, || { if ativo { p.halo(cx, r.base(), 48., 36., a.cor, 0.3) } let c = a.cor.com(0.2 * calor); p.cheio(r, 0., c, c); p.halo(lx, r.base(), r.w * 1.2, r.a * 1.15, a.cor, 0.95 * calor); p.halo(lx, r.base() + 1., r.w * 0.62, r.a * 0.72, claro(0.75), 0.95 * calor) }) }
                    p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 3., n(0.62), n(0.62), 1.); p.borda(Ret::novo(r.x + 1.5, r.y + 1.5, r.w - 3., r.a - 3.), 2., b(0.35 + 0.5 * alto), b(0.2 + 0.3 * alto), 1.); let c = claro(0.8).com(0.8 * calor * pres); p.borda(Ret::novo(r.x + 1.5, r.y + 1.5, r.w - 3., r.a - 3.), 2., c, c, 1.);
                }
                // o 7 revitalizado: a luz da cor do icone segue o mouse dentro de um vidro redondo
                Estilo::Novo7 => {
                    let g = Ret::novo(r.x + 1.5, r.y + 1., r.w - 3., r.a - 2.); let v = f32::max(if ativo { 0.8 } else if aberto { 0.3 } else { 0. }, calor * 0.7);
                    p.cheio(g, 7., b(0.5 * v), b(0.12 * v)); p.dentro(g, 7., || { let lx = self.luz.clamp(g.x, g.dir().max(g.x)); let c = if aberto { a.cor } else { t.luz }; p.halo(lx, g.base() + 2., g.w * 1.1, g.a * 1.1, c, 0.95 * calor); p.halo(lx, g.base(), g.w * 0.5, g.a * 0.6, Cor::BRANCO, 0.75 * calor); if ativo { p.halo(cx, g.base(), g.w * 0.7, g.a * 0.7, a.cor, 0.5) } p.cheio(Ret::novo(g.x + 2., g.y + 1., g.w - 4., g.a * 0.42), 6., b(0.5 * v), b(0.04)) });
                    p.borda(g, 7., b(0.95 * v), b(0.3 * v), 1.1);
                }
                Estilo::Frutiger => {
                    let g = Ret::novo(r.x + 1., r.y + 0.5, r.w - 2., r.a - 1.); p.cheio(g, 8., a.cor.com(0.85 * alto * pres), a.cor.com(0.4 * alto * pres)); luz_viva(8.);
                    p.cheio(Ret::novo(g.x + 2., g.y + 1., g.w - 4., g.a * 0.45), 6., b(0.9 * alto), b(0.15 * alto)); p.borda(g, 8., b(0.95 * alto), b(0.5 * alto), 1.1);
                }
                Estilo::Liquid => { let g = Ret::novo(r.x + 1., r.y + 1., r.w - 2., r.a - 2.); if calor > 0.02 || ativo { p.cheio(g, 7., b(0.42 * alto), b(0.1 * alto)); luz_viva(7.); p.borda(g, 7., b(0.85 * alto), b(0.2 * alto), 1.) } }
                Estilo::Metal => { p.cheio(r, 4., if ativo { n(0.3) } else { b(0.75 * alto) }, if ativo { n(0.08) } else { b(0.1) }); luz_viva(4.); p.borda(r, 4., n(0.45), b(0.8), 1.) }
                Estilo::Neon => p.halo(cx, chao, c.w * 0.75, 26., a.cor, 0.75 * calor),
                Estilo::Mac => {}
            }
        }
        // pedindo atencao: laranja, piscando no comeco e depois parado, ate a janela ser aberta
        if let Some(q) = a.chama.filter(|_| self.papel != Papel::Dock).map(|c| c.elapsed().as_secs_f32()) {
            let v = if q < PISCA { 0.62 + 0.38 * (q * 2. * PI / 1.1).sin() } else { 0.85 }; let l = |r: f32, g: f32, b: f32, a: f32| Cor { r, g, b, a: a * v * pres }; let raio = if sete { 2.5 } else { 7. };
            p.cheio(Ret { a: r.a * 0.48, ..r }, raio, l(1., 0.86, 0.58, 0.95), l(1., 0.68, 0.26, 0.85)); p.cheio(Ret { y: r.y + r.a * 0.48, a: r.a * 0.52, ..r }, raio, l(0.96, 0.46, 0.04, 0.9), l(1., 0.72, 0.2, 0.9)); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), raio, l(1., 0.95, 0.8, 1.), l(1., 0.85, 0.5, 0.9), 1.)
        }
        let (tipo, k) = (cfg.ao_clicar.no(t.estilo), self.apertado(Alvo::App(i))); let cor = if !aberto && matches!(t.estilo, Estilo::Win7 | Estilo::Vista) { Cor::BRANCO } else { a.cor }; let raio = match t.estilo { Estilo::Frutiger => 8., Estilo::Liquid | Estilo::Mac | Estilo::Novo7 => 7., Estilo::Metal => 4., _ => 2.5 };
        if let Some(q) = q { self.efeito(tipo, cx, Y + ALT / 2., q.0, a.cor) } if aberto || tipo != AoClicar::Win7 || !matches!(t.estilo, Estilo::Win7 | Estilo::Vista) { self.toque(tipo, r, raio, q.map(|q| q.0), k, cor, t); }
        let abre = q.filter(|q| q.1).map(|q| q.0); let ao = cfg.ao_abrir.no(t.estilo); let (pulo, zoom, giro) = (matches!(ao, AoAbrir::Tudo | AoAbrir::Pulo), matches!(ao, AoAbrir::Tudo | AoAbrir::Zoom), ao == AoAbrir::Giro);
        // 7: o botao acende e um reflexo passa pelo vidro enquanto o programa abre
        if let (AoAbrir::Win7, Some(q)) = (ao, abre.filter(|q| *q < 1.2)) {
            let v = (PI * q / 1.2).sin(); p.cheio(Ret { a: r.a * 0.48, ..r }, raio, b(0.55 * v), b(0.22 * v)); p.dentro(r, raio, || { p.halo(cx, r.base(), r.w * 0.7, 28., a.cor, 0.9 * v); let x = r.x - 26. + (r.w + 52.) * (q / 0.6).fract(); p.linha(x + 9., r.y, x - 9., r.base(), b(0.5 * v), 13.); p.linha(x + 9., r.y, x - 9., r.base(), b(0.45 * v), 5.) }); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), raio, b(0.85 * v), b(0.5 * v), 1.)
        }
        let dock = self.papel == Papel::Dock; let base = if dock { 23. } else if self.fiel { 25.6 } else { PEQ as f32 }; let s = base * esc * escala_toque(tipo, q.map(|q| q.0), k) * abre.filter(|q| ao == AoAbrir::Win11 && *q < 0.4).map_or(1., |q| 1. - 0.28 * (PI * q / 0.4).sin()); let sobe = if ao == AoAbrir::Mac { abre.map_or(0., |q| { let u = (q / PULO).fract(); 24. * 4. * u * (1. - u) }) } else { 0. } + abre.filter(|_| pulo).map_or(0., |q| (q * PI / 0.4).sin().abs() * 18. * (1. - q / 1.2).max(0.)) + a.chama.filter(|_| dock).map(|c| c.elapsed().as_secs_f32()).filter(|q| *q < PISCA).map_or(0., |q| { let u = (q / PULO).fract(); 96. * u * (1. - u) });
        let folga = if dock { 3.4 } else if red { 2.5 + 1.5 * (1. - self.solta(t)) } else { 4. }; let empurra = if self.fiel { k / self.e } else { 0. }; let cx = ix - pilha as f32 * 1.3; let mut r = Ret::novo(cx - s / 2. + empurra, chao - if self.fiel { (ALT - s) / 2. } else { folga } - s - sobe + empurra, s, s); if s == base { let e = self.e; r.x = (r.x * e).round() / e; r.y = (r.y * e).round() / e } // nitido quando parado
        if esc > 1.05 && !dock { p.halo(cx, r.base() - 1., s * 0.55, 4., Cor::PRETO, 0.43) }
        if let Some([peq, med, grd]) = self.bmps.get(&a.id) {
            let px = s * self.e; let img = if px <= 24.5 { peq } else if px <= 32.5 { med } else { grd }; let volta = abre.filter(|q| giro && *q < 0.7).map_or(0., |q| { let k = q / 0.7; 2. * PI * (1. - (1. - k).powi(3)) });
            if volta != 0. { p.girado(volta, cx, r.y + s / 2., || p.imagem(img, r, pres)) } else { p.imagem(img, r, pres) }
            if tipo == AoClicar::Mac && k > 0.01 { if let Some((_, s)) = self.escuro.as_ref().filter(|x| x.0 == a.id) { p.imagem(s, r, 0.5 * k) } }
            if let Some(q) = abre.filter(|q| zoom && *q < 0.55) { let k = q / 0.55; let z = s * (1. + 1.5 * k); p.imagem(grd, Ret::novo(cx - z / 2., r.y + s / 2. - z / 2. - 14. * k, z, z), 0.65 * (1. - k)) }
        }
        if nome { let x = ix + s / 2. + 6.; let z = Ret::novo(x, Y, (c.dir() - x - 8.).max(1.), chao - Y); let g = if t.texto.r > 0.5 { Cor::PRETO.com(0.7 * pres) } else { Cor::BRANCO.com(0.6 * pres) }; let s = if a.janelas.len() > 1 || a.titulo.is_empty() { &a.nome } else { &a.titulo }; for (o, k) in [(1., g), (0., t.texto.com(pres))] { p.texto(s, Ret { y: z.y + o, ..z }, 10.5, false, false, k) } }
        if aberto { match t.estilo {
            Estilo::Win7 | Estilo::Vista | Estilo::Frutiger => {}
            // um tracinho de luz por janela, ate tres
            Estilo::Novo7 => { let m = a.janelas.len().min(3); let l = if ativo && m == 1 { 18. } else { 7. }; let tudo = m as f32 * l + (m as f32 - 1.) * 3.; for k in 0..m { let x = cx - tudo / 2. + k as f32 * (l + 3.); let z = Ret::novo(x, chao - 3.4, l, 2.2); p.halo(x + l / 2., chao - 2.4, l * 0.9, 5., a.cor, 0.95 * pres); let c = Cor { r: 0.5 + a.cor.r * 0.5, g: 0.5 + a.cor.g * 0.5, b: 0.5 + a.cor.b * 0.5, a: pres * if ativo { 1. } else { 0.75 } }; p.cheio(z, 1.1, c, c) } }
            Estilo::Neon => { let l = c.w * if ativo { 0.36 } else { 0.18 }; p.halo(cx, chao - 1.5, l * 1.6, 6., a.cor, 0.9 * pres); p.linha(cx - l, chao - 1.5, cx + l, chao - 1.5, a.cor.com(pres), 2.) }
            Estilo::Mac => { let c = if a.chama.is_some() { Cor { r: 1., g: 0.55, b: 0.1, a: pres } } else { t.texto.com(0.8 * pres) }; p.disco(cx, chao - 1.7, 1.1, 1.1, c, c) }
            _ => { p.halo(cx, chao - 1.5, if ativo { 14. } else { 8. }, 3.5, a.cor, pres); p.halo(cx, chao - 1.5, if ativo { 8. } else { 4. }, 2., Cor::BRANCO, pres) }
        } }
    }
}

pub const CENA: usize = 3; // relogio da paisagem
const BOLHA: f32 = 18.;
fn raio_bolha(n: usize) -> f32 { 1.5 + n as f32 * 0.6 }
fn bolha(p: &Pincel, x: f32, y: f32, r: f32) { p.halo(x, y, r, r, Cor::BRANCO, 0.25); p.elipse(x, y, r, r, Cor::BRANCO.com(0.6), 0.8); p.halo(x - r * 0.35, y - r * 0.4, r * 0.4, r * 0.4, Cor::BRANCO, 0.95) }
/// Paisagem dentro do vidro.
fn cena(p: &Pincel, f: Ret, t: &Tema, q: f32, bolhas: &[ID2D1Bitmap], e: f32) {
    match t.cena {
        Cena::Nenhuma => {}
        Cena::Bolhas => for i in 0..(f.w / 34.) as u32 {
            let n = (i * 37 % 11) as usize; let x = f.x + (i * 7919 % 1009) as f32 / 1009. * f.w + (q + i as f32).sin() * 5.; let y = f.base() + 7. - ((i * 613 % 97) as f32 / 97. * 44. + q * (5 + i % 5 * 2) as f32) % 44.;
            if let Some(m) = bolhas.get(n) { let l = (BOLHA * e).ceil() / e; p.imagem(m, Ret::novo(x - BOLHA / 2., y - BOLHA / 2., l, l), 1.) } else { bolha(p, x, y, raio_bolha(n)) }
        },
        Cena::Grama => {
            p.cheio(f, 0., Cor { r: 0.16, g: 0.52, b: 0.93, a: 0.42 }, Cor { r: 0.72, g: 0.93, b: 1., a: 0.42 });
            for i in 0..(f.w / 210.) as u32 { let x = f.x + ((i * 7919 % 997) as f32 / 997. * f.w + q * 4.) % f.w; if x > f.dir() - 290. { continue } for (dx, r) in [(0., 24.), (18., 17.), (-19., 15.)] { p.halo(x + dx, f.y + 11., r, r * 0.42, Cor::BRANCO, 0.85) } }
            for i in 0..(f.w / 150.) as u32 + 2 { let x = f.x + i as f32 * 150.; let h = 8. + (i * 29 % 7) as f32; p.disco(x, f.base() + 22., 130., 22. + h, Cor { r: 0.62, g: 0.9, b: 0.2, a: 0.95 }, Cor { r: 0.16, g: 0.58, b: 0.1, a: 0.95 }) }
        }
        Cena::Aurora => for i in 0..(f.w / 120.) as u32 + 1 {
            let x = f.x + i as f32 * 120. + (q * 0.6 + i as f32 * 1.7).sin() * 40.; let c = [Cor { r: 0.2, g: 1., b: 0.68, a: 1. }, Cor { r: 0.2, g: 0.75, b: 1., a: 1. }, Cor { r: 0.62, g: 0.42, b: 1., a: 1. }][(i % 3) as usize];
            p.halo(x, f.y + 13. + (q + i as f32).cos() * 5., 115., 19., c, 0.62)
        },
    }
}

/// Icone encolhe e volta com um leve exagero ao clicar.
fn aperto(q: Option<f32>) -> f32 { match q { Some(q) if q < 0.5 => 1. - 0.3 * (-q * 7.).exp() * (q * 17.).cos(), _ => 1. } }

/// Tamanho do icone durante o clique. No 7, no Vista e no Mac ele nao muda.
fn escala_toque(t: AoClicar, q: Option<f32>, k: f32) -> f32 { match t { AoClicar::Onda | AoClicar::Bolhas | AoClicar::Brilho => aperto(q), AoClicar::Win11 => 1. - 0.2 * k, AoClicar::Liquid => 1. + 0.1 * k, _ => 1. } }

#[cfg(test)]
mod testes {
    use super::*;
    fn esp(larg: f32) -> Espaco { Espaco { larg, fim: larg - 155., cel: 50., lado: 52. } }
    #[test] fn nunca_sai_do_monitor() {
        for larg in [1366., 1920., 800.] { for n in [0, 1, 13, 40, 90] { for passo in 0..40 { for centro in [true, false] {
            let s = esp(larg); let m = medir(&vec![1.; n], &s, larg * passo as f32 / 39., 1., true, centro); let ult = m.cel.last().unwrap_or(&m.orbe).dir();
            assert!(m.orbe.x >= 0. && ult <= s.fim + 0.5, "larg {larg} n {n} mouse {passo}: {} a {ult}", m.orbe.x);
        } } } }
    }
    #[test] fn icone_sob_o_mouse_cresce() { let (s, u) = (esp(1920.), [1.; 9]); let a = medir(&u, &s, 0., 0., true, true); let x = a.cel[4].x + a.cel[4].w / 2.; let b = medir(&u, &s, x, 1., true, true); assert!(b.esc[4] > 1.9 && b.esc[0] < b.esc[3]); assert!(b.cel[4].tem(x, Y)); }
    /// Refazer so uma faixa tem que dar a mesma imagem que refazer tudo.
    #[test] fn faixa_igual_ao_quadro_inteiro() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let m = Modelo::com_apps((0..12).map(|i| { let mut a = App::de_programa(&i.to_string(), &crate::modelo::sistema("notepad.exe")); a.id = i.to_string(); a.janelas = vec![i + 1]; a }).collect()); let h = ("12:00".to_string(), "01/01/2027".to_string()); let c = Config::default();
        let nova = |e: f32| Barra::nova(HWND::default(), vec![], RECT { right: 1920, bottom: 1080, ..Default::default() }, 1080, e).unwrap();
        for e in [1., 1.5] { for t in Tema::todos() {
            let estado = |b: &mut Barra, x: f32, n: usize| { b.dentro = true; b.entrada = 1.; b.luz = x; b.sobre = Alvo::App(n); b.calores = vec![0.; 12]; b.calores[n] = 1.; b.calores[9] = 0.4; b.press_em = Alvo::App(n); b.press = 0.6 };
            let mut a = nova(e); estado(&mut a, 500., 3); a.desenhar(&m, &t, &c, &h, false, false); estado(&mut a, 560., 4); a.desenhar(&m, &t, &c, &h, false, true); let mut b = nova(e); estado(&mut b, 560., 4); b.desenhar(&m, &t, &c, &h, false, false);
            assert!(a.faixa.is_some_and(|f| f.1 - f.0 < a.pincel.sup.w), "{} nao usou faixa", t.nome); let (x, y) = (a.pincel.sup.pixels(), b.pincel.sup.pixels()); let dif = x.iter().zip(y).filter(|(p, q)| p.abs_diff(**q) > 4).count(); assert!(dif < 200, "{} {e}: {dif} diferentes, faixa {:?}", t.nome, a.faixa);
        } }
    }
    #[test] fn arrastar_muda_a_ordem() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let (c, h) = (Config::default(), ("12:00".to_string(), "01/01/2027".to_string()));
        for t in Tema::todos() {
            let mut m = Modelo::com_apps((0..7).map(|i| { let mut a = App::de_programa(&i.to_string(), &crate::modelo::sistema("notepad.exe")); a.id = i.to_string(); a }).collect()); let mut b = Barra::nova(HWND::default(), vec![], RECT { right: 1366, bottom: 768, ..Default::default() }, 768, 1.).unwrap(); b.desenhar(&m, &t, &c, &h, false, false);
            let ordem = |m: &Modelo| m.apps.iter().map(|a| a.id.clone()).collect::<String>(); let meio = |b: &Barra, n: usize| b.m.cel[n].x + b.m.cel[n].w / 2.;
            let x = meio(&b, 1); b.mexer(x, &t); b.apertar(Alvo::App(1)); assert!(b.pegar(x, &m.apps)); assert!(b.levar(x + 3., &mut m.apps).is_empty() && !b.levando()); assert!(!b.pousar_icone()); assert_eq!(ordem(&m), "0123456"); // tremer a mao ainda e clique
            b.apertar(Alvo::App(1)); b.pegar(x, &m.apps); let fim = meio(&b, 4) + 3.; let mut k = x; while k < fim { k = (k + 7.).min(fim); b.levar(k, &mut m.apps); b.desenhar(&m, &t, &c, &h, false, true) } assert_eq!(ordem(&m), "0234156", "{}", t.nome); assert_eq!(b.sobre, Alvo::App(4));
            assert!(b.pousar_icone()); for _ in 0..80 { std::thread::sleep(std::time::Duration::from_millis(5)); b.passo(false); } assert!(b.desvio.iter().all(|d| *d == 0.));
            b.apertar(Alvo::App(4)); let x = meio(&b, 4); b.pegar(x, &m.apps); b.levar(-500., &mut m.apps); assert_eq!(ordem(&m), "1023456"); b.levar(5000., &mut m.apps); assert_eq!(ordem(&m), "0234561"); assert!(b.lugar(6).dir() <= b.m.cel[6].dir() + 0.5); m.apps.remove(6); b.desenhar(&m, &t, &c, &h, false, false); assert!(!b.pousar_icone()); // o app sumiu no meio do arrasto
        }
    }
    /// Solta, a barra deixa folga em volta. Com uma janela encostada, cobre a largura toda, ate a borda de baixo, sem emenda.
    #[test] fn barra_solta_enche_a_tela() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let (c, h) = (Config::default(), ("12:00".to_string(), "01/01/2027".to_string())); let m = Modelo::com_apps(vec![App::de_programa("a", &crate::modelo::sistema("notepad.exe"))]);
        for t in Tema::todos().into_iter().filter(|t| t.estilo.redondo() && t.estilo != Estilo::Mac) {
            let mut b = Barra::nova(HWND::default(), vec![], RECT { right: 1366, bottom: 768, ..Default::default() }, 768, 1.).unwrap(); b.flutua = true; b.desenhar(&m, &t, &c, &h, false, false); assert!(b.formas(&t)[0].x > 0. && b.topo(&t) < 768 - 32);
            b.encher = true; let mut antes = 0.; for _ in 0..200 { std::thread::sleep(std::time::Duration::from_millis(4)); let vivo = b.passo(false); b.desenhar(&m, &t, &c, &h, false, true); assert!(b.cheia >= antes); antes = b.cheia; for f in b.formas(&t) { assert!(f.x > -0.1 && f.dir() < 1366.1 && f.w > 0.) } if !vivo { break } }
            let f = b.formas(&t); assert_eq!((f.len(), f[0].x, f[0].w, f[0].a, b.topo(&t)), (1, 0., 1366., ALT, 736), "{}", t.nome); let px = b.pincel.sup.pixels(); let l = 1366 * 4; for x in [0, 700, 1365] { assert!(px[(TELA as usize - 2) * l + x * 4 + 3] > 0, "{}: buraco em {x}", t.nome) }
            b.encher = false; for _ in 0..200 { std::thread::sleep(std::time::Duration::from_millis(4)); if !b.passo(false) { break } } assert_eq!(b.cheia, 0.);
        }
    }
    /// Estados da barra em sequencia, para olhar: SAIDA=pasta cargo test estados_da_barra -- --ignored
    #[test] #[ignore] fn estados_da_barra() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let w = 1100usize; let mut out = vec![]; let sis = crate::modelo::sistema; let h = ("12:00".to_string(), "01/01/2027".to_string());
        for nome in ["Windows 7 Raiz", "Windows 7 Revitalizado", "Revitalizado Noite"] { for estado in 0..5 {
            let t = Tema::todos().into_iter().find(|t| t.nome == nome).unwrap(); let mut c = Config::default(); c.trocar_tema(&t); c.etiquetas = estado == 4; let e = c.escala(); let mut m = Modelo::com_apps(["notepad.exe", "cmd.exe", "taskmgr.exe", "control.exe", "magnify.exe", "mspaint.exe", "calc.exe"].iter().enumerate().map(|(i, x)| { let mut a = App::de_programa(x, &sis(x)); a.id = i.to_string(); a.janelas = (0..[1, 3, 0, 2, 0, 1, 0][i]).map(|k| (i * 10 + k + 1) as isize).collect(); if i == 5 { a.chama = Some(Instant::now()) } a }).collect()); m.ativa = 1;
            let mut b = Barra::nova(HWND::default(), vec![], RECT { right: w as i32, bottom: 700, ..Default::default() }, 700, e).unwrap(); b.tipo_iniciar = if t.fiel { Icone::Win7Original } else { c.icone(false, t.estilo) }; b.entrada = 1.; b.desenhar(&m, &t, &c, &h, false, false); b.calores = vec![0.; 7]; b.dentro = true;
            match estado { 1 => { b.calores[1] = 1.; b.sobre = Alvo::App(1); b.luz = b.m.cel[1].x + 14. } 2 => { b.calores[2] = 1.; b.sobre = Alvo::App(2); b.luz = b.m.cel[2].x + 20.; b.ini = 1. } 3 => { b.ini = 1.; b.menu = true; b.cheia = 1.; b.flutua = true; b.calores[0] = 1.; b.sobre = Alvo::App(0); b.luz = b.m.cel[0].x + 30. } _ => {} }
            b.desenhar(&m, &t, &c, &h, false, false); let s = &b.pincel.sup; let px = s.pixels(); let y0 = s.a as usize - 56; for y in y0..s.a as usize { for x in 0..w { let p = &px[(y * w + x) * 4..][..4]; let v = &t.vidro; let k = if y as f32 >= Y * e && p[3] > 0 { v.a } else { 0. }; for (i, q) in [v.b, v.g, v.r].iter().enumerate() { let f = [215. - x as f32 * 0.08, 150., 70. + x as f32 * 0.09][i] * (1. - k) + q * 255. * k; out.push((p[i] as f32 + f * (1. - p[3] as f32 / 255.)).min(255.) as u8) } out.push(255) } }
        } }
        crate::win::salvar_png(std::path::Path::new(&format!("{}/estados.png", std::env::var("SAIDA").unwrap())), &out, w as u32, (out.len() / 4 / w) as u32).unwrap();
    }
    /// Com a barra de 40 pixels, tudo tem o tamanho do Windows 7.
    #[test] fn medidas_do_7() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let mut c = Config::default(); let t = Tema::todos().into_iter().find(|t| t.fiel).unwrap(); c.trocar_tema(&t); c.icone_inicio = None; let m = Modelo::com_apps((0..3).map(|i| { let mut a = App::de_programa("a", &crate::modelo::sistema("notepad.exe")); a.id = i.to_string(); a }).collect()); let e = c.escala();
        let mut b = Barra::nova(HWND::default(), vec![], RECT { right: 1920, bottom: 1080, ..Default::default() }, 1080, e).unwrap(); b.desenhar(&m, &t, &c, &("12:00".into(), "01/01/2027".into()), false, false); let px = |v: f32| (v * e).round() as i32; assert_eq!((px(ALT), px(b.m.cel[1].w), px(b.m.orbe.w), px(b.medidas(&t).2), px(CANTO)), (40, 62, 54, 32, 15)); assert!(b.m.orbe.x * e <= 8.);
    }
    #[test] fn zoom_do_dock() {
        for larg in [1097f32, 780.] { for n in [3usize, 12, 40] { let pres = vec![1.; n]; let (p, _, _, _) = medir_dock(&pres, larg, 0., 0., true); let z = medir_dock(&pres, larg, 0., 0., true).1;
            for i in 0..n { let luz = p.cel[i].x + p.cel[i].w * 0.3; let (m, l, _, _) = medir_dock(&pres, larg, luz, 1., true); assert!(m.cel[i].tem(luz, Y), "{larg} {n} {i}"); assert!(m.orbe.x >= 0. && l.dir() <= larg);
                for q in m.cel.windows(2) { assert!((q[0].dir() - q[1].x).abs() < 0.01) } for (c, e) in m.cel.iter().zip(&m.esc) { assert!(23. * e <= c.w + 0.01) } }
            assert!(p.orbe.x > 0. && z.dir() < larg && (p.orbe.x - (larg - z.dir())).abs() < 0.1);
        } }
    }
    /// O tema do Mac inteiro: barra de menus em cima, dock embaixo.
    #[test] #[ignore] fn mac_inteiro() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let w = 1366usize; let mut out = vec![]; let sis = crate::modelo::sistema;
        for nome in ["Mac Claro", "Mac Escuro"] { for estado in 0..4 {
            let t = Tema::todos().into_iter().find(|t| t.nome == nome).unwrap(); let mut c = Config::default(); c.trocar_tema(&t); let mut m = Modelo::com_apps(["notepad.exe", "cmd.exe", "taskmgr.exe", "control.exe", "magnify.exe", "mspaint.exe", "calc.exe"].iter().enumerate().map(|(i, x)| { let mut a = App::de_programa(x, &sis(x)); a.id = i.to_string(); a.nome = x.replace(".exe", ""); if i % 2 == 0 { a.janelas = vec![i as isize + 1] } a }).collect()); m.ativa = 1;
            let topo = estado == 0; let e = if topo { 0.875 } else { 1.75 }; let mut b = Barra::nova(HWND::default(), vec![], RECT { right: w as i32, bottom: 700, ..Default::default() }, 700, e).unwrap(); b.porte = 1.75; b.papel = if topo { Papel::Topo } else { Papel::Dock }; b.tipo_iniciar = if topo { Icone::Apple } else { c.icone(false, t.estilo) }; if !topo { b.lixeira() }
            let h = (String::new(), "seg. 28 de dez.  12:00".to_string()); b.desenhar(&m, &t, &c, &h, false, false); if estado == 2 { b.entrada = 1.; b.dentro = true; b.sobre = Alvo::App(3); b.luz = b.m.cel[3].x + 14. } if estado == 3 { b.entrada = 1.; b.dentro = true; b.sobre = Alvo::Lixo; b.luz = b.lixo.x + 14. } b.desenhar(&m, &t, &c, &h, false, false);
            let f = b.formas(&t); let s = &b.pincel.sup; let px = s.pixels(); let y0 = if topo { (Y * e) as usize } else { 0 }; for y in y0..s.a as usize { for x in 0..w { let p = &px[(y * w + x) * 4..][..4]; let v = &t.vidro; let k = if f.iter().any(|f| f.tem(x as f32 / e, Y + 1.) && y as f32 >= f.y * e && y as f32 <= f.base() * e) { v.a } else { 0. }; for (i, q) in [v.b, v.g, v.r].iter().enumerate() { let g = [215. - x as f32 * 0.08, 150., 70. + x as f32 * 0.07][i] * (1. - k) + q * 255. * k; out.push((p[i] as f32 + g * (1. - p[3] as f32 / 255.)).min(255.) as u8) } out.push(255) } }
        } }
        crate::win::salvar_png(std::path::Path::new(&format!("{}/mac.png", std::env::var("SAIDA").unwrap())), &out, w as u32, (out.len() / 4 / w) as u32).unwrap();
    }
    #[test] fn icone_saindo_libera_espaco() { let s = esp(1920.); let l = |p: f32| medir(&[1., p, 1.], &s, 0., 0., true, true).cel.iter().map(|c| c.w).collect::<Vec<_>>(); assert_eq!(l(0.)[1], 0.); assert!(l(0.5)[1] < l(1.)[1]); assert_eq!(l(0.)[2], l(1.)[2]); }
}
