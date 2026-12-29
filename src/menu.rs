//! Menu de botao direito proprio, no vidro do tema, com submenus e animacao.
use crate::{desenho::{Pincel, Ret}, tema::{Cor, Tema}, win};
use std::{cell::RefCell, rc::Rc, time::Instant};
use windows::{
    core::w,
    Win32::{Foundation::*, Graphics::{Direct2D::ID2D1Bitmap, Gdi::*}, System::LibraryLoader::GetModuleHandleW, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}},
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tipo { Normal, Linha, Titulo }
pub struct Item { id: usize, texto: String, atalho: &'static str, simb: &'static str, marca: bool, apagado: bool, tipo: Tipo, sub: Rc<Vec<Item>>, img: Option<(Vec<u8>, u32)>, cores: Option<(Cor, Cor)> }
impl Item {
    pub fn novo(id: usize, texto: &str) -> Item { Item { id, texto: texto.into(), atalho: "", simb: "", marca: false, apagado: false, tipo: Tipo::Normal, sub: Rc::new(vec![]), img: None, cores: None } }
    pub fn linha() -> Item { Item { tipo: Tipo::Linha, ..Item::novo(0, "") } }
    pub fn titulo(s: &str) -> Item { Item { tipo: Tipo::Titulo, ..Item::novo(0, s) } }
    pub fn com(texto: &str, simb: &'static str, sub: Vec<Item>) -> Item { Item { sub: Rc::new(sub), simb, ..Item::novo(0, texto) } }
    pub fn simb(self, simb: &'static str) -> Item { Item { simb, ..self } }
    pub fn atalho(self, atalho: &'static str) -> Item { Item { atalho, ..self } }
    pub fn marca(self, marca: bool) -> Item { Item { marca, ..self } }
    pub fn apagado(self, apagado: bool) -> Item { Item { apagado, ..self } }
    pub fn imagem(self, px: &[u8], t: u32) -> Item { Item { img: Some((px.to_vec(), t)), ..self } }
    pub fn cores(self, a: Cor, b: Cor) -> Item { Item { cores: Some((a, b)), ..self } }
    fn alt(&self) -> f32 { match self.tipo { Tipo::Normal => 28., Tipo::Linha => 9., Tipo::Titulo => 24. } }
    fn vale(&self) -> bool { self.tipo == Tipo::Normal && !self.apagado }
}

const M: f32 = 5.;
struct Nivel { hwnd: HWND, pincel: Pincel, itens: Rc<Vec<Item>>, ys: Vec<(f32, f32)>, r: RECT, sobre: Option<usize>, desde: Instant, calor: Vec<f32>, luz: f32, ini: Instant, pronto: bool, imgs: Vec<Option<ID2D1Bitmap>>, aberto: Option<usize> }
impl Drop for Nivel { fn drop(&mut self) { unsafe { let _ = DestroyWindow(self.hwnd); } } }
struct Estado { niveis: Vec<Nivel>, tema: Tema, e: f32, area: RECT, regua: Pincel, fim: Option<usize>, solto: bool, ativou: bool, cursor: POINT }
thread_local! { static E: RefCell<Option<Estado>> = const { RefCell::new(None) }; }
fn com<R>(f: impl FnOnce(&mut Estado) -> R) -> Option<R> { E.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.as_mut().map(f))) }

pub fn aberto() -> bool { E.with(|m| m.try_borrow().map_or(true, |m| m.is_some())) }
pub fn cancelar() { com(|s| s.fim = Some(0)); }

/// Onde o menu cabe inteiro dentro da area. O primeiro abre para cima do ponto; os outros, ao lado do pai.
fn encaixar(x: i32, y: i32, w: i32, h: i32, area: &RECT, pai: Option<&RECT>) -> (i32, i32) {
    let (px, py) = match pai { Some(p) => (if p.right - 3 + w <= area.right { p.right - 3 } else { p.left - w + 3 }, y), None => (x, y - h) };
    (px.min(area.right - w).max(area.left), py.min(area.bottom - h).max(area.top))
}

impl Nivel {
    fn novo(itens: Rc<Vec<Item>>, x: i32, y: i32, pai: Option<&RECT>, s: &Estado) -> Option<Nivel> {
        let larg = itens.iter().map(|i| s.regua.largura(&i.texto) + if i.atalho.is_empty() { 0. } else { s.regua.largura(i.atalho) + 24. }).fold(120f32, f32::max).min(340.) + 72.;
        let soma: f32 = itens.iter().map(Item::alt).sum(); let cabe = (s.area.bottom - s.area.top) as f32 / s.e - M * 2.; let k = (cabe / soma).min(1.); // lista enorme: linhas mais baixas
        let mut yy = M; let ys = itens.iter().map(|i| { let r = (yy, i.alt() * k); yy += r.1; r }).collect::<Vec<_>>();
        let (w, h) = ((larg * s.e) as i32, ((yy + M) * s.e) as i32); let (x, y) = encaixar(x, y, w, h, &s.area, pai);
        unsafe {
            let m = GetModuleHandleW(None).ok()?; let hw = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, w!("LumaeroMenu"), w!("Menu"), WS_POPUP, x, y, w, h, None, None, Some(m.into()), None).ok()?;
            let Ok(pincel) = Pincel::novo(w, h, s.e) else { let _ = DestroyWindow(hw); return None };
            win::vidro(hw, Cor { a: s.tema.vidro.a.max(0.5), ..s.tema.vidro }, true); let imgs = itens.iter().map(|i| i.img.as_ref().and_then(|(p, t)| pincel.bitmap(p, *t, *t))).collect();
            let n = Nivel { hwnd: hw, pincel, calor: vec![0.; itens.len()], itens, ys, r: RECT { left: x, top: y, right: x + w, bottom: y + h }, sobre: None, desde: Instant::now(), luz: larg / 2., ini: Instant::now(), pronto: false, imgs, aberto: None };
            n.crescer(0.); let _ = ShowWindow(hw, if pai.is_none() { SW_SHOW } else { SW_SHOWNOACTIVATE }); Some(n)
        }
    }
    /// Abre de baixo para cima, saindo da barra.
    fn crescer(&self, k: f32) { let h = self.r.bottom - self.r.top; let q = ((0.55 + 0.45 * k) * h as f32) as i32; unsafe { let _ = SetWindowPos(self.hwnd, None, self.r.left, self.r.bottom - q, self.r.right - self.r.left, q, SWP_NOACTIVATE | SWP_NOZORDER); } }
    fn tem(&self, p: POINT) -> bool { p.x >= self.r.left && p.x < self.r.right && p.y >= self.r.top && p.y < self.r.bottom }
    fn qual(&self, p: POINT, e: f32) -> Option<usize> { let y = (p.y - self.r.top) as f32 / e; self.ys.iter().position(|(a, h)| y >= *a && y < a + h).filter(|i| self.itens[*i].vale()) }
    fn apontar(&mut self, i: Option<usize>) { if i != self.sobre { self.sobre = i; self.desde = Instant::now() } }
    fn andar(&mut self, d: i32) {
        let n = self.itens.len() as i32; let mut i = self.sobre.map_or(if d > 0 { -1 } else { n }, |i| i as i32);
        for _ in 0..n { i = (i + d).rem_euclid(n); if self.itens[i as usize].vale() { return self.apontar(Some(i as usize)); } }
    }
    fn quadro(&mut self) {
        let mut muda = false; if !self.pronto { let k = (self.ini.elapsed().as_secs_f32() / 0.15).min(1.); self.crescer(1. - (1. - k).powi(3)); self.pronto = k >= 1.; muda = true }
        for i in 0..self.calor.len() { let meta = if self.sobre == Some(i) || self.aberto == Some(i) { 1. } else { 0. }; let c = &mut self.calor[i]; if (meta - *c).abs() > 0.01 { *c += (meta - *c) * if meta > *c { 0.45 } else { 0.22 }; muda = true } else { *c = meta } }
        if muda { unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); } }
    }
    fn desenhar(&self, t: &Tema, e: f32) {
        let p = &self.pincel; let b = |a: f32| Cor::BRANCO.com(a); let (w, h) = (p.sup.w as f32 / e, p.sup.a as f32 / e); let claro = t.texto.r < 0.5; let fundo = if claro { Cor::BRANCO } else { Cor { r: 0.02, g: 0.05, b: 0.1, a: 1. } };
        p.comecar(); p.cheio(Ret::novo(0., 0., w, h), 0., fundo.com(0.4), fundo.com(0.58)); p.cheio(Ret::novo(0., 0., w, (h * 0.5).min(56.)), 0., b(0.28), b(0.02)); p.halo(w / 2., h, w * 0.7, 46., t.luz, 0.32);
        p.linha(33., M, 33., h - M, t.texto.com(0.13), 1.); p.borda(Ret::novo(0.5, 0.5, w - 1., h - 1.), 8., b(0.62), b(0.25), 1.);
        for (i, it) in self.itens.iter().enumerate() {
            let (y, a) = self.ys[i]; let q = self.calor[i]; let r = Ret::novo(M, y, w - M * 2., a);
            match it.tipo { Tipo::Linha => { p.linha(40., y + a / 2., w - 10., y + a / 2., t.texto.com(0.22), 1.); continue } Tipo::Titulo => { p.rotulo(&it.texto, Ret::novo(40., y, w - 50., a), t.texto.com(0.62)); continue } Tipo::Normal => {} }
            if q > 0.01 {
                // faixa de vidro com a luz seguindo o mouse
                let g = Ret::novo(r.x, r.y + 0.5, r.w, r.a - 1.); p.cheio(g, 5., b(0.4 * q), t.luz.com(0.3 * q)); p.dentro(g, 5., || { p.halo(self.luz, g.base(), 90., 26., t.luz, 0.75 * q); p.halo(self.luz, g.base(), 40., 14., Cor::BRANCO, 0.45 * q) }); p.borda(g, 5., b(0.75 * q), b(0.35 * q), 1.)
            }
            let c = t.texto.com(if it.apagado { 0.4 } else { 1. }); let ic = Ret::novo(r.x + 4., y, 22., a);
            if it.marca { p.simbolo("\u{E73E}", ic, c) } else if let Some((c1, c2)) = it.cores { p.disco(ic.x + 11., y + a / 2., 7., 7., c1.com(1.), c2.com(1.)); p.elipse(ic.x + 11., y + a / 2., 7., 7., b(0.8), 1.) } else if let Some(b) = &self.imgs[i] { p.imagem(b, Ret::novo(ic.x + 2., y + a / 2. - 9., 18., 18.), 1.) } else if !it.simb.is_empty() { p.simbolo(it.simb, ic, c) }
            p.rotulo(&it.texto, Ret::novo(40. + 2. * q, y, w - 72., a), c);
            if !it.sub.is_empty() { p.simbolo("\u{E76C}", Ret::novo(w - 27. + 2. * q, y, 18., a), c) } if !it.atalho.is_empty() { let l = p.largura(it.atalho); p.rotulo(it.atalho, Ret::novo(w - l - 16., y, l + 4., a), c.com(0.65)) }
        }
        p.terminar();
    }
}

