//! O player na barra e o painel que abre dele. O desenho da barra nao muda com a musica: isto fica em janelas pequenas por cima.
use crate::{barra::ALT, desenho::{Pincel, Ret}, musica::{tempo, Capa, Faixa, Medidor, COLUNAS}, previa::Casa, tema::{Cor, Estilo, Tema}, vidro::Vidro, win};
use std::{sync::Arc, time::Instant};
use windows::Win32::{Foundation::*, Graphics::{Direct2D::ID2D1Bitmap, Gdi::*}, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};

pub const LARGO: f32 = 196.;
pub const CURTO: f32 = 58.;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Botao { Abrir, Volta, Toca, Pula, Fonte, Regua }
const SIMB: [&str; 4] = ["\u{E892}", "\u{E768}", "\u{E769}", "\u{E893}"];
pub fn simbolo(b: Botao, tocando: bool) -> &'static str { match b { Botao::Volta => SIMB[0], Botao::Pula => SIMB[3], _ => SIMB[if tocando { 2 } else { 1 }] } }
pub fn pode(b: Botao, f: &Faixa) -> bool { match b { Botao::Volta => f.volta, Botao::Pula => f.pula, Botao::Regua => f.busca, Botao::Fonte => f.fontes.len() > 1, _ => true } }

/// Guarda a capa ja pronta para desenhar; refaz so quando troca.
#[derive(Default)]
pub struct Imagem(Option<(usize, ID2D1Bitmap)>);
impl Imagem {
    pub fn por(&mut self, p: &Pincel, c: Option<&Arc<Capa>>) { let k = c.map_or(0, |c| Arc::as_ptr(c) as usize); if self.0.as_ref().map_or(0, |i| i.0) != k { self.0 = c.and_then(|c| Some((k, p.bitmap(&c.px, c.lado, c.lado)?))) } }
    /// So a figura (ou a nota musical), sem moldura.
    pub fn crua(&self, p: &Pincel, r: Ret, t: &Tema) { match &self.0 { Some((_, b)) => p.imagem(b, r, 1.), None => { p.cheio(r, 0., t.orbe_claro, t.orbe_escuro); p.simbolo_de("\u{E8D6}", r, r.w * 0.5, Cor::BRANCO) } } }
    pub fn desenhar(&self, p: &Pincel, r: Ret, raio: f32, t: &Tema) {
        p.dentro(r, raio, || match &self.0 { Some((_, b)) => p.imagem(b, r, 1.), None => { p.cheio(r, 0., t.orbe_claro, t.orbe_escuro); p.simbolo_de("\u{E8D6}", r, r.w * 0.5, Cor::BRANCO) } });
        p.dentro(r, raio, || p.cheio(Ret { a: r.a * 0.45, ..r }, 0., Cor::BRANCO.com(0.34), Cor::BRANCO.com(0.05))); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), raio, Cor::BRANCO.com(0.75), Cor::BRANCO.com(0.25), 1.)
    }
}
/// 8, 10, 11 e Mac: sem brilho de vidro nos botoes.
fn chato(t: &Tema) -> bool { t.estilo == Estilo::Mac || matches!(t.estilo.base(), Estilo::Win8 | Estilo::Win10 | Estilo::Win11) }
/// A bola azul do Media Player no 7, no Vista e no XP; nos outros, as cores do tema.
fn bola_de(t: &Tema) -> (Cor, Cor) { let c = |r: f32, g: f32, b: f32| Cor { r, g, b, a: 1. }; match t.estilo { Estilo::Win7 | Estilo::Vista => (c(0.42, 0.76, 0.98), c(0.02, 0.16, 0.46)), Estilo::Xp => (c(0.5, 0.74, 1.), c(0.06, 0.27, 0.72)), _ => (t.orbe_claro, t.orbe_escuro) } }
/// Realce que acende e apaga aos poucos. true = ainda mudando.
fn esquentar(v: &mut f32, aceso: bool, dt: f32) -> bool { let m = if aceso { 1. } else { 0. }; *v += (m - *v) * (1. - (-dt * 14.).exp()); if (m - *v).abs() < 0.01 { *v = m; false } else { true } }

