//! Conversa com o Windows: janelas, icones, vidro, abrir programas.
use std::{ffi::c_void, path::Path};
use windows::{
    core::{w, BOOL, HSTRING, PCSTR, PCWSTR, PWSTR},
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*, Imaging::*},
        Storage::EnhancedStorage::{PKEY_AppUserModel_ID, PKEY_Link_TargetParsingPath},
        System::{Com::{StructuredStorage::*, *}, LibraryLoader::*, Threading::*},
        UI::{Input::KeyboardAndMouse::*, Shell::{PropertiesSystem::*, *}, WindowsAndMessaging::*},
    },
};

pub fn h(v: isize) -> HWND { HWND(v as *mut c_void) }

pub fn titulo(w: HWND) -> String { let mut b = [0u16; 300]; let n = unsafe { GetWindowTextW(w, &mut b) }; String::from_utf16_lossy(&b[..n as usize]) }
pub fn classe(w: HWND) -> String { let mut b = [0u16; 100]; let n = unsafe { GetClassNameW(w, &mut b) }; String::from_utf16_lossy(&b[..n as usize]) }
pub fn e_desktop(w: HWND) -> bool { matches!(classe(w).as_str(), "Progman" | "WorkerW") }

/// Janelas que aparecem no Alt+Tab, em ordem de criacao aproximada.
pub fn janelas() -> Vec<isize> { let mut v = janelas_da_frente(); v.sort(); v }
/// As mesmas, da que esta na frente para a que esta no fundo.
pub fn janelas_da_frente() -> Vec<isize> {
    unsafe extern "system" fn cada(w: HWND, l: LPARAM) -> BOOL {
        let v = &mut *(l.0 as *mut Vec<isize>);
        if !IsWindowVisible(w).as_bool() { return TRUE; }
        let ex = GetWindowLongPtrW(w, GWL_EXSTYLE) as u32; let app = ex & WS_EX_APPWINDOW.0 != 0;
        if ex & WS_EX_TOOLWINDOW.0 != 0 || (ex & WS_EX_NOACTIVATE.0 != 0 && !app) { return TRUE; }
        if !app && GetWindow(w, GW_OWNER).is_ok_and(|o| !o.is_invalid()) { return TRUE; }
        if GetWindowTextLengthW(w) == 0 || e_desktop(w) { return TRUE; } let mut oculta = 0u32;
        if DwmGetWindowAttribute(w, DWMWA_CLOAKED, &mut oculta as *mut _ as *mut c_void, 4).is_ok() && oculta != 0 { return TRUE; }
        let mut pid = 0; GetWindowThreadProcessId(w, Some(&mut pid));
        if pid != GetCurrentProcessId() { v.push(w.0 as isize); }
        TRUE
    }
    let mut v: Vec<isize> = vec![]; unsafe { let _ = EnumWindows(Some(cada), LPARAM(&mut v as *mut _ as isize)); }
    v
}

pub fn exe_de(w: HWND) -> String {
    unsafe {
        let mut pid = 0; GetWindowThreadProcessId(w, Some(&mut pid));
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() };
        let mut b = [0u16; 1024]; let mut n = 1024;
        let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok(); let _ = CloseHandle(p);
        if ok { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() }
    }
}

unsafe fn texto_de(s: &IPropertyStore, k: &PROPERTYKEY) -> String {
    let Ok(v) = s.GetValue(k) else { return String::new() };
    let Ok(p) = PropVariantToStringAlloc(&v) else { return String::new() };
    let t = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as *const c_void)); t
}
pub fn id_da_janela(w: HWND) -> String { let id = unsafe { SHGetPropertyStoreForWindow::<IPropertyStore>(w).map(|s| texto_de(&s, &PKEY_AppUserModel_ID)).unwrap_or_default() }; if id.is_empty() { id_do_pacote(w) } else { id } }
/// Apps da loja feitos como programa comum (Spotify, WhatsApp) so contam o identificador pelo processo.
fn id_do_pacote(w: HWND) -> String {
    unsafe {
        let mut pid = 0; GetWindowThreadProcessId(w, Some(&mut pid)); let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() };
        let mut b = [0u16; 256]; let mut n = 256; let r = windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId(p, &mut n, Some(PWSTR(b.as_mut_ptr()))); let _ = CloseHandle(p);
        if r == ERROR_SUCCESS && n > 0 { String::from_utf16_lossy(&b[..n as usize - 1]) } else { String::new() }
    }
}

