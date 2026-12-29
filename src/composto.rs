//! Janela viva em pedacos, montada pela placa de video: cada pedaco pode virar um trapezio, com bordas suaves.
//! A copia ao vivo usa uma parte interna do Windows; se ela faltar, quem chama usa a animacao comum.
use std::ffi::c_void;
use windows::{
    core::{Interface, BOOL, HRESULT, PCSTR},
    Win32::{Foundation::*, Graphics::{Direct2D::Common::*, DirectComposition::*, Dwm::*}, System::LibraryLoader::*},
};

type Criar = unsafe extern "system" fn(HWND, HWND, u32, *const DWM_THUMBNAIL_PROPERTIES, *mut c_void, *mut *mut c_void, *mut isize) -> HRESULT;
struct Tira { forma: IDCompositionVisual3, _corte: IDCompositionVisual2, _copia: IDCompositionVisual, mini: isize, v: (f32, f32) }
pub struct Composto { dev: IDCompositionDesktopDevice, _alvo: IDCompositionTarget, raiz: IDCompositionVisual3, tiras: Vec<Tira>, pub tam: SIZE }

/// Cantos de uma tira: (esquerda, direita, y) em cima e embaixo.
pub type Trapezio = [(f32, f32, f32); 2];

/// Matriz que leva a tira (0..w, y0..y1) para o trapezio. As linhas horizontais continuam retas.
fn matriz(w: f32, y0: f32, y1: f32, t: Trapezio) -> [f32; 16] {
    let [(l0, r0, a), (l1, r1, b)] = t; let (h, w0, w1) = ((y1 - y0).max(0.01), (r0 - l0).max(0.5), (r1 - l1).max(0.5));
    // u = (y - y0) / h ; divisor d(u) = 1 + g u, com g = w0 / w1 - 1
    let g = w0 / w1 - 1.; let d1 = 1. + g; let (gx, lx, ly) = (w0 / w, l1 * d1 - l0, b * d1 - a); let k = -y0 / h;
    [gx, 0., 0., 0., lx / h, ly / h, 0., g / h, 0., 0., 1., 0., l0 + lx * k, a + ly * k, 0., 1. + g * k]
}

impl Composto {
    pub fn novo(hw: HWND, janela: HWND, n: usize) -> Option<Composto> {
        unsafe {
            let criar: Criar = std::mem::transmute(GetProcAddress(LoadLibraryW(windows::core::w!("dwmapi.dll")).ok()?, PCSTR(147 as *const u8))?);
            let dev: IDCompositionDesktopDevice = DCompositionCreateDevice2(None::<&windows::core::IUnknown>).ok()?; let alvo = dev.CreateTargetForHwnd(hw, true).ok()?; let raiz: IDCompositionVisual3 = dev.CreateVisual().ok()?.cast().ok()?; alvo.SetRoot(&raiz).ok()?;
            let mut m = 0isize; m = DwmRegisterThumbnail(hw, janela).unwrap_or(m); let tam = DwmQueryThumbnailSourceSize(m).unwrap_or_default(); let _ = DwmUnregisterThumbnail(m); if tam.cx < 1 || tam.cy < 1 { return None; }
            let n = n.min((tam.cy / 4).max(1) as usize); let mut c = Composto { dev, _alvo: alvo, raiz, tiras: vec![], tam }; let (w, h) = (tam.cx as f32, tam.cy as f32);
            for i in 0..n {
                let p = DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | DWM_TNP_VISIBLE | DWM_TNP_OPACITY | 0x0400_0000, rcDestination: RECT { left: 0, top: 0, right: tam.cx, bottom: tam.cy }, rcSource: RECT { left: 0, top: 0, right: tam.cx, bottom: tam.cy }, opacity: 255, fVisible: TRUE, fSourceClientAreaOnly: BOOL(0) };
                let (mut v, mut mini) = (std::ptr::null_mut(), 0isize); let r = criar(hw, janela, 2, &p, c.dev.as_raw(), &mut v, &mut mini); if r.is_err() || v.is_null() { return None; }
                let copia = IDCompositionVisual::from_raw(v); let forma: IDCompositionVisual3 = c.dev.CreateVisual().ok()?.cast().ok()?; let corte = c.dev.CreateVisual().ok()?; let (v0, v1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                // um pixel a mais embaixo cobre a emenda com a proxima tira
                corte.SetClip2(&D2D_RECT_F { left: 0., top: v0 * h, right: w, bottom: if i + 1 < n { v1 * h + 1. } else { h } }).ok()?; forma.SetBorderMode(DCOMPOSITION_BORDER_MODE_SOFT).ok()?;
                corte.AddVisual(&copia, false, None).ok()?; forma.AddVisual(&corte, false, None).ok()?; c.raiz.AddVisual(&forma, false, None).ok()?; c.tiras.push(Tira { forma, _corte: corte, _copia: copia, mini, v: (v0, v1) });
            }
            Some(c)
        }
    }
    pub fn quadro(&self, alfa: f32, f: impl Fn(f32, f32) -> Trapezio) {
        let (w, h) = (self.tam.cx as f32, self.tam.cy as f32);
        unsafe {
            for t in &self.tiras { let m = matriz(w, t.v.0 * h, t.v.1 * h, f(t.v.0, t.v.1)); let m: windows_numerics::Matrix4x4 = std::mem::transmute(m); let _ = t.forma.SetTransform2(&m); }
            let _ = self.raiz.SetOpacity2(alfa.clamp(0., 1.)); let _ = self.dev.Commit();
        }
    }
}
impl Drop for Composto { fn drop(&mut self) { unsafe { for t in &self.tiras { let _ = DwmUnregisterThumbnail(t.mini); } } } }