impl Estado {
    fn abrir_sub(&mut self, n: usize, i: usize) {
        self.niveis.truncate(n + 1); let v = &self.niveis[n]; let (itens, pai) = (v.itens[i].sub.clone(), v.r); let y = pai.top + ((v.ys[i].0 - M) * self.e) as i32;
        if let Some(novo) = Nivel::novo(itens, 0, y, Some(&pai), self) { self.niveis[n].aberto = Some(i); self.niveis.push(novo) }
    }
    fn escolher(&mut self, n: usize) { if let Some(i) = self.niveis[n].sobre { let it = &self.niveis[n].itens[i]; if !it.sub.is_empty() { if self.niveis[n].aberto != Some(i) { self.abrir_sub(n, i) } } else { self.fim = Some(it.id) } } }
    fn tecla(&mut self, t: VIRTUAL_KEY) {
        let n = self.niveis.len() - 1;
        match t {
            VK_ESCAPE | VK_LEFT if n > 0 => { self.niveis.pop(); self.niveis[n - 1].aberto = None } VK_ESCAPE => self.fim = Some(0), VK_DOWN => self.niveis[n].andar(1), VK_UP => self.niveis[n].andar(-1), VK_RETURN => self.entrar(n),
            VK_RIGHT if self.niveis[n].sobre.is_some_and(|i| !self.niveis[n].itens[i].sub.is_empty()) => self.entrar(n), _ => {}
        }
    }
    fn entrar(&mut self, n: usize) { self.escolher(n); if self.niveis.len() > n + 1 { self.niveis[n + 1].andar(1) } }
    fn quadro(&mut self) {
        unsafe {
            let mut p = POINT::default(); let _ = GetCursorPos(&mut p); let em = (0..self.niveis.len()).rev().find(|i| self.niveis[*i].tem(p));
            let botao = [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].iter().any(|b| GetAsyncKeyState(b.0 as i32) < 0); if !botao { self.solto = true } else if self.solto && em.is_none() { self.fim = Some(0) }
            if GetForegroundWindow() == self.niveis[0].hwnd { self.ativou = true } else if self.ativou { self.fim = Some(0) }
            if p != self.cursor { self.cursor = p; let e = self.e; for (i, v) in self.niveis.iter_mut().enumerate() { if em == Some(i) { let q = v.qual(p, e); v.apontar(q); v.luz = (p.x - v.r.left) as f32 / e; let _ = InvalidateRect(Some(v.hwnd), None, false); } else if em.is_none_or(|m| i > m) { v.apontar(None) } } }
            if let Some(n) = em { let v = &self.niveis[n]; let ms = v.desde.elapsed().as_millis(); if let Some(i) = v.sobre { if v.aberto != Some(i) { if !v.itens[i].sub.is_empty() && ms > 140 { self.abrir_sub(n, i) } else if v.aberto.is_some() && ms > 220 { self.niveis.truncate(n + 1); self.niveis[n].aberto = None } } } }
        }
        for v in &mut self.niveis { v.quadro() }
    }
}

