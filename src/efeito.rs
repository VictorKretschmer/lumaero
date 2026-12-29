//! Janela sugada para o icone ao minimizar, e de volta ao abrir. Usa fatias da miniatura ao vivo.
use crate::{tema::AoMinimizar, win};
use std::{cell::{Cell, RefCell}, ffi::c_void, time::Instant};
use windows::{
    core::w,
    Win32::{Foundation::*, Graphics::{Dwm::*, Gdi::*}, Media::{timeBeginPeriod, timeEndPeriod}, System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::*},
};

/// Quantas tiras cada efeito usa. Cada uma custa uns 0,04 ms por quadro.
fn fatias(t: AoMinimizar) -> usize { match t { AoMinimizar::Genio => 90, AoMinimizar::Liquido => 40, AoMinimizar::Persiana => 22, AoMinimizar::Tiras => 18, _ => 1 } }

/// Para onde a janela vai: icone na tela, monitor e tipo de efeito.
#[derive(Clone, Copy)]
pub struct Destino { pub icone: RECT, pub monitor: RECT, pub tipo: AoMinimizar }
struct Efeito { hwnd: HWND, minis: Vec<isize>, tam: SIZE, de: RECT, d: Destino, volta: bool, janela: isize, ini: Instant, acabou: bool, tempo: f32, nativa: i32 }
thread_local! { static ATUAL: RefCell<Option<Efeito>> = const { RefCell::new(None) }; pub static DESTINO: Cell<Option<Destino>> = const { Cell::new(None) }; }

/// Animacao do proprio Windows, desligada so enquanto a nossa roda.
fn animacao_do_windows(nova: Option<i32>) -> i32 {
    let mut a = ANIMATIONINFO { cbSize: size_of::<ANIMATIONINFO>() as u32, iMinAnimate: nova.unwrap_or(0) };
    unsafe { let _ = SystemParametersInfoW(if nova.is_some() { SPI_SETANIMATION } else { SPI_GETANIMATION }, a.cbSize, Some(&mut a as *mut _ as *mut c_void), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); } a.iMinAnimate
}

fn duracao(t: AoMinimizar) -> f32 { match t { AoMinimizar::Genio | AoMinimizar::Elastico | AoMinimizar::Liquido => 0.5, AoMinimizar::Tv | AoMinimizar::Arco | AoMinimizar::Tiras => 0.42, AoMinimizar::Win7 | AoMinimizar::Dissolver => 0.26, _ => 0.34 } }
fn suave(k: f32) -> f32 { let k = k.clamp(0., 1.); k * k * (3. - 2. * k) }
fn entre(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }

/// Posicao (esq, topo, dir, base) de uma fatia da janela. `k` 0 = aberta, 1 = dentro do icone.
fn fatia(tipo: AoMinimizar, de: [f32; 4], ic: [f32; 4], v0: f32, v1: f32, k: f32) -> [f32; 4] {
    let tira = |r: [f32; 4]| [r[0], entre(r[1], r[3], v0), r[2], entre(r[1], r[3], v1)]; let todo = |q: f32| -> [f32; 4] { std::array::from_fn(|i| entre(de[i], ic[i], q)) }; let (cx, cy) = ((de[0] + de[2]) / 2., (de[1] + de[3]) / 2.);
    match tipo {
        AoMinimizar::Liquido => { let r = tira(todo(suave(k))); let d = (v0 * 8. + k * 13.).sin() * (std::f32::consts::PI * k).sin() * (r[2] - r[0]) * 0.07; [r[0] + d, r[1], r[2] + d, r[3]] }
        // recua um pouco antes de ir, como um elastico
        AoMinimizar::Elastico => todo(k * k * (2.9 * k - 1.9)),
        // TV antiga: vira uma linha de luz e depois um ponto
        AoMinimizar::Tv => { let (a, l) = (1. - suave(k / 0.55), 1. - suave((k - 0.5) / 0.5)); let (mw, mh) = ((de[2] - de[0]) / 2. * l, ((de[3] - de[1]) / 2. * a).max(1.5)); [cx - mw, cy - mh, cx + mw, cy + mh] }
        AoMinimizar::Persiana => { let r = tira(de); let d = 60. * k * k; [r[0], r[1] + d, r[2], r[1] + d + (r[3] - r[1]) * (1. - suave(k))] }
        AoMinimizar::Tiras => { let r = tira(de); let par = (v0 / (v1 - v0).max(0.001)).round() as i32 % 2 == 0; let d = (de[2] - de[0]) * 1.1 * k * k * if par { 1. } else { -1. }; [r[0] + d, r[1], r[2] + d, r[3]] }
        AoMinimizar::Arco => { let r = todo(suave(k)); let d = -4. * k * (1. - k) * 170.; [r[0], r[1] + d, r[2], r[3] + d] }
        AoMinimizar::Dissolver => { let q = 1. - 0.09 * suave(k); let (mw, mh) = ((de[2] - de[0]) / 2. * q, (de[3] - de[1]) / 2. * q); [cx - mw, cy - mh, cx + mw, cy + mh] }
        AoMinimizar::Genio => {
            let topo = entre(de[1], ic[1], suave((k - 0.25) / 0.75)); let base = entre(de[3], ic[3], suave(k / 0.4)); let (y0, y1) = (entre(topo, base, v0), entre(topo, base, v1));
            let f = suave(k / 0.4) * suave(((y0 + y1) / 2. - de[1]) / (ic[1] - de[1]).max(1.)); [entre(de[0], ic[0], f), y0, entre(de[2], ic[2], f), y1]
        }
        // encolhe em direcao ao botao e some antes de chegar
        AoMinimizar::Win7 => { let q = 0.72 * (1. - (1. - k.clamp(0., 1.)).powi(2)); std::array::from_fn(|i| entre(de[i], ic[i], q)) }
        AoMinimizar::Queda => { let d = (ic[3] - de[1]) * k * k; [de[0], de[1] + d, de[2], de[3] + d] }
        _ => { let q = suave(k); std::array::from_fn(|i| entre(de[i], ic[i], q)) }
    }
}

fn iniciar(j: isize, volta: bool) -> bool {
    let Some(d) = DESTINO.get() else { return false }; if d.tipo == AoMinimizar::Nada || ATUAL.with_borrow(|a| a.is_some()) { return false; }
    unsafe {
        let alvo = win::h(j); let Some(de) = win::lugar_real(alvo) else { return false };
        // o quadro cobre a janela e o caminho ate o icone
        let q = RECT { left: de.left.min(d.monitor.left), top: de.top.min(d.monitor.top), right: de.right.max(d.monitor.right), bottom: de.bottom.max(d.monitor.bottom) };
        let Ok(m) = GetModuleHandleW(None) else { return false }; let Ok(hw) = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TRANSPARENT, w!("LumaeroEfeito"), None, WS_POPUP, q.left, q.top, q.right - q.left, q.bottom - q.top, None, None, Some(m.into()), None) else { return false };
        let vazio = CreateRectRgn(0, 0, -1, -1); let _ = DwmEnableBlurBehindWindow(hw, &DWM_BLURBEHIND { dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION, fEnable: TRUE, hRgnBlur: vazio, ..Default::default() }); let _ = DeleteObject(vazio.into());
        let mut minis: Vec<isize> = DwmRegisterThumbnail(hw, alvo).into_iter().collect(); let tam = minis.first().and_then(|m| DwmQueryThumbnailSourceSize(*m).ok()).unwrap_or_default();
        minis.extend((1..fatias(d.tipo).min((tam.cy / 3).max(1) as usize)).filter_map(|_| DwmRegisterThumbnail(hw, alvo).ok()));
        if tam.cx < 1 || tam.cy < 1 { for m in minis { let _ = DwmUnregisterThumbnail(m); } let _ = DestroyWindow(hw); return false; }
        let l = |r: RECT| RECT { left: r.left - q.left, top: r.top - q.top, right: r.right - q.left, bottom: r.bottom - q.top };
        let e = Efeito { hwnd: hw, minis, tam, de: l(de), d: Destino { icone: l(d.icone), ..d }, volta, janela: j, ini: Instant::now(), acabou: false, tempo: duracao(d.tipo), nativa: animacao_do_windows(None) }; timeBeginPeriod(1); e.quadro(0.); if e.nativa != 0 { animacao_do_windows(Some(0)); }
        let _ = ShowWindow(hw, SW_SHOWNOACTIVATE); let _ = DwmFlush(); SetTimer(Some(hw), 1, 10, None); ATUAL.set(Some(e)); true
    }
}