/// Icone de outro programa, em BGRA com transparencia.
pub fn desenhar_icone(i: u32, t: i32) -> Option<Vec<u8>> {
    let ic = HICON(i as i32 as isize as *mut c_void); let s = Superficie::nova(t, t).ok()?;
    unsafe { DrawIconEx(s.dc, 0, 0, ic, t, t, 0, None, DI_NORMAL).ok()?; } let mut px = s.pixels().to_vec();
    if px.iter().skip(3).step_by(4).all(|a| *a == 0) {
        // icone antigo, sem transparencia propria: a mascara diz o que aparece (preto = aparece)
        let m = Superficie::nova(t, t).ok()?; unsafe { DrawIconEx(m.dc, 0, 0, ic, t, t, 0, None, DI_MASK).ok()?; }
        for (p, q) in px.chunks_exact_mut(4).zip(m.pixels().chunks_exact(4)) { if q[0] == 0 { p[3] = 255 } else { p.fill(0) } }
    }
    Some(px)
}
/// (programa, identificador) de um atalho .lnk
pub fn atalho(lnk: &Path) -> (String, String) {
    unsafe { SHGetPropertyStoreFromParsingName::<_, _, IPropertyStore>(&HSTRING::from(lnk), None::<&IBindCtx>, GPS_DEFAULT).map(|s| (texto_de(&s, &PKEY_Link_TargetParsingPath), texto_de(&s, &PKEY_AppUserModel_ID))).unwrap_or_default() }
}

/// Nome bonito do programa ("Discord"), guardado dentro do proprio arquivo.
pub fn nome_do_programa(exe: &str) -> Option<String> {
    use windows::Win32::Storage::FileSystem::*;
    unsafe {
        let arq = HSTRING::from(exe); let n = GetFileVersionInfoSizeW(&arq, None); if n == 0 { return None; } let mut b = vec![0u8; n as usize]; GetFileVersionInfoW(&arq, None, n, b.as_mut_ptr() as *mut _).ok()?;
        let (mut p, mut t) = (std::ptr::null_mut(), 0u32); if !VerQueryValueW(b.as_ptr() as *const _, w!("\\VarFileInfo\\Translation"), &mut p, &mut t).as_bool() || t < 4 { return None; } let l = std::ptr::read_unaligned(p as *const [u16; 2]);
        if !VerQueryValueW(b.as_ptr() as *const _, &HSTRING::from(format!("\\StringFileInfo\\{:04x}{:04x}\\FileDescription", l[0], l[1])), &mut p, &mut t).as_bool() || t < 2 { return None; }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(p as *const u16, t as usize - 1)).trim_matches(|c: char| c == '\0' || c.is_whitespace()).to_string(); (!s.is_empty() && s.chars().count() <= 50).then_some(s)
    }
}

/// Icone em BGRA com transparencia, do tamanho pedido.
pub fn icone(caminho: &str, t: i32) -> Option<Vec<u8>> {
    if caminho.is_empty() { return None; }
    unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(caminho), None::<&IBindCtx>).ok()?;
        let bmp = f.GetImage(SIZE { cx: t, cy: t }, SIIGBF_ICONONLY).ok()?;
        let mut px = vec![0u8; (t * t * 4) as usize]; let dc = CreateCompatibleDC(None); let mut bi = cabecalho(t, t);
        let n = GetDIBits(dc, bmp, 0, t as u32, Some(px.as_mut_ptr() as *mut c_void), &mut bi, DIB_RGB_COLORS);
        let _ = DeleteDC(dc); let _ = DeleteObject(bmp.into());
        if n == 0 { return None; }
        if px.iter().skip(3).step_by(4).all(|a| *a == 0) { px.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); }
        premultiplicar(&mut px); Some(px)
    }
}

/// Alguns icones (os da loja) vem com a cor cheia na borda transparente, o que deixaria um contorno branco.
fn premultiplicar(px: &mut [u8]) { if px.chunks_exact(4).any(|p| p[..3].iter().any(|c| *c > p[3])) { for p in px.chunks_exact_mut(4) { for i in 0..3 { p[i] = (p[i] as u16 * p[3] as u16 / 255) as u8 } } } }

pub fn cabecalho(w: i32, alt: i32) -> BITMAPINFO {
    BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -alt, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() }
}

