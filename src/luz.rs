//! A luz da musica na barra. Cada estilo le as faixas do som (grave, medio, agudo) e pinta os pixels direto, sem Direct2D:
//! primeiro uma conta por coluna, depois a altura de cada linha.
use crate::{musica::BANDAS, tema::{Aero, Cor, CorLuz, Luz, Tema}};

/// O som ja suavizado: sobe rapido, desce devagar e lembra o pico de cada faixa.
pub struct Som { pub b: [f32; BANDAS], pico: [f32; BANDAS], pub bate: f32, pub nivel: f32, fase: f32 }
impl Default for Som { fn default() -> Som { Som { b: [0.; BANDAS], pico: [0.; BANDAS], bate: 0., nivel: 0., fase: 0. } } }
impl Som {
    pub fn andar(&mut self, m: &[f32; BANDAS], batida: f32, dt: f32) {
        for i in 0..BANDAS { let k = if m[i] > self.b[i] { 26. } else { 6.5 }; self.b[i] += (m[i] - self.b[i]) * (1. - (-dt * k).exp()); self.pico[i] = (self.pico[i] - dt * 0.5).max(self.b[i]) }
        let k = if batida > self.bate { 30. } else { 7. }; self.bate += (batida - self.bate) * (1. - (-dt * k).exp()); self.nivel = self.b.iter().sum::<f32>() / BANDAS as f32; self.fase += dt * (0.35 + 1.3 * self.nivel)
    }
    pub fn vivo(&self) -> bool { self.bate > 0.015 || self.b.iter().any(|b| *b > 0.015) }
    /// Uma musica inventada, para as amostras.
    pub fn exemplo(t: f32) -> Som {
        let bate = (-(t * 2.1).fract() * 3.2).exp(); let mut b = [0.; BANDAS]; for (i, v) in b.iter_mut().enumerate() { let q = i as f32 / BANDAS as f32; *v = ((0.42 + 0.3 * (t * 3.1 + i as f32 * 0.9).sin() + 0.16 * (t * 5.3 + i as f32 * 1.7).sin()) * (1. - q * 0.35) + bate * (1. - q) * 0.45).clamp(0.05, 1.) }
        let nivel = b.iter().sum::<f32>() / BANDAS as f32; Som { b, pico: b.map(|v| (v + 0.12).min(1.)), bate, nivel, fase: t * 0.9 }
    }
}
/// Um pedaco da barra em pixels: de onde a onde e a altura do chao.
pub struct Chao { pub x0: f32, pub x1: f32, pub alt: f32 }
pub struct Quadro<'a> { pub luz: Luz, pub som: &'a Som, pub forca: u8, pub cores: [Cor; 3] }

/// Cor do grave, do medio e do agudo.
pub fn cores(c: CorLuz, capa: Option<Cor>, t: &Tema) -> [Cor; 3] {
    let vira = |c: Cor, g: f32, s: f32| { let mut a = Aero::de(c.com(1.)); a.h = (a.h + g).rem_euclid(1.); a.s = (a.s * s).min(1.); a.v = a.v.max(0.82); a.cor().com(1.) };
    match c { CorLuz::Capa => { let c = capa.unwrap_or(t.luz); [vira(c, 0., 1.15), vira(c, 0.07, 1.), vira(c, 0.15, 0.85)] } CorLuz::Tema => [t.orbe_claro.com(1.), t.luz.com(1.), vira(t.luz, 0.05, 0.6)], CorLuz::Arco => [Cor { r: 1., g: 0.25, b: 0.35, a: 1. }, Cor { r: 0.25, g: 0.9, b: 0.5, a: 1. }, Cor { r: 0.3, g: 0.5, b: 1., a: 1. }] }
}
fn suave(k: f32) -> f32 { let k = k.clamp(0., 1.); k * k * (3. - 2. * k) }
fn em(b: &[f32; BANDAS], q: f32) -> f32 { let x = q.clamp(0., 1.) * (BANDAS - 1) as f32; let i = (x as usize).min(BANDAS - 2); b[i] + (b[i + 1] - b[i]) * suave(x - i as f32) }
fn tinta(c: &[Cor; 3], q: f32) -> [f32; 3] { let q = q.clamp(0., 1.) * 2.; let (a, b, k) = if q < 1. { (c[0], c[1], q) } else { (c[1], c[2], q - 1.) }; [a.b + (b.b - a.b) * k, a.g + (b.g - a.g) * k, a.r + (b.r - a.r) * k] }

