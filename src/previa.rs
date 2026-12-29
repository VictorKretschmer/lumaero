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
    mac: bool, letra: Cor, pub hwnd: HWND, vidro: Option<Vidro>, pub janelas: Vec<isize>, minis: Vec<(isize, Ret)>, de: RECT, r: RECT, agora: RECT, origem: RECT, pincel: Pincel, icone: Option<(ID2D1Bitmap, ID2D1Bitmap)>, cor: Cor, e: f32, pub sobre: Option<usize>, calor: Vec<f32>, sujo: Cell<bool>, ini: Instant, saida: Option<Instant>, pronto: bool, rapido: bool, fora: Option<Instant>, pub arrasto: Option<Instant>, desde: Instant, espiando: bool }

fn cartao(i: usize) -> Ret { Ret::novo(M + i as f32 * (LW + M), M, LW, TIT + LA) }
fn xis(i: usize, mac: bool) -> Ret { let c = cartao(i); Ret::novo(if mac { c.x + 5. } else { c.dir() - 20. }, c.y + 4., 16., 16.) }
fn entre(a: RECT, b: RECT, k: f32) -> RECT { let f = |a: i32, b: i32| (a as f32 + (b - a) as f32 * k).round() as i32; RECT { left: f(a.left, b.left), top: f(a.top, b.top), right: f(a.right, b.right), bottom: f(a.bottom, b.bottom) } }

