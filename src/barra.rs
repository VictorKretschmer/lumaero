//! Uma barra por monitor: posicoes, animacao e desenho.
use crate::{desenho::{Pincel, Ret}, modelo::{App, Modelo, GRD, PEQ}, tema::{AoAbrir, AoClicar, Cena, Config, Cor, Estilo, Tema}, win};
use std::{collections::HashMap, f32::consts::PI, time::Instant};
use windows::Win32::{Foundation::{HWND, RECT}, Graphics::Direct2D::ID2D1Bitmap, UI::WindowsAndMessaging::*};

pub const ALT: f32 = 32.;
pub const TELA: f32 = 104.; // sobra em cima para os icones crescerem
const Y: f32 = TELA - ALT;
const SISTEMA: f32 = 54.; // internet e volume
const RELOGIO: f32 = 78.;
const ICONE: f32 = 23.; // cada icone de segundo plano
const SETA: f32 = 18.;
const CANTO: f32 = 9.; // barrinha de mostrar a area de trabalho

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Alvo { Nada, Iniciar, Sistema, Relogio, Desktop, App(usize), Bandeja(usize), Seta }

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
        let v = 1. + if ampliar { 0.95 } else { 0.08 } * f * e; extra += (v - 1.) * cel * 0.55 * p; v
    }).collect();
    let mut x = (ini - if centro { extra / 2. } else { 0. }).min(fim - total - extra - 4.).max(4.);
    let orbe = Ret::novo(x, Y, lado, ALT); x += lado;
    let cel = esc.iter().zip(pres).map(|(v, p)| { let w = cel * p * (1. + (v - 1.) * 0.55); let r = Ret::novo(x, Y, w, ALT); x += w; r }).collect();
    Medidas { orbe, cel, esc }
}

pub struct Barra {
    pub hwnd: HWND, pub vidros: [HWND; 2], pub monitor: RECT, pub base: i32, pub e: f32, pub w: f32, pub pincel: Pincel, bmps: HashMap<String, (ID2D1Bitmap, ID2D1Bitmap)>, orbe: Option<(ID2D1Bitmap, f32, f32)>,
    pub m: Medidas, pub mouse: f32, pub luz: f32, pub entrada: f32, pub fase: f32, pub dentro: bool, pub sobre: Alvo, pub parado: Option<Instant>, pub anima: bool, ultimo: Instant,
    clique: Option<(Alvo, Instant, bool)>, forma: Vec<(i32, i32)>, pub oculta: bool, pub arrasto: Option<(Instant, bool)>, pub rastreia: bool,
    /// Largura atual e final da bandeja, quantos icones e se ha a setinha.
    band: f32, band_fim: f32, band_n: usize, seta: bool, tray: HashMap<u64, (ID2D1Bitmap, ID2D1Bitmap)>,
    /// Fundo ja desenhado: (tema, formas, momento da paisagem, imagem).
    fundo: Option<(String, Vec<Ret>, i32, ID2D1Bitmap)>,
}

impl Barra {
    pub fn nova(hwnd: HWND, vidros: [HWND; 2], monitor: RECT, base: i32, e: f32) -> windows::core::Result<Barra> {
        let px = monitor.right - monitor.left;
        Ok(Barra {
            hwnd, vidros, monitor, base, e, w: px as f32 / e, pincel: Pincel::novo(px, (TELA * e) as i32, e)?, bmps: HashMap::new(), orbe: None, m: Medidas::default(), mouse: 0., luz: 0., entrada: 0., fase: 0., dentro: false, sobre: Alvo::Nada,
            parado: None, anima: false, ultimo: Instant::now(), clique: None, forma: vec![], oculta: false, arrasto: None, rastreia: false, band: -1., band_fim: 0., band_n: 0, seta: false, tray: HashMap::new(), fundo: None,
        })
    }
    fn margem(t: &Tema) -> f32 { match t.estilo { s if s.capsula() => 12., Estilo::Frutiger => 14., _ => 0. } }
    /// Inicio da parte direita: internet e volume, relogio, barrinha.
    fn fim(&self, t: &Tema) -> f32 { self.w - SISTEMA - RELOGIO - CANTO - Self::margem(t) - self.band.max(0.) }
    pub fn medir(&mut self, m: &Modelo, t: &Tema, c: &Config) {
        (self.band_n, self.seta) = (m.band.len(), m.seta); self.band_fim = self.band_n as f32 * ICONE + if m.seta { SETA } else { 0. }; if self.band < 0. { self.band = self.band_fim }
        let (cel, lado, _) = t.estilo.medidas(); let pres: Vec<f32> = m.apps.iter().map(App::presenca).collect();
        self.m = medir(&pres, &Espaco { larg: self.w, fim: self.fim(t), cel, lado }, self.luz, self.entrada, c.ampliar.unwrap_or(t.estilo.ampliar()), c.centralizado.unwrap_or(t.estilo.centro()))
    }