/// Mostra o menu e espera a escolha (0 = nenhuma). `area` e onde ele pode aparecer.
pub fn mostrar(x: i32, y: i32, area: RECT, e: f32, tema: &Tema, itens: Vec<Item>) -> usize {
    if aberto() || itens.is_empty() { return 0; }
    let Ok(regua) = Pincel::novo(8, 8, 1.) else { return 0 }; let mut s = Estado { niveis: vec![], tema: tema.clone(), e, area, regua, fim: None, solto: false, ativou: false, cursor: POINT { x: i32::MIN, y: 0 } };
    let Some(n) = Nivel::novo(Rc::new(itens), x, y, None, &s) else { return 0 }; let hw = n.hwnd; s.niveis.push(n); E.set(Some(s));
    let r = unsafe {
        let _ = SetForegroundWindow(hw); let _ = SetFocus(Some(hw)); SetTimer(Some(hw), 1, 15, None); let mut m = MSG::default();
        loop {
            if let Some(f) = com(|s| s.fim).flatten() { break f; }
            if GetMessageW(&mut m, None, 0, 0).0 <= 0 { PostQuitMessage(0); break 0; } let _ = TranslateMessage(&m); DispatchMessageW(&m);
        }
    };
    drop(E.take()); r
}

pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_ERASEBKGND => return LRESULT(1),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_PAINT => { if com(|s| if let Some(v) = s.niveis.iter().find(|v| v.hwnd == hw) { v.desenhar(&s.tema, s.e); let p = &v.pincel; let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(hw, &mut ps); let _ = BitBlt(dc, 0, 0, p.sup.w, p.sup.a, Some(p.sup.dc), 0, 0, SRCCOPY); let _ = EndPaint(hw, &ps); }).is_none() { return DefWindowProcW(hw, m, wp, l); } }
        WM_TIMER => { com(Estado::quadro); }
        WM_LBUTTONUP | WM_RBUTTONUP => { com(|s| { s.cursor.x = i32::MIN; s.quadro(); if let Some(n) = s.niveis.iter().position(|v| v.hwnd == hw) { s.escolher(n) } }); }
        WM_KEYDOWN => { com(|s| s.tecla(VIRTUAL_KEY(wp.0 as u16))); }
        WM_CLOSE => cancelar(),
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn menu_nunca_sai_da_area() {
        let a = RECT { left: 1920, top: 195, right: 3286, bottom: 915 };
        for x in [1900, 1920, 2500, 3280, 3400] { for y in [150, 500, 915, 1200] { for (w, h) in [(200, 60), (400, 700)] {
            let r = encaixar(x, y, w, h, &a, None); let pai = RECT { left: r.0, top: r.1, right: r.0 + w, bottom: r.1 + h }; let s = encaixar(0, y, w, h, &a, Some(&pai));
            for (x, y) in [r, s] { assert!(x >= a.left && y >= a.top && x + w <= a.right && y + h <= a.bottom, "{x},{y}") }
        } } }
    }
}