/// Imagem do usuario (png, jpg, ico, bmp, gif) reduzida para caber em 96 px. Devolve (pixels, largura, altura).
pub fn imagem(arq: &Path) -> windows::core::Result<(Vec<u8>, u32, u32)> { imagem_ate(arq, 96., true) }
/// `pronta` = cor ja multiplicada pela transparencia, como o Direct2D quer.
pub fn imagem_ate(arq: &Path, lado: f32, pronta: bool) -> windows::core::Result<(Vec<u8>, u32, u32)> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let d = f.CreateDecoderFromFilename(&HSTRING::from(arq), None, GENERIC_READ, WICDecodeMetadataCacheOnLoad)?;
        let q = d.GetFrame(0)?; let (mut w, mut a) = (0, 0); q.GetSize(&mut w, &mut a)?;
        let k = (lado / w.max(a).max(1) as f32).min(1.); let (nw, na) = (((w as f32 * k) as u32).max(1), ((a as f32 * k) as u32).max(1));
        let c = f.CreateFormatConverter()?; c.Initialize(&q, if pronta { &GUID_WICPixelFormat32bppPBGRA } else { &GUID_WICPixelFormat32bppBGRA }, WICBitmapDitherTypeNone, None, 0., WICBitmapPaletteTypeCustom)?;
        let s = f.CreateBitmapScaler()?; s.Initialize(&c, nw, na, WICBitmapInterpolationModeFant)?;
        let mut px = vec![0u8; (nw * na * 4) as usize]; s.CopyPixels(std::ptr::null(), nw * 4, &mut px)?; Ok((px, nw, na))
    }
}

pub fn salvar_png(arq: &Path, px: &[u8], w: u32, a: u32) -> windows::core::Result<()> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let s = f.CreateStream()?; s.InitializeFromFilename(&HSTRING::from(arq), GENERIC_WRITE.0)?;
        let e = f.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?; e.Initialize(&s, WICBitmapEncoderNoCache)?;
        let mut q = None; e.CreateNewFrame(&mut q, std::ptr::null_mut())?; let q = q.unwrap(); q.Initialize(None)?; q.SetSize(w, a)?;
        let mut fmt = GUID_WICPixelFormat32bppBGRA; q.SetPixelFormat(&mut fmt)?; q.WritePixels(a, w * 4, px)?; q.Commit()?; e.Commit()
    }
}

pub fn cantos(w: HWND, redondo: bool) { let c = if redondo { DWMWCP_ROUND } else { DWMWCP_DONOTROUND }; unsafe { let _ = DwmSetWindowAttribute(w, DWMWA_WINDOW_CORNER_PREFERENCE, &c as *const _ as *const c_void, 4); } }
/// Faz o preto da janela virar transparente, sem borrao: o vidro fica em uma janela logo atras.
pub fn transparente(w: HWND) { unsafe { let vazio = CreateRectRgn(0, 0, -1, -1); let _ = DwmEnableBlurBehindWindow(w, &DWM_BLURBEHIND { dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION, fEnable: TRUE, hRgnBlur: vazio, ..Default::default() }); let _ = DeleteObject(vazio.into()); } }

/// Menus escuros, como o resto do sistema.
pub fn menus_escuros() {
    unsafe {
        if let Some(p) = LoadLibraryW(w!("uxtheme.dll")).ok().and_then(|m| GetProcAddress(m, PCSTR(135 as *const u8))) { let f: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(p); f(1); }
    }
}

