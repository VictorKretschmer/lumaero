//! Vidro proprio, igual em todos os monitores: o fundo nitido misturado com o borrado, na medida escolhida, e a cor do tema por cima.
//! O desfoque do Windows tem uma forca so, tao alta que o fundo vira uma cor lisa; misturar e o que permite escolher.
use crate::{tema::Cor, win};
use std::{cell::RefCell, ffi::c_void};
use windows::{
    core::{w, Interface, Result},
    System::DispatcherQueueController,
    UI::{Color, Composition::{CompositionRoundedRectangleGeometry, Compositor, Desktop::DesktopWindowTarget, SpriteVisual}},
    Win32::{Foundation::*, Graphics::Dwm::*, System::{LibraryLoader::GetModuleHandleW, WinRT::{Composition::ICompositorDesktopInterop, *}}, UI::WindowsAndMessaging::*},
};
use windows_numerics::Vector2;

type Base = (DispatcherQueueController, Compositor);
thread_local! { static BASE: std::mem::ManuallyDrop<RefCell<Option<Base>>> = const { std::mem::ManuallyDrop::new(RefCell::new(None)) }; }
fn compositor() -> Result<Compositor> {
    BASE.with(|b| { let mut b = b.borrow_mut(); if let Some(b) = &*b { return Ok(b.1.clone()); }
        let q = unsafe { CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_NONE })? }; let c = Compositor::new()?; *b = Some((q, c.clone())); Ok(c) })
}

/// Cor por cima e quanto do fundo aparece borrado (0 a 1).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Receita { pub cor: Cor, pub borrao: f32 }

pub struct Vidro { pub hwnd: HWND, comp: Option<(DesktopWindowTarget, SpriteVisual, SpriteVisual)>,
    /// Cantos maiores que os 8 pixels do Windows: (raio, recorte).
    curva: RefCell<Option<(f32, CompositionRoundedRectangleGeometry)>> }
impl Vidro {
    /// Recorta o vidro com cantos de `raio` pixels; 0 = volta aos do Windows.
    pub fn curvar(&self, raio: f32) {
        let Some((alvo, ..)) = &self.comp else { return }; let mut k = self.curva.borrow_mut(); if raio <= 0. { if k.take().is_some() { let _ = alvo.Root().and_then(|r| r.SetClip(None)); } return; }
        let r = (|| -> Result<CompositionRoundedRectangleGeometry> { let c = compositor()?; let g = c.CreateRoundedRectangleGeometry()?; g.SetCornerRadius(Vector2 { X: raio, Y: raio })?; alvo.Root()?.SetClip(&c.CreateGeometricClipWithGeometry(&g)?)?; Ok(g) })();
        if let Ok(g) = r { win::cantos(self.hwnd, false); *k = Some((raio, g)) }
    }
    pub fn novo(dono: Option<HWND>, topo: bool, redondo: bool, r: Receita) -> Result<Vidro> {
        unsafe {
            let ex = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_NOREDIRECTIONBITMAP | if topo { WS_EX_TOPMOST } else { WINDOW_EX_STYLE(0) }; let hw = CreateWindowExW(ex, w!("LumaeroVidro"), w!("Lumaero"), WS_POPUP, 0, 0, 1, 1, dono, None, Some(GetModuleHandleW(None)?.into()), None)?;
            win::fora_da_espiada(hw); let comp = Self::montar(hw).ok(); let v = Vidro { hwnd: hw, comp, curva: RefCell::new(None) }; v.ajustar(r, redondo); Ok(v)
        }
    }
    #[cfg(test)] pub fn vazio() -> Vidro { Vidro { hwnd: HWND::default(), comp: None, curva: RefCell::new(None) } }
    fn montar(hw: HWND) -> Result<(DesktopWindowTarget, SpriteVisual, SpriteVisual)> {
        let c = compositor()?; let alvo = unsafe { c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(hw, false)? }; let raiz = c.CreateContainerVisual()?; let (fundo, cor) = (c.CreateSpriteVisual()?, c.CreateSpriteVisual()?);
        let tudo = Vector2 { X: 1., Y: 1. }; raiz.SetRelativeSizeAdjustment(tudo)?; for v in [&fundo, &cor] { v.SetRelativeSizeAdjustment(tudo)?; raiz.Children()?.InsertAtTop(v)? }
        let sim = TRUE; unsafe { DwmSetWindowAttribute(hw, DWMWA_USE_HOSTBACKDROPBRUSH, &sim as *const _ as *const c_void, 4)? } fundo.SetBrush(&c.CreateHostBackdropBrush()?)?; alvo.SetRoot(&raiz)?; Ok((alvo, fundo, cor))
    }
    pub fn ajustar(&self, r: Receita, redondo: bool) {
        win::cantos(self.hwnd, redondo && self.curva.borrow().is_none()); let q = |v: f32| (v.clamp(0., 1.) * 255.) as u8;
        if let Some((_, fundo, cor)) = &self.comp { let _ = fundo.SetOpacity(r.borrao.clamp(0., 1.)); if let Ok(b) = compositor().and_then(|k| k.CreateColorBrushWithColor(Color { A: q(r.cor.a), R: q(r.cor.r), G: q(r.cor.g), B: q(r.cor.b) })) { let _ = cor.SetBrush(&b); } }
    }
    pub fn mover(&self, r: RECT) { if let Some((_, g)) = &*self.curva.borrow() { let _ = g.SetSize(Vector2 { X: (r.right - r.left) as f32, Y: (r.bottom - r.top) as f32 }); } unsafe { let _ = SetWindowPos(self.hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW); } }
    pub fn esconder(&self) { unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); } }
}
impl Drop for Vidro { fn drop(&mut self) { self.comp = None; if !self.hwnd.is_invalid() { unsafe { let _ = DestroyWindow(self.hwnd); } } } }
