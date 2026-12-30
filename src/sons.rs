//! Sons curtos de cada estilo, feitos na hora com contas: nenhum arquivo e nenhum som de outro sistema.
use crate::tema::Estilo;
use std::{cell::RefCell, f32::consts::TAU, sync::mpsc::{channel, Sender}};
use windows::{core::PCWSTR, Win32::Media::Audio::*};

const HZ: f32 = 32000.;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Som { Ligar, Abrir, Baixar, Voltar, Menu }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Jeito { Vidro, Madeira, Liso, Antigo }
impl Jeito { pub fn de(e: Estilo) -> Jeito { match e { Estilo::Mac => Jeito::Madeira, Estilo::Xp => Jeito::Antigo, e if e.liso() || e == Estilo::Win8 => Jeito::Liso, _ => Jeito::Vidro } } }

fn nota(o: &mut Vec<f32>, j: Jeito, ini: f32, dura: f32, de: f32, ate: f32, g: f32) {
    let (a, n) = ((ini * HZ) as usize, (dura * HZ) as usize); if o.len() < a + n { o.resize(a + n, 0.) } let mut fase = 0f32;
    for i in 0..n {
        let s = i as f32 / HZ; let k = i as f32 / n as f32; fase += TAU * (de + (ate - de) * k) / HZ; let cai = |v: f32| (-s * v / dura).exp();
        let v = match j {
            Jeito::Vidro => fase.sin() * cai(4.5) + 0.3 * (fase * 2.004).sin() * cai(7.) + 0.14 * (fase * 4.07).sin() * cai(13.),
            Jeito::Madeira => fase.sin() * cai(7.) + 0.22 * (fase * 3.93).sin() * cai(24.), Jeito::Liso => fase.sin() * cai(5.5) + 0.08 * (fase * 2.).sin() * cai(9.),
            Jeito::Antigo => (fase.sin() + (fase * 3.).sin() / 9. + (fase * 5.).sin() / 25.) * cai(4.) };
        // comeco e fim suaves, para nao estalar
        o[a + i] += v * g * (s / 0.006).min(1.) * ((1. - k) / 0.12).min(1.)
    }
}
fn eco(o: &mut Vec<f32>, atraso: f32, g: f32) { let d = (atraso * HZ) as usize; let n = o.len(); o.resize(n + d * 2, 0.); for i in d..o.len() { o[i] += o[i - d] * g } let f = o.len(); for i in 0..d.min(f) { o[f - 1 - i] *= i as f32 / d as f32 } }
fn onda(s: Som, j: Jeito) -> Vec<f32> {
    let mut o = vec![]; let tom = match j { Jeito::Vidro => 1., Jeito::Madeira => 0.75, Jeito::Liso => 0.89, Jeito::Antigo => 0.67 };
    let mut n = |i: f32, d: f32, a: f32, b: f32, g: f32| nota(&mut o, j, i, d, a * tom, b * tom, g);
    match s {
        Som::Ligar => for (i, f) in [523.3, 659.3, 880., 1174.7].iter().enumerate() { n(i as f32 * 0.13, 1.1 - i as f32 * 0.1, *f, *f, 0.5 - i as f32 * 0.07) },
        Som::Abrir => { n(0., 0.22, 784., 784., 0.4); n(0.07, 0.32, 1174.7, 1174.7, 0.36) } Som::Baixar => n(0., 0.24, 880., 523.3, 0.42),
        Som::Voltar => n(0., 0.24, 523.3, 880., 0.42), Som::Menu => n(0., 0.16, 1046.5, 1046.5, 0.32),
    }
    if j == Jeito::Vidro { eco(&mut o, 0.09, 0.26) } o
}
/// Arquivo WAV pronto na memoria: 16 bits, um canal.
fn wav(s: Som, j: Jeito, forca: u8) -> Vec<u8> {
    let g = 0.55 * (forca.min(100) as f32 / 100.).powf(1.6); let o = onda(s, j); let n = o.len() as u32 * 2; let mut v = Vec::with_capacity(n as usize + 44); let hz = HZ as u32;
    v.extend(b"RIFF"); v.extend((36 + n).to_le_bytes()); v.extend(b"WAVEfmt "); v.extend(16u32.to_le_bytes()); v.extend([1, 0, 1, 0]); v.extend(hz.to_le_bytes()); v.extend((hz * 2).to_le_bytes()); v.extend([2, 0, 16, 0]); v.extend(b"data"); v.extend(n.to_le_bytes());
    v.extend(o.iter().flat_map(|a| (((a * g).clamp(-1., 1.) * 32000.) as i16).to_le_bytes())); v
}
type Pedido = (Som, Jeito, u8);
thread_local! { static CANAL: RefCell<Option<Sender<Pedido>>> = const { RefCell::new(None) }; static AGORA: std::cell::Cell<Option<(Jeito, u8)>> = const { std::cell::Cell::new(None) }; }
/// Desligado, nem a linha de som existe.
pub fn ligar(sim: bool, e: Estilo, forca: u8) { AGORA.set((sim && forca > 0).then(|| (Jeito::de(e), forca))); if !sim { CANAL.with(|c| *c.borrow_mut() = None) } }
pub fn tocar(s: Som) { if let Some((j, f)) = AGORA.get() { pedir((s, j, f)) } }
/// Toca mesmo desligado, para a pessoa ouvir antes.
pub fn provar(e: Estilo, forca: u8) { pedir((Som::Ligar, Jeito::de(e), forca)) }
fn pedir(p: Pedido) {
    CANAL.with(|c| { let mut c = c.borrow_mut(); let c = c.get_or_insert_with(|| { let (vai, vem) = channel::<Pedido>(); std::thread::spawn(move || {
        // o Windows le a memoria enquanto toca: ela so e trocada depois de mandar parar
        let mut atual = vec![]; while let Ok((s, j, f)) = vem.recv() { let novo = wav(s, j, f); unsafe { let _ = PlaySoundW(PCWSTR::null(), None, SND_FLAGS(0)); atual = novo; let _ = PlaySoundW(PCWSTR(atual.as_ptr() as *const u16), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT); } }
        unsafe { let _ = PlaySoundW(PCWSTR::null(), None, SND_FLAGS(0)); } drop(atual)
    }); vai }); let _ = c.send(p); })
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn sons_curtos_e_sem_estalo() {
        for j in [Jeito::Vidro, Jeito::Madeira, Jeito::Liso, Jeito::Antigo] { for s in [Som::Ligar, Som::Abrir, Som::Baixar, Som::Voltar, Som::Menu] {
            let o = onda(s, j); let pico = o.iter().fold(0f32, |a, b| a.max(b.abs())); assert!(pico > 0.1 && pico < 1.6, "{s:?} {j:?} {pico}"); assert!(o.len() as f32 / HZ < if s == Som::Ligar { 1.9 } else { 0.7 }); assert!(o[0].abs() < 0.01 && o[o.len() - 1].abs() < 0.01, "{s:?} {j:?}");
            let w = wav(s, j, 60); assert_eq!(&w[..4], b"RIFF"); assert_eq!(w.len(), 44 + o.len() * 2); assert!(wav(s, j, 0)[44..].iter().all(|b| *b == 0))
        } }
    }
}