    pub fn alvo(&self, x: f32, t: &Tema) -> Alvo {
        let r = self.fim(t) + self.band;
        if x < r && x >= r - self.band { let i = ((r - x) / ICONE).ceil() as usize; return if i <= self.band_n { Alvo::Bandeja(self.band_n - i.max(1)) } else if self.seta { Alvo::Seta } else { Alvo::Nada }; }
        if x >= r + SISTEMA + RELOGIO { return Alvo::Desktop; } if x >= r + SISTEMA { return Alvo::Relogio; } if x >= r { return Alvo::Sistema; }
        if self.m.orbe.tem(x, Y) { return Alvo::Iniciar; }
        self.m.cel.iter().position(|c| c.tem(x, Y)).map_or(Alvo::Nada, Alvo::App)
    }

    // ---------- animacao ----------
    pub fn acordar(&mut self) { if !self.anima { self.anima = true; self.ultimo = Instant::now(); unsafe { SetTimer(Some(self.hwnd), 1, 15, None); } } }
    pub fn dormir(&mut self) { self.anima = false; unsafe { let _ = KillTimer(Some(self.hwnd), 1); } }
    pub fn clicar(&mut self, a: Alvo, abriu: bool) { self.clique = Some((a, Instant::now(), abriu)); self.acordar() }
    pub fn mexer(&mut self, x: f32, t: &Tema) -> bool {
        if !self.dentro { self.dentro = true; if self.entrada < 0.05 { self.luz = x } }
        self.mouse = x; let a = self.alvo(x, t); let mudou = a != self.sobre; self.sobre = a; self.acordar(); mudou
    }
    pub fn sair(&mut self) { self.dentro = false; self.arrasto = None; self.parado = None; self.acordar() }

    /// Um quadro. Devolve false quando nao ha mais nada se movendo.
    pub fn passo(&mut self, espera: bool) -> bool {
        let dt = self.ultimo.elapsed().as_secs_f32().min(0.05); self.ultimo = Instant::now(); self.fase += dt;
        let meta = if self.dentro { 1. } else { 0. }; self.entrada += (meta - self.entrada) * (1. - (-dt * 14.).exp()); self.luz += (self.mouse - self.luz) * (1. - (-dt * 20.).exp());
        if self.clique.is_some_and(|c| c.1.elapsed().as_secs_f32() > if c.2 { 1.2 } else { 0.7 }) { self.clique = None }
        self.band += (self.band_fim - self.band) * (1. - (-dt * 16.).exp()); let abre = (self.band_fim - self.band).abs() > 0.4; if !abre { self.band = self.band_fim }
        let move_se = abre || self.clique.is_some() || espera || (meta - self.entrada).abs() > 0.004 || (self.mouse - self.luz).abs() > 0.3;
        if !move_se { self.entrada = meta; self.luz = self.mouse; if !self.dentro { self.sobre = Alvo::Nada } } move_se
    }