// ---------- na barra ----------
pub struct Tocador { pub hwnd: HWND, p: Pincel, e: f32, larg: f32, capa: Imagem, sobre: Option<Botao>, segura: Option<Botao>, calor: [f32; 4], pub rastreia: bool, onde: (i32, i32, u8), visto: bool }
const NA_BARRA: [Botao; 4] = [Botao::Abrir, Botao::Volta, Botao::Toca, Botao::Pula];
fn na_barra(b: Botao, larg: f32) -> Option<Ret> {
    if larg < LARGO { return match b { Botao::Abrir => Some(Ret::novo(2., 0., 30., ALT)), Botao::Toca => Some(Ret::novo(32., 0., 24., ALT)), _ => None }; }
    match b { Botao::Abrir => Some(Ret::novo(2., 0., 121., ALT)), Botao::Volta => Some(Ret::novo(124., 0., 22., ALT)), Botao::Toca => Some(Ret::novo(146., 0., 24., ALT)), Botao::Pula => Some(Ret::novo(170., 0., 22., ALT)), _ => None }
}
impl Tocador {
    pub fn novo(hwnd: HWND, e: f32) -> windows::core::Result<Tocador> { Ok(Tocador { hwnd, p: Self::folha(LARGO, e)?, e, larg: LARGO, capa: Default::default(), sobre: None, segura: None, calor: [0.; 4], rastreia: false, onde: (0, 0, 0), visto: false }) }
    fn folha(larg: f32, e: f32) -> windows::core::Result<Pincel> { Pincel::novo((larg * e).round() as i32, (ALT * e).round() as i32, e) }
    pub fn botao(&self, x: i32) -> Option<Botao> { let x = x as f32 / self.e; NA_BARRA.into_iter().find(|b| na_barra(*b, self.larg).is_some_and(|r| r.tem(x, 1.))) }
    pub fn mexer(&mut self, x: Option<i32>) -> bool { let s = x.and_then(|x| self.botao(x)); if x.is_none() { self.segura = None; self.rastreia = false } let m = s != self.sobre; self.sobre = s; m }
    pub fn apertar(&mut self, x: i32) { self.segura = self.botao(x) }
    /// O botao clicado, se o mouse soltou onde apertou.
    pub fn largar(&mut self, x: i32) -> Option<Botao> { let b = self.botao(x); self.segura.take().filter(|s| Some(*s) == b) }
    pub fn passo(&mut self, dt: f32) -> bool { let mut m = false; for (i, b) in NA_BARRA.iter().enumerate() { m |= esquentar(&mut self.calor[i], self.sobre == Some(*b), dt) } m }
    /// Lugar na tela em pixels e o quanto ja apareceu.
    pub fn por(&mut self, dir: i32, y: i32, larg: f32, alfa: f32, f: Option<&Faixa>, som: Option<&Medidor>, t: &Tema, baixo: f32, refaz: bool) {
        let Some(f) = f.filter(|_| alfa > 0.02) else { return self.esconder() }; let mut refaz = refaz || !self.visto; if larg != self.larg { let Ok(p) = Self::folha(larg, self.e) else { return }; self.p = p; self.larg = larg; self.capa = Default::default(); refaz = true }
        let onde = (dir - self.p.sup.w, y, (alfa.min(1.) * 255.) as u8); if !refaz && onde == self.onde { return; } if refaz { self.desenhar(f, som, t, baixo) } self.onde = onde; self.p.sup.mostrar_com(self.hwnd, onde.0, onde.1, onde.2); if !self.visto { self.visto = true; unsafe { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); } }
    }
    pub fn esconder(&mut self) { if std::mem::take(&mut self.visto) { self.sobre = None; unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); } } }
    /// Nas duas telas o player costuma ser identico: um desenha e o outro copia.
    pub fn repintar_de(&mut self, o: &Tocador) -> bool {
        let igual = self.visto && o.visto && self.calor == o.calor && self.segura == o.segura && self.larg == o.larg && self.e == o.e && (self.p.sup.w, self.p.sup.a) == (o.p.sup.w, o.p.sup.a);
        if igual { self.p.sup.copiar(&o.p.sup); self.p.sup.mostrar_com(self.hwnd, self.onde.0, self.onde.1, self.onde.2) } igual
    }
    /// So o desenho muda, no mesmo lugar.
    pub fn repintar(&mut self, f: &Faixa, som: Option<&Medidor>, t: &Tema, baixo: f32) { if self.visto { self.desenhar(f, som, t, baixo); self.p.sup.mostrar_com(self.hwnd, self.onde.0, self.onde.1, self.onde.2) } }
    pub fn lugar(&self) -> RECT { RECT { left: self.onde.0, top: self.onde.1, right: self.onde.0 + self.p.sup.w, bottom: self.onde.1 + self.p.sup.a } }
    fn desenhar(&mut self, f: &Faixa, som: Option<&Medidor>, t: &Tema, baixo: f32) {
        self.capa.por(&self.p, f.capa.as_ref()); let p = &self.p; let b = |a: f32| Cor::BRANCO.com(a); let cor = f.capa.as_ref().map_or(t.luz, |c| c.cor); let alt = ALT - baixo; let grande = self.larg >= LARGO; p.comecar();
        let tudo = Ret::novo(1., 1.5, self.larg - 2., alt - 3.); p.cheio(tudo, 5., Cor::PRETO.com(0.01), Cor::PRETO.com(0.01)); // recebe o mouse
        let ch = crate::desenho::chave((&f.titulo, &f.artista, f.tocando, f.volta, f.pula, self.calor.map(f32::to_bits), self.segura.map(|s| s as u8), [t.texto, t.vidro, cor].map(|c| c.bits()), [alt, self.larg].map(f32::to_bits))); let q = self.calor[0]; let liso = chato(t); p.guardado(0, ch, || if liso { let c = t.texto.com(0.1 * q); p.cheio(tudo, if t.raio_painel() > 0. { 4. } else { 0. }, c, c) } else { p.cheio(tudo, 5., b(0.1 + 0.16 * q), b(0.03 + 0.08 * q)); p.borda(Ret::novo(tudo.x + 0.5, tudo.y + 0.5, tudo.w - 1., tudo.a - 1.), 5., b(0.3 + 0.3 * q), b(0.1 + 0.15 * q), 1.) });
        // o som recente, como ondas de luz no fundo do vidro
        if let Some(s) = som { let (x0, x1) = if grande { (35., self.larg - 5.) } else { (4., self.larg - 4.) }; let l = (x1 - x0) / COLUNAS as f32; p.dentro(tudo, 5., || for (i, h) in s.hist.iter().enumerate().filter(|(_, h)| **h > 0.01) { let a = (alt - 8.) * h; let k = 0.25 + 0.75 * i as f32 / COLUNAS as f32; p.cheio(Ret::novo(x0 + i as f32 * l, alt - 2.5 - a, (l - 1.2).max(1.), a), 1., cor.com(0.62 * k), cor.com(0.18 * k)) }) }
        let l = alt - 8.; let bate = som.map_or(0., |s| s.batida) * if f.tocando { 1. } else { 0. }; // a capa cresce em oito degraus de um quinto de pixel, cada um guardado pronto
        let nivel = (bate.clamp(0., 1.) * 8.).round(); let z = l + 0.2 * nivel; let (cx, cy) = (6. + l / 2., alt / 2.); if bate > 0.02 { p.halo(cx, cy, l, l * 0.8, cor, 0.7 * bate) } p.guardado(10 + nivel as u8, crate::desenho::chave((f.capa.as_ref().map(|c| Arc::as_ptr(c) as usize), &f.titulo, alt.to_bits(), [t.orbe_claro, t.orbe_escuro].map(|c| c.bits()))), || self.capa.desenhar(p, Ret::novo(cx - z / 2., cy - z / 2., z, z), 4., t));
        p.guardado(1, ch, || { if grande {
            let x = 6. + l + 6.; let w = 122. - x; let sombra = if t.texto.r > 0.5 { Cor::PRETO.com(0.65) } else { b(0.6) }; let meio = f.artista.is_empty();
            for (o, k) in [(1., sombra), (0., t.texto)] { p.texto(&f.titulo, Ret::novo(x, if meio { alt / 2. - 7. } else { alt / 2. - 13.2 } + o, w, 14.), 10.5, true, false, k); if !meio { p.texto(&f.artista, Ret::novo(x, alt / 2. - 0.2 + o, w, 12.), 9.2, false, false, k.com(k.a * 0.86)) } }
        }
        for (i, q) in NA_BARRA.iter().enumerate().skip(1) { let Some(r) = na_barra(*q, self.larg) else { continue }; let ok = pode(*q, f); let v = if ok { self.calor[i] } else { 0. }; let cy = alt / 2.; let cx = r.x + r.w / 2.; if v > 0.01 && liso { let c = t.texto.com(0.14 * v); p.disco_em(cx, cy, 10.5, 10.5, c, c) } else if v > 0.01 { p.disco(cx, cy, 10.5, 10.5, b(0.5 * v), b(0.16 * v)); p.halo(cx, cy + 4., 13., 10., cor, 0.7 * v); p.elipse(cx, cy, 10.5, 10.5, b(0.7 * v), 1.) }
            if *q == Botao::Toca && matches!(t.estilo, Estilo::Xp | Estilo::Vista) { let (c1, c2) = bola_de(t); p.bola(cx, cy, 10.5, 10.5, -3., c1, c2); p.disco_em(cx, cy - 5., 7.5, 4.6, b(0.7), b(0.08)); p.elipse(cx, cy, 10.5, 10.5, b(0.7), 1.) }
            let s = if *q == Botao::Toca { 13. } else { 11. } * if self.segura == Some(*q) { 0.86 } else { 1. }; let z = Ret::novo(r.x, cy - 12., r.w, 24.); let c = t.texto.com(if ok { 1. } else { 0.32 }); if t.texto.r > 0.5 { p.simbolo_de(simbolo(*q, f.tocando), Ret { y: z.y + 1., ..z }, s, Cor::PRETO.com(0.45)) } p.simbolo_de(simbolo(*q, f.tocando), z, s, c) } });
        p.terminar()
    }
    #[cfg(test)] pub fn retrato(f: &Faixa, som: &Medidor, t: &Tema, larg: f32, e: f32, sobre: Option<Botao>) -> (Vec<u8>, i32, i32) { let mut x = Tocador::novo(HWND::default(), e).unwrap(); x.p = Self::folha(larg, e).unwrap(); x.larg = larg; for (i, b) in NA_BARRA.iter().enumerate() { if Some(*b) == sobre { x.calor[i] = 1. } } x.desenhar(f, Some(som), t, 0.); (x.p.sup.pixels().to_vec(), x.p.sup.w, x.p.sup.a) }
    #[cfg(test)] pub fn dentro_da_folha() { for l in [LARGO, CURTO] { let v: Vec<Ret> = NA_BARRA.iter().filter_map(|b| na_barra(*b, l)).collect(); for (i, a) in v.iter().enumerate() { assert!(a.x >= 0. && a.dir() <= l); for b in &v[i + 1..] { assert!(a.dir() <= b.x) } } } }
}