impl Previa {
    /// `origem` e o botao do app na tela; a janela fica sempre inteira dentro de `mon`. `de` e onde a anterior estava.
    pub fn nova(Casa { hwnd, vidro }: Casa, a: &App, t: &Tema, origem: RECT, mon: RECT, e: f32, de: Option<RECT>, acima: isize) -> windows::core::Result<Previa> {
        let larg = (mon.right - mon.left) as f32 / e; let max = (((larg - 20.) / (LW + M)) as usize).max(1); let janelas: Vec<isize> = a.janelas.iter().take(max).copied().collect();
        let (w, h) = (((janelas.len() as f32 * (LW + M) + M) * e) as i32, ((LA + TIT + M * 2.) * e) as i32);
        let x = ((origem.left + origem.right - w) / 2).min(mon.right - w - 4).max(mon.left + 4); let y = origem.top - h - (8. * e) as i32; let r = RECT { left: x, top: y, right: x + w, bottom: y + h };
        let pincel = Pincel::novo(w, h, e)?; let icone = pincel.bitmap(&a.p, PEQ as u32, PEQ as u32).zip(pincel.bitmap(&a.g, GRD as u32, GRD as u32)); let mut minis = vec![];
        for (i, j) in janelas.iter().enumerate() { unsafe {
            let Ok(t) = DwmRegisterThumbnail(hwnd, win::h(*j)) else { continue }; let z = DwmQueryThumbnailSourceSize(t).unwrap_or_default(); let c = cartao(i); let k = ((LW - 8.) / z.cx.max(1) as f32).min((LA - 8.) / z.cy.max(1) as f32); let (tw, th) = (z.cx as f32 * k, z.cy as f32 * k);
            minis.push((t, Ret::novo(c.x + (LW - tw) / 2., c.y + TIT + (LA - th) / 2., tw, th)));
        } }
        let ini = de.unwrap_or(RECT { top: r.bottom - h / 3, ..r }); if de.is_none() { win::cantos(hwnd, true); win::transparente(hwnd) }
        let mut v = Previa { mac: t.estilo == Estilo::Mac, letra: t.letra(), hwnd, vidro: Some(vidro), calor: vec![0.; janelas.len()], janelas, minis, de: ini, r, agora: ini, origem, pincel, icone, cor: a.cor, e, sobre: None, sujo: Cell::new(true), ini: Instant::now(), saida: None, pronto: false, rapido: true, fora: None, arrasto: None, desde: Instant::now(), espiando: false };
        v.mover(ini, 0.);
        // por cima dos programas e logo atras da barra, para nunca cobrir os icones dela
        unsafe { let _ = SetWindowPos(hwnd, Some(if acima != 0 { win::h(acima) } else { HWND_TOPMOST }), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW | SWP_NOOWNERZORDER); if let Some(q) = &v.vidro { win::atras_de(q.hwnd, hwnd) } SetTimer(Some(hwnd), 1, 15, None); } Ok(v)
    }
    /// Entrega a janela para a proxima miniatura, sem fechar.
    pub fn passar_adiante(mut self) -> Option<(Casa, RECT)> { let vidro = self.vidro.take()?; let hwnd = std::mem::take(&mut self.hwnd); Some((Casa { hwnd, vidro }, self.agora)) }
    pub fn saindo(&self) -> bool { self.saida.is_some() }
    pub fn fechar(&mut self) { if self.saida.is_none() { self.de = self.agora; self.saida = Some(Instant::now()); self.parar_de_espiar(); self.ritmo(true) } }
    fn ritmo(&mut self, r: bool) { if r != self.rapido { self.rapido = r; unsafe { SetTimer(Some(self.hwnd), 1, if r { 15 } else { 100 }, None); } } }
    fn mover(&mut self, r: RECT, alfa: f32) {
        self.agora = r; if let Some(v) = &self.vidro { v.mover(r) } let (w, h) = (r.right - r.left, (r.bottom - r.top).max(1)); let ox = (w - self.pincel.sup.w) / 2; let px = |v: f32| (v * self.e) as i32;
        unsafe {
            let _ = SetWindowPos(self.hwnd, None, r.left, r.top, w, h, SWP_NOACTIVATE | SWP_NOZORDER);
            for (t, d) in &self.minis { let _ = DwmUpdateThumbnailProperties(*t, &DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_OPACITY | DWM_TNP_VISIBLE, opacity: (alfa * 255.) as u8, fVisible: TRUE, rcDestination: RECT { left: ox + px(d.x), top: px(d.y), right: ox + px(d.dir()), bottom: px(d.base()) }, ..Default::default() }); }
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
        if !self.pronto { let k = (self.ini.elapsed().as_secs_f32() / ENTRA).min(1.); let q = 1. - (1. - k).powi(3); self.mover(entre(self.de, self.r, q), k); self.pronto = k >= 1.; self.repintar() }
        let mut muda = false; for i in 0..self.calor.len() { let meta = if self.sobre == Some(i) { 1. } else { 0. }; let c = &mut self.calor[i]; if (meta - *c).abs() > 0.01 { *c += (meta - *c) * 0.28; muda = true } else { *c = meta } } if muda { self.sujo.set(true); self.repintar() }
        if !self.espiando && self.pronto && self.sobre.is_some() && self.desde.elapsed().as_millis() > 380 { self.espiar() }
        let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } let em = |r: &RECT, fx: i32, fy: i32| p.x >= r.left - fx && p.x < r.right + fx && p.y >= r.top - fy && p.y < r.bottom + fy;
        if em(&self.r, 0, 0) || em(&self.origem, 6, 14) { self.fora = None } else if self.fora.get_or_insert_with(Instant::now).elapsed().as_millis() > 260 { self.fechar() }
        if self.saida.is_none() { self.ritmo(!self.pronto || muda) } false
    }
    fn repintar(&self) { unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); } }
    fn desenhar(&self) {
        let p = &self.pincel; let b = |a: f32| Cor::BRANCO.com(a); let w = p.sup.w as f32 / self.e; let alt = p.sup.a as f32 / self.e; p.comecar(); if self.mac { return self.desenhar_mac(w, alt) } p.cheio(Ret::novo(0., 0., w, 44.), 0., b(0.38), b(0.03)); p.borda(Ret::novo(0.5, 0.5, w - 1., alt - 1.), 8., b(0.55), b(0.2), 1.);
        for (i, j) in self.janelas.iter().enumerate() {
            let (c, q) = (cartao(i), self.calor[i]); if q > 0.01 { p.cheio(c, 4., b(0.55 * q), self.cor.com(0.42 * q)); p.dentro(c, 4., || p.halo(c.x + LW / 2., c.base(), LW * 0.6, 60., self.cor, 0.7 * q)); p.borda(c, 4., b(0.85 * q), b(0.6 * q), 1.) }
            if let Some((peq, grd)) = &self.icone { p.imagem(peq, Ret::novo(c.x + 5., c.y + 4., 16., 16.), 1.); if self.minis.get(i).is_none_or(|m| m.1.w < 2.) { p.imagem(grd, Ret::novo(c.x + LW / 2. - 24., c.y + TIT + LA / 2. - 24., 48., 48.), 1.) } }
            p.titulo(&win::titulo(win::h(*j)), Ret::novo(c.x + 26., c.y + 3., LW - 50., 18.));
            if q > 0.05 { let x = xis(i, false); p.cheio(x, 3., Cor { r: 0.9, g: 0.35, b: 0.3, a: 0.95 * q }, Cor { r: 0.7, g: 0.12, b: 0.1, a: 0.95 * q }); p.linha(x.x + 5., x.y + 5., x.dir() - 5., x.base() - 5., b(q), 1.6); p.linha(x.dir() - 5., x.y + 5., x.x + 5., x.base() - 5., b(q), 1.6) }
        }
        p.terminar();
    }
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
        if self.sujo.replace(false) { self.desenhar() } let p = &self.pincel; let (w, h) = (self.agora.right - self.agora.left, self.agora.bottom - self.agora.top); let ox = (w - p.sup.w) / 2;
        unsafe { let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(self.hwnd, &mut ps); if ox > 0 { let _ = PatBlt(dc, 0, 0, ox, h, BLACKNESS); let _ = PatBlt(dc, ox + p.sup.w, 0, ox + 1, h, BLACKNESS); } let _ = BitBlt(dc, ox, 0, p.sup.w, p.sup.a, Some(p.sup.dc), 0, 0, SRCCOPY); let _ = EndPaint(self.hwnd, &ps); }
    }
}
impl Drop for Previa { fn drop(&mut self) { self.parar_de_espiar(); unsafe { for m in &self.minis { let _ = DwmUnregisterThumbnail(m.0); } if !self.hwnd.is_invalid() { let _ = DestroyWindow(self.hwnd); } } } }