impl Efeito {
    fn quadro(&self, t: f32) {
        let k = if self.volta { 1. - t } else { t }; let f = |r: RECT| [r.left as f32, r.top as f32, r.right as f32, r.bottom as f32]; let n = self.minis.len() as f32; let alfa = match self.d.tipo { AoMinimizar::Genio | AoMinimizar::Tv => 1. - suave((k - 0.88) / 0.12), AoMinimizar::Elastico | AoMinimizar::Arco | AoMinimizar::Liquido => 1. - suave((k - 0.7) / 0.3), AoMinimizar::Win7 => 1. - suave(k / 0.9), AoMinimizar::Dissolver => 1. - k, _ => 1. - k * k };
        for (i, m) in self.minis.iter().enumerate() {
            let (v0, v1) = (i as f32 / n, (i + 1) as f32 / n); let r = fatia(self.d.tipo, f(self.de), f(self.d.icone), v0, v1, k); let src = |v: f32| (v * self.tam.cy as f32).round() as i32;
            let p = DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_OPACITY | if t == 0. { DWM_TNP_RECTSOURCE | DWM_TNP_VISIBLE } else { 0 }, rcDestination: RECT { left: r[0].round() as i32, top: r[1].round() as i32, right: r[2].round() as i32, bottom: (r[3].round() as i32).max(r[1].round() as i32 + 1) }, rcSource: RECT { left: 0, top: src(v0), right: self.tam.cx, bottom: src(v1) }, opacity: (alfa * 255.) as u8, fVisible: TRUE, ..Default::default() };
            unsafe { let _ = DwmUpdateThumbnailProperties(*m, &p); }
        }
    }
}
impl Drop for Efeito { fn drop(&mut self) { unsafe { timeEndPeriod(1); } if self.nativa != 0 { animacao_do_windows(Some(self.nativa)); } unsafe { for m in &self.minis { let _ = DwmUnregisterThumbnail(*m); } let _ = DestroyWindow(self.hwnd); } } }

pub fn minimizar(j: isize) { iniciar(j, false); win::minimizar(win::h(j)) }
/// A janela foi minimizada por outro caminho (o botao dela, um atalho).
pub fn sumiu(j: isize) { if animacao_do_windows(None) == 0 { iniciar(j, false); } }
pub fn ativar(j: isize) { if confirmar(j) { return win::ativar(win::h(j)); } if !unsafe { IsIconic(win::h(j)) }.as_bool() || !iniciar(j, true) { win::ativar(win::h(j)) } }

pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    if m != WM_TIMER { return DefWindowProcW(hw, m, wp, l); }
    if ESPIA.with_borrow(|e| e.as_ref().is_some_and(|e| e.hwnd == hw)) { if ESPIA.with_borrow_mut(|e| e.as_mut().is_some_and(Espiada::passo)) { drop(ESPIA.take()) } return LRESULT(0); }
    // 0 = segue, 1 = traz a janela de verdade, 2 = tira o quadro
    let (passo, j) = ATUAL.with_borrow_mut(|a| { let Some(e) = a else { return (0, 0) }; let t = e.ini.elapsed().as_secs_f32() / e.tempo; if t > 1.25 { return (2, 0); } e.quadro(t.min(1.)); if e.minis.len() == 1 { let _ = DwmFlush(); } if t >= 1. && e.volta && !e.acabou { e.acabou = true; (1, e.janela) } else { (0, 0) } });
    if passo == 1 { win::ativar(win::h(j)) } if passo == 2 { let e = ATUAL.take(); drop(e) } LRESULT(0)
}

// ---------- espiar: a miniatura cresce ate o lugar da janela ----------
struct Espiada { hwnd: HWND, sombra: HWND, mini: isize, de: RECT, para: RECT, k: f32, escuro: f32, meta: f32, antes: Instant, janela: isize, fim: Option<Instant> }
thread_local! { static ESPIA: RefCell<Option<Espiada>> = const { RefCell::new(None) }; }
impl Espiada {
    /// true quando acabou.
    fn passo(&mut self) -> bool {
        if self.fim.is_some_and(|t| t.elapsed().as_millis() > 160) { return true; } let dt = self.antes.elapsed().as_secs_f32().min(0.05); self.antes = Instant::now(); let q = 1. - (-dt * 15.).exp();
        self.k += (self.meta - self.k) * q; let sombra = if self.fim.is_some() { 0. } else { self.meta }; self.escuro += (sombra - self.escuro) * q; self.aplicar(); if self.meta == 0. { return self.k < 0.015; }
        if self.fim.is_none() && (1. - self.k).abs() < 0.002 { self.k = 1.; self.aplicar(); unsafe { let _ = KillTimer(Some(self.hwnd), 1); } } false
    }
    fn aplicar(&self) {
        let f = |a: i32, b: i32| (a as f32 + (b - a) as f32 * self.k).round() as i32; let r = RECT { left: f(self.de.left, self.para.left), top: f(self.de.top, self.para.top), right: f(self.de.right, self.para.right), bottom: f(self.de.bottom, self.para.bottom) };
        unsafe {
            let _ = DwmUpdateThumbnailProperties(self.mini, &DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_OPACITY | DWM_TNP_VISIBLE, rcDestination: r, opacity: ((self.k * 3.).min(1.) * 255.) as u8, fVisible: TRUE, ..Default::default() });
            let _ = SetLayeredWindowAttributes(self.sombra, COLORREF(0), (self.escuro * 165.) as u8, LWA_ALPHA);
        }
    }
}
impl Drop for Espiada { fn drop(&mut self) { unsafe { let _ = DwmUnregisterThumbnail(self.mini); let _ = DestroyWindow(self.hwnd); if !self.sombra.is_invalid() { let _ = DestroyWindow(self.sombra); } } } }