// ---------- painel ----------
pub const PW: f32 = 340.;
pub const PA: f32 = 148.;
const REGUA: Ret = Ret { x: 140., y: 74., w: 184., a: 16. };
const NO_PAINEL: [Botao; 6] = [Botao::Abrir, Botao::Volta, Botao::Toca, Botao::Pula, Botao::Fonte, Botao::Regua];
fn no_painel(b: Botao) -> Ret { match b { Botao::Abrir => Ret::novo(16., 18., 112., 112.), Botao::Volta => Ret::novo(170., 104., 32., 32.), Botao::Toca => Ret::novo(212., 100., 40., 40.), Botao::Pula => Ret::novo(262., 104., 32., 32.), Botao::Fonte => Ret::novo(136., 10., 192., 18.), Botao::Regua => REGUA } }
pub struct Painel { pub hwnd: HWND, vidro: Vidro, p: Pincel, e: f32, r: RECT, agora: RECT, pub origem: RECT, ini: Instant, saida: Option<Instant>, ultimo: Instant, capa: Imagem, icone: Option<ID2D1Bitmap>, nome: String, fonte: String, sobre: Option<Botao>, segura: Option<Botao>, puxa: Option<f32>, calor: [f32; 6], rapido: bool, segundo: i32, cor: Cor }
impl Painel {
    /// `origem` e o player na barra. `desce` = a barra fica no topo da tela.
    pub fn novo(Casa { hwnd, vidro }: Casa, origem: RECT, mon: RECT, e: f32, desce: bool, acima: isize) -> windows::core::Result<Painel> {
        let (w, h) = ((PW * e).round() as i32, (PA * e).round() as i32); let v = (8. * e) as i32; let x = ((origem.left + origem.right - w) / 2).min(mon.right - w - 6).max(mon.left + 6); let y = if desce { origem.bottom + v } else { origem.top - h - v }; let r = RECT { left: x, top: y, right: x + w, bottom: y + h };
        win::transparente(hwnd); let mut s = Painel { hwnd, vidro, p: Pincel::novo(w, h, e)?, e, r, agora: r, origem, ini: Instant::now(), saida: None, ultimo: Instant::now(), capa: Default::default(), icone: None, nome: String::new(), fonte: String::new(), sobre: None, segura: None, puxa: None, calor: [0.; 6], rapido: true, segundo: -1, cor: Cor::BRANCO };
        s.mover(0.); unsafe { let _ = GetAsyncKeyState(VK_LBUTTON.0 as i32); let _ = SetWindowPos(hwnd, Some(if acima != 0 { win::h(acima) } else { HWND_TOPMOST }), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW | SWP_NOOWNERZORDER); win::atras_de(s.vidro.hwnd, hwnd); win::relogio(hwnd, 1, 15); } Ok(s)
    }
    /// Quem toca: nome e icone. So troca a imagem quando a fonte muda.
    pub fn fonte(&mut self, id: &str, nome: String, icone: Option<&[u8]>, lado: u32) { if self.fonte != id { self.fonte = id.into(); self.nome = nome; self.icone = icone.and_then(|i| self.p.bitmap(i, lado, lado)) } }
    pub fn fechar(&mut self) { if self.saida.is_none() { self.saida = Some(Instant::now()); self.ritmo(true) } }
    pub fn saindo(&self) -> bool { self.saida.is_some() }
    fn ritmo(&mut self, r: bool) { if r != self.rapido { self.rapido = r; { win::relogio(self.hwnd, 1, if r { 15 } else { 60 }); } } }
    /// Abre crescendo a partir da barra.
    fn mover(&mut self, k: f32) {
        let h = self.r.bottom - self.r.top; let a = (h as f32 * (0.6 + 0.4 * k)) as i32; let desce = self.r.top > self.origem.top; self.agora = if desce { RECT { bottom: self.r.top + a, ..self.r } } else { RECT { top: self.r.bottom - a, ..self.r } }; let r = self.agora;
        self.vidro.mover(r); unsafe { let _ = SetWindowPos(self.hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_NOZORDER); }
    }
    pub fn botao(&self, x: i32, y: i32) -> Option<Botao> { let (x, y) = (x as f32 / self.e, y as f32 / self.e); if self.saindo() { return None; } NO_PAINEL.into_iter().rev().find(|b| no_painel(*b).tem(x, y)) }
    fn ponto(x: f32) -> f32 { ((x - REGUA.x) / REGUA.w).clamp(0., 1.) }
    pub fn mexer(&mut self, x: i32, y: i32) { if self.puxa.is_some() { self.puxa = Some(Self::ponto(x as f32 / self.e)); self.segundo = -1; self.ritmo(true); return; } let s = self.botao(x, y); if s != self.sobre { self.sobre = s; self.ritmo(true) } }
    /// true = pegou a regua; a janela precisa segurar o mouse.
    pub fn apertar(&mut self, x: i32, y: i32, f: &Faixa) -> bool { self.segura = self.botao(x, y); self.ritmo(true); self.segundo = -1; if self.segura == Some(Botao::Regua) && f.busca { self.puxa = Some(Self::ponto(x as f32 / self.e)); true } else { false } }
    /// O botao clicado e, na regua, o ponto escolhido (0 a 1).
    pub fn largar(&mut self, x: i32, y: i32) -> Option<(Botao, f32)> { self.ritmo(true); self.segundo = -1; if let Some(p) = self.puxa.take() { self.segura = None; return Some((Botao::Regua, p)); } let b = self.botao(x, y); self.segura.take().filter(|s| Some(*s) == b && *s != Botao::Regua).map(|b| (b, 0.)) }
    pub fn desistir(&mut self) { self.puxa = None; self.segura = None }
    pub fn sujar(&mut self) { self.segundo = -1; self.ritmo(true) }
    /// Um quadro. true = ja pode sumir.
    pub fn passo(&mut self, f: &Faixa, t: &Tema) -> bool {
        let dt = self.ultimo.elapsed().as_secs_f32().min(0.05); self.ultimo = Instant::now(); let mut suja = false; let mut anda = false;
        if let Some(s) = self.saida { let k = s.elapsed().as_secs_f32() / 0.13; if k >= 1. { return true; } self.mover(1. - k * k); suja = true; anda = true } else { let k = (self.ini.elapsed().as_secs_f32() / 0.2).min(1.); if self.agora != self.r { self.mover(1. - (1. - k).powi(3)); suja = true; anda = true } }
        let mut q = POINT::default(); unsafe { let _ = GetCursorPos(&mut q); } let em = |r: &RECT| q.x >= r.left && q.x < r.right && q.y >= r.top && q.y < r.bottom; if !em(&self.r) && self.sobre.is_some() && self.puxa.is_none() { self.sobre = None }
        let clicou = [VK_LBUTTON, VK_RBUTTON].iter().fold(false, |c, k| c | (unsafe { GetAsyncKeyState(k.0 as i32) } != 0)); if clicou && !cfg!(test) && !em(&self.r) && !em(&self.origem) && self.puxa.is_none() && self.ini.elapsed().as_millis() > 250 { self.fechar() }
        for (i, b) in NO_PAINEL.iter().enumerate() { if esquentar(&mut self.calor[i], self.sobre == Some(*b) && pode(*b, f), dt) { suja = true; anda = true } }
        let s = f.agora() as i32; if s != self.segundo { self.segundo = s; suja = true } if suja { self.desenhar(f, t); unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); } } if self.saida.is_none() { self.ritmo(anda || self.puxa.is_some()) } false
    }
    fn desenhar(&mut self, f: &Faixa, t: &Tema) {
        self.capa.por(&self.p, f.capa.as_ref()); self.cor = f.capa.as_ref().map_or(t.luz, |c| c.cor); let (p, cor, l) = (&self.p, self.cor, t.letra()); let b = |a: f32| Cor::BRANCO.com(a); p.comecar();
        let liso = chato(t); if liso || matches!(t.estilo, Estilo::Xp | Estilo::Vista) { crate::estilo::fundo(p, PW, PA, t); if t.estilo == Estilo::Mac || t.estilo.base() == Estilo::Win11 { p.halo(72., 74., 190., 120., cor, 0.22) } } else { p.halo(72., 74., 190., 120., cor, 0.4); p.cheio(Ret::novo(0., 0., PW, 42.), 0., b(0.3), b(0.03)); p.borda(Ret::novo(0.5, 0.5, PW - 1., PA - 1.), 8., b(0.55), b(0.2), 1.) }
        let c = no_painel(Botao::Abrir); p.halo(c.x + c.w / 2., c.base() + 2., 60., 10., Cor::PRETO, 0.4); self.capa.desenhar(p, c, 8., t); if self.calor[0] > 0.01 { p.borda(Ret::novo(c.x - 1., c.y - 1., c.w + 2., c.a + 2.), 9., b(0.9 * self.calor[0]), cor.com(0.8 * self.calor[0]), 2.) }
        let z = no_painel(Botao::Fonte); let varias = f.fontes.len() > 1; if self.calor[4] > 0.01 { p.cheio(z, 5., b(0.4 * self.calor[4]), b(0.12 * self.calor[4])) } let mut x = 140.; if let Some(i) = &self.icone { p.imagem(i, Ret::novo(x, z.y + 2., 14., 14.), 1.); x += 19. } p.texto(&self.nome, Ret::novo(x, z.y, z.dir() - x - 24., z.a), 11., false, false, l.com(0.85)); if varias { p.simbolo_de("\u{E8AB}", Ret::novo(z.dir() - 22., z.y, 20., z.a), 11., l) }
        p.texto(&f.titulo, Ret::novo(140., 31., 186., 21.), 15., true, false, l); p.texto(&f.artista, Ret::novo(140., 51., 186., 17.), 12., false, false, l.com(0.82));
        let (r, dura) = (REGUA, f.dura); let k = self.puxa.unwrap_or(if dura > 0. { f.agora() / dura } else { 0. }); let y = r.y + r.a / 2.; let g = 2.2 + 0.8 * self.calor[5]; p.cheio(Ret::novo(r.x, y - g, r.w, g * 2.), g, l.com(0.28), l.com(0.18));
        if dura > 0. { let w = (r.w * k).max(g * 2.); p.cheio(Ret::novo(r.x, y - g, w, g * 2.), g, b(0.95), cor.com(1.)); p.borda(Ret::novo(r.x, y - g, w, g * 2.), g, l.com(0.25), l.com(0.25), 0.8); if f.busca { let q = 4.5 + 2. * self.calor[5].max(if self.puxa.is_some() { 1. } else { 0. }); p.halo(r.x + r.w * k, y, q * 2.2, q * 2.2, cor, 0.6); p.bola(r.x + r.w * k, y, q, q, -2., b(1.), Cor { r: 0.76, g: 0.84, b: 0.93, a: 1. }); p.elipse(r.x + r.w * k, y, q, q, Cor::PRETO.com(0.35), 0.8) }
            p.texto(&tempo(k * dura), Ret::novo(r.x, r.base() - 2., 60., 13.), 10., false, false, l.com(0.8)); let s = tempo(dura); let w = p.largura_de(&s, 10.); p.texto(&s, Ret::novo(r.dir() - w - 1., r.base() - 2., w + 4., 13.), 10., false, false, l.com(0.8)) }
        for (i, q) in NO_PAINEL.iter().enumerate().skip(1).take(3) { let z = no_painel(*q); let ok = pode(*q, f); let v = self.calor[i]; let toca = *q == Botao::Toca; let (cx, cy, d) = (z.x + z.w / 2., z.y + z.a / 2., z.w / 2. * if self.segura == Some(*q) { 0.93 } else { 1. });
            if v > 0.01 && !liso { p.halo(cx, cy, d * 1.5, d * 1.5, t.luz, 0.8 * v) } if liso { let k = if toca { 0.12 } else { 0. } + 0.12 * v; p.cheio(Ret::novo(cx - d, cy - d, d * 2., d * 2.), if t.raio_painel() > 0. { d } else { 0. }, l.com(k), l.com(k)) } else if toca { let (c1, c2) = bola_de(t); p.bola(cx, cy, d, d, -d * 0.3, c1, c2); p.dentro(Ret::novo(cx - d, cy - d, d * 2., d * 2.), d, || p.disco(cx, cy - d * 0.62, d * 0.86, d * 0.6, b(0.75), b(0.1))); p.elipse(cx, cy, d - 0.5, d - 0.5, b(0.85), 1.2) } else { p.disco(cx, cy, d, d, b(0.18 + 0.35 * v), b(0.06 + 0.12 * v)); p.elipse(cx, cy, d - 0.5, d - 0.5, l.com(if ok { 0.35 + 0.3 * v } else { 0.15 }), 1.) }
            p.simbolo_de(simbolo(*q, f.tocando), z, if toca { 17. } else { 14. }, if toca && !liso { Cor::BRANCO } else { l.com(if ok { 1. } else { 0.3 }) }) }
        p.terminar()
    }
    pub fn pintar(&self) {
        let (w, h) = (self.agora.right - self.agora.left, self.agora.bottom - self.agora.top); let y = if self.r.top > self.origem.top { h - self.p.sup.a } else { 0 };
        unsafe { let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(self.hwnd, &mut ps); let _ = BitBlt(dc, 0, y, w, self.p.sup.a, Some(self.p.sup.dc), 0, 0, SRCCOPY); let _ = EndPaint(self.hwnd, &ps); }
    }
    #[cfg(test)] pub fn retrato(f: &Faixa, t: &Tema, e: f32) -> (Vec<u8>, i32, i32) { let z = RECT::default(); let mut x = Painel { hwnd: HWND::default(), vidro: Vidro::vazio(), p: Pincel::novo((PW * e) as i32, (PA * e) as i32, e).unwrap(), e, r: z, agora: z, origem: z, ini: Instant::now(), saida: None, ultimo: Instant::now(), capa: Default::default(), icone: None, nome: "Spotify".into(), fonte: String::new(), sobre: None, segura: None, puxa: None, calor: [0., 0., 1., 0., 0., 1.], rapido: true, segundo: -1, cor: Cor::BRANCO }; x.desenhar(f, t); (x.p.sup.pixels().to_vec(), x.p.sup.w, x.p.sup.a) }
}
impl Drop for Painel { fn drop(&mut self) { if !self.hwnd.is_invalid() { unsafe { let _ = DestroyWindow(self.hwnd); } } } }

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn botoes_nao_se_cobrem() { Tocador::dentro_da_folha(); let v: Vec<Ret> = NO_PAINEL.iter().map(|b| no_painel(*b)).collect(); for (i, a) in v.iter().enumerate() { assert!(a.x >= 0. && a.dir() <= PW && a.base() <= PA); for b in &v[i + 1..] { assert!(a.dir() <= b.x || b.dir() <= a.x || a.base() <= b.y || b.base() <= a.y, "{a:?} {b:?}") } } }
    /// Todos os temas, na barra e no painel. SAIDA=pasta cargo test tocador_fotos -- --ignored --nocapture
    #[test] #[ignore] fn tocador_fotos() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let l = 96u32; let px: Vec<u8> = (0..l * l).flat_map(|i| { let (x, y) = (i % l, i / l); let d = ((x as f32 - 60.).powi(2) + (y as f32 - 34.).powi(2)).sqrt(); if d < 20. { [90, 210, 255, 255] } else { [(200 - y) as u8, (60 + y) as u8, (150 + x / 2) as u8, 255] } }).collect(); let cor = crate::modelo::cor_media(&px); let capa = Arc::new(Capa { px, lado: l, cor });
        let f = Faixa::de_teste("Céu de vidro e bolhas de verão", "Banda Aurora", Some(capa)); let mut som = Medidor::novo(); som.hist = (0..COLUNAS).map(|i| 0.25 + 0.7 * (i as f32 * 0.9).sin().abs()).collect(); som.batida = 0.8;
        let temas = Tema::todos(); let e = 1.5; let (cw, ch) = (560usize, 300usize); let col = 3; let (w, a) = (cw * col, ch * temas.len().div_ceil(col)); let mut out = vec![0u8; w * a * 4]; for (i, q) in out.chunks_exact_mut(4).enumerate() { let y = (i / w % ch) as f32 / ch as f32; q.copy_from_slice(&[(230. - 90. * y) as u8, (170. + 20. * y) as u8, (80. + 60. * y) as u8, 255]) }
        for (k, t) in temas.iter().enumerate() { let (x0, y0) = (k % col * cw + 10, k / col * ch + 6); let (pt, bt) = (t.receita_painel().cor, t.receita().cor); let pinta = |px: &[u8], pw: i32, pa: i32, x0: usize, y0: usize, v: Cor, out: &mut Vec<u8>| for y in 0..pa as usize { for x in 0..pw as usize { let s = &px[(y * pw as usize + x) * 4..][..4]; let o = ((y0 + y) * w + x0 + x) * 4; let al = s[3] as f32 / 255.; for (c, q) in [v.b, v.g, v.r].iter().enumerate() { let g = out[o + c] as f32 * (1. - v.a) + q * 255. * v.a; out[o + c] = (s[c] as f32 + g * (1. - al)).min(255.) as u8 } } };
            let i = Instant::now(); let (p, pw, pa) = Painel::retrato(&f, t, e); pinta(&p, pw, pa, x0, y0, pt, &mut out); let (p, pw, pa) = Tocador::retrato(&f, &som, t, LARGO, e, Some(Botao::Pula)); pinta(&p, pw, pa, x0, y0 + 234, bt, &mut out); let (p, pw, pa) = Tocador::retrato(&f, &som, t, CURTO, e, None); pinta(&p, pw, pa, x0 + 320, y0 + 234, bt, &mut out); if k == 0 { println!("primeiro {:.1} ms", i.elapsed().as_secs_f32() * 1000.) } }
        win::salvar_png(std::path::Path::new(&format!("{}/tocador.png", std::env::var("SAIDA").unwrap())), &out, w as u32, a as u32).unwrap();
        let mut x = Tocador::novo(HWND::default(), 1.).unwrap(); let i = Instant::now(); for _ in 0..100 { x.desenhar(&f, Some(&som), &temas[0], 0.) } println!("um quadro na barra: {:.2} ms", i.elapsed().as_secs_f32() * 10.);
    }
}
