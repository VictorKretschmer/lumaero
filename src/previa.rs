//! Miniaturas ao vivo das janelas de um app.
use crate::{desenho::{Pincel, Ret}, modelo::{App, GRD, PEQ}, tema::Cor, win};
use std::time::Instant;
use windows::Win32::{Foundation::*, Graphics::{Direct2D::ID2D1Bitmap, Dwm::*, Gdi::*}, UI::WindowsAndMessaging::*};

const LW: f32 = 200.;
const LA: f32 = 118.;
const M: f32 = 10.;
const TIT: f32 = 24.;

pub struct Previa { pub hwnd: HWND, pub janelas: Vec<isize>, minis: Vec<isize>, r: RECT, origem: RECT, pincel: Pincel, icone: Option<(ID2D1Bitmap, ID2D1Bitmap)>, cor: Cor, e: f32, pub sobre: Option<usize>, fora: u32, pub arrasto: Option<Instant>, desde: Instant, espiando: bool }

fn cartao(i: usize) -> Ret { Ret::novo(M + i as f32 * (LW + M), M, LW, TIT + LA) }
fn xis(i: usize) -> Ret { let c = cartao(i); Ret::novo(c.dir() - 20., c.y + 3., 17., 17.) }

impl Previa {
    /// `origem` e o botao do app na tela; a janela fica sempre inteira dentro de `mon`.
    pub fn nova(hwnd: HWND, a: &App, vidro: Cor, origem: RECT, mon: RECT, e: f32) -> windows::core::Result<Previa> {
        let larg = (mon.right - mon.left) as f32 / e; let max = (((larg - 20.) / (LW + M)) as usize).max(1); let janelas: Vec<isize> = a.janelas.iter().take(max).copied().collect();
        let (w, h) = (((janelas.len() as f32 * (LW + M) + M) * e) as i32, ((LA + TIT + M * 2.) * e) as i32);
        let x = ((origem.left + origem.right - w) / 2).min(mon.right - w - 4).max(mon.left + 4); let y = origem.top - h - (8. * e) as i32; let r = RECT { left: x, top: y, right: x + w, bottom: y + h };
        let pincel = Pincel::novo(w, h, e)?; let icone = pincel.bitmap(&a.p, PEQ as u32, PEQ as u32).zip(pincel.bitmap(&a.g, GRD as u32, GRD as u32)); let mut minis = vec![];
        unsafe {
            win::vidro(hwnd, vidro, true); let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            for (i, j) in janelas.iter().enumerate() {
                let Ok(t) = DwmRegisterThumbnail(hwnd, win::h(*j)) else { continue }; minis.push(t); let Ok(z) = DwmQueryThumbnailSourceSize(t) else { continue }; if z.cx < 1 || z.cy < 1 { continue }
                let c = cartao(i); let k = ((LW - 8.) / z.cx as f32).min((LA - 8.) / z.cy as f32); let (tw, th) = (z.cx as f32 * k, z.cy as f32 * k); let (tx, ty) = (c.x + (LW - tw) / 2., c.y + TIT + (LA - th) / 2.); let px = |v: f32| (v * e) as i32;
                let _ = DwmUpdateThumbnailProperties(t, &DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_OPACITY | DWM_TNP_VISIBLE, opacity: 255, fVisible: TRUE, rcDestination: RECT { left: px(tx), top: px(ty), right: px(tx + tw), bottom: px(ty + th) }, ..Default::default() });
            }
            SetTimer(Some(hwnd), 1, 120, None);
        }
        Ok(Previa { hwnd, janelas, minis, r, origem, pincel, icone, cor: a.cor, e, sobre: None, fora: 0, arrasto: None, desde: Instant::now(), espiando: false })
    }
    pub fn qual(&self, x: i32, y: i32) -> Option<usize> { (0..self.janelas.len()).find(|i| cartao(*i).tem(x as f32 / self.e, y as f32 / self.e)) }
    pub fn no_xis(&self, i: usize, x: i32, y: i32) -> bool { xis(i).tem(x as f32 / self.e, y as f32 / self.e) }
    pub fn mexer(&mut self, s: Option<usize>) { if s != self.sobre { self.sobre = s; self.desde = Instant::now(); if self.espiando { self.espiar() } unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); } } }
    /// Mostra so a janela apontada, em tamanho real; as outras viram vidro.
    fn espiar(&mut self) { let j = self.sobre.map(|i| self.janelas[i]); win::espiar(j, self.hwnd); self.espiando = j.is_some() }
    /// true quando o mouse ja saiu do botao e das miniaturas.
    pub fn vigiar(&mut self) -> bool {
        if !self.espiando && self.sobre.is_some() && self.desde.elapsed().as_millis() > 450 { self.espiar() }
        let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } let em = |r: &RECT, fx: i32, fy: i32| p.x >= r.left - fx && p.x < r.right + fx && p.y >= r.top - fy && p.y < r.bottom + fy;
        self.fora = if em(&self.r, 0, 0) || em(&self.origem, 6, 14) { 0 } else { self.fora + 1 }; self.fora > 2
    }
    pub fn pintar(&self) {
        let p = &self.pincel; let b = |a: f32| Cor::BRANCO.com(a); let w = self.pincel.sup.w as f32 / self.e; p.comecar(); p.cheio(Ret::novo(0., 0., w, 40.), 0., b(0.35), b(0.03));
        for (i, j) in self.janelas.iter().enumerate() {
            let c = cartao(i); if self.sobre == Some(i) { p.cheio(c, 4., b(0.59), self.cor.com(0.43)); p.borda(c, 4., b(0.78), b(0.78), 1.) }
            if let Some((peq, grd)) = &self.icone { p.imagem(peq, Ret::novo(c.x + 5., c.y + 4., 16., 16.), 1.); p.imagem(grd, Ret::novo(c.x + LW / 2. - 24., c.y + TIT + LA / 2. - 24., 48., 48.), 1.) }
            p.titulo(&win::titulo(win::h(*j)), Ret::novo(c.x + 26., c.y + 3., LW - 50., 18.));
            if self.sobre == Some(i) { let x = xis(i); p.cheio(x, 3., Cor { r: 0.9, g: 0.35, b: 0.3, a: 0.95 }, Cor { r: 0.7, g: 0.12, b: 0.1, a: 0.95 }); p.linha(x.x + 5., x.y + 5., x.dir() - 5., x.base() - 5., Cor::BRANCO, 1.6); p.linha(x.dir() - 5., x.y + 5., x.x + 5., x.base() - 5., Cor::BRANCO, 1.6) }
        }
        p.terminar();
        unsafe { let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(self.hwnd, &mut ps); let _ = BitBlt(dc, 0, 0, p.sup.w, p.sup.a, Some(p.sup.dc), 0, 0, SRCCOPY); let _ = EndPaint(self.hwnd, &ps); }
    }
}
impl Drop for Previa { fn drop(&mut self) { if self.espiando { win::espiar(None, self.hwnd) } unsafe { for m in &self.minis { let _ = DwmUnregisterThumbnail(*m); } let _ = DestroyWindow(self.hwnd); } } }