/// E uma janela do proprio Lumaero? O menu de tela inteira nao pode ser confundido com um jogo.
pub fn nossa(w: HWND) -> bool { let mut p = 0; unsafe { GetWindowThreadProcessId(w, Some(&mut p)); p == GetCurrentProcessId() } }
/// Avisa a janela uma vez por quadro do monitor, sem acumular: so manda o proximo depois que `pronto` for chamado.
pub struct Compasso { fim: std::sync::Arc<std::sync::atomic::AtomicBool>, pendente: std::sync::Arc<std::sync::atomic::AtomicBool> }
impl Compasso {
    pub fn novo(w: HWND, aviso: u32) -> Compasso {
        use std::sync::atomic::{AtomicBool, Ordering::Relaxed}; let c = Compasso { fim: Default::default(), pendente: Default::default() }; let (fim, pendente, j): (std::sync::Arc<AtomicBool>, std::sync::Arc<AtomicBool>, isize) = (c.fim.clone(), c.pendente.clone(), w.0 as isize);
        std::thread::spawn(move || while !fim.load(Relaxed) { if unsafe { DwmFlush() }.is_err() { std::thread::sleep(std::time::Duration::from_millis(8)) } if !pendente.swap(true, Relaxed) && unsafe { PostMessageW(Some(h(j)), aviso, WPARAM(0), LPARAM(0)) }.is_err() { break } }); c
    }
    pub fn pronto(&self) { self.pendente.store(false, std::sync::atomic::Ordering::Relaxed) }
}
impl Drop for Compasso { fn drop(&mut self) { self.fim.store(true, std::sync::atomic::Ordering::Relaxed) } }
/// Poe `w` logo atras de `q`, sem levar junto a janela dona.
pub fn atras_de(w: HWND, q: HWND) { unsafe { let _ = SetWindowPos(w, Some(q), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER); } }
pub fn tela_cheia(m: &RECT) -> bool {
    unsafe {
        let w = GetForegroundWindow(); if w.is_invalid() || e_desktop(w) || nossa(w) || classe(w) == "Shell_TrayWnd" { return false; }
        // maximizada com barra de titulo ou moldura nao e tela cheia, mesmo quando ela passa por baixo da barra
        if IsZoomed(w).as_bool() && GetWindowLongPtrW(w, GWL_STYLE) as u32 & (WS_CAPTION.0 | WS_THICKFRAME.0) != 0 { return false; }
        let mut r = RECT::default(); let _ = GetWindowRect(w, &mut r); r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
    }
}

/// Ha alguma janela encostada na barra deste monitor (maximizada, dividindo a tela ou arrastada ate la)? `chao` e o fim da area livre.
pub fn encosta(m: &RECT, chao: i32) -> bool {
    janelas().into_iter().map(h).any(|w| unsafe {
        if IsIconic(w).as_bool() { return false; } let mut r = RECT::default(); if DwmGetWindowAttribute(w, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as *mut c_void, size_of::<RECT>() as u32).is_err() { return false; }
        let meio = (r.left + r.right) / 2; meio >= m.left && meio < m.right && r.top < m.bottom && r.top >= m.top - 40 && r.bottom >= chao - 2
    })
}
/// Muda quando a janela da frente troca, anda ou maximiza: olhar so isso e quase de graca.
pub fn marca_da_frente() -> (isize, [i32; 4], bool) { unsafe { let w = GetForegroundWindow(); let mut r = RECT::default(); let _ = GetWindowRect(w, &mut r); (w.0 as isize, [r.left, r.top, r.right, r.bottom], IsIconic(w).as_bool()) } }

/// (monitor inteiro, area livre) de onde fica um retangulo.
pub fn monitor_de(r: &RECT) -> (RECT, RECT) { let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() }; unsafe { let _ = GetMonitorInfoW(MonitorFromRect(r, MONITOR_DEFAULTTONEAREST), &mut i); } (i.rcMonitor, i.rcWork) }
/// Minimizada que vai voltar maximizada.
pub fn volta_cheia(w: HWND) -> bool { let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() }; unsafe { GetWindowPlacement(w, &mut p).is_ok() && p.flags.contains(WPF_RESTORETOMAXIMIZED) } }
/// Onde a janela aparece quando esta aberta, mesmo que agora esteja minimizada.
pub fn lugar_real(w: HWND) -> Option<RECT> {
    unsafe {
        let mut r = RECT::default(); if !IsIconic(w).as_bool() { return GetWindowRect(w, &mut r).ok().map(|_| r); }
        let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() }; GetWindowPlacement(w, &mut p).ok()?; Some(if p.flags.contains(WPF_RESTORETOMAXIMIZED) { { // maximizada passa uns pixels da tela: a moldura fica de fora
            let a = monitor_de(&p.rcNormalPosition).1; let m = GetSystemMetrics(SM_CXSIZEFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER); RECT { left: a.left - m, top: a.top - m, right: a.right + m, bottom: a.bottom + m } } } else { p.rcNormalPosition })
    }
}

