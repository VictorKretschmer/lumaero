//! O player solto na tela, em varios formatos. Uma janela so, sem vidro do Windows: o que e transparente deixa o clique passar.
use crate::{desenho::{Pincel, Ret}, musica::{tempo, Faixa, Medidor, COLUNAS}, tema::{Cor, Estilo, Tema}, tocador::{pode, simbolo, Botao, Imagem}, win};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};
use windows::Win32::{Foundation::*, UI::WindowsAndMessaging::*};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Forma { Original, Vidro, Midia, Vinil, Cd, Fita, Bolso, Retro, Ilha, Bolha, Aquario, Minimo }
use Forma::*;
impl Forma {
    pub const TODOS: [(Forma, &'static str); 12] = [(Original, "Combinar com o tema"), (Vidro, "Vidro Aero"), (Midia, "Mídia clássica"), (Vinil, "Disco de vinil"), (Cd, "CD na caixinha"), (Fita, "Fita cassete"), (Bolso, "Player de bolso"), (Retro, "Rádio retrô"), (Ilha, "Ilha"), (Bolha, "Bolha"), (Aquario, "Aquário"), (Minimo, "Só o essencial")];
    pub fn no(self, e: Estilo) -> Forma { if self != Original { return self; } match e { Estilo::Win7 | Estilo::Vista | Estilo::Xp => Midia, Estilo::Novo7 | Estilo::Novo10 | Estilo::Novo11 => Vidro, Estilo::Win10 | Estilo::Win11 | Estilo::Win8 => Minimo, Estilo::Frutiger => Aquario, Estilo::Liquid => Bolha, Estilo::Mac => Ilha, Estilo::Neon => Vinil, Estilo::Metal => Cd } }
    pub fn tam(self) -> (f32, f32) { match self { Original | Vidro => (304., 104.), Midia => (334., 96.), Vinil => (212., 246.), Cd => (224., 254.), Fita => (274., 176.), Bolso => (154., 254.), Retro => (294., 122.), Ilha => (324., 100.), Bolha => (196., 196.), Aquario => (244., 184.), Minimo => (304., 66.) } }
    fn botao(self, b: Botao) -> Option<Ret> {
        let c = |x: f32, y: f32, r: f32| Some(Ret::novo(x - r, y - r, r * 2., r * 2.));
        let (cx, cy, vao, r, g) = match self { Original | Vidro => (196., 77., 40., 13., 16.), Midia => (178., 55., 40., 14., 23.), Vinil => (106., 102., 46., 17., 21.), Cd => (118., 104., 46., 17., 21.), Fita => (137., 151., 36., 12., 13.), Bolso => (77., 184., 38., 13., 20.), Retro => (232., 94., 27., 11., 12.), Ilha => (206., 70., 38., 12., 15.), Bolha => (98., 100., 46., 16., 20.), Aquario => (122., 156., 40., 13., 17.), Minimo => (256., 31., 30., 12., 14.) };
        match b { Botao::Volta => c(cx - vao, cy, r), Botao::Toca => c(cx, cy, g), Botao::Pula => c(cx + vao, cy, r), Botao::Regua => match self { Original | Vidro => Some(Ret::novo(102., 48., 188., 12.)), Midia => Some(Ret::novo(12., 10., 310., 12.)), Vinil => Some(Ret::novo(26., 229., 160., 11.)), Cd => Some(Ret::novo(36., 234., 170., 12.)), Fita => Some(Ret::novo(30., 114., 214., 12.)), Bolso => Some(Ret::novo(22., 102., 110., 12.)), Retro => Some(Ret::novo(14., 88., 176., 12.)), Ilha => Some(Ret::novo(98., 41., 210., 12.)), Bolha => None, Aquario => Some(Ret::novo(18., 122., 208., 12.)), Minimo => Some(Ret::novo(64., 48., 150., 12.)) }, _ => None }
    }
    /// Os botoes ficam sobre o desenho e so aparecem com o mouse.
    fn escondidos(self) -> bool { matches!(self, Vinil | Cd | Bolha | Minimo | Ilha) }
    fn gira(self) -> bool { matches!(self, Vinil | Cd | Fita | Bolha | Aquario) }
}
const BOTOES: [Botao; 4] = [Botao::Volta, Botao::Toca, Botao::Pula, Botao::Regua];
fn cinza(v: f32, a: f32) -> Cor { Cor { r: v, g: v, b: v, a } }
fn cor(h: u32, a: f32) -> Cor { Cor { r: (h >> 16 & 255) as f32 / 255., g: (h >> 8 & 255) as f32 / 255., b: (h & 255) as f32 / 255., a } }
fn mistura(a: Cor, b: Cor, k: f32) -> Cor { let m = |x: f32, y: f32| x + (y - x) * k; Cor { r: m(a.r, b.r), g: m(a.g, b.g), b: m(a.b, b.b), a: m(a.a, b.a) } }

/// O que muda de um quadro para outro.
#[derive(Clone, Default)]
struct Pose { calor: [f32; 4], quente: f32, giro: f32, fase: f32, segura: Option<Botao>, k: f32 }
struct Cena<'a> { p: &'a Pincel, d: Forma, f: &'a Faixa, som: Option<&'a Medidor>, capa: &'a Imagem, t: &'a Tema, c: Cor, o: &'a Pose, ch: u64 }
/// Tudo o que muda as partes paradas do desenho.
fn chave_de(d: Forma, f: &Faixa, t: &Tema, o: &Pose) -> u64 { crate::desenho::chave((d as u8, &f.titulo, &f.artista, (f.tocando, f.volta, f.pula, f.busca), f.capa.as_ref().map(|c| std::sync::Arc::as_ptr(c) as usize), [t.luz, t.orbe_claro, t.orbe_escuro, t.texto, da_capa(f, t)].map(|c| c.bits()), o.calor.map(f32::to_bits), o.quente.to_bits(), o.segura.map(|s| s as u8))) }
impl Cena<'_> {
    fn parado(&self, n: u8, f: impl Fn()) { self.p.guardado(n, self.ch, f) }
    fn sombra(&self, r: Ret, raio: f32) { for i in 1..=3 { let i = i as f32; let k = Cor::PRETO.com(0.085); self.p.cheio(Ret::novo(r.x - i * 0.8, r.y - i * 0.8 + 1., r.w + i * 1.6, r.a + i * 1.6), raio + i, k, k) } }
    fn letra(&self, s: &str, r: Ret, tam: f32, forte: bool, centro: bool, c: Cor) { let s1 = if c.r > 0.5 { Cor::PRETO.com(0.6 * c.a) } else { Cor::BRANCO.com(0.5 * c.a) }; self.p.texto(s, Ret { y: r.y + 1., ..r }, tam, forte, centro, s1); self.p.texto(s, r, tam, forte, centro, c) }
    fn nomes(&self, r: Ret, tam: f32, centro: bool, c: Cor) { if self.f.artista.is_empty() { return self.letra(&self.f.titulo, Ret::novo(r.x, r.y + r.a / 2. - tam * 0.75, r.w, tam * 1.5), tam, true, centro, c); } let m = r.a * 0.54; self.letra(&self.f.titulo, Ret { a: m, ..r }, tam, true, centro, c); self.letra(&self.f.artista, Ret::novo(r.x, r.y + m, r.w, r.a - m), tam * 0.84, false, centro, c.com(c.a * 0.85)) }
    /// Capa sem brilho, para girar.
    fn capa_lisa(&self, r: Ret, raio: f32) { self.p.dentro(r, raio, || self.capa.crua(self.p, r, self.t)) }
    fn regua(&self, vazio: Cor, cheio: Cor) {
        let Some(r) = self.d.botao(Botao::Regua) else { return }; if self.f.dura <= 0. { return; } let q = self.o.calor[3]; let g = 1.8 + q; let y = r.y + r.a / 2.; self.p.cheio(Ret::novo(r.x, y - g, r.w, g * 2.), g, vazio, vazio); let w = (r.w * self.o.k).max(g * 2.); self.p.cheio(Ret::novo(r.x, y - g, w, g * 2.), g, mistura(cheio, Cor::BRANCO, 0.6).com(cheio.a), cheio);
        if self.f.busca && q > 0.02 { let x = r.x + r.w * self.o.k; self.p.halo(x, y, 11., 11., cheio, 0.7 * q); self.p.bola(x, y, 5. * q, 5. * q, -2., Cor::BRANCO, cor(0xC2D6EE, 1.)) }
    }
    /// Os tres botoes. `disco` desenha o fundo de cada um: (centro, raio, calor, e o de tocar).
    fn botoes(&self, letra: Cor, alfa: f32, disco: impl Fn(f32, f32, f32, f32, bool)) {
        if alfa < 0.02 { return; } for (i, b) in BOTOES.iter().enumerate().take(3) { let Some(z) = self.d.botao(*b) else { continue }; let ok = pode(*b, self.f); let v = if ok { self.o.calor[i] } else { 0. }; let (cx, cy, r) = (z.x + z.w / 2., z.y + z.a / 2., z.w / 2. * if self.o.segura == Some(*b) { 0.91 } else { 1. }); disco(cx, cy, r, v, i == 1); let tam = r * if i == 1 { 0.86 } else { 0.92 }; let c = letra.com(letra.a * alfa * if ok { 1. } else { 0.35 }); self.p.simbolo_de(simbolo(*b, self.f.tocando), z, tam, c) }
    }
    /// Bolinhas de vidro escuro por cima do desenho, com o mouse perto.
    fn botoes_soltos(&self) { let a = self.o.quente; let p = self.p; self.botoes(Cor::BRANCO, a, |x, y, r, v, _| { p.disco(x, y, r, r, Cor::PRETO.com(0.42 * a), Cor::PRETO.com(0.62 * a)); if v > 0.01 { p.halo(x, y, r * 1.4, r * 1.4, self.c, 0.8 * v * a) } p.dentro(Ret::novo(x - r, y - r, r * 2., r * 2.), r, || p.disco(x, y - r * 0.75, r, r * 0.75, Cor::BRANCO.com(0.4 * a), Cor::BRANCO.com(0.08 * a))); p.elipse(x, y, r - 0.5, r - 0.5, Cor::BRANCO.com((0.55 + 0.4 * v) * a), 1.) }) }
    /// Botoes redondos de gel, da cor do tema no de tocar.
    fn botoes_de_gel(&self, letra: Cor) { let (p, t) = (self.p, self.t); self.botoes(letra, 1., |x, y, r, v, toca| { if v > 0.01 { p.halo(x, y, r * 1.6, r * 1.6, t.luz, 0.8 * v) } if toca { p.bola(x, y, r, r, -r * 0.3, t.orbe_claro, t.orbe_escuro) } else { p.disco(x, y, r, r, Cor::BRANCO.com(0.3 + 0.35 * v), Cor::BRANCO.com(0.1 + 0.15 * v)) } p.dentro(Ret::novo(x - r, y - r, r * 2., r * 2.), r, || p.disco(x, y - r * 0.62, r * 0.86, r * 0.6, Cor::BRANCO.com(0.75), Cor::BRANCO.com(0.1))); p.elipse(x, y, r - 0.5, r - 0.5, Cor::BRANCO.com(0.8), 1.) }) }
    fn som_em(&self, i: usize, de: usize) -> f32 { self.som.map_or(0., |s| s.hist[COLUNAS - de + i]) }
    fn bate(&self) -> f32 { self.som.map_or(0., |s| s.batida) }
    fn desenhar(&self) {
        let (p, t, o, c) = (self.p, self.t, self.o, self.c); let b = |a: f32| Cor::BRANCO.com(a); let n = |a: f32| Cor::PRETO.com(a); let bate = self.bate(); let (w, a) = self.d.tam();
        match self.d {
            Original | Vidro => {
                let r = Ret::novo(4., 3., w - 8., a - 8.); self.parado(0, || { self.sombra(r, 11.); p.cheio(r, 11., t.orbe_claro.com(0.62), t.orbe_escuro.com(0.82)) }); p.dentro(r, 11., || { p.halo(50., a, 150., 60., c, 0.75 + 0.25 * bate); for i in 0..COLUNAS { let h = 26. * self.som_em(i, COLUNAS); let l = r.w / COLUNAS as f32; if h > 0.5 { p.cheio(Ret::novo(r.x + i as f32 * l, r.base() - h, l - 1.2, h), 1., b(0.3), b(0.04)) } } });
                self.parado(1, || { p.dentro(r, 11., || p.cheio(Ret { a: 38., ..r }, 0., b(0.5), b(0.07))); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 11., b(0.9), b(0.35), 1.); self.nomes(Ret::novo(102., 9., 190., 37.), 13.5, false, b(1.)); self.botoes_de_gel(b(1.)) });
                let z = 78. + 2. * bate; self.capa.desenhar(p, Ret::novo(52. - z / 2., 51. - z / 2., z, z), 7., t); self.regua(n(0.4), t.luz.com(1.))
            }
            Midia => {
                let r = Ret::novo(4., 3., w - 8., a - 8.); self.parado(0, || { self.sombra(r, 9.); p.cheio(r, 9., cor(0x33475C, 0.93), cor(0x05090F, 0.95)) }); p.dentro(r, 9., || p.halo(178., a - 4., 120., 46., cor(0x2D9CFF, 1.), 0.5 + 0.4 * bate));
                self.parado(1, || { p.dentro(r, 9., || p.cheio(Ret { a: 42., ..r }, 0., b(0.36), b(0.06))); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 9., b(0.6), b(0.15), 1.); self.nomes(Ret::novo(14., 34., 104., 36.), 12.5, false, b(1.)); self.capa.desenhar(p, Ret::novo(270., 30., 52., 52.), 4., t);
                    self.botoes(b(1.), 1., |x, y, r, v, toca| { p.halo(x, y, r * 1.45, r * 1.45, cor(0x4CC3FF, 1.), if toca { 0.45 + 0.5 * v } else { 0.8 * v }); if toca { p.bola(x, y, r, r, r * 0.55, cor(0x5FD0FF, 1.), cor(0x0B3C86, 1.)) } else { p.disco(x, y, r, r, cor(0x51667C, 1.), cor(0x141D29, 1.)) } p.dentro(Ret::novo(x - r, y - r, r * 2., r * 2.), r, || p.disco(x, y - r * 0.7, r * 0.9, r * 0.66, b(0.8), b(0.12))); p.elipse(x, y, r - 0.5, r - 0.5, cinza(0.85, 0.9), 1.3) }) });
                self.regua(n(0.55), cor(0x39B3FF, 1.)); let q = format!("{} / {}", tempo(o.k * self.f.dura), tempo(self.f.dura)); p.guardado(2, crate::desenho::chave(&q), || p.texto(&q, Ret::novo(14., 70., 104., 13.), 9.5, false, false, cor(0x9CCBF2, 1.)));
                for i in 0..7 { let h = 3. + 40. * self.som_em(i * 2, 14); p.cheio(Ret::novo(236. + i as f32 * 4.4, 82. - h, 3.2, h), 0.5, cor(0x9FE0FF, 0.95), cor(0x1C78D8, 0.9)) }
            }
            Vinil => {
                let (x, y, r) = (106., 102., 95.); self.parado(0, || { p.halo(x, y + 4., r + 9., r + 9., Cor::PRETO, 0.75); p.disco(x, y, r, r, cinza(0.16, 1.), cinza(0.035, 1.)); for i in 0..9 { let q = 42. + i as f32 * 6.; p.elipse(x, y, q, q, b(if i % 3 == 0 { 0.1 } else { 0.045 }), 1.) }
                // o brilho fica parado; so o rotulo gira
                for g in [-0.72f32, 2.42] { let q = |g: f32, r: f32| (x + g.cos() * r, y + g.sin() * r); p.poligono(&[(x, y), q(g - 0.2, r - 1.), q(g, r), q(g + 0.2, r - 1.)], b(0.13), b(0.13)) } });
                if bate > 0.02 { p.halo(x, y, 58., 58., c, 0.55 * bate) } p.girado(o.giro, x, y, || { self.capa_lisa(Ret::novo(x - 35., y - 35., 70., 70.), 35.); p.elipse(x, y, 35., 35., n(0.6), 1.5) }); p.disco(x, y, 4., 4., cinza(0.95, 1.), cinza(0.6, 1.)); p.elipse(x, y, r - 0.5, r - 0.5, b(0.22), 1.);
                // braco: anda para dentro conforme a musica passa; pausado, descansa
                let (bx, by) = (194., 20.); let g = if self.f.tocando { 1.98 + 0.3 * o.k } else { 1.66 }; let (fx, fy) = (bx + g.cos() * 104., by + g.sin() * 104.); p.linha(bx + 1.5, by + 3., fx + 1.5, fy + 3., n(0.4), 4.); p.linha(bx, by, fx, fy, cinza(0.86, 1.), 3.); p.girado(g, fx, fy, || p.cheio(Ret::novo(fx - 9., fy - 4., 18., 8.), 2., cinza(0.95, 1.), cinza(0.55, 1.))); p.bola(bx, by, 10., 10., -4., cinza(1., 1.), cinza(0.5, 1.)); p.elipse(bx, by, 10., 10., n(0.35), 1.);
                let z = Ret::novo(8., 200., w - 16., 42.); self.parado(1, || { self.sombra(z, 9.); p.cheio(z, 9., cinza(0.24, 0.92), cinza(0.07, 0.94)); p.cheio(Ret { a: 17., ..z }, 8., b(0.2), b(0.04)); p.borda(z, 9., b(0.4), b(0.12), 1.); self.nomes(Ret::novo(20., 200., w - 40., 27.), 11., true, b(1.)) }); self.regua(b(0.2), c); self.botoes_soltos()
            }
            Cd => {
                let r = Ret::novo(5., 4., w - 10., a - 10.); self.parado(0, || { self.sombra(r, 6.); p.cheio(r, 6., cor(0xEAF5FC, 0.55), cor(0xA9C4D6, 0.62)); p.cheio(Ret { w: 16., ..r }, 5., cinza(0.2, 0.85), cinza(0.08, 0.9)); for i in 0..14 { p.linha(9., 18. + i as f32 * 16., 17., 18. + i as f32 * 16., b(0.16), 2.) } });
                let (x, y, q) = (118., 104., 90.); p.halo(x, y + 3., q + 6., q + 6., Cor::PRETO, 0.5); p.disco(x, y, q, q, cinza(0.96, 1.), cinza(0.74, 1.)); p.girado(o.giro, x, y, || self.capa_lisa(Ret::novo(x - 84., y - 84., 168., 168.), 84.));
                // arco-iris do reflexo, parado como na vida real
                self.parado(1, || { for (i, h) in [0xFF6B8Bu32, 0xFFD25E, 0x7DF08A, 0x5BC8FF, 0xB48CFF].iter().enumerate() { for m in [0., PI] { let g = -1.15 + i as f32 * 0.15 + m; let e = |g: f32| (x + g.cos() * 88., y + g.sin() * 88.); p.poligono(&[(x, y), e(g), e(g + 0.08), e(g + 0.16)], cor(*h, 0.3), cor(*h, 0.3)) } }
                p.elipse(x, y, q - 0.5, q - 0.5, b(0.85), 1.2); p.disco(x, y, 23., 23., cinza(0.98, 0.85), cinza(0.8, 0.85)); p.elipse(x, y, 23., 23., b(0.9), 1.); p.disco(x, y, 9., 9., cor(0x44606F, 1.), cor(0x6D8A9A, 1.)); p.elipse(x, y, 9., 9., n(0.35), 1.);
                p.poligono(&[(r.x + 40., r.y + 1.), (r.x + 110., r.y + 1.), (r.x + 22., r.y + 130.), (r.x + 18., r.y + 64.)], b(0.3), b(0.02)); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 6., b(0.95), b(0.45), 1.3); self.nomes(Ret::novo(30., 198., w - 46., 34.), 12.5, true, cor(0x0E2A3C, 1.)) }); self.regua(n(0.25), c); self.botoes_soltos()
            }
            Fita => {
                // capa clara ou cinza: escurece e aviva, para a fita ter cor
                let c = viva(c);
                let r = Ret::novo(5., 4., w - 10., a - 10.); self.parado(0, || { self.sombra(r, 11.); p.cheio(r, 11., mistura(c, Cor::BRANCO, 0.32).com(0.97), mistura(c, Cor::PRETO, 0.45).com(0.98)); p.cheio(Ret { a: 30., ..r }, 11., b(0.35), b(0.02)); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 11., b(0.75), n(0.3), 1.2); for (x, y) in [(15., 14.), (w - 15., 14.), (15., a - 16.), (w - 15., a - 16.)] { p.disco(x, y, 3.2, 3.2, cinza(0.95, 1.), cinza(0.45, 1.)) }
                    let e = Ret::novo(24., 14., w - 48., 116.); p.cheio(e, 6., cor(0xFFFDF4, 1.), cor(0xEDE6D3, 1.)); p.cheio(Ret::novo(e.x, 48., e.w, 5.), 0., c, c); p.cheio(Ret::novo(e.x, 55., e.w, 3.), 0., mistura(c, Cor::BRANCO, 0.5), mistura(c, Cor::BRANCO, 0.5)); p.texto("A", Ret::novo(30., 17., 18., 26.), 19., true, true, c); p.texto(&self.f.titulo, Ret::novo(54., 16., 180., 17.), 12.5, true, false, cinza(0.12, 1.)); p.texto(&self.f.artista, Ret::novo(54., 31., 180., 15.), 10.5, false, false, cinza(0.3, 1.)) });
                let j = Ret::novo(62., 63., 150., 46.); p.cheio(j, 23., cinza(0.1, 1.), cinza(0.2, 1.)); let y = 86.; p.dentro(j, 23., || { for (x, k) in [(92., 1. - o.k), (182., o.k)] { let q = 19. + 21. * k; p.disco(x, y, q, q, cor(0x4A3226, 1.), cor(0x2A1A12, 1.)); p.elipse(x, y, q, q, b(0.12), 1.) } }); p.cheio(Ret { a: 18., ..j }, 18., b(0.22), b(0.02)); p.borda(j, 23., n(0.7), b(0.6), 1.2);
                for x in [92., 182.] { p.disco(x, y, 15., 15., cinza(1., 1.), cinza(0.82, 1.)); p.disco(x, y, 9.5, 9.5, cinza(0.14, 1.), cinza(0.1, 1.)); p.girado(o.giro * 0.8, x, y, || for i in 0..6 { p.girado(o.giro * 0.8 + i as f32 * TAU / 6., x, y, || p.cheio(Ret::novo(x - 1.6, y - 10., 3.2, 4.8), 0.8, cinza(0.95, 1.), cinza(0.95, 1.))) }) }
                self.regua(n(0.22), c); self.parado(1, || { p.poligono(&[(66., a - 7.), (74., 134.), (200., 134.), (208., a - 7.)], n(0.28), n(0.42)); self.botoes(b(1.), 1., |x, y, r, v, _| { p.disco(x, y, r, r, cinza(0.42 + 0.3 * v, 1.), cinza(0.12, 1.)); p.elipse(x, y, r - 0.5, r - 0.5, b(0.5 + 0.4 * v), 1.) }) })
            }
            Bolso => {
                let r = Ret::novo(5., 4., w - 10., a - 10.); self.parado(0, || { self.sombra(r, 17.); p.cheio(r, 17., mistura(c, Cor::BRANCO, 0.55).com(1.), mistura(c, Cor::PRETO, 0.18).com(1.)); p.cheio(Ret::novo(r.x + 3., r.y + 2., 22., r.a - 4.), 12., b(0.6), b(0.12)); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 17., b(0.95), n(0.25), 1.3) }); let s = Ret::novo(15., 15., w - 30., 108.);
                self.parado(1, || { p.cheio(Ret::novo(s.x - 2., s.y - 2., s.w + 4., s.a + 4.), 6., cinza(0.08, 1.), cinza(0.2, 1.)); p.cheio(s, 4., cor(0xF4FAFF, 1.), cor(0xB9D8F2, 1.)); p.dentro(s, 4., || { p.cheio(Ret { a: 14., ..s }, 0., cor(0xE8EEF4, 1.), cor(0xB4C0CC, 1.)); p.texto("Tocando agora", Ret::novo(s.x, s.y, s.w, 14.), 9., true, true, cinza(0.2, 1.)) });
                self.capa.desenhar(p, Ret::novo(55., 32., 44., 44.), 3., t); p.texto(&self.f.titulo, Ret::novo(19., 77., 116., 14.), 10.5, true, true, cinza(0.1, 1.)); p.texto(&self.f.artista, Ret::novo(19., 90., 116., 12.), 9., false, true, cinza(0.3, 1.)) }); self.regua(n(0.22), cor(0x2C86E0, 1.)); self.parado(2, || { p.poligono(&[(s.x + 52., s.y), (s.dir(), s.y), (s.dir(), s.y + 60.)], b(0.35), b(0.05));
                let (x, y) = (77., 184.); p.disco(x, y, 53., 53., cinza(1., 1.), cinza(0.86, 1.)); p.elipse(x, y, 53., 53., n(0.18), 1.); let dc = Cor { r: 0.3, g: 0.34, b: 0.4, a: 1. }; self.botoes(dc, 1., |x, y, r, v, toca| { if v > 0.01 { p.halo(x, y, r * 1.3, r * 1.3, t.luz, 0.8 * v) } if toca { p.disco(x, y, r + 1., r + 1., mistura(c, Cor::BRANCO, 0.75).com(1.), mistura(c, Cor::BRANCO, 0.4).com(1.)); p.elipse(x, y, r + 1., r + 1., n(0.2), 1.) } }) })
            }
            Retro => {
                let r = Ret::novo(5., 4., w - 10., a - 10.); self.sombra(r, 5.); p.cheio(r, 5., cor(0x8E99A8, 1.), cor(0x3B4552, 1.)); p.cheio(Ret::novo(r.x + 1., r.y + 1., r.w - 2., 9.), 4., b(0.4), b(0.05)); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 5., b(0.8), n(0.6), 1.3);
                let s = Ret::novo(14., 15., w - 28., 68.); p.cheio(s, 3., cor(0x04140A, 1.), cor(0x0A2413, 1.)); p.borda(s, 3., n(0.8), b(0.35), 1.); let v = cor(0x5BFF8A, 1.); let q = tempo(o.k * self.f.dura); p.texto(&q, Ret::novo(24., 20., 80., 34.), 25., true, false, v.com(0.25)); p.texto(&q, Ret::novo(23., 19., 80., 34.), 25., true, false, v);
                // o nome passa correndo quando nao cabe
                let z = Ret::novo(22., 60., s.w - 16., 17.); let nome = if self.f.artista.is_empty() { self.f.titulo.clone() } else { format!("{} - {}", self.f.artista, self.f.titulo) }; let l = p.largura_de(&nome, 11.5); p.dentro(z, 0., || if l <= z.w { p.texto(&nome, z, 11.5, false, false, v) } else { let u = l + 40.; let x = z.x - (o.fase * 26.) % u; for x in [x, x + u] { p.texto(&nome, Ret::novo(x, z.y, l + 8., z.a), 11.5, false, false, v) } });
                for i in 0..15 { let h = (self.som_em(i * 2, 30) * 9.).round() as i32; for j in 0..9 { let k = if j >= 7 { cor(0xFF5A4A, 1.) } else if j >= 5 { cor(0xFFD84A, 1.) } else { v }; let k = k.com(if j < h { 1. } else { 0.1 }); p.cheio(Ret::novo(118. + i as f32 * 10., 53. - j as f32 * 3.9, 8., 2.7), 0., k, k) } }
                for i in 0..17 { let y = 17. + i as f32 * 4.; p.linha(s.x + 1., y, s.dir() - 1., y, n(0.13), 1.) } self.regua(n(0.5), v); self.botoes(cor(0x101820, 1.), 1., |x, y, r, v, _| { let z = Ret::novo(x - r, y - r + 1., r * 2., r * 2. - 2.); p.cheio(z, 3., cinza(0.93 + 0.07 * v, 1.), cinza(0.6 + 0.2 * v, 1.)); p.borda(z, 3., b(1.), n(0.5), 1.) })
            }
            Ilha => {
                let q = o.quente * o.quente * (3. - 2. * o.quente); let (lw, la) = (196. + 122. * q, 34. + 58. * q); let r = Ret::novo((w - lw) / 2., 4., lw, la); let raio = 17. + 7. * q; self.sombra(r, raio); p.cheio(r, raio, cinza(0.09, 0.96), cinza(0.02, 0.97)); p.dentro(r, raio, || p.halo(r.x + 30., r.base(), 110., 40., c, 0.35 + 0.4 * bate)); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), raio, b(0.3), b(0.1), 1.);
                let z = 24. + 50. * q; self.capa.desenhar(p, Ret::novo(r.x + 5. + 4. * q, r.y + 5. + 4. * q, z, z), 7. + 4. * q, t); let x = r.x + z + 12. + 6. * q;
                if q < 0.99 { p.camada(r, 1. - q, || { self.letra(&self.f.titulo, Ret::novo(x, r.y, r.dir() - x - 34., 34.), 11.5, true, false, b(1.)); for i in 0..5 { let h = 3. + 15. * self.som_em(i * 2, 10); p.cheio(Ret::novo(r.dir() - 30. + i as f32 * 4., r.y + 17. - h / 2., 2.6, h), 1.3, mistura(c, Cor::BRANCO, 0.4), c) } }) }
                if q > 0.01 { p.camada(r, q, || { self.nomes(Ret::novo(98., 9., 210., 32.), 12.5, false, b(1.)); self.regua(b(0.2), mistura(c, Cor::BRANCO, 0.35)); self.botoes(b(1.), 1., |x, y, r, v, _| if v > 0.01 { p.disco(x, y, r, r, b(0.28 * v), b(0.16 * v)) }) }) }
            }
            Bolha => {
                let (x, y) = (98., 98.); let r = 82. + 4. * bate; p.halo(x, y + 6., r + 8., r + 8., Cor::PRETO, 0.4); p.disco(x, y, r, r, c.com(0.25), mistura(c, Cor::BRANCO, 0.35).com(0.62)); self.capa_lisa(Ret::novo(x - 62., y - 62., 124., 124.), 62.); p.elipse(x, y, 62., 62., b(0.75), 1.5);
                p.dentro(Ret::novo(x - 62., y - 62., 124., 124.), 62., || { p.cheio(Ret::novo(x - 62., y + 16., 124., 46.), 0., n(0.05), n(0.72)); self.nomes(Ret::novo(x - 44., y + 25., 88., 27.), 10.5, true, b(1.)) });
                for i in 0..7 { let i = i as f32; let g = i * 2.4; let k = (o.fase * (0.1 + 0.02 * i) + i * 0.29).fract(); let (bx, by) = (x + g.sin() * 68. + (o.fase * 1.3 + g).sin() * 4., y + 66. - 134. * k); if ((bx - x).powi(2) + (by - y).powi(2)).sqrt() < r - 8. { let q = 2.5 + (i * 1.7) % 4.; let al = (k * PI).sin(); p.disco(bx, by, q, q, b(0.1 * al), b(0.45 * al)); p.elipse(bx, by, q, q, b(0.75 * al), 0.8); p.disco(bx - q * 0.3, by - q * 0.35, q * 0.3, q * 0.3, b(0.95 * al), b(0.5 * al)) } }
                p.elipse(x, y, r - 0.7, r - 0.7, b(0.85), 1.6); p.dentro(Ret::novo(x - r, y - r, r * 2., r * 2.), r, || { p.disco(x, y - r * 0.68, r * 0.72, r * 0.42, b(0.72), b(0.03)); p.halo(x + r * 0.45, y + r * 0.72, r * 0.45, r * 0.24, Cor::BRANCO, 0.55) }); self.botoes_soltos();
                if o.k > 0. { for i in 0..(o.k * 60.) as i32 { let g = -PI / 2. + i as f32 * TAU / 60.; p.disco(x + g.cos() * 72., y + g.sin() * 72., 1.6, 1.6, b(0.95), b(0.8)) } }
            }
            Aquario => {
                let r = Ret::novo(5., 4., w - 10., a - 10.); self.sombra(r, 15.); p.cheio(r, 15., cor(0xDFF6FF, 0.5), cor(0x8FD8F5, 0.45)); p.dentro(r, 15., || {
                    let onda = |x: f32, m: f32| 62. - 14. * o.k + (x * 0.045 + o.fase * 1.6 + m).sin() * (2.2 + 4. * bate) + (x * 0.09 - o.fase * 1.1).sin() * 1.4; let agua = |m: f32, c0: Cor, c1: Cor| { let mut q: Vec<(f32, f32)> = (0..=26).map(|i| { let x = r.x + i as f32 * r.w / 26.; (x, onda(x, m)) }).collect(); q.push((r.dir(), r.base())); q.push((r.x, r.base())); p.poligono(&q, c0, c1) };
                    agua(1.8, cor(0x6FD3F2, 0.6), cor(0x0E78B8, 0.6)); agua(0., cor(0x4FC4EE, 0.75), cor(0x0A5C9E, 0.92)); for i in 0..3 { let x = 60. + i as f32 * 66. + (o.fase * 0.4 + i as f32).sin() * 8.; p.poligono(&[(x, 60.), (x + 16., 60.), (x - 8., r.base()), (x - 42., r.base())], b(0.2), b(0.)) }
                    for (i, h) in [(0., 24.), (1., 16.), (2., 30.), (3., 20.)] { let x = 20. + i * 9.; let v = |k: f32| (x + (o.fase * 1.2 + i + k * 2.).sin() * 5. * k, r.base() - h * k); let (m, z) = (v(0.6), v(1.)); p.poligono(&[(x - 3., r.base()), (m.0 - 2.5, m.1), z, (m.0 + 2.5, m.1), (x + 3., r.base())], cor(0x7BE07A, 0.95), cor(0x1F8E4A, 0.95)) }
                    // dois peixes atravessam sem pressa
                    for (i, h, vel) in [(0., 0xFF9A3Cu32, 15.), (1., 0xFFE066, -11.)] { let u = r.w + 60.; let s = (o.fase * vel + i * 130.).rem_euclid(u) - 30.; let x = r.x + s; let y = 103. + i * 34. + (o.fase * 1.5 + i * 2.).sin() * 4.; let d = if vel > 0. { 1. } else { -1. }; let rabo = (o.fase * 9.).sin() * 2.; let k = cor(h, 1.); p.poligono(&[(x - d * 7., y), (x - d * 15., y - 5. + rabo), (x - d * 15., y + 5. + rabo)], k, k); p.disco(x, y, 9., 5.5, mistura(k, Cor::BRANCO, 0.5), k); p.disco(x + d * 5., y - 1.2, 1.2, 1.2, n(1.), n(1.)) }
                    for i in 0..8 { let i = i as f32; let k = (o.fase * (0.13 + 0.02 * i) + i * 0.37).fract(); let x = 200. + (i * 13.7) % 30. + (o.fase * 2. + i).sin() * 3.; let y = r.base() - k * (r.base() - 66.); let q = 1.8 + i % 3.; p.disco(x, y, q, q, b(0.12), b(0.5)); p.elipse(x, y, q, q, b(0.8), 0.7) }
                    p.cheio(Ret { a: 44., ..r }, 0., b(0.45), b(0.03)) });
                p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 15., b(1.), b(0.5), 1.6); self.parado(0, || { self.capa.desenhar(p, Ret::novo(17., 15., 58., 58.), 9., t); self.nomes(Ret::novo(84., 20., 142., 38.), 13., false, cor(0x063A5C, 1.)); self.botoes_de_gel(b(1.)) }); self.regua(n(0.3), b(1.))
            }
            Minimo => {
                let r = Ret::novo(4., 4., w - 8., a - 8.); let v = 0.012 + 0.42 * o.quente; p.cheio(r, 9., n(v), n(v)); if bate > 0.02 { p.halo(32., 33., 34., 34., c, 0.6 * bate) } self.parado(0, || { self.capa.desenhar(p, Ret::novo(9., 10., 46., 46.), 6., t); self.nomes(Ret::novo(64., 9., 232. - 82. * o.quente, 36.), 13., false, b(1.)); self.botoes(b(1.), o.quente, |x, y, r, v, _| if v > 0.01 { p.disco(x, y, r, r, b(0.35 * v), b(0.2 * v)) }) }); self.regua(b(0.35), b(1.))
            }
        }
    }
}
fn viva(c: Cor) -> Cor { let (n, m) = (c.r.min(c.g).min(c.b), c.r.max(c.g).max(c.b)); if m - n < 0.04 { return cor(0x2F7FB8, 1.); } let alvo = m.min(0.72); let k = |v: f32| alvo * (0.22 + 0.78 * (v - n) / (m - n)); Cor { r: k(c.r), g: k(c.g), b: k(c.b), a: 1. } }
fn da_capa(f: &Faixa, t: &Tema) -> Cor { f.capa.as_ref().map_or(t.luz, |c| c.cor).com(1.) }
/// Um estilo parado, para escolher olhando.
pub fn retrato(d: Forma, f: &Faixa, som: &Medidor, t: &Tema, e: f32) -> Option<(Vec<u8>, i32, i32)> {
    let (w, a) = d.tam(); let p = Pincel::novo((w * e).round() as i32, (a * e).round() as i32, e).ok()?; let mut capa = Imagem::default(); capa.por(&p, f.capa.as_ref()); let o = Pose { giro: 0.5, fase: 3.1, k: 0.39, quente: if d == Ilha { 1. } else { 0. }, ..Default::default() }; p.comecar(); Cena { p: &p, d, f, som: Some(som), capa: &capa, t, c: da_capa(f, t), o: &o, ch: chave_de(d, f, t, &o) }.desenhar(); p.terminar(); Some((p.sup.pixels().to_vec(), p.sup.w, p.sup.a))
}