pub type Mat = [f32; 16];
struct Copia { forma: IDCompositionVisual3, _copia: IDCompositionVisual, mini: isize, tam: (f32, f32) }
/// Varias janelas vivas no mesmo palco, cada uma com a sua matriz.
pub struct Palco { dev: IDCompositionDesktopDevice, _alvo: IDCompositionTarget, raiz: IDCompositionVisual3, hw: HWND, criar: Criar, copias: Vec<Option<Copia>> }
impl Palco {
    pub fn novo(hw: HWND) -> Option<Palco> { unsafe {
        let criar: Criar = std::mem::transmute(GetProcAddress(LoadLibraryW(windows::core::w!("dwmapi.dll")).ok()?, PCSTR(147 as *const u8))?);
        let dev: IDCompositionDesktopDevice = DCompositionCreateDevice2(None::<&windows::core::IUnknown>).ok()?; let alvo = dev.CreateTargetForHwnd(hw, true).ok()?; let raiz: IDCompositionVisual3 = dev.CreateVisual().ok()?.cast().ok()?; alvo.SetRoot(&raiz).ok()?; Some(Palco { dev, _alvo: alvo, raiz, hw, criar, copias: vec![] })
    } }
    fn medida(&self, j: HWND) -> SIZE { unsafe { let Ok(m) = DwmRegisterThumbnail(self.hw, j) else { return SIZE::default() }; let t = DwmQueryThumbnailSourceSize(m).unwrap_or_default(); let _ = DwmUnregisterThumbnail(m); t } }
    /// O Windows ainda tem a imagem desta janela? Minimizada, as vezes so sobra a barrinha de titulo.
    pub fn serve(&self, j: HWND) -> bool { let t = self.medida(j); t.cx > 60 && t.cy > 45 }
    pub fn por(&mut self, j: HWND) { let c = self.copiar(j); self.copias.push(c) }
    fn copiar(&self, j: HWND) -> Option<Copia> { unsafe {
        let t = self.medida(j); if t.cx < 1 || t.cy < 1 { return None; } let r = RECT { left: 0, top: 0, right: t.cx, bottom: t.cy }; let p = DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | DWM_TNP_VISIBLE | DWM_TNP_OPACITY | 0x0400_0000, rcDestination: r, rcSource: r, opacity: 255, fVisible: TRUE, fSourceClientAreaOnly: BOOL(0) };
        let (mut v, mut mini) = (std::ptr::null_mut(), 0isize); if (self.criar)(self.hw, j, 2, &p, self.dev.as_raw(), &mut v, &mut mini).is_err() || v.is_null() { return None; } let copia = IDCompositionVisual::from_raw(v); let forma: IDCompositionVisual3 = self.dev.CreateVisual().ok()?.cast().ok()?; let _ = forma.SetBorderMode(DCOMPOSITION_BORDER_MODE_SOFT); let _ = forma.SetBitmapInterpolationMode(DCOMPOSITION_BITMAP_INTERPOLATION_MODE_LINEAR); forma.AddVisual(&copia, false, None).ok()?; Some(Copia { forma, _copia: copia, mini, tam: (t.cx as f32, t.cy as f32) })
    } }
    pub fn tam(&self, i: usize) -> (f32, f32) { self.copias.get(i).and_then(|c| c.as_ref()).map_or((1600., 1000.), |c| c.tam) }
    /// Do fundo para a frente.
    pub fn empilhar(&self, ordem: &[usize]) { unsafe { let _ = self.raiz.RemoveAllVisuals(); for c in ordem.iter().filter_map(|i| self.copias.get(*i)?.as_ref()) { let _ = self.raiz.AddVisual(&c.forma, false, None); } } }
    pub fn colocar(&self, i: usize, m: &Mat, alfa: f32) { if let Some(Some(c)) = self.copias.get(i) { unsafe { let m: windows_numerics::Matrix4x4 = std::mem::transmute(*m); let _ = c.forma.SetTransform2(&m); let _ = c.forma.SetOpacity2(alfa.clamp(0., 1.)); } } }
    pub fn pronto(&self) { unsafe { let _ = self.dev.Commit(); } }
}
impl Drop for Palco { fn drop(&mut self) { unsafe { for c in self.copias.iter().flatten() { let _ = DwmUnregisterThumbnail(c.mini); } } } }

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn matriz_acerta_os_cantos() {
        let t = [(100., 700., 50.), (250., 420., 90.)]; let m = matriz(800., 60., 90., t); let p = |x: f32, y: f32| { let d = x * m[3] + y * m[7] + m[15]; ((x * m[0] + y * m[4] + m[12]) / d, (x * m[1] + y * m[5] + m[13]) / d) };
        for (x, y, q) in [(0., 60., (100., 50.)), (800., 60., (700., 50.)), (0., 90., (250., 90.)), (800., 90., (420., 90.))] { let r = p(x, y); assert!((r.0 - q.0).abs() < 0.05 && (r.1 - q.1).abs() < 0.05, "{r:?} {q:?}") }
    }
}
#[cfg(test)]
#[allow(non_snake_case)] pub mod prova {
    use super::*; use crate::win; use windows::{core::w, Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::*}}; use std::time::Duration;
    unsafe extern "system" fn DefWindowProcW_(h: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(h, m, a, l) }
    unsafe extern "system" fn listras(hw: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { if m != WM_PAINT { return DefWindowProcW(hw, m, a, l) } let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(hw, &mut ps); let mut r = RECT::default(); let _ = GetClientRect(hw, &mut r); let t = GetWindowLongPtrW(hw, GWLP_USERDATA) as u32;
        let cheio = |r: RECT, c: u32| { let b = CreateSolidBrush(COLORREF(c)); FillRect(dc, &r, b); let _ = DeleteObject(b.into()); }; for i in 0..=r.bottom / 20 { cheio(RECT { left: 0, top: i * 20, right: r.right, bottom: i * 20 + 20 }, match t { 0 => 0x303030, 9 => 0, _ => if i % 2 == 0 { 0xA05020 } else { 0x90D0E0 } }) } if t == 1 { for x in 0..r.right / 60 { cheio(RECT { left: x * 60, top: 0, right: x * 60 + 6, bottom: r.bottom }, 0x2040FF) } } let _ = EndPaint(hw, &ps); LRESULT(0) }
    pub unsafe fn cria(ex: WINDOW_EX_STYLE, x: i32, y: i32, cx: i32, cy: i32, tipo: isize) -> HWND { RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(listras), lpszClassName: w!("LumaeroProva"), ..Default::default() }); let h = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | ex, w!("LumaeroProva"), w!("Lumaero"), WS_POPUP, x, y, cx, cy, None, None, None, None).unwrap(); SetWindowLongPtrW(h, GWLP_USERDATA, tipo); let _ = ShowWindow(h, SW_SHOWNOACTIVATE); let _ = UpdateWindow(h); h }
    pub unsafe fn bombear(ms: u64) { let i = std::time::Instant::now(); let mut m = MSG::default(); while i.elapsed() < Duration::from_millis(ms) { while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { crate::win::despachar(&m); } std::thread::sleep(Duration::from_millis(5)) } }
    pub unsafe fn foto(x: i32, y: i32, w: i32, h: i32, nome: &str) { let s = win::Superficie::nova(w, h).unwrap(); let t = GetDC(None); let _ = BitBlt(s.dc, 0, 0, w, h, Some(t), x, y, SRCCOPY); ReleaseDC(None, t); let mut p = s.pixels().to_vec(); p.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); win::salvar_png(std::path::Path::new(&format!("{}/{nome}.png", std::env::var("SAIDA").unwrap())), &p, w as u32, h as u32).unwrap() }
    #[test] #[ignore] fn prova_dos_vidros() { unsafe {
        let _ = windows::Win32::System::Ole::OleInitialize(None);
        for (n, x, y) in [("tela1", 100, 700), ("tela2", 2100, 600)] {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(DefWindowProcW_), lpszClassName: w!("LumaeroVidro"), ..Default::default() }); let fundo = cria(WINDOW_EX_STYLE(0), x, y, 1170, 200, 1); let cor = crate::tema::Cor { r: 0.16, g: 0.47, b: 0.75, a: 0.18 };
            let v: Vec<_> = [0., 0.25, 0.5, 0.65, 0.8, 1.].iter().enumerate().map(|(i, q)| { let v = crate::vidro::Vidro::novo(None, true, true, crate::vidro::Receita { cor, borrao: *q, lente: None }).unwrap(); let l = x + 10 + i as i32 * 192; v.mover(RECT { left: l, top: y + 60, right: l + 182, bottom: y + 160 }); v }).collect(); bombear(400); foto(x, y, 1170, 200, n); drop(v); let _ = DestroyWindow(fundo);
        }
    } }
    /// Espiar a area de trabalho some com uma janela de teste? So compara cores na memoria; nenhuma imagem e guardada.
    #[test] #[ignore] fn prova_da_espiada() { unsafe {
        let _ = windows::Win32::System::Ole::OleInitialize(None); let j = cria(WINDOW_EX_STYLE(0), 2300, 300, 400, 300, 1); let _ = SetWindowPos(j, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); let _ = SetWindowPos(j, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); let barra = cria(WINDOW_EX_STYLE(0), 2300, 620, 400, 40, 1); win::fora_da_espiada(barra); bombear(300);
        let le = |y: i32| { let s = win::Superficie::nova(400, 20).unwrap(); let t = GetDC(None); let _ = BitBlt(s.dc, 0, 0, 400, 20, Some(t), 2300, y, SRCCOPY); ReleaseDC(None, t); s.pixels().to_vec() }; let difere = |a: &[u8], b: &[u8]| a.iter().zip(b).filter(|(x, y)| x.abs_diff(**y) > 12).count() * 100 / a.len();
        let (a, b) = (le(400), le(620)); let ok = win::espiar_desktop(true, barra); bombear(700); let (a2, b2) = (le(400), le(620)); let fim = win::espiar_desktop(false, HWND::default()); bombear(600); let a3 = le(400);
        println!("ligou {ok} desligou {fim}; janela mudou {}%, barra mudou {}%, depois de sair {}%", difere(&a, &a2), difere(&b, &b2), difere(&a, &a3)); for h in [j, barra] { let _ = DestroyWindow(h); }
    } }
}