/// Tecla Windows sozinha, ou junto com uma letra (A = volume e internet, N = notificacoes).
pub fn tecla_windows(letra: Option<u8>) {
    unsafe {
        let (win, solta) = (VK_LWIN.0 as u8, KEYEVENTF_KEYUP); keybd_event(win, 0, KEYBD_EVENT_FLAGS(0), 0);
        if let Some(l) = letra { keybd_event(l, 0, KEYBD_EVENT_FLAGS(0), 0); keybd_event(l, 0, solta, 0); } keybd_event(win, 0, solta, 0);
    }
}

// ---------- barra do Windows ----------
fn barras_do_windows() -> Vec<HWND> {
    unsafe extern "system" fn cada(w: HWND, l: LPARAM) -> BOOL { let mut pid = 0; GetWindowThreadProcessId(w, Some(&mut pid)); if pid != GetCurrentProcessId() && matches!(classe(w).as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") { (*(l.0 as *mut Vec<HWND>)).push(w) } TRUE }
    let mut v: Vec<HWND> = vec![]; unsafe { let _ = EnumWindows(Some(cada), LPARAM(&mut v as *mut _ as isize)); } v
}
/// Procurar em todas as janelas custa caro; so refaz de vez em quando.
fn barras_lembradas() -> Vec<HWND> {
    thread_local! { static L: std::cell::RefCell<(u32, Vec<HWND>)> = const { std::cell::RefCell::new((0, vec![])) }; }
    L.with_borrow_mut(|l| { l.0 += 1; if l.0 % 8 == 1 || l.1.is_empty() || l.1.iter().any(|w| !unsafe { IsWindow(Some(*w)) }.as_bool()) { l.1 = barras_do_windows() } l.1.clone() })
}
pub fn barra_principal() -> Option<HWND> { barras_do_windows().into_iter().find(|w| classe(*w) == "Shell_TrayWnd") }
fn appbar(w: HWND) -> APPBARDATA { APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: w, ..Default::default() } }
/// Se a barra do Windows ja se escondia sozinha (1) ou nao (0), para devolver igual.
pub fn estado_da_barra() -> isize { unsafe { SHAppBarMessage(ABM_GETSTATE, &mut appbar(HWND::default())) as isize & 1 } }
fn definir_estado(e: isize) { crate::bandeja::com_a_do_windows(|| unsafe { if let Some(b) = barra_principal() { let mut d = appbar(b); d.lParam = LPARAM(e | 2); SHAppBarMessage(ABM_SETSTATE, &mut d); } }) }
pub fn esconder_barra_do_windows() { if estado_da_barra() == 0 { definir_estado(1) } for b in barras_lembradas() { unsafe { if IsWindowVisible(b).as_bool() { let _ = ShowWindow(b, SW_HIDE); } } } }
pub fn devolver_barra_do_windows(estado: isize) { definir_estado(estado); for b in barras_do_windows() { unsafe { let _ = ShowWindow(b, SW_SHOWNA); } } }

/// Reserva a faixa de baixo, para janelas maximizadas pararem em cima da barra.
pub fn reservar(w: HWND, r: RECT) { reservar_em(w, r, ABE_BOTTOM) }
pub fn reservar_em(w: HWND, r: RECT, lado: u32) { crate::bandeja::com_a_do_windows(|| unsafe { let mut d = appbar(w); d.uCallbackMessage = WM_APP; SHAppBarMessage(ABM_NEW, &mut d); d.uEdge = lado; d.rc = r; SHAppBarMessage(ABM_SETPOS, &mut d); }) }
pub fn liberar(w: HWND) { crate::bandeja::com_a_do_windows(|| unsafe { SHAppBarMessage(ABM_REMOVE, &mut appbar(w)); }) }
/// Troca o desenho do mouse.
pub fn ponteiro(c: windows::core::PCWSTR) { unsafe { if let Ok(c) = LoadCursorW(None, c) { SetCursor(Some(c)); } } }
pub fn por_cima(w: HWND) { unsafe { let _ = SetWindowPos(w, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } }

/// Segunda copia do programa, que so espera: se a barra cair, a do Windows volta sozinha.
pub fn criar_vigia(estado: isize) { if let Ok(e) = std::env::current_exe() { let _ = std::process::Command::new(e).args(["--vigia", &std::process::id().to_string(), &estado.to_string()]).spawn(); } }
pub fn vigiar(pid: u32, estado: isize) { unsafe { if let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) { WaitForSingleObject(p, INFINITE); let _ = CloseHandle(p); } devolver_barra_do_windows(estado) } }
/// Traz a janela de volta como estava. Restaurar duas vezes tiraria do maximizado, entao espera a primeira valer.
pub fn ativar(w: HWND) { unsafe {
    if IsIconic(w).as_bool() {
        let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() }; let cheia = GetWindowPlacement(w, &mut p).is_ok() && p.flags.contains(WPF_RESTORETOMAXIMIZED); if !ShowWindowAsync(w, if cheia { SW_SHOWMAXIMIZED } else { SW_RESTORE }).as_bool() { comando(w, SC_RESTORE) }
        for _ in 0..40 { if !IsIconic(w).as_bool() { break } std::thread::sleep(std::time::Duration::from_millis(5)) } if IsIconic(w).as_bool() { return; }
    }
    if !SetForegroundWindow(w).as_bool() || GetForegroundWindow() != w { SwitchToThisWindow(w, true); }
} }
/// Programas de administrador (Gerenciador de Tarefas) recusam os pedidos comuns, mas aceitam os comandos do menu da janela.
pub fn comando(w: HWND, c: u32) { unsafe { let _ = PostMessageW(Some(w), WM_SYSCOMMAND, WPARAM(c as usize), LPARAM(0)); } }
pub fn minimizar(w: HWND) { unsafe { if !ShowWindowAsync(w, SW_MINIMIZE).as_bool() { comando(w, SC_MINIMIZE) } } }
pub fn fechar(w: HWND) { unsafe { if PostMessageW(Some(w), WM_CLOSE, WPARAM(0), LPARAM(0)).is_err() { comando(w, SC_CLOSE) } } }
pub fn alternar_desktop() { unsafe { if let Ok(s) = CoCreateInstance::<_, IShellDispatch4>(&Shell, None, CLSCTX_INPROC_SERVER) { let _ = s.ToggleDesktop(); } } }

