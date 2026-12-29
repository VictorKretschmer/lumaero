//! Contas digitadas na busca: "12,5 * 4", "200 + 10%", "15% de 80".

/// Resultado, se o texto e uma conta. Um numero sozinho ou qualquer palavra nao e.
pub fn fazer(s: &str) -> Option<f64> {
    if s.len() > 80 { return None; } let mut s = s.trim().trim_end_matches('=').to_lowercase().replace("% de ", "% * ").replace(['×', 'x'], "*").replace(['÷', ':'], "/").replace('−', "-"); s.retain(|c| !c.is_whitespace());
    if s.contains(',') { s = s.replace('.', "").replace(',', ".") } let mut l = Leitor { s: s.as_bytes(), i: 0, contas: 0 }; let v = l.soma()?; (l.i == l.s.len() && l.contas > 0 && v.is_finite()).then_some(v)
}
struct Leitor<'a> { s: &'a [u8], i: usize, contas: usize }
impl Leitor<'_> {
    fn come(&mut self, c: &[u8]) -> Option<u8> { let q = *self.s.get(self.i)?; if c.contains(&q) { self.i += 1; Some(q) } else { None } }
    /// "200 + 10%" soma dez por cento de 200, como na calculadora.
    fn soma(&mut self) -> Option<f64> { let mut v = self.produto()?.0; while let Some(o) = self.come(b"+-") { self.contas += 1; let (mut d, por_cento) = self.produto()?; if por_cento { d *= v } if o == b'+' { v += d } else { v -= d } } Some(v) }
    fn produto(&mut self) -> Option<(f64, bool)> { let (mut v, mut p) = self.sinal()?; while let Some(o) = self.come(b"*/") { self.contas += 1; p = false; let d = self.sinal()?.0; if o == b'*' { v *= d } else { if d == 0. { return None; } v /= d } } Some((v, p)) }
    fn sinal(&mut self) -> Option<(f64, bool)> { if self.come(b"-").is_some() { let (v, p) = self.sinal()?; return Some((-v, p)); } self.potencia() }
    fn potencia(&mut self) -> Option<(f64, bool)> { let mut v = self.numero()?; if self.come(b"^").is_some() { self.contas += 1; v = v.powf(self.sinal()?.0) } let p = self.come(b"%").is_some(); Some((if p { v / 100. } else { v }, p)) }
    fn numero(&mut self) -> Option<f64> {
        if self.come(b"(").is_some() { let v = self.soma()?; self.come(b")")?; return Some(v); } let a = self.i; while self.come(b"0123456789.").is_some() {} std::str::from_utf8(&self.s[a..self.i]).ok()?.parse().ok()
    }
}
/// Com virgula, sem zeros sobrando e sem o ruido do ponto flutuante.
pub fn escrever(v: f64) -> String { if v.abs() >= 1e15 || v != 0. && v.abs() < 1e-9 { return format!("{v:e}").replace('.', ","); } let casas = (14 - v.abs().max(1.).log10() as i32).clamp(0, 10) as usize; let s = format!("{v:.casas$}"); let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { &s }; if s == "-0" { "0".into() } else { s.replace('.', ",") } }

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn contas() {
        for (s, r) in [("2+2", "4"), ("12,5 * 4", "50"), ("0,1+0,2", "0,3"), ("200 + 10%", "220"), ("200-25%", "150"), ("15% de 80", "12"), ("3 x 4", "12"), ("(2+3)*4=", "20"), ("2^10", "1024"), ("-3+5", "2"), ("10/4", "2,5"), ("1.000,50 + 1", "1001,5"), ("1/3", "0,3333333333"), ("2*-3", "-6"), ("5-5", "0")] { assert_eq!(fazer(s).map(escrever).as_deref(), Some(r), "{s}") }
        for s in ["", "42", "7-zip", "1080p", "5/0", "2+", "(2+3", "paint", "x", "1..2+1", "50%", "- 4", &"(".repeat(500)] { assert_eq!(fazer(s), None, "{s}") }
    }
}
