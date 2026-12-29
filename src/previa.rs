//! Miniaturas ao vivo das janelas de um app. A janela desliza de um app para o outro, como no Windows 7.
use crate::{desenho::{Pincel, Ret}, efeito, modelo::{App, GRD, PEQ}, tema::{Cor, Estilo, Tema}, vidro::Vidro, win};
use std::{cell::Cell, time::Instant};
use windows::Win32::{Foundation::*, Graphics::{Direct2D::ID2D1Bitmap, Dwm::*, Gdi::*}, UI::WindowsAndMessaging::*};

const LW: f32 = 200.;
const LA: f32 = 118.;
const M: f32 = 10.;
const TIT: f32 = 24.;
const ENTRA: f32 = 0.22;
const SAI: f32 = 0.14;

/// A janela e o vidro logo atras dela.
pub struct Casa { pub hwnd: HWND, pub vidro: Vidro }
pub struct Previa { /// Cartao liso, com o botao de fechar redondo na esquerda.
    mac: bool, est: Estilo, raio: f32, letra: Cor, pub hwnd: HWND, vidro: Option<Vidro>, pub janelas: Vec<isize>, minis: Vec<(isize, Ret)>, de: RECT, r: RECT, agora: RECT, origem: RECT, pincel: Pincel, icone: Option<(ID2D1Bitmap, ID2D1Bitmap)>, cor: Cor, e: f32, pub sobre: Option<usize>, calor: Vec<f32>, sujo: Cell<bool>, ini: Instant, saida: Option<Instant>, pronto: bool, rapido: bool, fora: Option<Instant>, pub arrasto: Option<Instant>, desde: Instant, espiando: bool, /// Pedimos para fechar: ficam apagadas ate a janela sumir.
    vao: Vec<isize>, mon: RECT, velha: Option<Velha>, mist: f32 }

/// O conteudo do app anterior, que se apaga enquanto o novo aparece no lugar.
pub struct Velha { minis: Vec<(isize, Ret)>, foto: win::Superficie }
impl Drop for Velha { fn drop(&mut self) { for m in &self.minis { unsafe { let _ = DwmUnregisterThumbnail(m.0); } } } }
/// De uma para a outra, ponto a ponto, as duas no meio de uma janela com `w` de largura.
fn misturar(a: &win::Superficie, b: &win::Superficie, k: f32, w: i32) -> Option<win::Superficie> {
    let mut s = win::Superficie::nova(w, b.a).ok()?; let q = (k.clamp(0., 1.) * 256.) as u32; let h = b.a; let d = s.pixels_mut();
    for (f, peso) in [(a, 256 - q), (b, q)] { let ox = (w - f.w) / 2; let p = f.pixels(); let (x0, x1) = (ox.max(0), (ox + f.w).min(w)); if x1 <= x0 { continue; } for y in 0..h.min(f.a) { let o = ((y * w + x0) * 4) as usize; let z = ((y * f.w + x0 - ox) * 4) as usize; let n = ((x1 - x0) * 4) as usize; for (d, p) in d[o..o + n].iter_mut().zip(&p[z..z + n]) { *d = (*d as u32 + *p as u32 * peso / 256).min(255) as u8 } } }
    Some(s)
}
/// Onde a miniatura fica para um botao em `origem`, sempre inteira dentro do monitor.
fn acima_de(origem: RECT, w: i32, h: i32, mon: RECT, e: f32) -> RECT { let x = ((origem.left + origem.right - w) / 2).min(mon.right - w - 4).max(mon.left + 4); let y = origem.top - h - (8. * e) as i32; RECT { left: x, top: y, right: x + w, bottom: y + h } }
#[cfg(test)] #[test] fn acompanha_o_icone_sem_sair_da_tela() { let m = RECT { left: 0, top: 0, right: 1000, bottom: 600 }; let f = |x| acima_de(RECT { left: x, top: 500, right: x + 40, bottom: 560 }, 200, 100, m, 1.).left; assert_eq!((f(400), f(410), f(0), f(990)), (320, 330, 4, 796)); }
#[cfg(test)] #[test] fn mistura_de_uma_para_a_outra() { let cria = |w: i32, v: u8| { let mut s = win::Superficie::nova(w, 2).unwrap(); s.pixels_mut().fill(v); s }; let (a, b) = (cria(4, 200), cria(8, 100)); let m = |k| { let s = misturar(&a, &b, k, 8).unwrap(); (s.pixels()[0], s.pixels()[16]) }; assert_eq!(m(0.), (0, 200)); assert_eq!(m(1.), (100, 100)); assert_eq!(m(0.5), (50, 150)); }
fn cartao(i: usize) -> Ret { Ret::novo(M + i as f32 * (LW + M), M, LW, TIT + LA) }
fn xis(i: usize, mac: bool) -> Ret { let c = cartao(i); Ret::novo(if mac { c.x + 5. } else { c.dir() - 20. }, c.y + 4., 16., 16.) }
fn entre(a: RECT, b: RECT, k: f32) -> RECT { let f = |a: i32, b: i32| (a as f32 + (b - a) as f32 * k).round() as i32; RECT { left: f(a.left, b.left), top: f(a.top, b.top), right: f(a.right, b.right), bottom: f(a.bottom, b.bottom) } }