pub struct Flutuante { pub hwnd: HWND, p: Pincel, pub e: f32, pub d: Forma, capa: Imagem, o: Pose, vel: f32, dentro: bool, sobre: Option<Botao>, puxa: Option<f32>, leva: Option<(POINT, POINT, bool)>, pub xy: (i32, i32), visto: bool, pula: bool, alfa: f32, pub rastreia: bool }
impl Flutuante {
    pub fn novo(hwnd: HWND, d: Forma, e: f32, onde: Option<[i32; 2]>, mon: RECT) -> windows::core::Result<Flutuante> {
        let (w, a) = d.tam(); let p = Pincel::novo((w * e).round() as i32, (a * e).round() as i32, e)?; let livre = win::monitor_de(&mon).1; let xy = onde.map_or((livre.right - p.sup.w - 24, livre.top + 24), |q| (q[0], q[1])); win::fora_da_espiada(hwnd);
        let mut s = Flutuante { hwnd, p, e, d, capa: Default::default(), o: Default::default(), vel: 0., dentro: false, sobre: None, puxa: None, leva: None, xy, visto: false, pula: false, alfa: 1., rastreia: false }; s.xy = s.cabe(xy); Ok(s)
    }
    fn lugar(&self, (x, y): (i32, i32)) -> RECT { RECT { left: x, top: y, right: x + self.p.sup.w, bottom: y + self.p.sup.a } }
    pub fn monitor(&self) -> RECT { win::monitor_de(&self.lugar(self.xy)).0 }
    /// Sempre inteiro na area livre, grudando de leve nas bordas.
    fn cabe(&self, xy: (i32, i32)) -> (i32, i32) { let l = win::monitor_de(&self.lugar(xy)).1; encaixar(xy, (self.p.sup.w, self.p.sup.a), &l) }
    /// Na frente de tudo ou logo acima da area de trabalho.
    pub fn camada(&self, frente: bool) { unsafe { for q in if frente { &[HWND_TOPMOST][..] } else { &[HWND_NOTOPMOST, HWND_BOTTOM][..] } { let _ = SetWindowPos(self.hwnd, Some(*q), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } } }
    pub fn esconder(&mut self) { if std::mem::take(&mut self.visto) { self.soltar(); (self.dentro, self.sobre) = (false, None); unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); } } }
    pub fn visivel(&self) -> bool { self.visto }
    fn botao(&self, x: i32, y: i32) -> Option<Botao> { if self.d.escondidos() && self.o.quente < 0.5 { return None; } let (x, y) = (x as f32 / self.e, y as f32 / self.e); BOTOES.into_iter().find(|b| self.d.botao(*b).is_some_and(|r| r.tem(x, y))) }
    fn ponto(&self, x: i32) -> f32 { self.d.botao(Botao::Regua).map_or(0., |r| ((x as f32 / self.e - r.x) / r.w).clamp(0., 1.)) }
    pub fn mexer(&mut self, q: Option<(i32, i32)>) {
        let Some((x, y)) = q else { self.rastreia = false; if self.leva.is_none() && self.puxa.is_none() { (self.dentro, self.sobre) = (false, None) } return };
        if self.puxa.is_some() { self.puxa = Some(self.ponto(x)); return; }
        if let Some((m, de, foi)) = self.leva { let mut c = POINT::default(); unsafe { let _ = GetCursorPos(&mut c); } let (dx, dy) = (c.x - m.x, c.y - m.y); if foi || dx.abs() + dy.abs() > 4 { self.leva = Some((m, de, true)); let novo = (de.x + dx, de.y + dy); let mon = win::monitor_de(&RECT { left: c.x, top: c.y, right: c.x + 1, bottom: c.y + 1 }).1; self.xy = encaixar(novo, (self.p.sup.w, self.p.sup.a), &mon); self.mostrar() } return; }
        self.dentro = true; self.sobre = self.botao(x, y)
    }
    pub fn apertar(&mut self, x: i32, y: i32, f: &Faixa, presa: bool) { match self.botao(x, y) { Some(Botao::Regua) if f.busca => self.puxa = Some(self.ponto(x)), Some(Botao::Regua) => {} Some(b) => self.o.segura = Some(b), None if !presa => { let mut c = POINT::default(); unsafe { let _ = GetCursorPos(&mut c); } self.leva = Some((c, POINT { x: self.xy.0, y: self.xy.1 }, false)) } None => {} } }
    /// O botao clicado (e o ponto da regua) e, se a pessoa arrastou, o lugar novo.
    pub fn largar(&mut self, x: i32, y: i32) -> (Option<(Botao, f32)>, Option<[i32; 2]>) { let b = self.botao(x, y); let r = self.puxa.map(|p| (Botao::Regua, p)).or(self.o.segura.filter(|s| Some(*s) == b).map(|b| (b, 0.))); let foi = self.leva.is_some_and(|l| l.2); self.soltar(); (r, foi.then_some([self.xy.0, self.xy.1])) }
    pub fn soltar(&mut self) { self.puxa = None; self.leva = None; self.o.segura = None }
    fn mostrar(&self) { self.p.sup.mostrar_com(self.hwnd, self.xy.0, self.xy.1, (self.alfa * 255.) as u8) }
    /// Um quadro. true = algo ainda se mexe.
    pub fn passo(&mut self, dt: f32, f: &Faixa, som: Option<&Medidor>, t: &Tema, apaga: bool) -> bool {
        let ir = |v: &mut f32, m: f32, vel: f32| { *v += (m - *v) * (1. - (-dt * vel).exp()); if (m - *v).abs() < 0.008 { *v = m; false } else { true } }; let mut anda = false;
        for (i, b) in BOTOES.iter().enumerate() { anda |= ir(&mut self.o.calor[i], if pode(*b, f) && (self.sobre == Some(*b) || *b == Botao::Regua && self.puxa.is_some()) { 1. } else { 0. }, 14.) }
        anda |= ir(&mut self.o.quente, if self.dentro { 1. } else { 0. }, 11.); anda |= ir(&mut self.alfa, if apaga && !self.dentro { 0.62 } else { 1. }, 6.); anda |= ir(&mut self.vel, if f.tocando { 1. } else { 0. }, 3.);
        self.o.giro = (self.o.giro + dt * 2.6 * self.vel) % (TAU * 5.); self.o.fase += dt * self.vel; self.o.k = self.puxa.unwrap_or(if f.dura > 0. { f.agora() / f.dura } else { 0. });
        // o que so tem ondas e tempo nao precisa de todos os quadros
        self.pula = !self.pula; if self.visto && !anda && self.puxa.is_none() && !self.d.gira() && self.pula { return f.tocando; } self.pintar(f, som, t); anda || f.tocando
    }
    pub fn pintar(&mut self, f: &Faixa, som: Option<&Medidor>, t: &Tema) {
        self.capa.por(&self.p, f.capa.as_ref()); self.p.comecar(); Cena { p: &self.p, d: self.d, f, som, capa: &self.capa, t, c: da_capa(f, t), o: &self.o, ch: chave_de(self.d, f, t, &self.o) }.desenhar(); self.p.terminar(); self.mostrar(); if !self.visto { self.visto = true; unsafe { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); } }
    }
}
impl Drop for Flutuante { fn drop(&mut self) { if !self.hwnd.is_invalid() { unsafe { let _ = DestroyWindow(self.hwnd); } } } }
fn encaixar((x, y): (i32, i32), (w, a): (i32, i32), l: &RECT) -> (i32, i32) { let um = |v: i32, t: i32, i: i32, f: i32| { let v = v.min(f - t).max(i); if v - i < 12 { i } else if f - t - v < 12 { (f - t).max(i) } else { v } }; (um(x, w, l.left, l.right), um(y, a, l.top, l.bottom)) }