/// Mostra a janela em tamanho real, crescendo a partir de `cartao`, com o resto da tela escurecido. Fica abaixo de `acima`.
pub fn espiar(j: isize, cartao: RECT, acima: HWND) {
    if ESPIA.with_borrow_mut(|e| e.as_mut().filter(|e| e.janela == j && e.fim.is_none()).map(|e| { e.meta = 1.; unsafe { SetTimer(Some(e.hwnd), 1, 10, None); } }).is_some()) { return; }
    let (mut sombra, mut escuro) = (HWND::default(), 0.); if let Some(mut v) = ESPIA.take() { sombra = std::mem::take(&mut v.sombra); escuro = v.escuro }
    unsafe {
        let alvo = win::h(j); let Some(real) = win::lugar_real(alvo) else { let _ = DestroyWindow(sombra); return }; let area = win::monitor_de(&real).1;
        // janela maximizada passa uns pixels da tela: corta, para nunca cobrir a barra
        let para = RECT { left: real.left.max(area.left - 8), top: real.top.max(area.top - 8), right: real.right, bottom: real.bottom.min(area.bottom) }; let q = RECT { left: para.left.min(cartao.left), top: para.top.min(cartao.top), right: para.right.max(cartao.right), bottom: para.bottom.max(cartao.bottom) };
        let Ok(m) = GetModuleHandleW(None) else { return }; let criar = |ex: WINDOW_EX_STYLE, r: RECT| CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TRANSPARENT | ex, w!("LumaeroEfeito"), None, WS_POPUP, r.left, r.top, r.right - r.left, r.bottom - r.top, None, None, Some(m.into()), None);
        if sombra.is_invalid() { sombra = criar(WS_EX_LAYERED, area).unwrap_or_default(); let _ = SetLayeredWindowAttributes(sombra, COLORREF(0), 0, LWA_ALPHA); }
        let Ok(hw) = criar(WINDOW_EX_STYLE(0), q) else { let _ = DestroyWindow(sombra); return }; let vazio = CreateRectRgn(0, 0, -1, -1); let _ = DwmEnableBlurBehindWindow(hw, &DWM_BLURBEHIND { dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION, fEnable: TRUE, hRgnBlur: vazio, ..Default::default() }); let _ = DeleteObject(vazio.into());
        let Ok(mini) = DwmRegisterThumbnail(hw, alvo) else { let _ = DestroyWindow(hw); let _ = DestroyWindow(sombra); return };
        let l = |r: RECT| RECT { left: r.left - q.left, top: r.top - q.top, right: r.right - q.left, bottom: r.bottom - q.top }; let v = Espiada { hwnd: hw, sombra, mini, de: l(cartao), para: l(para), k: 0., escuro, meta: 1., antes: Instant::now(), janela: j, fim: None }; v.aplicar();
        let mostra = SWP_NOACTIVATE | SWP_SHOWWINDOW; let _ = SetWindowPos(hw, Some(acima), 0, 0, 0, 0, mostra | SWP_NOMOVE | SWP_NOSIZE); let _ = SetWindowPos(sombra, Some(hw), area.left, area.top, area.right - area.left, area.bottom - area.top, mostra); SetTimer(Some(hw), 1, 10, None); ESPIA.set(Some(v));
    }
}
pub fn parar_de_espiar() { ESPIA.with_borrow_mut(|e| if let Some(e) = e { if e.fim.is_none() { e.meta = 0.; unsafe { SetTimer(Some(e.hwnd), 1, 10, None); } } }) }
/// Clicou na janela que esta espiando: ela ja esta no lugar, so falta trocar pela de verdade.
fn confirmar(j: isize) -> bool { ESPIA.with_borrow_mut(|e| e.as_mut().filter(|e| e.janela == j && e.k > 0.5).map(|e| { e.fim = Some(Instant::now()); e.meta = 1.; unsafe { SetTimer(Some(e.hwnd), 1, 10, None); } }).is_some()) }

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn comeca_na_janela_e_termina_no_icone() {
        let (de, ic) = ([100., 50., 900., 650.], [400., 1040., 440., 1070.]);
        for t in [AoMinimizar::Genio, AoMinimizar::Encolher, AoMinimizar::Elastico, AoMinimizar::Arco] { let a = fatia(t, de, ic, 0., 1., 0.); let b = fatia(t, de, ic, 0., 1., 1.); for i in 0..4 { assert!((a[i] - de[i]).abs() < 0.1 && (b[i] - ic[i]).abs() < 0.1, "{t:?} {a:?} {b:?}") } }
    }
    #[test] fn todo_efeito_comeca_no_lugar() { let (de, ic) = ([100., 50., 900., 650.], [400., 1040., 440., 1070.]); for (t, _) in AoMinimizar::TODOS { let n = fatias(t); for i in 0..n { let v = |i: usize| i as f32 / n as f32; let a = fatia(t, de, ic, v(i), v(i + 1), 0.); assert!((a[0] - 100.).abs() < 0.1 && (a[2] - 900.).abs() < 0.1 && (a[1] - 50. - 600. * v(i)).abs() < 0.1 && (a[3] - 50. - 600. * v(i + 1)).abs() < 0.1, "{t:?} {a:?}"); for p in 0..=20 { assert!(fatia(t, de, ic, v(i), v(i + 1), p as f32 / 20.).iter().all(|x| x.is_finite())) } } } }
    /// Fotografa o meio de cada animacao com uma janela de teste: SAIDA=arquivo.png cargo test foto -- --ignored
    #[test] #[ignore] fn foto_dos_efeitos() { unsafe {
        let _ = windows::Win32::System::Ole::OleInitialize(None); let m = GetModuleHandleW(None).unwrap(); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedimento), hInstance: m.into(), lpszClassName: w!("LumaeroEfeito"), hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0), ..Default::default() });
        let (w, h) = (900, 860); let (cw, ch) = (w / 3, h / 3); let ts: Vec<AoMinimizar> = AoMinimizar::TODOS.iter().map(|t| t.0).filter(|t| !matches!(t, AoMinimizar::Original | AoMinimizar::Nada)).collect(); let folha = win::Superficie::nova(cw * 4, ch * ts.len() as i32).unwrap(); let tela = GetDC(None); SetStretchBltMode(folha.dc, HALFTONE);
        for (l, t) in ts.iter().enumerate() {
            let j = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW, w!("STATIC"), w!("Lumaero"), WS_POPUP | WS_VISIBLE, 100, 80, 700, 500, None, None, None, None).unwrap(); let dc = GetDC(Some(j)); for i in 0..10 { let b = CreateSolidBrush(COLORREF(if i % 2 == 0 { 0xE0A030 } else { 0xF8F0E0 })); FillRect(dc, &RECT { left: 0, top: i * 50, right: 700, bottom: i * 50 + 50 }, b); let _ = DeleteObject(b.into()); } ReleaseDC(Some(j), dc); let _ = DwmFlush();
            DESTINO.set(Some(Destino { icone: RECT { left: 500, top: 830, right: 528, bottom: 858 }, monitor: RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, tipo: *t })); assert!(iniciar(j.0 as isize, false), "{t:?}"); let _ = ShowWindow(j, SW_HIDE); let ini = Instant::now(); let mut foto = 0; let mut quadros = 0; let mut msg = MSG::default();
            while ATUAL.with_borrow(|a| a.is_some()) { if GetMessageW(&mut msg, None, 0, 0).as_bool() { DispatchMessageW(&msg); quadros += 1 } let k = ini.elapsed().as_secs_f32() / duracao(*t); if foto < 4 && k >= [0.2, 0.4, 0.6, 0.8][foto] { let _ = StretchBlt(folha.dc, foto as i32 * cw, l as i32 * ch, cw, ch, Some(tela), 0, 0, w, h, SRCCOPY); foto += 1 } }
            println!("{t:?}: {quadros} quadros em {:.2} s", ini.elapsed().as_secs_f32()); let _ = DestroyWindow(j);
        }
        ReleaseDC(None, tela); let mut px = folha.pixels().to_vec(); px.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); if let Ok(s) = std::env::var("SAIDA") { win::salvar_png(std::path::Path::new(&s), &px, folha.w as u32, folha.a as u32).unwrap() }
    } }
    #[test] fn fatias_ficam_coladas() { let (de, ic) = ([0., 0., 800., 600.], [300., 1000., 340., 1030.]); for p in 0..=20 { let k = p as f32 / 20.; for i in 0..9 { let v = |n: i32| n as f32 / 10.; let a = fatia(AoMinimizar::Genio, de, ic, v(i), v(i + 1), k); let b = fatia(AoMinimizar::Genio, de, ic, v(i + 1), v(i + 2), k); assert!((a[3] - b[1]).abs() < 0.01 && a[2] > a[0]) } } }
}
