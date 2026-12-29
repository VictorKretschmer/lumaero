//! Desenhos do botao Iniciar. Todos feitos aqui, em vetor, inspirados em cada versao do Windows.
use crate::{desenho::{Pincel, Ret}, originais, tema::{Cor, Tema}};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Eq, Hash)]
pub enum Icone { Folha, Gota, Launchpad, Win7, Vista, Xp, Win95, Win8, Win10, Win11, Imagem, Win7Original, VistaOriginal, XpOriginal, Longhorn, Win95Original, Win8Original, Win10Original, Win11Original, Apple, Finder, Ubuntu, Kde, Gnome, Tux, Android }
/// Numero do primeiro icone nos menus e na janela de personalizacao, e o de baixar todos.
pub const ID: usize = 120;
pub const ID_TODOS: usize = 180;
impl Icone {
    pub const TODOS: [(Icone, &'static str); 25] = [
        (Icone::Folha, "Folha (Lumaero)"), (Icone::Gota, "Gota"), (Icone::Launchpad, "Launchpad"), (Icone::Win7, "Windows 7"), (Icone::Vista, "Windows Vista"), (Icone::Xp, "Windows XP"), (Icone::Win95, "Windows 95"), (Icone::Win8, "Windows 8"), (Icone::Win10, "Windows 10"), (Icone::Win11, "Windows 11"),
        (Icone::Win7Original, "Windows 7"), (Icone::VistaOriginal, "Windows Vista"), (Icone::XpOriginal, "Windows XP"), (Icone::Longhorn, "Longhorn"), (Icone::Win95Original, "Windows 95"), (Icone::Win8Original, "Windows 8"), (Icone::Win10Original, "Windows colorido"), (Icone::Win11Original, "Windows 11"),
        (Icone::Apple, "Apple"), (Icone::Finder, "Finder"), (Icone::Ubuntu, "Ubuntu"), (Icone::Kde, "KDE"), (Icone::Gnome, "GNOME"), (Icone::Tux, "Linux (Tux)"), (Icone::Android, "Android")];
    pub fn original(self) -> bool { originais::fonte(self).is_some() }
    /// Bola de vidro: ganha o reflexo que atravessa quando o mouse chega.
    pub fn bola(self) -> bool { matches!(self, Icone::Folha | Icone::Gota | Icone::Win7 | Icone::Vista) }
    /// Tem os proprios quadros de mouse em cima e apertado, entao nao cresce nem ganha luz por fora.
    pub fn pronto(self) -> bool { matches!(self, Icone::Win7Original | Icone::VistaOriginal | Icone::XpOriginal | Icone::Longhorn) && originais::tem(self) }
    /// O botao do XP e comprido, com o nome escrito.
    pub fn largo(self) -> bool { self == Icone::XpOriginal }
    /// Desenho nosso que lembra o original, enquanto ele nao foi baixado.
    fn parecido(self) -> Option<Icone> { Some(match self { Icone::Win7Original => Icone::Win7, Icone::VistaOriginal | Icone::Longhorn => Icone::Vista, Icone::XpOriginal => Icone::Xp, Icone::Win95Original => Icone::Win95, Icone::Win8Original | Icone::Win10Original => Icone::Win8, Icone::Win11Original => Icone::Win11, _ => return None }) }
}

fn c(h: u32) -> Cor { let f = |d: u32| ((h >> d) & 255) as f32 / 255.; Cor { r: f(16), g: f(8), b: f(0), a: 1. } }
const QUATRO: [(u32, u32); 4] = [(0xFF9A5C, 0xD93A12), (0xC4EE6A, 0x4E9A12), (0x8FD4FF, 0x1C6FD0), (0xFFE88A, 0xF2A60C)];

/// Bandeira de quatro panos. `onda` = altura da ondulacao; `abre` = quanto o lado direito e maior.
fn bandeira(p: &Pincel, cx: f32, cy: f32, l: f32, onda: f32, abre: f32, vao: f32, cores: [(Cor, Cor); 4]) {
    for (n, (a, b)) in cores.into_iter().enumerate() {
        let (i, j) = ((n % 2) as f32, (n / 2) as f32); let (x0, x1) = (if i == 0. { -0.5 } else { vao / 2. }, if i == 0. { -vao / 2. } else { 0.5 }); let (y0, y1) = (if j == 0. { -0.5 } else { vao / 2. }, if j == 0. { -vao / 2. } else { 0.5 });
        let pt = |x: f32, y: f32| { let k = 1. - abre * (0.5 - x); (cx + x * l, cy + y * l * k + (x * 2. * PI).sin() * -onda * l) };
        let mut v: Vec<(f32, f32)> = (0..=8).map(|s| pt(x0 + (x1 - x0) * s as f32 / 8., y0)).collect(); v.extend((0..=8).rev().map(|s| pt(x0 + (x1 - x0) * s as f32 / 8., y1))); p.poligono(&v, a, b);
    }
}
fn colorida(k: f32) -> [(Cor, Cor); 4] { QUATRO.map(|(a, b)| { let m = |h: u32| { let q = c(h); let f = |v: f32| v + (1. - v) * k; Cor { r: f(q.r), g: f(q.g), b: f(q.b), a: 1. } }; (m(a), m(b)) }) }

/// Os quadros do original, um por cima do outro. `q` ate 1 acende; acima de 1 o quadro apertado entra.
fn camadas(p: &Pincel, f: &originais::Quadros, cx: f32, cy: f32, d: f32, q: f32, t: &Tema) {
    let k = d / f.lado; let r = Ret::novo(cx - f.cx * k, cy - f.cy * k, f.w as f32 * k, f.a as f32 * k);
    for (px, a) in f.px.iter().zip([1., q.min(1.), (q - 1.).max(0.)]) { if a > 0.004 {
        let tinta = f.uma_cor.then(|| { let c = t.letra(); let v = if a < 1. { 0.75 } else { 1. }; px.chunks_exact(4).flat_map(|o| { let a = o[3] as f32; [c.b * a * v, c.g * a * v, c.r * a * v, a].map(|v| v as u8) }).collect::<Vec<u8>>() });
        if let Some(m) = p.bitmap(tinta.as_deref().unwrap_or(px), f.w, f.a) { p.imagem(&m, r, a) }
    } }
}
/// O botao comprido do XP: fundo verde, bandeira e o nome inclinado.
pub fn botao_xp(p: &Pincel, r: Ret, q: f32) {
    let original = originais::tem(Icone::XpOriginal).then(|| originais::quadros(Icone::XpOriginal, 0)).flatten();
    // enquanto o original nao foi baixado, um botao verde desenhado aqui: reto na esquerda e redondo na direita
    let Some(f) = original else {
        let (m, ap) = (q.min(1.), (q - 1.).max(0.)); let mis = |a: u32, h: u32| { let (a, h) = (c(a), c(h)); Cor { r: a.r + (h.r - a.r) * m - 0.12 * ap, g: a.g + (h.g - a.g) * m - 0.12 * ap, b: a.b + (h.b - a.b) * m - 0.12 * ap, a: 1. } };
        p.dentro(r, 0., || { let z = Ret::novo(r.x - 12., r.y, r.w + 11., r.a); p.cheio(z, r.a * 0.36, mis(0x5EAC56, 0x78C870), mis(0x2C7A2C, 0x3C9A3C)); p.dentro(z, r.a * 0.36, || { p.cheio(Ret::novo(z.x, z.y + r.a * 0.08, z.w, r.a * 0.3), 0., Cor::BRANCO.com(0.3 * (1. - ap)), Cor::BRANCO.com(0.)); p.cheio(Ret::novo(z.x, z.base() - r.a * 0.2, z.w, r.a * 0.2), 0., Cor::PRETO.com(0.), Cor::PRETO.com(0.25)); if ap > 0. { p.cheio(Ret::novo(z.x, z.y, z.w, r.a * 0.3), 0., Cor::PRETO.com(0.35 * ap), Cor::PRETO.com(0.)) } }); p.borda(Ret::novo(z.x, z.y + 0.5, z.w - 0.5, z.a - 1.), r.a * 0.36, c(0x8FD388).com(0.7), c(0x174F17), 1.) });
        let k = r.a / 33.; let d = ap * k; bandeira(p, r.x + 21. * k + d, r.y + 16.5 * k + d, 20. * k, 0.07, 0.08, 0.07, colorida(0.15)); return p.inclinado(0.18, r.y + r.a / 2., || for (o, c) in [(1.2 * k, Cor::PRETO.com(0.55)), (0., Cor::BRANCO)] { p.texto("Iniciar", Ret::novo(r.x + 37. * k + d + o, r.y - 1. * k + d + o, 60. * k, r.a), 15.5 * k, true, false, c) })
    }; for (px, a) in f.px.iter().zip([1., q.min(1.), (q - 1.).max(0.)]) { if a > 0.004 { if let Some(m) = p.bitmap(px, f.w, f.a) { p.imagem(&m, r, a) } } }
    let k = r.a / 33.; let (dx, dy) = ((q - 1.).max(0.) * k, (q - 1.).max(0.) * k); if let Some(b) = originais::bandeira_xp(0) { if let Some(m) = p.bitmap(&b.px[0], b.w, b.a) { p.imagem(&m, Ret::novo(r.x + 9. * k + dx, r.y + 6. * k + dy, 25. * k, 20. * k), 1.) } }
    p.inclinado(0.18, r.y + r.a / 2., || for (o, c) in [(1.2 * k, Cor::PRETO.com(0.55)), (0., Cor::BRANCO)] { p.texto("Iniciar", Ret::novo(r.x + 38. * k + dx + o, r.y - 1. * k + dy + o, 60. * k, r.a), 15.5 * k, true, false, c) })
}

/// `q` (0 a 1) e quanto o mouse ja acendeu o botao; de 1 a 2, quanto esta apertado (so nos originais).
pub fn desenhar(p: &Pincel, i: Icone, cx: f32, cy: f32, d: f32, q: f32, t: &Tema) {
    let b = |a: f32| Cor::BRANCO.com(a); let n = |a: f32| Cor::PRETO.com(a); let r = d / 2.;
    let brilho = |forte: f32| p.disco_em(cx, cy - d * 0.25, d * 0.39, d * 0.23, b(forte), b(0.06));
    match i {
        _ if i.original() => if let Some(f) = originais::quadros(i, (d * p.escala()).ceil() as u32) { if i == Icone::XpOriginal { botao_xp(p, Ret::novo(cx - r, cy - d / 6., d, d / 3.), q) } else { camadas(p, &f, cx, cy, d, q, t) } } else {
            if let Some(j) = i.parecido() { desenhar(p, j, cx, cy, d, q.min(1.), t) } else {
                p.bola(cx, cy, r, r, d * 0.3, c(0xDCE6EE), c(0x6C8296)); p.texto(&Icone::TODOS.iter().find(|x| x.0 == i).map_or("?", |x| x.1)[..1], Ret::novo(cx - r, cy - r, d, d), d * 0.5, true, true, Cor::BRANCO); brilho(0.5); p.elipse(cx, cy, r, r, b(0.7), 1.)
            }
            // setinha: ainda falta baixar
            let (x, y, k) = (cx + d * 0.34, cy + d * 0.34, d * 0.17); p.disco(x, y, k, k, c(0x3FA7F5), c(0x0B5FC0)); p.elipse(x, y, k, k, b(1.), d * 0.03);
            p.linha(x, y - k * 0.5, x, y + k * 0.45, b(1.), d * 0.045); p.linha(x - k * 0.4, y + k * 0.05, x, y + k * 0.5, b(1.), d * 0.045); p.linha(x + k * 0.4, y + k * 0.05, x, y + k * 0.5, b(1.), d * 0.045)
        },
        Icone::Folha | Icone::Imagem => p.orbe(cx, cy, d, t),
        // placa clara de cantos redondos com nove pastilhas coloridas
        Icone::Launchpad => {
            let z = Ret::novo(cx - r * 0.96, cy - r * 0.96, d * 0.96, d * 0.96); let raio = d * 0.22; p.cheio(z, raio, c(0xF7F8FA), c(0xC9CDD4)); p.borda(z, raio, b(0.9), n(0.14), d * 0.02);
            for (k, h) in [0xFF5B51, 0xFF9F2E, 0xFFD02F, 0x4CD55E, 0x35C3F2, 0x2F7BF6, 0x8E5BF0, 0xF25C9C, 0x8A93A0].into_iter().enumerate() { let l = d * 0.19; let (x, y) = (cx + (k % 3) as f32 * d * 0.25 - d * 0.25 - l / 2., cy + (k / 3) as f32 * d * 0.25 - d * 0.25 - l / 2.); p.cheio(Ret::novo(x, y, l, l), l * 0.3, c(h), c(h)) }
        }
        Icone::Gota => {
            p.bola(cx, cy, r, r, d * 0.3, t.orbe_claro, t.orbe_escuro); let mut v = vec![]; for s in 0..=24 { let a = PI * (-0.18 + 1.36 * s as f32 / 24.); v.push((cx + a.cos() * d * 0.19, cy + d * 0.09 + a.sin() * d * 0.19)) } v.push((cx, cy - d * 0.3)); p.poligono(&v, b(0.98), Cor { r: 0.6, g: 0.9, b: 1., a: 0.95 });
            p.halo(cx - d * 0.06, cy + d * 0.12, d * 0.06, d * 0.08, Cor::BRANCO, 0.9); brilho(0.6); p.elipse(cx, cy, r, r, b(0.67), 1.1)
        }
        Icone::Win7 | Icone::Vista => {
            let sete = i == Icone::Win7; let (claro, escuro) = if sete { (c(0x4FB4EE), c(0x0B2F5E)) } else { (c(0x2C6F9C), c(0x050D16)) };
            p.disco(cx, cy + 0.6, r + 1.2, r + 1.2, n(0.75), n(0.)); p.bola(cx, cy, r, r, d * 0.34, claro, escuro); p.halo(cx, cy + r * 0.72, r * 0.8, r * 0.55, c(if sete { 0x8FE6FF } else { 0x5AD0FF }), 0.55 + 0.45 * q); p.halo(cx, cy, r, r, c(0xBDF1FF), 0.6 * q);
            bandeira(p, cx + d * 0.005, cy + d * 0.01, d * 0.54, 0.055, 0.14, 0.07, colorida(0.18 * q)); brilho(if sete { 0.62 } else { 0.5 }); p.elipse(cx, cy, r - 0.4, r - 0.4, c(if sete { 0x0A2647 } else { 0x02060B }), 1.1); p.elipse(cx, cy, r - 1.4, r - 1.4, b(0.4 + 0.3 * q), 0.9)
        }
        Icone::Xp => { let g = Ret::novo(cx - r, cy - r * 0.86, d, d * 0.86); p.cheio(g, d * 0.2, c(0x7CC576), c(0x2B7A2B)); p.cheio(Ret { a: g.a * 0.4, ..g }, d * 0.2, b(0.5 + 0.3 * q), b(0.05)); p.borda(g, d * 0.2, c(0x1F5E22), c(0x14431A), 1.); bandeira(p, cx, cy, d * 0.56, 0.07, 0.08, 0.07, colorida(0.2 * q)) }
        Icone::Win95 => {
            let g = Ret::novo((cx - r).round(), (cy - r * 0.86).round(), d.round(), (d * 0.86).round()); p.cheio(g, 0., c(0xC0C0C0), c(0xC0C0C0)); let e = 1.2; p.linha(g.x, g.y, g.dir(), g.y, b(1.), e); p.linha(g.x, g.y, g.x, g.base(), b(1.), e); p.linha(g.x, g.base(), g.dir(), g.base(), n(0.9), e); p.linha(g.dir(), g.y, g.dir(), g.base(), n(0.9), e);
            let s = d * 0.05; for (k, x) in [-0.36f32, -0.29].iter().enumerate() { for j in 0..5 { let y = cy - d * 0.2 + j as f32 * d * 0.1; p.cheio(Ret::novo(cx + x * d, y + k as f32 * s * 0.5, s, s), 0., n(0.85), n(0.85)) } }
            let x = cx + d * 0.08; bandeira(p, x, cy, d * 0.56, 0.06, 0., 0., [(n(1.), n(1.)); 4]); let f = |h| (c(h), c(h)); bandeira(p, x, cy, d * 0.47, 0.06, 0., 0.14, [f(0xF04A20), f(0x2FB52F), f(0x2A5CE0), f(0xF6D21C)])
        }
        Icone::Win8 | Icone::Win10 => { let claro = i == Icone::Win10 && t.estilo == crate::tema::Estilo::Win10 && t.texto.r < 0.5; let oito = i == Icone::Win8 && t.estilo == crate::tema::Estilo::Win8; let k = if oito { let l = |x: f32| 1. + (x - 1.) * q.min(1.); Cor { r: l(t.luz.r), g: l(t.luz.g), b: l(t.luz.b), a: 1. } } else if i == Icone::Win8 { c(0x3FB6F0) } else if claro { t.texto } else { b(1.) }; let q = if oito { 0. } else { q }; let k = Cor { r: k.r + (0.45 - k.r) * q * 0.9, g: k.g + (0.8 - k.g) * q * 0.9, ..k }; for (dy, x) in [(0.8, n(if claro { 0. } else { 0.35 })), (0., k)] { bandeira(p, cx, cy + dy, d * 0.64, 0., 0.16, 0.06, [(x, x); 4]) } }
        Icone::Win11 => for m in 0..4 { let (a, o) = (d * 0.31, d * 0.02); let g = Ret::novo(cx + if m % 2 == 0 { -a - o } else { o }, cy + if m < 2 { -a - o } else { o }, a, a); let (x, y) = if q > 0.5 { (0x7FDCFF, 0x45B2F0) } else { (0x5CCBFB, 0x2FA3EA) }; if m < 2 { p.cheio(g, 0.6, c(x), c(y)) } else { p.cheio(g, 0.6, c(y), c(0x0A7BD8)) } },
        _ => {}
    }
}

/// O desenho em pixels, para mostrar em menus.
pub fn pixels(i: Icone, lado: i32, t: &Tema) -> Vec<u8> { let Ok(p) = Pincel::novo(lado, lado, 1.) else { return vec![0; (lado * lado * 4) as usize] }; let m = lado as f32 / 2.; p.comecar(); desenhar(&p, i, m, m, lado as f32 - 6., 0., t); p.terminar(); p.sup.pixels().to_vec() }