/// Pinta a luz (o que nao for luz fica transparente). `sujo` sao as colunas pintadas da vez passada, que ela apaga; devolve as desta vez.
/// `apps` = centro de cada icone, em pixels; `e` = escala da tela.
pub fn pintar(px: &mut [u8], w: usize, h: usize, chao: &[Chao], raio: f32, apps: &[f32], e: f32, q: &Quadro, sujo: (usize, usize)) -> (usize, usize) {
    if sujo.0 == 0 && sujo.1 >= w { px.fill(0) } else if sujo.1 > sujo.0 { for l in px.chunks_exact_mut(w * 4) { l[sujo.0 * 4..sujo.1.min(w) * 4].fill(0) } } let (mut de, mut ate) = (w, 0); if q.luz == Luz::Nada { return (0, 0); } let s = q.som; let ganho = 0.3 + 1.1 * q.forca.min(100) as f32 / 100.; let passo = if q.luz == Luz::Barras { 1 } else { 2 };
    for c in chao {
        let (i0, i1) = ((c.x0.max(0.) as usize).min(w), (c.x1.ceil().max(0.) as usize).min(w)); if i1 <= i0 + 4 { continue; } let larg = c.x1 - c.x0; let alt = c.alt.min(h as f32); let n = (i1 - i0).div_ceil(passo);
        // uma conta por coluna: altura (ou brilho), segunda medida e cor
        let mut col: Vec<(f32, f32, [f32; 3])> = Vec::with_capacity(n);
        for k in 0..n {
            let x = i0 as f32 + (k * passo) as f32 + 0.5 * passo as f32; let u = ((x - c.x0) / larg).clamp(0., 1.); let d = (2. * u - 1.).abs(); // grave no meio, agudo nas pontas
            col.push(match q.luz {
                Luz::Aurora => { let z = d + 0.1 * (s.fase + u * 5.).sin(); let v = (em(&s.b, z) + em(&s.b, z + 0.1) + em(&s.b, z - 0.1)) / 3. + 0.3 * s.bate * (1. - d); (alt * (0.35 + 0.95 * v), v.min(1.), tinta(&q.cores, d + 0.25 * (s.fase * 0.7 + u * 3.).sin())) }
                Luz::Onda => { let v = em(&s.b, d); let y = 0.1 + 0.66 * v + 0.07 * (0.4 + s.nivel) * ((u * larg / (46. * e) + s.fase * 3.).sin() + 0.6 * (u * larg / (27. * e) - s.fase * 4.1).sin()); (alt * y.clamp(0.03, 0.94), (s.nivel * 3.).min(1.), tinta(&q.cores, d)) }
                Luz::Barras => { let p = 9. * e; let m = (c.x0 + c.x1) / 2.; let i = ((x - m) / p).floor(); let dentro = (x - m) / p - i < 0.68; let z = (((i + 0.5) * p).abs() / (larg / 2.)).min(1.); if dentro { (alt * 0.92 * em(&s.b, z), alt * 0.92 * em(&s.pico, z), tinta(&q.cores, z)) } else { (-1., -1., [0.; 3]) } }
                Luz::Fio => { let abre = 0.12 + 0.95 * (0.55 * s.bate + 0.75 * s.nivel).min(1.); let v = suave((abre - d) / 0.22 + 0.5) * (0.45 + 0.75 * em(&s.b, d)); (v.min(1.), 0., tinta(&q.cores, d / abre.max(0.05))) }
                Luz::Palco => { let (mut v, mut t) = (0f32, 0.); for (i, a) in apps.iter().enumerate() { let r = 1. - ((x - a) / (27. * e)).powi(2); if r > 0. { let z = (i * 7 % 11) as f32 / 11.; let f = r * r * em(&s.b, z); if f > v { (v, t) = (f, z) } } } (alt * (0.4 + 0.75 * v), v * 1.25, tinta(&q.cores, t)) }
                _ => { let v = (0.35 * s.nivel + 0.8 * s.bate).min(1.); (alt * 1.15, v * (1. - 0.45 * d * d), tinta(&q.cores, d)) }
            })
        }
        // so as colunas que tem luz
        let acende = |c: &(f32, f32, [f32; 3])| match q.luz { Luz::Barras => c.0 >= 0., Luz::Fio => c.0 > 0., Luz::Aurora | Luz::Palco | Luz::Clarao => c.0 > 0. && c.1 > 0., _ => true }; let Some(k0) = col.iter().position(acende) else { continue }; let k1 = col.iter().rposition(acende).unwrap_or(k0) + 1; de = de.min(i0 + k0 * passo); ate = ate.max((i0 + k1 * passo).min(i1));
        let chao_y = alt; let r = raio.min(alt / 2.);
        for y in 0..(alt.ceil() as usize).min(h) {
            let d = chao_y - y as f32 - 0.5; let yy = y as f32 + 0.5; let cy = if yy < r { r - yy } else if yy > alt - r { yy - (alt - r) } else { 0. }; let recuo = if cy > 0. { r - (r * r - cy * cy).max(0.).sqrt() } else { 0. };
            let linha = &mut px[y * w * 4..(y + 1) * w * 4];
            for (k, (a, v, t)) in col.iter().enumerate().take(k1).skip(k0) {
                let (f, branco) = match q.luz {
                    Luz::Aurora | Luz::Palco | Luz::Clarao => { let k = 1. - d / a; if k <= 0. { continue; } (k * k * v * 0.78, 0.3 * k * k) }
                    Luz::Onda => { let z = a - d; let corpo = if z > 0. { 0.42 - 0.24 * d / a } else { 0. }; let fio = (1. - z.abs() / (1.7 * e)).max(0.); let brilho = (1. - z.abs() / (9. * e)).max(0.); ((corpo + 0.8 * fio + 0.3 * brilho * brilho) * v, 0.55 * fio) }
                    Luz::Barras => { let z = (a - d + 0.5).clamp(0., 1.); let ponta = (1. - (d - v).abs() / (1.1 * e)).max(0.); if z <= 0. && ponta <= 0. || *a < 0. { continue; } ((z * (0.34 + 0.42 * d / alt)).max(0.7 * ponta * (v / (3. * e)).min(1.)), 0.45 * ponta) }
                    Luz::Fio => { let fio = (1. - d / (2.6 * e)).clamp(0., 1.); let brilho = (1. - d / (19. * e)).max(0.); ((0.95 * fio.sqrt() + 0.5 * brilho * brilho) * a, 0.6 * fio) }
                    Luz::Original | Luz::Nada => continue,
                };
                let f = (f * ganho).min(0.96); if f < 0.004 { continue; }
                for x in i0 + k * passo..(i0 + (k + 1) * passo).min(i1) { let xx = x as f32 + 0.5; let m = (xx - c.x0 - recuo + 0.5).min(c.x1 - recuo - xx + 0.5).clamp(0., 1.); let f = f * m * 255.; let o = &mut linha[x * 4..x * 4 + 4]; for i in 0..3 { o[i] = ((t[i] + (1. - t[i]) * branco) * f) as u8 } o[3] = f as u8 }
            }
        }
    }
    if ate > de { (de, ate) } else { (0, 0) }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn luz_segue_o_som_e_fica_dentro_da_barra() {
        let t = &Tema::todos()[0]; let (w, h) = (600usize, 40usize); let chao = [Chao { x0: 50., x1: 550., alt: 37. }]; let apps: Vec<f32> = (0..6).map(|i| 200. + i as f32 * 40.).collect(); let soma = |p: &[u8]| p.iter().skip(3).step_by(4).map(|a| *a as u64).sum::<u64>();
        for (l, nome) in Luz::TODOS { if matches!(l, Luz::Original | Luz::Nada) { continue; }
            let mut p = vec![9u8; w * h * 4]; let com = |k: f32, p: &mut Vec<u8>| { let mut s = Som::exemplo(0.4); for v in s.b.iter_mut().chain(s.pico.iter_mut()) { *v *= k } s.bate *= k; s.nivel *= k; pintar(p, w, h, &chao, 9., &apps, 1., &Quadro { luz: l, som: &s, forca: 60, cores: cores(CorLuz::Capa, None, t) }, (0, w)); soma(p) };
            let (baixo, alto) = (com(0.25, &mut p), com(1., &mut p)); assert!(alto > baixo * 5 / 4 && baixo > 0, "{nome} {baixo} {alto}");
            for y in 0..h { for x in 0..w { let o = &p[(y * w + x) * 4..][..4]; assert!(o[0] <= o[3] && o[1] <= o[3] && o[2] <= o[3]); if x < 49 || x > 551 || y > 37 { assert_eq!(o[3], 0, "{nome} {x},{y}") } } } assert_eq!(p[(36 * w + 50) * 4 + 3], 0, "canto {nome}")
        }
        let mut s = Som::exemplo(0.2); assert!(s.vivo()); for _ in 0..90 { s.andar(&[0.; BANDAS], 0., 0.033) } assert!(!s.vivo());
    }
    /// Apagar so as colunas da vez passada da a mesma imagem que apagar tudo.
    #[test] fn luz_apaga_so_o_que_acendeu() {
        let t = &Tema::todos()[0]; let (w, h) = (600usize, 40usize); let apps: Vec<f32> = (0..6).map(|i| 200. + i as f32 * 40.).collect();
        for (l, nome) in Luz::TODOS { let (mut a, mut b, mut sujo) = (vec![0u8; w * h * 4], vec![0u8; w * h * 4], (0, w));
            for i in 0..12 { let mut s = Som::exemplo(i as f32 * 0.17); if i % 4 == 3 { s = Som::default() } let z = (i % 5) as f32 * 9.; let chao = [Chao { x0: 50. + z, x1: 550. - z, alt: 37. }]; let q = Quadro { luz: l, som: &s, forca: 60, cores: cores(CorLuz::Capa, None, t) }; sujo = pintar(&mut a, w, h, &chao, 9., &apps, 1., &q, sujo); pintar(&mut b, w, h, &chao, 9., &apps, 1., &q, (0, w)); assert!(a == b, "{nome} {i}") } }
    }
    /// Quanto custa cada estilo por quadro em uma barra de 1920: cargo test --release custo_da_luz -- --ignored --nocapture
    #[test] #[ignore] fn custo_da_luz() {
        let t = &Tema::todos()[0]; let (w, h) = (1920usize, 48usize); let mut p = vec![0u8; w * h * 4]; let apps: Vec<f32> = (0..18).map(|i| 500. + i as f32 * 45.).collect(); let s = Som::exemplo(0.3);
        for (l, n) in Luz::TODOS { let i = std::time::Instant::now(); for _ in 0..60 { pintar(&mut p, w, h, &[Chao { x0: 0., x1: 1920., alt: 48. }], 0., &apps, 1., &Quadro { luz: l, som: &s, forca: 60, cores: cores(CorLuz::Capa, None, t) }, (0, w)); } println!("{n}: {:.2} ms", i.elapsed().as_secs_f32() * 1000. / 60.) }
    }
}