/// Deixa as janelas de vidro para ver a area de trabalho, como o Peek do Windows 7. `barra` continua aparecendo.
pub fn espiar_desktop(sim: bool, barra: HWND) -> bool {
    type F = unsafe extern "system" fn(BOOL, HWND, HWND, u32, *const c_void) -> windows::core::HRESULT;
    unsafe { let Some(f) = LoadLibraryW(w!("dwmapi.dll")).ok().and_then(|m| GetProcAddress(m, PCSTR(113 as *const u8))) else { return false }; let f: F = std::mem::transmute(f); f(sim.into(), barra, barra, 1, std::ptr::null()).is_ok() }
}
/// A janela nao vira vidro quando alguem espia a area de trabalho.
pub fn fora_da_espiada(w: HWND) { let sim = TRUE; unsafe { let _ = DwmSetWindowAttribute(w, DWMWA_EXCLUDED_FROM_PEEK, &sim as *const _ as *const c_void, 4); } }

/// Junta caminhos em uma linha de comando; barra no fim precisa ser dobrada antes da aspa.
pub fn aspas(arqs: &[String]) -> String { arqs.iter().map(|a| if a.ends_with('\\') { format!("\"{a}\\\"") } else { format!("\"{a}\"") }).collect::<Vec<_>>().join(" ") }

/// Abre em outra linha de execucao, para a animacao nao travar.
pub fn abrir(alvo: String, arqs: Vec<String>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); let args = HSTRING::from(aspas(&arqs));
        ShellExecuteW(None, PCWSTR::null(), &HSTRING::from(alvo), if arqs.is_empty() { PCWSTR::null() } else { PCWSTR(args.as_ptr()) }, PCWSTR::null(), SW_SHOWNORMAL);
        CoUninitialize();
    })
}

pub fn abrir_como_admin(alvo: String) { std::thread::spawn(move || unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); ShellExecuteW(None, w!("runas"), &HSTRING::from(alvo), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL); CoUninitialize(); }); }

/// "Finalizar tarefa": encerra os programas donos das janelas, sem salvar nada.
pub fn finalizar(js: &[isize]) {
    let recusou = |p: u32| for j in js { unsafe { let mut q = 0; GetWindowThreadProcessId(h(*j), Some(&mut q)); if p == q { fechar(h(*j)) } } };
    let mut pids: Vec<u32> = js.iter().map(|j| unsafe { let mut p = 0; GetWindowThreadProcessId(h(*j), Some(&mut p)); p }).filter(|p| *p != 0 && *p != unsafe { GetCurrentProcessId() }).collect(); pids.sort(); pids.dedup();
    for p in pids { unsafe { if let Ok(x) = OpenProcess(PROCESS_TERMINATE, false, p) { let _ = TerminateProcess(x, 1); let _ = CloseHandle(x); } else { recusou(p) } } }
}

