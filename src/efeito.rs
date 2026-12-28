//! Janela sugada para o icone ao minimizar, e de volta ao abrir. Usa fatias da miniatura ao vivo.
use crate::{tema::AoMinimizar, win};
use std::{cell::{Cell, RefCell}, ffi::c_void, time::Instant};
use windows::{
    core::w,
    Win32::{Foundation::*, Graphics::{Dwm::*, Gdi::*}, System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::*},
};

const TEMPO: f32 = 0.36;
const FATIAS: usize = 36;

/// Para onde a janela vai: icone na tela, monitor e tipo de efeito.
#[derive(Clone, Copy)]
pub struct Destino { pub icone: RECT, pub monitor: RECT, pub tipo: AoMinimizar }
struct Efeito { hwnd: HWND, minis: Vec<isize>, tam: SIZE, de: RECT, d: Destino, volta: bool, janela: isize, ini: Instant, acabou: bool }
thread_local! { static ATUAL: RefCell<Option<Efeito>> = const { RefCell::new(None) }; pub static DESTINO: Cell<Option<Destino>> = const { Cell::new(None) }; }

/// Animacao do proprio Windows, desligada so enquanto a nossa roda.
fn animacao_do_windows(nova: Option<i32>) -> i32 {
    let mut a = ANIMATIONINFO { cbSize: size_of::<ANIMATIONINFO>() as u32, iMinAnimate: nova.unwrap_or(0) };
    unsafe { let _ = SystemParametersInfoW(if nova.is_some() { SPI_SETANIMATION } else { SPI_GETANIMATION }, a.cbSize, Some(&mut a as *mut _ as *mut c_void), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); } a.iMinAnimate
}

fn suave(k: f32) -> f32 { let k = k.clamp(0., 1.); k * k * (3. - 2. * k) }
fn entre(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }

/// Posicao (esq, topo, dir, base) de uma fatia da janela. `k` 0 = aberta, 1 = dentro do icone.
fn fatia(tipo: AoMinimizar, de: [f32; 4], ic: [f32; 4], v0: f32, v1: f32, k: f32) -> [f32; 4] {
    match tipo {
        AoMinimizar::Genio => {
            let topo = entre(de[1], ic[1], suave((k - 0.25) / 0.75)); let base = entre(de[3], ic[3], suave(k / 0.55)); let (y0, y1) = (entre(topo, base, v0), entre(topo, base, v1));
            let f = suave(k / 0.4) * suave(((y0 + y1) / 2. - de[1]) / (ic[1] - de[1]).max(1.)); [entre(de[0], ic[0], f), y0, entre(de[2], ic[2], f), y1]
        }
        AoMinimizar::Queda => { let d = (ic[3] - de[1]) * k * k; [de[0], de[1] + d, de[2], de[3] + d] }
        _ => { let q = suave(k); std::array::from_fn(|i| entre(de[i], ic[i], q)) }
    }
}

fn iniciar(j: isize, volta: bool) -> bool {
    let Some(d) = DESTINO.get() else { return false }; if d.tipo == AoMinimizar::Nada || ATUAL.with_borrow(|a| a.is_some()) || animacao_do_windows(None) == 0 { return false; }
    unsafe {
        let alvo = win::h(j); let mut de = RECT::default();
        if volta { let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() }; if GetWindowPlacement(alvo, &mut p).is_err() { return false; } de = if p.flags.contains(WPF_RESTORETOMAXIMIZED) { RECT { bottom: d.icone.top, ..d.monitor } } else { p.rcNormalPosition } }
        else if GetWindowRect(alvo, &mut de).is_err() { return false; }
        // o quadro cobre a janela e o caminho ate o icone
        let q = RECT { left: de.left.min(d.monitor.left), top: de.top.min(d.monitor.top), right: de.right.max(d.monitor.right), bottom: de.bottom.max(d.monitor.bottom) };
        let Ok(m) = GetModuleHandleW(None) else { return false }; let Ok(hw) = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TRANSPARENT, w!("LumaeroEfeito"), None, WS_POPUP, q.left, q.top, q.right - q.left, q.bottom - q.top, None, None, Some(m.into()), None) else { return false };
        let vazio = CreateRectRgn(0, 0, -1, -1); let _ = DwmEnableBlurBehindWindow(hw, &DWM_BLURBEHIND { dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION, fEnable: TRUE, hRgnBlur: vazio, ..Default::default() }); let _ = DeleteObject(vazio.into());
        let minis: Vec<isize> = (0..if d.tipo == AoMinimizar::Genio { FATIAS } else { 1 }).filter_map(|_| DwmRegisterThumbnail(hw, alvo).ok()).collect(); let tam = minis.first().and_then(|m| DwmQueryThumbnailSourceSize(*m).ok()).unwrap_or_default();
        if tam.cx < 1 || tam.cy < 1 { for m in minis { let _ = DwmUnregisterThumbnail(m); } let _ = DestroyWindow(hw); return false; }
        let l = |r: RECT| RECT { left: r.left - q.left, top: r.top - q.top, right: r.right - q.left, bottom: r.bottom - q.top };
        let e = Efeito { hwnd: hw, minis, tam, de: l(de), d: Destino { icone: l(d.icone), ..d }, volta, janela: j, ini: Instant::now(), acabou: false }; e.quadro(0.); animacao_do_windows(Some(0));
        let _ = ShowWindow(hw, SW_SHOWNOACTIVATE); let _ = DwmFlush(); SetTimer(Some(hw), 1, 10, None); ATUAL.set(Some(e)); true
    }
}