impl Previa {
    /// `origem` e o botao do app na tela; a janela fica sempre inteira dentro de `mon`. `de` e onde a anterior estava.
    pub fn nova(Casa { hwnd, vidro }: Casa, a: &App, t: &Tema, origem: RECT, mon: RECT, e: f32, de: Option<(RECT, Option<Velha>)>, acima: isize) -> windows::core::Result<Previa> {
        let larg = (mon.right - mon.left) as f32 / e; let max = (((larg - 20.) / (LW + M)) as usize).max(1); let janelas: Vec<isize> = a.janelas.iter().take(max).copied().collect();
        let (w, h) = (((janelas.len() as f32 * (LW + M) + M) * e) as i32, ((LA + TIT + M * 2.) * e) as i32);
        let r = acima_de(origem, w, h, mon, e); let (de, velha) = match de { Some((r, v)) => (Some(r), v), None => (None, None) };
        let pincel = Pincel::novo(w, h, e)?; let icone = pincel.bitmap(&a.p, PEQ as u32, PEQ as u32).zip(pincel.bitmap(&a.g, GRD as u32, GRD as u32)); let mut minis = vec![];
        for (i, j) in janelas.iter().enumerate() { unsafe {
            let Ok(t) = DwmRegisterThumbnail(hwnd, win::h(*j)) else { continue }; let z = DwmQueryThumbnailSourceSize(t).unwrap_or_default(); let c = cartao(i); let k = ((LW - 8.) / z.cx.max(1) as f32).min((LA - 8.) / z.cy.max(1) as f32); let (tw, th) = (z.cx as f32 * k, z.cy as f32 * k);
            minis.push((t, Ret::novo(c.x + (LW - tw) / 2., c.y + TIT + (LA - th) / 2., tw, th)));
        } }
        let ini = de.unwrap_or(RECT { top: r.bottom - h / 3, ..r }); if de.is_none() { win::cantos(hwnd, t.raio_painel() > 0.); win::transparente(hwnd) }
        let mut v = Previa { mac: t.estilo == Estilo::Mac, est: t.estilo, raio: t.raio_painel(), letra: if t.estilo == Estilo::Win8 { Cor::BRANCO } else { t.letra() }, hwnd, vidro: Some(vidro), calor: vec![0.; janelas.len()], janelas, minis, de: ini, r, agora: ini, origem, pincel, icone, cor: a.cor, e, sobre: None, sujo: Cell::new(true), ini: Instant::now(), saida: None, pronto: false, rapido: true, fora: None, arrasto: None, desde: Instant::now(), espiando: false, vao: vec![], mon, velha, mist: 0. };
        v.mover(ini, 0.);
        // por cima dos programas e logo atras da barra, para nunca cobrir os icones dela
        unsafe { let _ = SetWindowPos(hwnd, Some(if acima != 0 { win::h(acima) } else { HWND_TOPMOST }), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW | SWP_NOOWNERZORDER); if let Some(q) = &v.vidro { win::atras_de(q.hwnd, hwnd) } win::relogio(hwnd, 1, 15); } Ok(v)
    }
    /// Entrega a janela para a proxima miniatura, sem fechar.
    pub fn passar_adiante(mut self) -> Option<(Casa, RECT, Option<Velha>)> { let vidro = self.vidro.take()?; let hwnd = std::mem::take(&mut self.hwnd); let p = &self.pincel.sup;
        let foto = win::Superficie::nova(p.w, p.a).ok().inspect(|f| unsafe { let _ = BitBlt(f.dc, 0, 0, p.w, p.a, Some(p.dc), 0, 0, SRCCOPY); }); let minis = std::mem::take(&mut self.minis); Some((Casa { hwnd, vidro }, self.agora, foto.map(|foto| Velha { minis, foto }))) }
    /// O dock cresce e empurra os icones: a miniatura anda junto com o dela, como o nome faz.
    pub fn seguir(&mut self, origem: RECT) { if self.saindo() || origem == self.origem { return; } self.origem = origem; let r = acima_de(origem, self.r.right - self.r.left, self.r.bottom - self.r.top, self.mon, self.e); if r != self.r { self.r = r; if self.pronto { self.mover(r, 1.) } } }
    pub fn saindo(&self) -> bool { self.saida.is_some() }
    pub fn fechar(&mut self) { if self.saida.is_none() { self.velha = None; self.de = self.agora; self.saida = Some(Instant::now()); self.parar_de_espiar(); self.ritmo(true) } }
    /// Fechou uma janela por aqui: as outras continuam na tela.
    pub fn vai_fechar(&mut self, j: isize) { self.parar_de_espiar(); self.sobre = None; if self.janelas.len() < 2 { return self.fechar(); } self.vao.push(j); self.mover(self.agora, 1.) }
    #[cfg(test)] pub fn segurar(&mut self) { self.fora = None }
    pub fn origem(&self) -> RECT { self.origem }
    /// Alguma destas janelas ja nao existe.
    pub fn faltando(&self) -> bool { !self.saindo() && self.pronto && self.janelas.iter().any(|j| unsafe { !IsWindow(Some(win::h(*j))).as_bool() || !IsWindowVisible(win::h(*j)).as_bool() }) }
    fn ritmo(&mut self, r: bool) { if r != self.rapido { self.rapido = r; { win::relogio(self.hwnd, 1, if r { 15 } else { 100 }); } } }
    fn mover(&mut self, r: RECT, alfa: f32) {
        self.mist = alfa; self.agora = r; if let Some(v) = &self.vidro { v.mover(r) } let (w, h) = (r.right - r.left, (r.bottom - r.top).max(1)); let ox = (w - self.pincel.sup.w) / 2; let px = |v: f32| (v * self.e) as i32;
        unsafe {
            if let Some(v) = &self.velha { let ox = (w - v.foto.w) / 2; for (t, d) in &v.minis { let _ = DwmUpdateThumbnailProperties(*t, &DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_OPACITY | DWM_TNP_VISIBLE, opacity: ((1. - alfa).clamp(0., 1.) * 255.) as u8, fVisible: TRUE, rcDestination: RECT { left: ox + px(d.x), top: px(d.y), right: ox + px(d.dir()), bottom: px(d.base()) }, ..Default::default() }); } }
            let _ = SetWindowPos(self.hwnd, None, r.left, r.top, w, h, SWP_NOACTIVATE | SWP_NOZORDER);
            for (i, (t, d)) in self.minis.iter().enumerate() { let alfa = if self.janelas.get(i).is_some_and(|j| self.vao.contains(j)) { alfa * 0.35 } else { alfa }; let _ = DwmUpdateThumbnailProperties(*t, &DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_OPACITY | DWM_TNP_VISIBLE, opacity: (alfa * 255.) as u8, fVisible: TRUE, rcDestination: RECT { left: ox + px(d.x), top: px(d.y), right: ox + px(d.dir()), bottom: px(d.base()) }, ..Default::default() }); }
        }
    }
    pub fn qual(&self, x: i32, y: i32) -> Option<usize> { if self.saindo() { return None; } (0..self.janelas.len()).find(|i| cartao(*i).tem(x as f32 / self.e, y as f32 / self.e)) }
    pub fn no_xis(&self, i: usize, x: i32, y: i32) -> bool { xis(i, self.mac).tem(x as f32 / self.e, y as f32 / self.e) }
    pub fn mexer(&mut self, s: Option<usize>) { if s != self.sobre { self.sobre = s; self.desde = Instant::now(); if self.espiando { self.espiar() } self.ritmo(true) } }
    /// Mostra so a janela apontada, em tamanho real, crescendo a partir da miniatura.
    fn espiar(&mut self) {
        let Some(i) = self.sobre else { return self.parar_de_espiar() }; let j = self.janelas[i]; let Some((_, d)) = self.minis.get(i) else { return }; let px = |v: f32| (v * self.e) as i32;
        efeito::espiar(j, RECT { left: self.r.left + px(d.x), top: self.r.top + px(d.y), right: self.r.left + px(d.dir()), bottom: self.r.top + px(d.base()) }, self.vidro.as_ref().map_or(self.hwnd, |v| v.hwnd)); self.espiando = true
    }
    fn parar_de_espiar(&mut self) { if self.espiando { self.espiando = false; efeito::parar_de_espiar() } }
    /// Um quadro. Devolve true quando ja pode sumir.
    pub fn passo(&mut self) -> bool {
        if let Some(s) = self.saida { let k = s.elapsed().as_secs_f32() / SAI; if k >= 1. { return true; } let fim = RECT { top: self.de.bottom - (self.de.bottom - self.de.top) / 3, ..self.de }; self.mover(entre(self.de, fim, k * k), 1. - k); self.repintar(); return false; }
        if !self.pronto { let k = (self.ini.elapsed().as_secs_f32() / ENTRA).min(1.); let q = 1. - (1. - k).powi(3); self.mover(entre(self.de, self.r, q), k); self.pronto = k >= 1.; if self.pronto { self.velha = None } self.repintar() }
        let mut muda = false; for i in 0..self.calor.len() { let meta = if self.sobre == Some(i) { 1. } else { 0. }; let c = &mut self.calor[i]; if (meta - *c).abs() > 0.01 { *c += (meta - *c) * 0.28; muda = true } else { *c = meta } } if muda { self.sujo.set(true); self.repintar() }
        if !self.espiando && self.pronto && self.sobre.is_some() && self.desde.elapsed().as_millis() > 380 { self.espiar() }
        let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } let em = |r: &RECT, fx: i32, fy: i32| p.x >= r.left - fx && p.x < r.right + fx && p.y >= r.top - fy && p.y < r.bottom + fy;
        if em(&self.r, 0, 0) || em(&self.origem, 6, 14) { self.fora = None } else if self.fora.get_or_insert_with(Instant::now).elapsed().as_millis() > 260 { self.fechar() }
        if self.saida.is_none() { self.ritmo(!self.pronto || muda) } false
    }
    fn repintar(&self) { unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); } }
    fn desenhar(&self) {
        let p = &self.pincel; let b = |a: f32| Cor::BRANCO.com(a); let w = p.sup.w as f32 / self.e; let alt = p.sup.a as f32 / self.e; p.comecar(); if self.mac { return self.desenhar_mac(w, alt) } if matches!(self.est, Estilo::Win8 | Estilo::Win10 | Estilo::Win11 | Estilo::Xp) { return self.desenhar_liso(w, alt) } if matches!(self.est, Estilo::Win7 | Estilo::Vista) { return self.desenhar_aero(w, alt) } p.cheio(Ret::novo(0., 0., w, 44.), 0., b(0.38), b(0.03)); p.borda(Ret::novo(0.5, 0.5, w - 1., alt - 1.), 8., b(0.55), b(0.2), 1.);
        for (i, j) in self.janelas.iter().enumerate() {
            let (c, q) = (cartao(i), self.calor[i]); if q > 0.01 { p.cheio(c, 4., b(0.55 * q), self.cor.com(0.42 * q)); p.dentro(c, 4., || p.halo(c.x + LW / 2., c.base(), LW * 0.6, 60., self.cor, 0.7 * q)); p.borda(c, 4., b(0.85 * q), b(0.6 * q), 1.) }
            if let Some((peq, grd)) = &self.icone { p.imagem(peq, Ret::novo(c.x + 5., c.y + 4., 16., 16.), 1.); if self.minis.get(i).is_none_or(|m| m.1.w < 2.) { p.imagem(grd, Ret::novo(c.x + LW / 2. - 24., c.y + TIT + LA / 2. - 24., 48., 48.), 1.) } }
            p.titulo(&win::titulo(win::h(*j)), Ret::novo(c.x + 26., c.y + 3., LW - 50., 18.));
            if q > 0.05 { let x = xis(i, false); p.cheio(x, 3., Cor { r: 0.9, g: 0.35, b: 0.3, a: 0.95 * q }, Cor { r: 0.7, g: 0.12, b: 0.1, a: 0.95 * q }); p.linha(x.x + 5., x.y + 5., x.dir() - 5., x.base() - 5., b(q), 1.6); p.linha(x.dir() - 5., x.y + 5., x.x + 5., x.base() - 5., b(q), 1.6) }
        }
        p.terminar();
    }
    /// Windows 7: moldura escura por fora e clara por dentro; a janela apontada ganha uma placa de vidro branca.
    fn desenhar_aero(&self, w: f32, alt: f32) {
        let p = &self.pincel; let (b, n) = (|a: f32| Cor::BRANCO.com(a), |a: f32| Cor::PRETO.com(a)); p.cheio(Ret::novo(0., 0., w, 26.), 0., b(0.2), b(0.02)); p.borda(Ret::novo(0.5, 0.5, w - 1., alt - 1.), 7., n(0.65), n(0.65), 1.); p.borda(Ret::novo(1.5, 1.5, w - 3., alt - 3.), 6., b(0.6), b(0.34), 1.);
        for (i, j) in self.janelas.iter().enumerate() {
            let (c, q) = (cartao(i), self.calor[i]); if q > 0.01 { p.cheio(Ret { a: c.a * 0.45, ..c }, 3., b(0.46 * q), b(0.26 * q)); p.cheio(Ret { y: c.y + c.a * 0.45, a: c.a * 0.55, ..c }, 3., b(0.16 * q), b(0.3 * q)); p.borda(c, 3., n(0.45 * q), n(0.45 * q), 1.); p.borda(Ret::novo(c.x + 1., c.y + 1., c.w - 2., c.a - 2.), 2., b(0.8 * q), b(0.5 * q), 1.) }
            self.icones(i, c); if let Some((_, m)) = self.minis.get(i).filter(|m| m.1.w >= 2.) { p.borda(Ret::novo(m.x - 0.5, m.y - 0.5, m.w + 1., m.a + 1.), 0., n(0.6), n(0.6), 1.) } p.titulo(&win::titulo(win::h(*j)), Ret::novo(c.x + 26., c.y + 3., LW - 50., 18.));
            if q > 0.05 { let x = xis(i, false); let v = |r: f32, g: f32, b: f32| Cor { r, g, b, a: q }; p.cheio(Ret { a: 8., ..x }, 2.5, v(0.93, 0.66, 0.6), v(0.85, 0.42, 0.34)); p.cheio(Ret { y: x.y + 8., a: 8., ..x }, 2.5, v(0.74, 0.17, 0.08), v(0.86, 0.42, 0.28)); p.borda(x, 2.5, v(0.3, 0.05, 0.04), v(0.3, 0.05, 0.04), 1.); self.cruz(x, b(q), 1.8) }
        }
        p.terminar()
    }
    /// 8, 10 e 11: sem vidro desenhado, realce liso e o quadrado vermelho de fechar.
    fn desenhar_liso(&self, w: f32, alt: f32) {
        let p = &self.pincel; let l = |a: f32| self.letra.com(a); let r11 = if self.raio > 0. { 5. } else { 0. }; if self.est == Estilo::Xp { let c = |v: f32| Cor { r: v, g: v, b: v * 0.93, a: 1. }; p.cheio(Ret::novo(0., 0., w, alt), 0., c(1.), c(0.93)) } p.borda(Ret::novo(0.5, 0.5, w - 1., alt - 1.), self.raio, l(0.24), l(0.24), 1.);
        for (i, j) in self.janelas.iter().enumerate() {
            let (c, q) = (cartao(i), self.calor[i]); if q > 0.01 { p.cheio(c, r11, l(0.14 * q), l(0.14 * q)) } self.icones(i, c); p.texto(&win::titulo(win::h(*j)), Ret::novo(c.x + 27., c.y + 3., LW - 54., 18.), 12., false, false, self.letra);
            if q > 0.05 { let x = xis(i, false); let v = Cor { r: 0.769, g: 0.169, b: 0.11, a: q }; let z = Ret::novo(x.x - 4., x.y - 4., 24., 24.); p.cheio(z, r11 * 0.8, v, v); self.cruz(Ret::novo(x.x, x.y, 16., 16.), Cor::BRANCO.com(q), 1.1) }
        }
        p.terminar()
    }
    fn icones(&self, i: usize, c: Ret) { let p = &self.pincel; if let Some((peq, grd)) = &self.icone { p.imagem(peq, Ret::novo(c.x + 5., c.y + 4., 16., 16.), 1.); if self.minis.get(i).is_none_or(|m| m.1.w < 2.) { p.imagem(grd, Ret::novo(c.x + LW / 2. - 24., c.y + TIT + LA / 2. - 24., 48., 48.), 1.) } } }
    fn cruz(&self, x: Ret, c: Cor, g: f32) { let p = &self.pincel; p.linha(x.x + 5., x.y + 5., x.dir() - 5., x.base() - 5., c, g); p.linha(x.dir() - 5., x.y + 5., x.x + 5., x.base() - 5., c, g) }
    /// O mesmo vidro do Dock: sem brilho em cima, realce suave e o titulo no meio.
    fn desenhar_mac(&self, w: f32, alt: f32) {
        let p = &self.pincel; let l = |a: f32| self.letra.com(a); p.borda(Ret::novo(0.5, 0.5, w - 1., alt - 1.), 8., l(0.22), l(0.16), 1.);
        for (i, j) in self.janelas.iter().enumerate() {
            let (c, q) = (cartao(i), self.calor[i]); if q > 0.01 { p.cheio(c, 7., l(0.13 * q), l(0.13 * q)) } let vazia = self.minis.get(i).is_none_or(|m| m.1.w < 2.); if let (true, Some((_, g))) = (vazia, &self.icone) { p.imagem(g, Ret::novo(c.x + LW / 2. - 24., c.y + TIT + LA / 2. - 24., 48., 48.), 1.) }
            p.texto(&win::titulo(win::h(*j)), Ret::novo(c.x + 26., c.y + 3., LW - 52., 18.), 11.5, false, true, self.letra);
            if q > 0.05 { let x = xis(i, true); let v = Cor { r: 1., g: 0.37, b: 0.34, a: q }; p.cheio(x, 8., v, v); let k = Cor { r: 0.35, g: 0.05, b: 0.03, a: q }; p.linha(x.x + 5., x.y + 5., x.dir() - 5., x.base() - 5., k, 1.4); p.linha(x.dir() - 5., x.y + 5., x.x + 5., x.base() - 5., k, 1.4) }
        }
        p.terminar()
    }
    pub fn pintar(&self) {
        if self.sujo.replace(false) { self.desenhar() } let p = &self.pincel; let (w, h) = (self.agora.right - self.agora.left, self.agora.bottom - self.agora.top); let ox = (w - p.sup.w) / 2; let junta = self.velha.as_ref().filter(|_| !self.saindo()).and_then(|v| misturar(&v.foto, &p.sup, self.mist, w));
        unsafe { let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(self.hwnd, &mut ps); if let Some(j) = junta { let _ = BitBlt(dc, 0, 0, w, j.a, Some(j.dc), 0, 0, SRCCOPY); let _ = EndPaint(self.hwnd, &ps); return; } if ox > 0 { let _ = PatBlt(dc, 0, 0, ox, h, BLACKNESS); let _ = PatBlt(dc, ox + p.sup.w, 0, ox + 1, h, BLACKNESS); } let _ = BitBlt(dc, ox, 0, p.sup.w, p.sup.a, Some(p.sup.dc), 0, 0, SRCCOPY); let _ = EndPaint(self.hwnd, &ps); }
    }
}
impl Drop for Previa { fn drop(&mut self) { self.parar_de_espiar(); unsafe { for m in &self.minis { let _ = DwmUnregisterThumbnail(m.0); } if !self.hwnd.is_invalid() { let _ = DestroyWindow(self.hwnd); } } } }