/// Memoria de imagem que o Windows exibe direto, com transparencia.
pub struct Superficie { pub dc: HDC, bmp: HBITMAP, velho: HGDIOBJ, pub w: i32, pub a: i32, bits: *mut u8 }
impl Superficie {
    pub fn nova(w: i32, a: i32) -> windows::core::Result<Self> {
        unsafe {
            let dc = CreateCompatibleDC(None); let mut bits = std::ptr::null_mut();
            let bmp = CreateDIBSection(Some(dc), &cabecalho(w, a), DIB_RGB_COLORS, &mut bits, None, 0)?; let velho = SelectObject(dc, bmp.into());
            Ok(Superficie { dc, bmp, velho, w, a, bits: bits as *mut u8 })
        }
    }
    pub fn pixels(&self) -> &[u8] { unsafe { let _ = GdiFlush(); std::slice::from_raw_parts(self.bits, (self.w * self.a * 4) as usize) } }
    /// `faixa` e o pedaco que mudou, para o Windows nao recompor a barra inteira.
    pub fn mostrar(&self, w: HWND, x: i32, y: i32, faixa: Option<(i32, i32)>) {
        let b = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
        let (p, t, z) = (POINT { x, y }, SIZE { cx: self.w, cy: self.a }, POINT::default()); let r = faixa.map(|(a, b)| RECT { left: a, top: 0, right: b, bottom: self.a });
        unsafe { let _ = UpdateLayeredWindowIndirect(w, &UPDATELAYEREDWINDOWINFO { cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32, pptDst: &p, psize: &t, hdcSrc: self.dc, pptSrc: &z, pblend: &b, dwFlags: ULW_ALPHA, prcDirty: r.as_ref().map_or(std::ptr::null(), |r| r), ..Default::default() }); }
    }
}
impl Drop for Superficie { fn drop(&mut self) { unsafe { SelectObject(self.dc, self.velho); let _ = DeleteObject(self.bmp.into()); let _ = DeleteDC(self.dc); } } }


#[cfg(test)]
mod testes {
    use super::*;
    /// Minimizar e voltar nao pode mudar o tamanho da janela.
    #[test] fn volta_maximizada() { unsafe {
        let (tx, rx) = std::sync::mpsc::channel(); std::thread::spawn(move || { let j = CreateWindowExW(WS_EX_NOACTIVATE, w!("STATIC"), w!("teste"), WS_OVERLAPPEDWINDOW, 50, 50, 300, 200, None, None, None, None).unwrap(); tx.send(j.0 as isize).unwrap(); let mut m = MSG::default(); while GetMessageW(&mut m, None, 0, 0).as_bool() { DispatchMessageW(&m); } });
        let j = h(rx.recv().unwrap()); let pausa = || std::thread::sleep(std::time::Duration::from_millis(250));
        for (abre, cheia) in [(SW_SHOWMAXIMIZED, true), (SW_SHOWNORMAL, false)] { let _ = ShowWindowAsync(j, abre); pausa(); for _ in 0..2 { minimizar(j); pausa(); assert!(IsIconic(j).as_bool()); ativar(j); pausa(); assert!(!IsIconic(j).as_bool() && IsZoomed(j).as_bool() == cheia, "cheia {cheia}"); } }
        let _ = PostMessageW(Some(j), WM_CLOSE, WPARAM(0), LPARAM(0));
    } }
    #[test] fn borda_transparente_nao_fica_branca() { let mut a = [255, 255, 255, 0, 200, 100, 50, 255]; super::premultiplicar(&mut a); assert_eq!(a, [0, 0, 0, 0, 200, 100, 50, 255]); let mut b = [10, 10, 10, 20]; super::premultiplicar(&mut b); assert_eq!(b, [10, 10, 10, 20]); }
    #[test] fn linha_de_comando() { assert_eq!(super::aspas(&["C:\\a b.txt".into(), "D:\\".into()]), "\"C:\\a b.txt\" \"D:\\\\\""); }
}