impl Efeito {
    fn quadro(&self, t: f32) {
        let k = if self.volta { 1. - t } else { t }; let f = |r: RECT| [r.left as f32, r.top as f32, r.right as f32, r.bottom as f32]; let n = self.minis.len() as f32; let alfa = if self.d.tipo == AoMinimizar::Genio { 1. - suave((k - 0.85) / 0.15) } else { 1. - k * k };
        for (i, m) in self.minis.iter().enumerate() {
            let (v0, v1) = (i as f32 / n, (i + 1) as f32 / n); let r = fatia(self.d.tipo, f(self.de), f(self.d.icone), v0, v1, k); let src = |v: f32| (v * self.tam.cy as f32).round() as i32;
            let p = DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | DWM_TNP_OPACITY | DWM_TNP_VISIBLE, rcDestination: RECT { left: r[0].round() as i32, top: r[1].round() as i32, right: r[2].round() as i32, bottom: (r[3].round() as i32).max(r[1].round() as i32 + 1) }, rcSource: RECT { left: 0, top: src(v0), right: self.tam.cx, bottom: src(v1) }, opacity: (alfa * 255.) as u8, fVisible: TRUE, ..Default::default() };
            unsafe { let _ = DwmUpdateThumbnailProperties(*m, &p); }
        }
    }
}
impl Drop for Efeito { fn drop(&mut self) { animacao_do_windows(Some(1)); unsafe { for m in &self.minis { let _ = DwmUnregisterThumbnail(*m); } let _ = DestroyWindow(self.hwnd); } } }

pub fn minimizar(j: isize) { iniciar(j, false); win::minimizar(win::h(j)) }
pub fn ativar(j: isize) { if !unsafe { IsIconic(win::h(j)) }.as_bool() || !iniciar(j, true) { win::ativar(win::h(j)) } }

pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    if m != WM_TIMER { return DefWindowProcW(hw, m, wp, l); }
    // 0 = segue, 1 = traz a janela de verdade, 2 = tira o quadro
    let (passo, j) = ATUAL.with_borrow_mut(|a| { let Some(e) = a else { return (0, 0) }; let t = e.ini.elapsed().as_secs_f32() / TEMPO; if t > 1.25 { return (2, 0); } e.quadro(t.min(1.)); if t >= 1. && e.volta && !e.acabou { e.acabou = true; (1, e.janela) } else { (0, 0) } });
    if passo == 1 { win::ativar(win::h(j)) } if passo == 2 { let e = ATUAL.take(); drop(e) } LRESULT(0)
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn comeca_na_janela_e_termina_no_icone() {
        let (de, ic) = ([100., 50., 900., 650.], [400., 1040., 440., 1070.]);
        for t in [AoMinimizar::Genio, AoMinimizar::Encolher] { let a = fatia(t, de, ic, 0., 1., 0.); let b = fatia(t, de, ic, 0., 1., 1.); for i in 0..4 { assert!((a[i] - de[i]).abs() < 0.1 && (b[i] - ic[i]).abs() < 0.1, "{t:?} {a:?} {b:?}") } }
    }
    #[test] fn fatias_ficam_coladas() { let (de, ic) = ([0., 0., 800., 600.], [300., 1000., 340., 1030.]); for p in 0..=20 { let k = p as f32 / 20.; for i in 0..9 { let v = |n: i32| n as f32 / 10.; let a = fatia(AoMinimizar::Genio, de, ic, v(i), v(i + 1), k); let b = fatia(AoMinimizar::Genio, de, ic, v(i + 1), v(i + 2), k); assert!((a[3] - b[1]).abs() < 0.01 && a[2] > a[0]) } } }
}