/// Musica inventada para as amostras.
pub fn amostra() -> (Faixa, Medidor) {
    let l = 96u32; let px: Vec<u8> = (0..l * l).flat_map(|i| { let (x, y) = ((i % l) as f32, (i / l) as f32); let sol = ((x - 62.).powi(2) + (y - 34.).powi(2)).sqrt(); let mar = 62. + (x * 0.13).sin() * 3.; if sol < 17. { [140, 235, 255, 255] } else if y > mar { [(190. - y) as u8, (150. - y * 0.4) as u8, 20, 255] } else { [(150. + y) as u8, (110. + y * 1.4) as u8, (230. - y) as u8, 255] } }).collect(); let cor = crate::modelo::cor_media(&px);
    let mut m = Medidor::mudo(); m.hist = (0..COLUNAS).map(|i| 0.25 + 0.65 * (i as f32 * 0.9).sin().abs()).collect(); m.batida = 0.4; (Faixa::exemplo("Céu de vidro", "Banda Aurora", std::sync::Arc::new(crate::musica::Capa { px, lado: l, cor })), m)
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn botoes_cabem_em_todos() { for (d, n) in Forma::TODOS { let (w, a) = d.tam(); let v: Vec<Ret> = BOTOES.iter().filter_map(|b| d.botao(*b)).collect(); assert!(v.len() >= 3); for (i, x) in v.iter().enumerate() { assert!(x.x >= 0. && x.dir() <= w && x.y >= 0. && x.base() <= a, "{n} {x:?}"); for y in &v[i + 1..] { assert!(x.dir() <= y.x || y.dir() <= x.x || x.base() <= y.y || y.base() <= x.y, "{n} {x:?} {y:?}") } } } for (e, _) in Estilo::TODOS { assert!(Original.no(e) != Original) } }
    #[test] fn gruda_e_nunca_sai_da_tela() { let l = RECT { left: 1920, top: 200, right: 3286, bottom: 900 }; assert_eq!(encaixar((0, 0), (300, 100), &l), (1920, 200)); assert_eq!(encaixar((9000, 9000), (300, 100), &l), (2986, 800)); assert_eq!(encaixar((1928, 500), (300, 100), &l), (1920, 500)); assert_eq!(encaixar((2500, 795), (300, 100), &l), (2500, 800)); assert_eq!(encaixar((2500, 500), (2000, 100), &l).0, 1920) }
    /// As partes guardadas nao mudam o desenho, nem com a musica trocando no meio.
    #[test] fn guardar_nao_muda_o_desenho() {
        let _v = crate::idioma::testes::VEZ.lock().unwrap_or_else(|e| e.into_inner());
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let (f, mut som) = amostra(); let mut g = f.clone(); g.titulo = "Outra musica".into(); g.tocando = false; let t = Tema::todos().remove(0);
        for (d, n) in &Forma::TODOS[1..] { for e in [1., 1.25] { let mut par: Vec<Flutuante> = (0..2).map(|_| Flutuante::novo(HWND::default(), *d, e, None, RECT { right: 1920, bottom: 1080, ..Default::default() }).unwrap()).collect(); par[1].p.sem_prontos.set(true);
            for k in 0..8 { let f = if k < 5 { &f } else { &g }; som.batida = k as f32 / 8.; for x in &mut par { x.o = Pose { giro: k as f32 * 0.2, fase: k as f32 * 0.3, k: 0.3 + 0.01 * k as f32, quente: if k > 3 { 1. } else { 0. }, calor: [0., if k > 3 { 0.7 } else { 0. }, 0., 0.], segura: None }; x.capa.por(&x.p, f.capa.as_ref()); x.p.comecar(); Cena { p: &x.p, d: *d, f, som: Some(&som), capa: &x.capa, t: &t, c: da_capa(f, &t), o: &x.o, ch: chave_de(*d, f, &t, &x.o) }.desenhar(); x.p.terminar() }
                let (a, b) = (par[0].p.sup.pixels(), par[1].p.sup.pixels()); let pior = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max().unwrap(); assert!(pior <= 4, "{n} {e} quadro {k}: diferenca de {pior}"); assert!(a.iter().any(|v| *v > 0)) }
        } }
    }
    /// Todos os formatos, com e sem o mouse. SAIDA=pasta cargo test flutuantes_fotos -- --ignored --nocapture
    #[test] #[ignore] fn flutuantes_fotos() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let (f, som) = amostra(); let t = Tema::todos().into_iter().find(|t| t.nome == "Revitalizado Noite").unwrap(); let (cw, ch, col) = (350usize, 270usize, 4); let l = &Forma::TODOS[1..]; let linhas = l.len().div_ceil(col); let (w, a) = (cw * col, ch * linhas * 2); let mut out = vec![0u8; w * a * 4]; for (i, q) in out.chunks_exact_mut(4).enumerate() { let y = (i / w % ch) as f32 / ch as f32; q.copy_from_slice(&[(230. - 90. * y) as u8, (170. + 20. * y) as u8, (90. + 60. * y) as u8, 255]) }
        for (k, (d, n)) in l.iter().enumerate() { for quente in [false, true] {
            let mut x = Flutuante::novo(HWND::default(), *d, 1., None, RECT { right: 1920, bottom: 1080, ..Default::default() }).unwrap(); x.o = Pose { giro: 0.5, fase: 3.1, k: 0.39, quente: if quente { 1. } else { 0. }, calor: if quente { [0., 1., 0., 1.] } else { [0.; 4] }, segura: None }; let i = std::time::Instant::now(); for _ in 0..30 { x.p.comecar(); x.capa.por(&x.p, f.capa.as_ref()); Cena { p: &x.p, d: *d, f: &f, som: Some(&som), capa: &x.capa, t: &t, c: da_capa(&f, &t), o: &x.o, ch: chave_de(*d, &f, &t, &x.o) }.desenhar(); x.p.terminar() } println!("{n} {quente}: {:.2} ms", i.elapsed().as_secs_f32() * 1000. / 30.);
            let (sw, sa) = (x.p.sup.w as usize, x.p.sup.a as usize); let px = x.p.sup.pixels(); let (x0, y0) = (k % col * cw + (cw - sw) / 2, (k / col + if quente { linhas } else { 0 }) * ch + (ch - sa) / 2); for y in 0..sa { for x in 0..sw { let s = &px[(y * sw + x) * 4..][..4]; let o = ((y0 + y) * w + x0 + x) * 4; for c in 0..3 { out[o + c] = (s[c] as f32 + out[o + c] as f32 * (1. - s[3] as f32 / 255.)).min(255.) as u8 } } }
        } }
        win::salvar_png(std::path::Path::new(&format!("{}/flutuantes.png", std::env::var("SAIDA").unwrap())), &out, w as u32, a as u32).unwrap()
    }
}
