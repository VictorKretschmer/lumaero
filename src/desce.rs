//! Nada fica embaixo da barra de menus do Mac: o Windows respeita o espaco dela so para janelas maximizadas,
//! e avisos de outros programas (antivirus, por exemplo) nascem no alto da tela. Aqui eles descem para logo abaixo dela.
use crate::win;
use std::{cell::RefCell, collections::HashMap, ffi::c_void};
use windows::Win32::{Foundation::*, Graphics::Dwm::*, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};
use windows::core::BOOL;

const VEZES: u8 = 4;
/// Onde cada janela estava na ultima olhada e quantas vezes ja foi empurrada.
#[derive(Default)] struct Vista { r: RECT, vezes: u8 }
thread_local! { static V: RefCell<HashMap<isize, Vista>> = Default::default(); }

/// Lugar novo de uma janela que entra na barra (`base` = fim dela). None = ja esta certa, ou nao e para mexer.
fn destino(r: &RECT, m: &RECT, base: i32, chao: i32, estica: bool) -> Option<RECT> {
    let (w, a) = (r.right - r.left, r.bottom - r.top); let meio = (r.left + r.right) / 2; if w < 60 || a < 20 || meio < m.left || meio >= m.right || r.top >= base || r.bottom <= m.top + 4 || r.top < m.top - 200 { return None; }
    if r.left <= m.left && r.right >= m.right && r.top <= m.top && r.bottom >= m.bottom { return None; } // tela cheia
    let top = base + if a < 200 { 6 } else { 0 }; let fim = if estica && top + a > chao { chao.max(top + 120) } else { top + a }; Some(RECT { top, bottom: fim, ..*r })
}
/// Olha uma janela; quando ela para num lugar errado, desce. true = nao aceita ser movida.
unsafe fn olhar(v: &mut HashMap<isize, Vista>, w: HWND, m: &RECT, base: i32, chao: i32) -> bool {
    let k = w.0 as isize; let mut r = RECT::default(); if GetWindowRect(w, &mut r).is_err() { return false; } let estilo = GetWindowLongPtrW(w, GWL_STYLE) as u32; let Some(d) = destino(&r, m, base, chao, estilo & WS_THICKFRAME.0 != 0) else { return false };
    let ex = GetWindowLongPtrW(w, GWL_EXSTYLE) as u32; if ex & WS_EX_TRANSPARENT.0 != 0 || IsZoomed(w).as_bool() || IsIconic(w).as_bool() || win::apagada(w) { return false; } let mut c = 0i32; if DwmGetWindowAttribute(w, DWMWA_CLOAKED, &mut c as *mut _ as *mut c_void, 4).is_ok() && c != 0 { return false; }
    let n = win::classe(w); if matches!(n.as_str(), "#32768" | "tooltips_class32" | "SysShadow" | "Progman" | "WorkerW" | "NotifyIconOverflowWindow" | "TopLevelWindowForOverflowXamlIsland" | "MozillaDropShadowWindowClass") || n.starts_with("Shell_") || n.starts_with("Windows.UI.Core") || n.starts_with("XamlExplorerHost") { return false; }
    // so mexe quando ela parou: empurrar no meio da animacao de entrada viraria briga
    let q = v.entry(k).or_default(); if q.vezes >= VEZES { return true; } if q.r != r { q.r = r; return false; }
    q.vezes += 1; if SetWindowPos(w, None, d.left, d.top, d.right - d.left, d.bottom - d.top, SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS).is_err() { q.vezes = VEZES } q.vezes >= VEZES
}
/// Uma olhada em todas as janelas, para cada barra (monitor, fim da barra). Devolve as que nao aceitam descer: a barra fica atras delas.
pub fn passo(barras: &[(RECT, i32, i32)]) -> Vec<Option<HWND>> { unsafe {
    let mut fora = vec![None; barras.len()]; if GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0 { return fora; } // a pessoa pode estar arrastando
    unsafe extern "system" fn cada(w: HWND, l: LPARAM) -> BOOL { if IsWindowVisible(w).as_bool() { (*(l.0 as *mut Vec<HWND>)).push(w) } TRUE }
    let mut l: Vec<HWND> = vec![]; let _ = EnumWindows(Some(cada), LPARAM(&mut l as *mut _ as isize));
    V.with_borrow_mut(|v| { v.retain(|k, _| l.iter().any(|w| w.0 as isize == *k)); for w in l { for (i, (m, base, chao)) in barras.iter().enumerate() { let mut r = RECT::default(); if GetWindowRect(w, &mut r).is_err() || destino(&r, m, *base, *chao, false).is_none() || win::nossa(w) { continue; } if olhar(v, w, m, *base, *chao) && fora[i].is_none() { fora[i] = Some(w) } } } }); fora
} }

#[cfg(test)]
mod testes {
    use super::*;
    const M: RECT = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
    fn r(l: i32, t: i32, d: i32, b: i32) -> RECT { RECT { left: l, top: t, right: d, bottom: b } }
    #[test] fn so_desce_o_que_entra_na_barra() {
        let d = |q: RECT, e: bool| destino(&q, &M, 28, 1000, e);
        assert_eq!(d(r(634, 8, 1286, 52), false), Some(r(634, 34, 1286, 78)), "aviso do antivirus"); assert_eq!(d(r(100, 0, 900, 600), true), Some(r(100, 28, 900, 628))); assert_eq!(d(r(100, 0, 900, 1000), true), Some(r(100, 28, 900, 1000)), "a que nao cabe encolhe"); assert_eq!(d(r(100, 0, 900, 1000), false), Some(r(100, 28, 900, 1028)));
        for q in [r(0, 0, 1920, 1080), r(-8, -8, 1928, 1088), r(100, 28, 900, 600), r(100, 400, 900, 900), r(2000, 0, 2500, 60), r(100, 0, 130, 60), r(300, -300, 800, 10)] { assert_eq!(d(q, true), None, "{q:?}") }
    }
    /// Uma janela de aviso no segundo monitor desce depois de parar, e quem insiste em voltar e deixado em paz.
    #[test] #[ignore] fn aviso_desce_ao_vivo() { unsafe {
        use crate::composto::prova::{bombear, cria}; let m = r(1920, 195, 3286, 963); let w = cria(WS_EX_TOPMOST | WS_EX_NOACTIVATE, 2280, 203, 640, 44, 1); let mut v = HashMap::new(); let foco = GetForegroundWindow(); let topo = || { let mut q = RECT::default(); let _ = GetWindowRect(w, &mut q); q.top };
        assert!(!olhar(&mut v, w, &m, 223, 930)); assert_eq!(topo(), 203, "ainda chegando"); assert!(!olhar(&mut v, w, &m, 223, 930)); bombear(60); assert_eq!(topo(), 229); assert!(!olhar(&mut v, w, &m, 223, 930));
        let mut desistiu = false; for _ in 0..12 { let _ = SetWindowPos(w, None, 2280, 203, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); if olhar(&mut v, w, &m, 223, 930) { desistiu = true; break; } bombear(20) } assert!(desistiu && GetForegroundWindow() == foco); let _ = DestroyWindow(w);
    } }
    #[test] #[ignore] fn custo_ao_vivo() { let i = std::time::Instant::now(); for _ in 0..200 { passo(&[(r(1920, 195, 3286, 963), 0, 0)]); } println!("{:.3} ms por olhada", i.elapsed().as_secs_f32() * 5.) }
}