    // ---------- vidro ----------
    fn formas(&self, t: &Tema) -> Vec<Ret> {
        if t.estilo == Estilo::Frutiger { return vec![Ret::novo(5., Y, self.w - 10., ALT - 3.)]; }
        if !t.estilo.capsula() { return vec![Ret::novo(0., Y, self.w, ALT)]; }
        let fim = self.m.cel.last().unwrap_or(&self.m.orbe).dir(); let r = self.fim(t);
        vec![Ret::novo(self.m.orbe.x - 5., Y, fim - self.m.orbe.x + 12., ALT - 3.), Ret::novo(r - 4., Y, self.w - r, ALT - 3.)]
    }
    pub fn aplicar_tema(&mut self, t: &Tema) { for v in self.vidros { win::vidro(v, t.vidro, t.estilo.redondo()) } self.forma.clear(); }
    fn posicionar(&mut self, t: &Tema) {
        let f = self.formas(t); let id: Vec<(i32, i32)> = f.iter().map(|r| ((r.x * self.e).round() as i32, (r.w * self.e).round() as i32)).collect(); if id == self.forma { return; }
        let topo = self.base - self.pincel.sup.a;
        for (i, v) in self.vidros.iter().enumerate() {
            unsafe {
                if let Some(r) = f.get(i) { let _ = SetWindowPos(*v, None, self.monitor.left + id[i].0, topo + (r.y * self.e).round() as i32, id[i].1, (r.a * self.e).round() as i32, SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW); }
                else { let _ = ShowWindow(*v, SW_HIDE); }
            }
        }
        self.forma = id;
    }
    pub fn esconder(&mut self, sim: bool) {
        self.oculta = sim; self.forma.clear();
        unsafe { if sim { for j in [self.hwnd, self.vidros[0], self.vidros[1]] { let _ = ShowWindow(j, SW_HIDE); } } else { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); } }
    }
    pub fn icone_iniciar(&mut self, i: &Option<(Vec<u8>, u32, u32)>) { self.orbe = i.as_ref().and_then(|(p, w, a)| self.pincel.bitmap(p, *w, *a).map(|b| (b, *w as f32, *a as f32))) }

    // ---------- desenho ----------
    pub fn pintar(&mut self, m: &Modelo, t: &Tema, c: &Config, hora: &(String, String), previa: bool) {
        if self.oculta { return; }
        self.desenhar(m, t, c, hora, previa); self.posicionar(t); self.pincel.sup.mostrar(self.hwnd, self.monitor.left, self.base - self.pincel.sup.a);
    }

    pub fn desenhar(&mut self, m: &Modelo, t: &Tema, c: &Config, hora: &(String, String), previa: bool) {
        self.medir(m, t, c); self.bmps.retain(|k, _| m.apps.iter().any(|a| a.id == *k));
        for a in &m.apps { if !self.bmps.contains_key(&a.id) { if let (Some(p), Some(g)) = (self.pincel.bitmap(&a.p, PEQ as u32, PEQ as u32), self.pincel.bitmap(&a.g, GRD as u32, GRD as u32)) { self.bmps.insert(a.id.clone(), (p, g)); } } }
        self.tray.retain(|k, _| m.band.iter().any(|i| i.chave == *k));
        for i in &m.band { if !self.tray.contains_key(&i.chave) { if let (Some(p), Some(g)) = (self.pincel.bitmap(&i.p, 16, 16), self.pincel.bitmap(&i.g, 32, 32)) { self.tray.insert(i.chave, (p, g)); } } }
        let p = &self.pincel; let (e, w) = (self.entrada, self.w); let b = |a: f32| Cor::BRANCO.com(a); p.comecar();
        let fs = self.formas(t); let quando = if t.cena == Cena::Nenhuma { 0 } else { (self.fase * 15.) as i32 };
        if !self.fundo.as_ref().is_some_and(|(n, f, q, _)| *n == t.nome && *f == fs && *q == quando) { let img = p.folha(|| for f in &fs { self.corpo(*f, t) }); self.fundo = img.map(|i| (t.nome.clone(), fs.clone(), quando, i)) }
        let p = &self.pincel;
        for f in &fs {
            let (x0, x1) = (f.x.floor(), f.dir().ceil()); if let Some((_, _, _, img)) = &self.fundo { let r = Ret::novo(x0, Y - 1., x1 - x0, ALT + 1.); p.recorte(img, r) }
            if e > 0.01 { p.dentro(*f, if t.estilo.redondo() { 8. } else { 0. }, || if t.estilo == Estilo::Neon { p.halo(self.luz, f.y, 260., 14., t.luz, 0.9 * e) } else if t.estilo != Estilo::Mac { p.halo(self.luz, f.base(), 190., 40., t.luz, 0.55 * e); p.halo(self.luz, f.y, 90., 11., Cor::BRANCO, 0.6 * e) }) }
        }
        self.iniciar(t, c); for (i, a) in m.apps.iter().enumerate() { self.botao(a, i, m.ativa, t, c) }

        let ini = self.fim(t); let r = ini + self.band; let k = |a: Alvo| if self.sobre == a { e } else { 0. }; let baixo = if t.estilo.redondo() { -1.5 } else { 0. };
        for (a, x, larg) in [(Alvo::Sistema, r, SISTEMA), (Alvo::Relogio, r + SISTEMA, RELOGIO)] { p.cheio(Ret::novo(x + 2., Y + 3. + baixo, larg - 4., ALT - 6.), 4., b(0.32 * k(a)), b(0.1 * k(a))) }
        p.dentro(Ret::novo(ini, Y - 4., self.band, ALT + 4.), 0., || {
            if m.seta { let a = Alvo::Seta; p.cheio(Ret::novo(ini, Y + 3. + baixo, SETA - 1., ALT - 6.), 4., b(0.32 * k(a)), b(0.1 * k(a))); p.simbolo(if m.aberta { "\u{E76C}" } else { "\u{E76B}" }, Ret::novo(ini, Y + baixo, SETA - 1., ALT), t.texto) }
            for (i, ic) in m.band.iter().enumerate() {
                let x = r - (m.band.len() - i) as f32 * ICONE; let q = k(Alvo::Bandeja(i)); p.halo(x + ICONE / 2., Y + ALT / 2. + baixo, 15., 15., t.luz, 0.9 * q); let s = 16. + 3. * q;
                if let Some((peq, grd)) = self.tray.get(&ic.chave) { p.imagem(if s * self.e <= 16.5 { peq } else { grd }, Ret::novo((x + (ICONE - s) / 2.).round(), (Y + (ALT - s) / 2. + baixo).round(), s, s), 1.) }
            }
        });
        p.simbolo("\u{E701}", Ret::novo(r + 4., Y + baixo, 23., ALT), t.texto); p.simbolo("\u{E767}", Ret::novo(r + 27., Y + baixo, 23., ALT), t.texto);
        p.relogio(Ret::novo(r + SISTEMA, Y + baixo, RELOGIO, ALT), &hora.0, &hora.1, t.texto);
        let mg = if t.estilo.redondo() { 7. } else { 2. }; let d = Ret::novo(r + SISTEMA + RELOGIO + 1., Y + mg + baixo, CANTO - 2., ALT - mg * 2.); let kd = k(Alvo::Desktop);
        p.cheio(d, 1.5, b(0.35 + 0.5 * kd), b(0.1 + 0.25 * kd)); p.borda(d, 1.5, b(0.47), b(0.47), 1.);

        if let Alvo::App(i) = self.sobre { if let Some(a) = m.apps.get(i) { let arr = self.arrasto.is_some(); if !previa && e > 0.3 && (arr || a.janelas.is_empty()) {
            let s = if arr && a.aceita_arquivo() { format!("Abrir com {}", a.nome) } else { a.nome.clone() }; p.etiqueta(&s, self.m.cel[i].x + self.m.cel[i].w / 2., 14., w, e);
        } } }
        if let (Alvo::Bandeja(i), true) = (self.sobre, e > 0.3) { if let Some(ic) = m.band.get(i).filter(|i| !i.dica.is_empty()) { p.etiqueta(ic.dica.lines().next().unwrap_or(""), r - (m.band.len() - i) as f32 * ICONE + ICONE / 2., 44., w, e) } }
        p.terminar();
    }

    /// O material da barra em cada estilo.
    fn corpo(&self, f: Ret, t: &Tema) {
        let p = &self.pincel; let (b, n) = (|a: f32| Cor::BRANCO.com(a), |a: f32| Cor::PRETO.com(a)); let raio = if t.estilo.redondo() { 8. } else { 0. }; let (meio, g) = (f.y + f.a * 0.46, t.brilho);
        p.cheio(f, raio, n(0.008), n(0.008)); // quase invisivel, mas recebe o mouse
        p.dentro(f, raio, || {
            self.cena(f, t);
            match t.estilo {
                Estilo::Win7 => {
                    p.cheio(Ret::novo(f.x, f.y, f.w, f.a * 0.46), 0., b(g), b(g * 0.38)); p.cheio(Ret::novo(f.x, meio, f.w, f.a * 0.54), 0., n(0.12), t.luz.com(g * 0.4));
                    // feixes de luz inclinados, como no vidro do 7
                    for i in 0..(f.w / 260.) as i32 { let x = i as f32 * 260. + 60.; for j in 0..3 { p.linha(x + j as f32 * 26. + 34., f.y, x + j as f32 * 26., f.base(), b(0.05 + 0.02 * j as f32), 14. - j as f32 * 3.) } }
                }
                Estilo::Vista => { p.cheio(Ret::novo(f.x, f.y, f.w, f.a * 0.46), 0., b(g), b(g * 0.3)); p.cheio(Ret::novo(f.x, meio, f.w, f.a * 0.54), 0., n(0.62), n(0.3)); p.halo(f.x + f.w * 0.5, f.base() + 4., f.w * 0.55, 16., t.luz, 0.35) }
                Estilo::Frutiger => {
                    p.cheio(Ret::novo(f.x, f.base() - 9., f.w, 9.), 0., b(0.), b(g * 0.5));
                    p.cheio(Ret::novo(f.x + 3., f.y + 1.5, f.w - 6., f.a * 0.44), 6., b((g * 1.5).min(0.9)), b(g * 0.22)); // gel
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
            Estilo::Liquid | Estilo::Frutiger => p.borda(Ret::novo(f.x + 0.6, f.y + 0.6, f.w - 1.2, f.a - 1.2), raio, b(0.95), b(0.4), 1.2),
            Estilo::Mac => p.borda(Ret::novo(f.x + 0.5, f.y + 0.5, f.w - 1., f.a - 1.), raio, b(0.38), b(0.2), 1.),
            Estilo::Neon => { p.halo(f.x + f.w / 2., f.y, f.w * 0.6, 7., t.luz, 0.8); p.linha(f.x, f.y + 0.5, f.dir(), f.y + 0.5, t.luz, 1.) }
            _ => { p.linha(f.x, f.y + 0.5, f.dir(), f.y + 0.5, n(0.55), 1.); p.linha(f.x, f.y + 1.5, f.dir(), f.y + 1.5, b(0.62), 1.) }
        }
    }

    /// Paisagem dentro do vidro.
    fn cena(&self, f: Ret, t: &Tema) {
        let p = &self.pincel; let q = self.fase; let b = |a: f32| Cor::BRANCO.com(a);
        match t.cena {
            Cena::Nenhuma => {}
            Cena::Bolhas => for i in 0..(f.w / 34.) as u32 {
                let r = 1.5 + (i * 37 % 11) as f32 * 0.6; let x = f.x + (i * 7919 % 1009) as f32 / 1009. * f.w + (q + i as f32).sin() * 5.; let y = f.base() + 7. - ((i * 613 % 97) as f32 / 97. * 44. + q * (5 + i % 5 * 2) as f32) % 44.;
                p.halo(x, y, r, r, Cor::BRANCO, 0.25); p.elipse(x, y, r, r, b(0.6), 0.8); p.halo(x - r * 0.35, y - r * 0.4, r * 0.4, r * 0.4, Cor::BRANCO, 0.95)
            },
            Cena::Grama => {
                p.cheio(f, 0., Cor { r: 0.16, g: 0.52, b: 0.93, a: 0.72 }, Cor { r: 0.72, g: 0.93, b: 1., a: 0.72 });
                for i in 0..(f.w / 210.) as u32 { let x = f.x + ((i * 7919 % 997) as f32 / 997. * f.w + q * 4.) % f.w; if x > f.dir() - 290. { continue } for (dx, r) in [(0., 24.), (18., 17.), (-19., 15.)] { p.halo(x + dx, f.y + 11., r, r * 0.42, Cor::BRANCO, 0.85) } }
                for i in 0..(f.w / 150.) as u32 + 2 { let x = f.x + i as f32 * 150.; let h = 8. + (i * 29 % 7) as f32; p.disco(x, f.base() + 22., 130., 22. + h, Cor { r: 0.62, g: 0.9, b: 0.2, a: 0.95 }, Cor { r: 0.16, g: 0.58, b: 0.1, a: 0.95 }) }
            }
            Cena::Aurora => for i in 0..(f.w / 120.) as u32 + 1 {
                let x = f.x + i as f32 * 120. + (q * 0.6 + i as f32 * 1.7).sin() * 40.; let c = [Cor { r: 0.2, g: 1., b: 0.68, a: 1. }, Cor { r: 0.2, g: 0.75, b: 1., a: 1. }, Cor { r: 0.62, g: 0.42, b: 1., a: 1. }][(i % 3) as usize];
                p.halo(x, f.y + 13. + (q + i as f32).cos() * 5., 115., 19., c, 0.62)
            },
        }
    }

    fn tempo_clique(&self, a: Alvo) -> Option<(f32, bool)> { self.clique.filter(|c| c.0 == a).map(|c| (c.1.elapsed().as_secs_f32(), c.2)) }

    fn efeito(&self, tipo: AoClicar, cx: f32, cy: f32, q: f32, c: Cor) {
        if q >= 0.6 { return; } let p = &self.pincel; let k = q / 0.6; let a = 1. - k;
        match tipo {
            AoClicar::Nada => {}
            AoClicar::Onda => { let r = 6. + 34. * k.sqrt(); p.halo(cx, cy, r, r * 0.8, c, a * 0.72); p.elipse(cx, cy, r, r * 0.8, Cor::BRANCO.com(a * 0.9), 2.2 * a + 0.3) }
            AoClicar::Brilho => { let r = 20. + 40. * k; p.halo(cx, cy, r, r, Cor::BRANCO, a); p.halo(cx, cy, r * 1.6, 9. * a + 1., c, a); p.halo(cx, cy, 5. * a + 1., r, c, a) }
            AoClicar::Bolhas => for i in 0..11 { let g = i as f32 * 2.4; let d = (10. + (i * 7 % 5) as f32 * 7.) * k.sqrt(); let (x, y) = (cx + g.cos() * d, cy + g.sin() * d * 0.6 - 34. * k * k); let r = 2. + (i * 5 % 4) as f32; p.halo(x, y, r, r, c, a * 0.6); p.elipse(x, y, r, r, Cor::BRANCO.com(a), 0.9) },
        }
    }

    fn iniciar(&self, t: &Tema, c: &Config) {
        let e = if self.sobre == Alvo::Iniciar { self.entrada } else { 0. }; let q = self.tempo_clique(Alvo::Iniciar); let o = self.m.orbe; let base = t.estilo.medidas().2; let p = &self.pincel;
        let (cx, cy) = (o.x + o.w / 2., if base > ALT { Y + ALT - base / 2. - 1. } else { Y + ALT / 2. - if t.estilo.redondo() { 1.5 } else { 0. } });
        if let Some(q) = q { self.efeito(c.ao_clicar, cx, cy, q.0, t.luz) } p.halo(cx, cy, base * 1.1, base * 1.1, t.luz, 0.85 * e);
        let d = (base + 3. * e) * aperto(q.map(|q| q.0));
        if let Some((b, w, a)) = &self.orbe { let k = d / w.max(*a); p.imagem(b, Ret::novo(cx - w * k / 2., cy - a * k / 2., w * k, a * k), 1.) } else { p.orbe(cx, cy, d, t) }
    }

    fn botao(&self, a: &App, i: usize, ativa: isize, t: &Tema, cfg: &Config) {
        let (p, c, pres) = (&self.pincel, self.m.cel[i], a.presenca()); let esc = self.m.esc[i] * pres; let calor = if self.sobre == Alvo::App(i) { self.entrada } else { 0. }; let (aberto, ativo) = (!a.janelas.is_empty(), a.janelas.contains(&ativa));
        let red = t.estilo.redondo(); let (cx, chao) = (c.x + c.w / 2., Y + ALT - if red { 3. } else { 0. }); let q = self.tempo_clique(Alvo::App(i)); let (b, n) = (|v: f32| Cor::BRANCO.com(v * pres), |v: f32| Cor::PRETO.com(v * pres));
        let r = Ret::novo(c.x + 1., Y + 1.5, (c.w - 2.).max(0.), chao - Y - 3.); let forca = if ativo { 1. } else if aberto { 0.42 } else { 0. }; let alto = f32::max(forca, calor * 0.75);
        if alto > 0.02 && pres > 0.3 {
            // a luz com a cor do icone segue o mouse, como no Windows 7
            let luz_viva = |raio: f32| if calor > 0. || ativo { p.dentro(r, raio, || { p.halo(if calor > 0. { self.luz } else { cx }, r.base(), 48., 36., a.cor, calor + if ativo { 0.3 } else { 0. }); p.halo(self.luz, r.base() - 2., 20., 15., Cor::BRANCO, 0.8 * calor) }) };
            match t.estilo {
                Estilo::Win7 | Estilo::Vista => {
                    if a.janelas.len() > 1 { p.borda(Ret { x: r.x + 3., ..r }, 3., b(0.4), b(0.3), 1.) }
                    p.cheio(Ret { a: r.a * 0.48, ..r }, 2.5, b(0.62 * alto), b(0.26 * alto)); p.cheio(Ret { y: r.y + r.a * 0.48, a: r.a * 0.52, ..r }, 2.5, b(0.1 * alto), b(0.24 * alto)); luz_viva(2.5);
                    p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 3., n(0.62), n(0.62), 1.); p.borda(Ret::novo(r.x + 1.5, r.y + 1.5, r.w - 3., r.a - 3.), 2., b(0.35 + 0.5 * alto), b(0.2 + 0.3 * alto), 1.);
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
        if let Some(q) = q { self.efeito(cfg.ao_clicar, cx, Y + ALT / 2., q.0, a.cor) }
        let abre = q.filter(|q| q.1).map(|q| q.0); let (pulo, zoom, giro) = match cfg.ao_abrir { AoAbrir::Tudo => (true, true, false), AoAbrir::Pulo => (true, false, false), AoAbrir::Zoom => (false, true, false), AoAbrir::Giro => (false, false, true), AoAbrir::Nada => (false, false, false) };
        let s = PEQ as f32 * esc * aperto(q.map(|q| q.0)); let sobe = abre.filter(|_| pulo).map_or(0., |q| (q * PI / 0.4).sin().abs() * 18. * (1. - q / 1.2).max(0.));
        let folga = if red { 2.5 } else { 4. }; let mut r = Ret::novo(cx - s / 2., chao - folga - s - sobe, s, s); if s == PEQ as f32 { r.x = r.x.round(); r.y = r.y.round() } // nitido quando parado
        if esc > 1.05 { p.halo(cx, r.base() - 1., s * 0.55, 4., Cor::PRETO, 0.43) }
        if let Some((peq, grd)) = self.bmps.get(&a.id) {
            let img = if s * self.e <= 26. { peq } else { grd }; let volta = abre.filter(|q| giro && *q < 0.7).map_or(0., |q| { let k = q / 0.7; 2. * PI * (1. - (1. - k).powi(3)) });
            if volta != 0. { p.girado(volta, cx, r.y + s / 2., || p.imagem(img, r, pres)) } else { p.imagem(img, r, pres) }
            if let Some(q) = abre.filter(|q| zoom && *q < 0.55) { let k = q / 0.55; let z = s * (1. + 1.5 * k); p.imagem(grd, Ret::novo(cx - z / 2., r.y + s / 2. - z / 2. - 14. * k, z, z), 0.65 * (1. - k)) }
        }
        if aberto { match t.estilo {
            Estilo::Win7 | Estilo::Vista | Estilo::Frutiger => {}
            Estilo::Neon => { let l = c.w * if ativo { 0.36 } else { 0.18 }; p.halo(cx, chao - 1.5, l * 1.6, 6., a.cor, 0.9 * pres); p.linha(cx - l, chao - 1.5, cx + l, chao - 1.5, a.cor.com(pres), 2.) }
            Estilo::Mac => { let l = if ativo { 2.2 } else { 1.5 }; let c = if ativo { t.texto } else { t.texto.com(0.65) }; p.disco(cx, chao - 1.8, l, 1.4, c, c) }
            _ => { p.halo(cx, chao - 1.5, if ativo { 14. } else { 8. }, 3.5, a.cor, pres); p.halo(cx, chao - 1.5, if ativo { 8. } else { 4. }, 2., Cor::BRANCO, pres) }
        } }
    }
}

/// Icone encolhe e volta com um leve exagero ao clicar.
fn aperto(q: Option<f32>) -> f32 { match q { Some(q) if q < 0.5 => 1. - 0.3 * (-q * 7.).exp() * (q * 17.).cos(), _ => 1. } }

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
    #[test] fn icone_saindo_libera_espaco() { let s = esp(1920.); let l = |p: f32| medir(&[1., p, 1.], &s, 0., 0., true, true).cel.iter().map(|c| c.w).collect::<Vec<_>>(); assert_eq!(l(0.)[1], 0.); assert!(l(0.5)[1] < l(1.)[1]); assert_eq!(l(0.)[2], l(1.)[2]); }
}
