//! Desenhos do botao Iniciar. Os nossos sao feitos aqui, em vetor. Logos de sistemas nunca sao desenhados: so aparecem se a pessoa baixar o original.
use crate::{desenho::{Pincel, Ret}, originais, tema::{Cor, Tema}};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Eq, Hash)]
pub enum Icone { Folha, Gota, Launchpad, Imagem,
    // os nomes antigos eram desenhos nossos, que sairam: ajustes guardados passam para o original
    #[serde(alias = "Win7")] Win7Original, #[serde(alias = "Vista")] VistaOriginal, #[serde(alias = "Xp")] XpOriginal, Longhorn, #[serde(alias = "Win95")] Win95Original, #[serde(alias = "Win8")] Win8Original, #[serde(alias = "Win10")] Win10Original, #[serde(alias = "Win11")] Win11Original,
    Apple, Finder, Ubuntu, Kde, Gnome, Tux, Android, Arch, Mint, Cachy, Fedora, Zorin }
/// Numero do primeiro icone nos menus e na janela de personalizacao, e o de baixar todos.
pub const ID: usize = 120;
pub const ID_TODOS: usize = 180;
impl Icone {
    pub const TODOS: [(Icone, &'static str); 23] = [
        (Icone::Folha, "Folha (Lumaero)"), (Icone::Gota, "Gota"), (Icone::Launchpad, "Launchpad"),
        (Icone::Win7Original, "Windows 7"), (Icone::VistaOriginal, "Windows Vista"), (Icone::XpOriginal, "Windows XP"), (Icone::Longhorn, "Longhorn"), (Icone::Win95Original, "Windows 95"), (Icone::Win8Original, "Windows 8"), (Icone::Win10Original, "Windows 10"), (Icone::Win11Original, "Windows 11"),
        (Icone::Apple, "Apple"), (Icone::Finder, "Finder"), (Icone::Ubuntu, "Ubuntu"), (Icone::Kde, "KDE"), (Icone::Gnome, "GNOME"), (Icone::Tux, "Linux (Tux)"), (Icone::Android, "Android"),
        (Icone::Arch, "Arch Linux"), (Icone::Mint, "Linux Mint"), (Icone::Cachy, "CachyOS"), (Icone::Fedora, "Fedora"), (Icone::Zorin, "Zorin OS")];
    pub fn original(self) -> bool { originais::fonte(self).is_some() }
    /// Bola de vidro: ganha o reflexo que atravessa quando o mouse chega.
    pub fn bola(self) -> bool { matches!(self, Icone::Folha | Icone::Gota) }
    /// Tem os proprios quadros de mouse em cima e apertado, entao nao cresce nem ganha luz por fora.
    pub fn pronto(self) -> bool { matches!(self, Icone::Win7Original | Icone::VistaOriginal | Icone::XpOriginal | Icone::Longhorn) && originais::tem(self) }
    /// O botao do XP e comprido, com o nome escrito.
    pub fn largo(self) -> bool { self == Icone::XpOriginal }
}

fn c(h: u32) -> Cor { let f = |d: u32| ((h >> d) & 255) as f32 / 255.; Cor { r: f(16), g: f(8), b: f(0), a: 1. } }
/// Os quadros do original, um por cima do outro. `q` ate 1 acende; acima de 1 o quadro apertado entra.
fn camadas(p: &Pincel, f: &originais::Quadros, cx: f32, cy: f32, d: f32, q: f32, t: &Tema) {
    let k = d / f.lado; let r = Ret::novo(cx - f.cx * k, cy - f.cy * k, f.w as f32 * k, f.a as f32 * k);
    for (px, a) in f.px.iter().zip([1., q.min(1.), (q - 1.).max(0.)]) { if a > 0.004 {
        let tinta = f.uma_cor.then(|| { let c = t.letra(); let v = if a < 1. { 0.75 } else { 1. }; px.chunks_exact(4).flat_map(|o| { let a = o[3] as f32; [c.b * a * v, c.g * a * v, c.r * a * v, a].map(|v| v as u8) }).collect::<Vec<u8>>() });
        if let Some(m) = p.bitmap(tinta.as_deref().unwrap_or(px), f.w, f.a) { p.imagem(&m, r, a) }
    } }
}
/// O botao comprido do XP. Sem o original, um botao verde so com o nome, sem logo.
pub fn botao_xp(p: &Pincel, r: Ret, q: f32) {
    let original = originais::tem(Icone::XpOriginal).then(|| originais::quadros(Icone::XpOriginal, 0)).flatten();
    // enquanto o original nao foi baixado, um botao verde desenhado aqui: reto na esquerda e redondo na direita
    let Some(f) = original else {
        let (m, ap) = (q.min(1.), (q - 1.).max(0.)); let mis = |a: u32, h: u32| { let (a, h) = (c(a), c(h)); Cor { r: a.r + (h.r - a.r) * m - 0.12 * ap, g: a.g + (h.g - a.g) * m - 0.12 * ap, b: a.b + (h.b - a.b) * m - 0.12 * ap, a: 1. } };
        p.dentro(r, 0., || { let z = Ret::novo(r.x - 12., r.y, r.w + 11., r.a); p.cheio(z, r.a * 0.36, mis(0x5EAC56, 0x78C870), mis(0x2C7A2C, 0x3C9A3C)); p.dentro(z, r.a * 0.36, || { p.cheio(Ret::novo(z.x, z.y + r.a * 0.08, z.w, r.a * 0.3), 0., Cor::BRANCO.com(0.3 * (1. - ap)), Cor::BRANCO.com(0.)); p.cheio(Ret::novo(z.x, z.base() - r.a * 0.2, z.w, r.a * 0.2), 0., Cor::PRETO.com(0.), Cor::PRETO.com(0.25)); if ap > 0. { p.cheio(Ret::novo(z.x, z.y, z.w, r.a * 0.3), 0., Cor::PRETO.com(0.35 * ap), Cor::PRETO.com(0.)) } }); p.borda(Ret::novo(z.x, z.y + 0.5, z.w - 0.5, z.a - 1.), r.a * 0.36, c(0x8FD388).com(0.7), c(0x174F17), 1.) });
        let k = r.a / 33.; let d = ap * k; return p.inclinado(0.18, r.y + r.a / 2., || for (o, c) in [(1.2 * k, Cor::PRETO.com(0.55)), (0., Cor::BRANCO)] { p.texto("Iniciar", Ret::novo(r.x + 22. * k + d + o, r.y - 1. * k + d + o, 60. * k, r.a), 15.5 * k, true, false, c) })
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
            {
                p.bola(cx, cy, r, r, d * 0.3, c(0xDCE6EE), c(0x6C8296)); let nome = Icone::TODOS.iter().find(|x| x.0 == i).map_or("?", |x| x.1); let s = match i { Icone::VistaOriginal => "V", _ => nome.strip_prefix("Windows ").unwrap_or(&nome[..1]) }; p.texto(s, Ret::novo(cx - d, cy - r, d * 2., d), d * if s.len() > 1 { 0.4 } else { 0.5 }, true, true, Cor::BRANCO); brilho(0.5); p.elipse(cx, cy, r, r, b(0.7), 1.)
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
        _ => {}
    }
}

/// O desenho em pixels, para mostrar em menus.
pub fn pixels(i: Icone, lado: i32, t: &Tema) -> Vec<u8> { let Ok(p) = Pincel::novo(lado, lado, 1.) else { return vec![0; (lado * lado * 4) as usize] }; let m = lado as f32 / 2.; p.comecar(); desenhar(&p, i, m, m, lado as f32 - 6., 0., t); p.terminar(); p.sup.pixels().to_vec() }

/// Desenha recursos/lumaero.ico, o icone do programa: cargo test gera_o_icone -- --ignored
#[cfg(test)] #[test] #[ignore] fn gera_o_icone() {
    unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let t = Tema::todos().into_iter().find(|t| t.nome == "Céu e Grama").unwrap(); let tmp = std::env::temp_dir().join("lumaero-icone.png"); let tams = [256u32, 64, 48, 32, 24, 16];
    let v: Vec<Vec<u8>> = tams.iter().map(|l| { let mut px = pixels(Icone::Folha, *l as i32, &t); for c in px.chunks_exact_mut(4) { let a = c[3] as u32; if a > 0 { for k in &mut c[..3] { *k = (*k as u32 * 255 / a).min(255) as u8 } } } crate::win::salvar_png(&tmp, &px, *l, *l).unwrap(); std::fs::read(&tmp).unwrap() }).collect();
    let mut s = vec![0u8, 0, 1, 0, tams.len() as u8, 0]; let mut o = 6 + 16 * tams.len(); for (l, p) in tams.iter().zip(&v) { s.extend([*l as u8, *l as u8, 0, 0, 1, 0, 32, 0]); s.extend((p.len() as u32).to_le_bytes()); s.extend((o as u32).to_le_bytes()); o += p.len() } for p in v { s.extend(p) } std::fs::create_dir_all("recursos").unwrap(); std::fs::write("recursos/lumaero.ico", s).unwrap()
}

/// Ajustes de antes da 0.8 guardavam os nomes dos desenhos que sairam.
#[cfg(test)] #[test] fn nome_antigo_vira_o_original() { for (a, i) in [("Win7", Icone::Win7Original), ("Vista", Icone::VistaOriginal), ("Xp", Icone::XpOriginal), ("Win95", Icone::Win95Original), ("Win8", Icone::Win8Original), ("Win10", Icone::Win10Original), ("Win11", Icone::Win11Original), ("Win11Original", Icone::Win11Original)] { assert_eq!(serde_json::from_str::<Icone>(&format!("\"{a}\"")).unwrap(), i) } }
