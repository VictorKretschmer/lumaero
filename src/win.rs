//! Conversa com o Windows: janelas, icones, vidro, abrir programas.
use std::{ffi::c_void, path::Path};
use windows::{
    core::{w, BOOL, HSTRING, PCSTR, PCWSTR, PWSTR},
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*, Imaging::*},
        Storage::EnhancedStorage::{PKEY_AppUserModel_ID, PKEY_Link_TargetParsingPath},
        System::{Com::{StructuredStorage::*, *}, LibraryLoader::*, Threading::*},
        UI::{Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK}, Input::KeyboardAndMouse::*, Shell::{PropertiesSystem::*, *}, WindowsAndMessaging::*},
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
        if pid != GetCurrentProcessId() || classe(w) == "LumaeroAjustes" { v.push(w.0 as isize); }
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
        reduzir(&f, &f.CreateDecoderFromFilename(&HSTRING::from(arq), None, GENERIC_READ, WICDecodeMetadataCacheOnLoad)?, lado, pronta)
    }
}
/// O mesmo, para uma imagem que ja esta na memoria.
pub fn imagem_da_memoria(b: &[u8], lado: f32) -> windows::core::Result<(Vec<u8>, u32, u32)> {
    unsafe { let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?; let s = f.CreateStream()?; s.InitializeFromMemory(b)?; reduzir(&f, &f.CreateDecoderFromStream(&s, std::ptr::null(), WICDecodeMetadataCacheOnLoad)?, lado, true) }
}
fn reduzir(f: &IWICImagingFactory, d: &IWICBitmapDecoder, lado: f32, pronta: bool) -> windows::core::Result<(Vec<u8>, u32, u32)> {
    unsafe {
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
/// Barra, menus e vidros. A janela Personalizar nao conta: ela se comporta como a de um programa.
pub fn nossa(w: HWND) -> bool { daqui(w) && classe(w) != "LumaeroAjustes" }
fn daqui(w: HWND) -> bool { let mut p = 0; unsafe { GetWindowThreadProcessId(w, Some(&mut p)); p == GetCurrentProcessId() } }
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
struct Batida { w: isize, id: usize, cada: u32, falta: u32, posta: Option<std::time::Instant> }
static BATIDAS: (std::sync::Mutex<Vec<Batida>>, std::sync::Condvar) = (std::sync::Mutex::new(vec![]), std::sync::Condvar::new());
/// Liga o relogio `id` de `w` (chega como WM_TIMER). Os rapidos batem junto com o monitor, todos no mesmo instante; os outros sao os comuns do Windows.
/// O relogio comum anda de 15 em 15 ms e o monitor de 16,7 em 16,7: de tempos em tempos um quadro se perdia.
pub fn relogio(w: HWND, id: usize, ms: u32) {
    if ms > 70 { parar(w, id); unsafe { SetTimer(Some(w), id, ms, None); } return; } if w.is_invalid() { return; } unsafe { let _ = KillTimer(Some(w), id); }
    static LINHA: std::sync::Once = std::sync::Once::new(); LINHA.call_once(|| { let _ = std::thread::Builder::new().stack_size(64 * 1024).spawn(bater); });
    let (cada, w) = (((ms as f32 / 16.67).round() as u32).max(1), w.0 as isize); let mut v = BATIDAS.0.lock().unwrap(); match v.iter_mut().find(|b| (b.w, b.id) == (w, id)) { Some(b) => { b.cada = cada; b.falta = b.falta.min(cada) } None => { v.push(Batida { w, id, cada, falta: cada, posta: None }); BATIDAS.1.notify_one() } }
}
pub fn parar(w: HWND, id: usize) { let w1 = w.0 as isize; BATIDAS.0.lock().unwrap().retain(|b| (b.w, b.id) != (w1, id)); unsafe { let _ = KillTimer(Some(w), id); } }
fn bater() {
    unsafe { use windows::Win32::System::Threading::*; let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL); }
    loop {
        drop(BATIDAS.1.wait_while(BATIDAS.0.lock().unwrap(), |v| v.is_empty()).unwrap()); let i = std::time::Instant::now();
        // com o monitor apagado a espera volta na hora
        if unsafe { DwmFlush() }.is_err() || i.elapsed().as_millis() < 2 { std::thread::sleep(std::time::Duration::from_millis(10)) }
        // quem ainda nao atendeu a batida passada nao recebe outra; 60 ms e a folga para quando outro laco (arrastar um arquivo) atende no lugar do nosso
        BATIDAS.0.lock().unwrap().retain_mut(|b| { b.falta = b.falta.saturating_sub(1); if b.falta > 0 || b.posta.is_some_and(|t| t.elapsed().as_millis() < 60) { return true; } b.falta = b.cada; b.posta = Some(std::time::Instant::now()); unsafe { PostMessageW(Some(h(b.w)), WM_TIMER, WPARAM(b.id), LPARAM(0)) }.is_ok() });
    }
}
/// Entrega a mensagem e avisa o compasso que o quadro foi feito.
pub fn despachar(m: &MSG) { unsafe { DispatchMessageW(m); } if m.message == WM_TIMER { let k = (m.hwnd.0 as isize, m.wParam.0); if let Some(b) = BATIDAS.0.lock().unwrap().iter_mut().find(|b| (b.w, b.id) == k) { b.posta = None } } }
/// Poe `w` logo atras de `q`, sem levar junto a janela dona.
#[cfg(test)] pub fn sumida(w: HWND) -> bool { let mut c = 0u32; unsafe { let _ = windows::Win32::Graphics::Dwm::DwmGetWindowAttribute(w, windows::Win32::Graphics::Dwm::DWMWA_CLOAKED, &mut c as *mut _ as *mut _, 4); } c != 0 }
pub fn atras_de(w: HWND, q: HWND) { unsafe { let _ = SetWindowPos(w, Some(q), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER); } }
/// Uma janela, vista de cima para baixo. `comum`: maximizada com barra de titulo ou moldura, que nunca e tela cheia.
#[derive(Clone, Copy)]
struct Camada { w: isize, r: RECT, comum: bool, topo: bool, /// Janela principal de quem abriu esta; `some`: transparente de tudo.
    raiz: isize, some: bool }
/// Barra de titulo inteira ou borda de esticar. O Minecraft em tela cheia continua "maximizado", mas so com um resto da moldura.
fn moldura_comum(estilo: u32) -> bool { estilo & WS_CAPTION.0 == WS_CAPTION.0 || estilo & WS_THICKFRAME.0 != 0 }
/// Cobre o monitor inteiro apesar do espaco guardado para a barra: nenhuma janela so maximizada faz isso.
/// Sem espaco guardado, a maximizada passa uns pixels da borda e a tela cheia fica no tamanho exato.
fn passou_da_area(r: &RECT, (m, livre): &(RECT, RECT)) -> bool { r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom && (*r == *m || (livre.top - m.top > 12 || m.bottom - livre.bottom > 12) && (r.bottom >= livre.bottom + 12 || r.top <= livre.top - 12)) }
/// Como a barra do Windows: some so no monitor onde a tela cheia esta por cima, e continua assim quando a pessoa usa o outro monitor.
/// `jogos` guarda quem ja tomou a tela estando em uso; assim, camadas invisiveis de outros programas nao contam.
fn cheia_em(v: &[Camada], frente: isize, m: &RECT, jogos: &mut std::collections::HashSet<isize>) -> bool {
    let cobre = |j: &Camada| !j.comum && j.r.left <= m.left && j.r.top <= m.top && j.r.right >= m.right && j.r.bottom >= m.bottom;
    // em uso e cobrindo tudo: nada que outro programa ponha por cima traz a barra de volta
    if let Some(j) = v.iter().find(|j| j.w == frente && cobre(j)) { jogos.insert(j.w); return true; }
    for j in v {
        let r = &j.r; let mini = j.r.right - j.r.left < 160 || j.r.bottom - j.r.top < 90; if j.some || (mini && j.w != frente) || (j.raiz != j.w && jogos.contains(&j.raiz)) { continue; } // sobras de overlay e avisos do proprio jogo
        if !j.comum && r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom { if jogos.contains(&j.w) { return true; } continue; }
        let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2); if x < m.left || x >= m.right || y < m.top || y >= m.bottom || (j.topo && j.w != frente) { continue; } return false;
    }
    false
}
/// A janela principal de quem abriu esta. GetAncestor so segue a dona das janelas do tipo popup.
fn dona(w: HWND) -> isize { let mut q = w; for _ in 0..16 { match unsafe { GetWindow(q, GW_OWNER) } { Ok(o) if !o.is_invalid() => q = o, _ => break } } q.0 as isize }
/// Janela em camadas com transparencia (quase) total.
pub fn apagada(w: HWND) -> bool { unsafe { let (mut a, mut f) = (255u8, LAYERED_WINDOW_ATTRIBUTES_FLAGS(0)); GetWindowLongPtrW(w, GWL_EXSTYLE) as u32 & WS_EX_LAYERED.0 != 0 && GetLayeredWindowAttributes(w, None, Some(&mut a), Some(&mut f)).is_ok() && f.contains(LWA_ALPHA) && a < 8 } }
type Marca = (isize, [i32; 4], bool);
thread_local! { static CHEIAS: std::cell::RefCell<(std::collections::HashSet<isize>, Option<(Marca, Vec<RECT>)>, Vec<bool>)> = Default::default(); }
/// Em quais monitores algo esta em tela cheia. Sem `sempre`, so olha de novo quando a janela da frente mudou.
pub fn telas_cheias(mons: &[RECT], sempre: bool) -> Vec<bool> {
    let marca = (marca_da_frente(), mons.to_vec());
    CHEIAS.with_borrow_mut(|(jogos, antes, foi)| {
        if !sempre && antes.as_ref() == Some(&marca) { return foi.clone(); }
        let camada = |w: isize| unsafe { let q = h(w); let mut r = RECT::default(); if IsIconic(q).as_bool() || GetWindowRect(q, &mut r).is_err() { return None; } Some(Camada { w, r, comum: IsZoomed(q).as_bool() && moldura_comum(GetWindowLongPtrW(q, GWL_STYLE) as u32) && !passou_da_area(&r, &monitor_de(&r)), topo: GetWindowLongPtrW(q, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0, raiz: dona(q), some: apagada(q) }) };
        let f = marca.0 .0; let q = h(f); let nossa = f != 0 && nossa(q); let mut l = janelas_da_frente(); if f != 0 && !l.contains(&f) && unsafe { IsWindowVisible(q).as_bool() } && (nossa || !(e_desktop(q) || classe(q) == "Shell_TrayWnd")) { l.insert(0, f) }
        // o que e nosso (menu Iniciar, Personalizar) nunca conta como tela cheia
        let v: Vec<Camada> = l.into_iter().filter_map(camada).map(|mut c| { if nossa && c.w == f { c.comum = true } c }).filter(|c| c.r.right > c.r.left).collect();
        jogos.retain(|j| v.iter().any(|c| c.w == *j) || unsafe { IsWindow(Some(h(*j))).as_bool() }); *foi = mons.iter().map(|m| cheia_em(&v, f, m, jogos)).collect(); *antes = Some(marca); foi.clone()
    })
}

/// Ha alguma janela encostada na barra deste monitor (maximizada, dividindo a tela ou arrastada ate la)? `chao` e o fim da area livre.
/// Alguma janela ocupa o meio da borda de cima do monitor?
pub fn no_alto(m: &RECT) -> bool {
    let x = (m.left + m.right) / 2; janelas().into_iter().map(h).any(|w| unsafe { let mut r = RECT::default(); !IsIconic(w).as_bool() && DwmGetWindowAttribute(w, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as *mut c_void, size_of::<RECT>() as u32).is_ok() && r.left < x && r.right > x && r.top < m.top + 26 && r.bottom > m.top + 60 })
}
/// Nenhuma janela aberta (fora as minimizadas) neste monitor.
pub fn vazio(m: &RECT) -> bool { !janelas().into_iter().map(h).any(|w| unsafe { let mut r = RECT::default(); !IsIconic(w).as_bool() && GetWindowRect(w, &mut r).is_ok() && { let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2); x >= m.left && x < m.right && y >= m.top && y < m.bottom } }) }
/// Maximizado, o Explorador diz que comeca uns pixels acima do que se ve: so conta quem entra alem da metade da barra.
/// A janela em uso ocupa a largura do monitor e passa por baixo da barra de menus (`base`)? O titulo dela ficaria coberto.
pub fn sob_o_topo(m: &RECT, base: i32) -> bool { unsafe { let w = GetForegroundWindow(); if w.is_invalid() || nossa(w) || e_desktop(w) || classe(w) == "Shell_TrayWnd" || IsIconic(w).as_bool() { return false; } let mut r = RECT::default(); DwmGetWindowAttribute(w, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as *mut c_void, size_of::<RECT>() as u32).is_ok() && coberta(&r, m, base) } }
fn coberta(r: &RECT, m: &RECT, base: i32) -> bool { r.left <= m.left + 2 && r.right >= m.right - 2 && r.top < m.top + (base - m.top) / 2 && r.top >= m.top - 12 && r.bottom > m.top + (m.bottom - m.top) / 2 }
#[cfg(test)] #[test] fn titulo_coberto() { let m = RECT { left: 0, top: 0, right: 1920, bottom: 1080 }; let r = |t, b| RECT { left: 0, top: t, right: 1920, bottom: b }; assert!(!coberta(&r(20, 1021), &m, 28), "Explorador maximizado"); assert!(coberta(&r(-8, 1080), &m, 28) && coberta(&r(0, 1080), &m, 28) && !coberta(&r(28, 1080), &m, 28) && !coberta(&RECT { left: 300, ..r(0, 900) }, &m, 28)) }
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
pub fn barras_do_windows() -> Vec<HWND> {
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
/// O Windows mostra a barra dele quando quer; aqui ela some no mesmo instante, sem esperar a proxima conferida.
/// Totalmente transparente: mesmo que o Explorador a mostre por um instante, nada aparece na tela.
fn apagar(w: HWND, sim: bool) { unsafe { let ex = GetWindowLongPtrW(w, GWL_EXSTYLE); let ja = ex & WS_EX_LAYERED.0 as isize != 0; if sim && apagada(w) || !sim && !ja { return; } if !ja { SetWindowLongPtrW(w, GWL_EXSTYLE, ex | WS_EX_LAYERED.0 as isize); } let _ = SetLayeredWindowAttributes(w, COLORREF(0), if sim { 0 } else { 255 }, LWA_ALPHA); } }
unsafe extern "system" fn barra_apareceu(_: HWINEVENTHOOK, _: u32, w: HWND, o: i32, _: i32, _: u32, _: u32) { if o == 0 && ESCONDIDAS.get() && matches!(classe(w).as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") { let _ = ShowWindow(w, SW_HIDE); } }
thread_local! { static ESCONDIDAS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; static OLHO: std::cell::Cell<(u32, HWINEVENTHOOK)> = const { std::cell::Cell::new((0, HWINEVENTHOOK(std::ptr::null_mut()))) }; }
/// Olha so as janelas do Explorador que e dono da barra; se ele reiniciar, passa para o novo.
fn olhar_barras(b: &[HWND]) { unsafe {
    let mut pid = 0; if let Some(w) = b.first() { GetWindowThreadProcessId(*w, Some(&mut pid)); } let (antes, g) = OLHO.get(); if pid == 0 || pid == antes { return; } if !g.is_invalid() { let _ = UnhookWinEvent(g); }
    OLHO.set((pid, SetWinEventHook(EVENT_OBJECT_SHOW, EVENT_OBJECT_SHOW, None, Some(barra_apareceu), pid, 0, WINEVENT_OUTOFCONTEXT)));
} }
pub fn esconder_barra_do_windows() { ESCONDIDAS.set(true); olhar_barras(&barras_lembradas()); if estado_da_barra() == 0 { definir_estado(1) } for b in barras_lembradas() { apagar(b, true); unsafe { if IsWindowVisible(b).as_bool() { let _ = ShowWindow(b, SW_HIDE); } } } }
pub fn devolver_barra_do_windows(estado: isize) { ESCONDIDAS.set(false); definir_estado(estado); for b in barras_do_windows() { apagar(b, false); unsafe { let _ = ShowWindow(b, SW_SHOWNA); } } }

/// Reserva a faixa de baixo, para janelas maximizadas pararem em cima da barra.
pub fn reservar(w: HWND, r: RECT) { reservar_em(w, r, ABE_BOTTOM) }
pub fn reservar_em(w: HWND, r: RECT, lado: u32) { crate::bandeja::com_a_do_windows(|| unsafe { let mut d = appbar(w); d.uCallbackMessage = WM_APP; SHAppBarMessage(ABM_NEW, &mut d); d.uEdge = lado; d.rc = r; SHAppBarMessage(ABM_SETPOS, &mut d); }) }
pub fn liberar(w: HWND) { crate::bandeja::com_a_do_windows(|| unsafe { SHAppBarMessage(ABM_REMOVE, &mut appbar(w)); }) }
/// Troca o desenho do mouse.
pub fn ponteiro(c: windows::core::PCWSTR) { unsafe { if let Ok(c) = LoadCursorW(None, c) { SetCursor(Some(c)); } } }
pub fn por_cima(w: HWND) { unsafe { let _ = SetWindowPos(w, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } }

/// Segunda copia do programa, que so espera: se a barra cair, a do Windows volta sozinha.
pub fn criar_vigia(estado: isize) { if let Ok(e) = std::env::current_exe() { let _ = std::process::Command::new(e).args(["--vigia", &std::process::id().to_string(), &estado.to_string()]).spawn(); } }
pub fn vigiar(pid: u32, estado: isize) { unsafe { if let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) { WaitForSingleObject(p, INFINITE); let _ = CloseHandle(p); } crate::original::socorrer(); devolver_barra_do_windows(estado) } }
/// A janela em uso, ou 0. Alguns programas (Epic Games) minimizam e continuam sendo a janela da frente do Windows:
/// minimizada nao esta em uso, senao o clique na barra mandaria minimizar de novo em vez de abrir.
/// Uma janelinha do app (salvar, avisos) conta como a janela dona dela.
pub fn em_uso() -> isize { unsafe { let w = GetForegroundWindow(); let dona = if w.is_invalid() || GetWindowLongPtrW(w, GWL_EXSTYLE) as u32 & WS_EX_APPWINDOW.0 != 0 { w } else { GetAncestor(w, GA_ROOTOWNER) }; let w = if !dona.is_invalid() && IsWindowVisible(dona).as_bool() { dona } else { w }; usada_de(w.0 as isize, IsIconic(w).as_bool()) } }
fn usada_de(frente: isize, minimizada: bool) -> isize { if minimizada { 0 } else { frente } }
/// Traz a janela de volta como estava. Restaurar duas vezes tiraria do maximizado, entao espera a primeira valer.
pub fn ativar(w: HWND) { unsafe {
    // na nossa propria janela o pedido vale na hora; esperar por ele travaria a barra
    if daqui(w) { let _ = ShowWindow(w, if IsIconic(w).as_bool() { SW_RESTORE } else { SW_SHOW }); let _ = SetForegroundWindow(w); return; }
    if IsIconic(w).as_bool() {
        let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() }; let cheia = GetWindowPlacement(w, &mut p).is_ok() && p.flags.contains(WPF_RESTORETOMAXIMIZED); if !ShowWindowAsync(w, if cheia { SW_SHOWMAXIMIZED } else { SW_RESTORE }).as_bool() { comando(w, SC_RESTORE) }
        for _ in 0..40 { if !IsIconic(w).as_bool() { break } std::thread::sleep(std::time::Duration::from_millis(5)) } if IsIconic(w).as_bool() { return; }
    }
    // com um aviso aberto, quem recebe o teclado e ele; a janela dona esta travada
    let p = GetLastActivePopup(w); let w = if !p.is_invalid() && p != w && IsWindowVisible(p).as_bool() { p } else { w };
    if !SetForegroundWindow(w).as_bool() || GetForegroundWindow() != w { SwitchToThisWindow(w, true); }
} }
/// Programas de administrador (Gerenciador de Tarefas) recusam os pedidos comuns, mas aceitam os comandos do menu da janela.
/// A janela cujo botao de minimizar esta debaixo do mouse. Programas que desenham os proprios botoes nem sempre dizem qual e; neles vale o lugar de costume.
pub fn no_minimizar() -> Option<isize> { unsafe {
    let mut p = POINT::default(); GetCursorPos(&mut p).ok()?; let w = GetAncestor(WindowFromPoint(p), GA_ROOT); let r = lugar_real(w)?; if !canto_dos_botoes(p, r) || daqui(w) { return None; }
    let mut q = 0usize; if SendMessageTimeoutW(w, WM_NCHITTEST, WPARAM(0), LPARAM(((p.y & 0xffff) << 16 | (p.x & 0xffff)) as isize), SMTO_ABORTIFHUNG, 30, Some(&mut q)).0 == 0 { return None; }
    let sim = match q as u32 { HTMINBUTTON => true, HTCLOSE | HTMAXBUTTON => false, _ => p.x < r.right - 75 && GetWindowLongPtrW(w, GWL_STYLE) as u32 & WS_MINIMIZEBOX.0 != 0 }; sim.then_some(w.0 as isize)
} }
#[cfg(test)] #[test] fn so_olha_o_canto_dos_botoes() { let r = RECT { left: 100, top: 50, right: 900, bottom: 600 }; let f = |x, y| canto_dos_botoes(POINT { x, y }, r); assert!(f(760, 60) && f(899, 50) && !f(700, 60) && !f(760, 95) && !f(900, 60)); assert!(canto_dos_botoes(POINT { x: 1790, y: 10 }, RECT { left: -8, top: -8, right: 1928, bottom: 1000 })); }
fn canto_dos_botoes(p: POINT, r: RECT) -> bool { p.y >= r.top && p.y < r.top + 40 && p.x < r.right && p.x > r.right - 160 }
pub fn comando(w: HWND, c: u32) { unsafe { let _ = PostMessageW(Some(w), WM_SYSCOMMAND, WPARAM(c as usize), LPARAM(0)); } }
pub fn minimizar(w: HWND) { unsafe { if daqui(w) { let _ = ShowWindow(w, SW_MINIMIZE); } else if !ShowWindowAsync(w, SW_MINIMIZE).as_bool() { comando(w, SC_MINIMIZE) } } }
/// Pede para fechar. Se o programa perguntar algo (salvar?), a pergunta vem para a frente em vez de ficar escondida.
pub fn fechar(w: HWND) {
    unsafe { if PostMessageW(Some(w), WM_CLOSE, WPARAM(0), LPARAM(0)).is_err() { comando(w, SC_CLOSE) } } if daqui(w) { return; }
    let j = w.0 as isize; std::thread::spawn(move || { let w = h(j); for i in 0..20 { std::thread::sleep(std::time::Duration::from_millis(80)); unsafe {
        if !IsWindow(Some(w)).as_bool() || !IsWindowVisible(w).as_bool() { return; } let p = GetLastActivePopup(w); let pergunta = !windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(w).as_bool() || p != w && IsWindowVisible(p).as_bool();
        if i > 1 && pergunta { if GetForegroundWindow() != p { ativar(w) } return; }
    } } });
}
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

/// O arquivo de verdade de um programa do menu, se houver: os da loja nao tem um que se possa abrir.
pub fn arquivo_de(alvo: &str) -> Option<String> {
    let existe = |s: &String| std::path::Path::new(s).is_absolute() && std::path::Path::new(s).exists(); let i: Option<IShellItem2> = unsafe { SHCreateItemFromParsingName(&HSTRING::from(alvo), None::<&IBindCtx>).ok() };
    i.and_then(|i| unsafe { let p = i.GetString(&PKEY_Link_TargetParsingPath).ok()?; let s = p.to_string().ok(); CoTaskMemFree(Some(p.0 as *const c_void)); s }).filter(existe).or_else(|| Some(alvo.to_string()).filter(existe))
}
/// A janela Propriedades do Windows.
pub fn propriedades(arq: &str) { unsafe { let _ = SHObjectProperties(None, SHOP_FILEPATH, &HSTRING::from(arq), PCWSTR::null()); } }
pub fn abrir_como_admin(alvo: String) { std::thread::spawn(move || unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); ShellExecuteW(None, w!("runas"), &HSTRING::from(alvo), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL); CoUninitialize(); }); }

/// "Finalizar tarefa": encerra os programas donos das janelas, sem salvar nada.
pub fn finalizar(js: &[isize]) {
    let recusou = |p: u32| for j in js { unsafe { let mut q = 0; GetWindowThreadProcessId(h(*j), Some(&mut q)); if p == q { fechar(h(*j)) } } };
    let mut pids: Vec<u32> = js.iter().map(|j| unsafe { let mut p = 0; GetWindowThreadProcessId(h(*j), Some(&mut p)); p }).filter(|p| *p != 0 && *p != unsafe { GetCurrentProcessId() }).collect(); pids.sort(); pids.dedup();
    for p in pids { unsafe { if let Ok(x) = OpenProcess(PROCESS_TERMINATE, false, p) { let _ = TerminateProcess(x, 1); let _ = CloseHandle(x); } else { recusou(p) } } }
}

/// Muda so a transparencia da janela; a imagem que ela mostra continua a mesma.
#[cfg(test)] pub fn so_alfa(w: HWND, alfa: u8) { let b = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: alfa, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() }; unsafe { let _ = UpdateLayeredWindow(w, None, None, None, None, None, COLORREF(0), Some(&b), ULW_ALPHA); } }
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
    pub fn pixels_mut(&mut self) -> &mut [u8] { unsafe { let _ = GdiFlush(); std::slice::from_raw_parts_mut(self.bits, (self.w * self.a * 4) as usize) } }
    /// Recebe a mesma imagem de outra folha do mesmo tamanho.
    pub fn copiar(&self, o: &Superficie) { if (self.w, self.a) == (o.w, o.a) { let de = o.pixels(); unsafe { std::ptr::copy_nonoverlapping(de.as_ptr(), self.bits, de.len()) } } }
    /// Recebe um pedaco de outra imagem, com `passo` bytes por linha.
    pub unsafe fn receber(&self, de: *const u8, passo: usize, (x0, x1): (i32, i32), (y0, y1): (i32, i32)) { let _ = GdiFlush(); let (l, n) = (self.w as usize * 4, (x1 - x0) as usize * 4); for y in 0..(y1 - y0) as usize { std::ptr::copy_nonoverlapping(de.add(y * passo), self.bits.add((y + y0 as usize) * l + x0 as usize * 4), n) } }
    /// `faixa` e o pedaco que mudou, para o Windows nao recompor a barra inteira.
    pub fn mostrar(&self, w: HWND, x: i32, y: i32, faixa: Option<(i32, i32)>) { self.exibir(w, x, y, faixa, 255) }
    pub fn mostrar_com(&self, w: HWND, x: i32, y: i32, alfa: u8) { self.exibir(w, x, y, None, alfa) }
    fn exibir(&self, w: HWND, x: i32, y: i32, faixa: Option<(i32, i32)>, alfa: u8) {
        let b = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: alfa, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
        let (p, t, z) = (POINT { x, y }, SIZE { cx: self.w, cy: self.a }, POINT::default()); let r = faixa.map(|(a, b)| RECT { left: a, top: 0, right: b, bottom: self.a });
        unsafe { let _ = UpdateLayeredWindowIndirect(w, &UPDATELAYEREDWINDOWINFO { cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32, pptDst: &p, psize: &t, hdcSrc: self.dc, pptSrc: &z, pblend: &b, dwFlags: ULW_ALPHA, prcDirty: r.as_ref().map_or(std::ptr::null(), |r| r), ..Default::default() }); }
    }
}
impl Drop for Superficie { fn drop(&mut self) { unsafe { SelectObject(self.dc, self.velho); let _ = DeleteObject(self.bmp.into()); let _ = DeleteDC(self.dc); } } }


#[cfg(test)]
mod testes {
    /// Medidas tiradas do Minecraft em tela cheia e de janelas maximizadas de verdade, com a barra do Mac.
    #[test] fn minimizada_nao_esta_em_uso() { assert_eq!((usada_de(7, true), usada_de(7, false), usada_de(0, false)), (0, 7, 0)); }
    #[test] fn jogo_maximizado_e_tela_cheia() {
        let q = |l, t, r, b| RECT { left: l, top: t, right: r, bottom: b }; let m = (q(0, 0, 1920, 1080), q(0, 28, 1920, 1021)); assert!(!moldura_comum(0x154B0000)); for e in [0x17CF0000u32, 0x15C70000, 0x14CF0000] { assert!(moldura_comum(e), "{e:x}") }
        assert!(passou_da_area(&q(-3, -3, 1923, 1083), &m)); assert!(!passou_da_area(&q(-8, 20, 1928, 1029), &m)); let baixo = (m.0, m.0); assert!(!passou_da_area(&q(-8, -8, 1928, 1088), &baixo)); assert!(passou_da_area(&q(0, 0, 1920, 1080), &baixo)); let so_baixo = (m.0, q(0, 0, 1920, 1048)); assert!(!passou_da_area(&q(-8, -8, 1928, 1056), &so_baixo)); assert!(passou_da_area(&q(0, 0, 1920, 1080), &so_baixo))
    }
    #[test] fn tela_cheia_como_no_windows() {
        let (a, b) = (RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, RECT { left: 1920, top: 195, right: 3286, bottom: 963 }); let j = |w, r: RECT, comum, topo| Camada { w, r, comum, topo, raiz: w, some: false }; let mut g = Default::default();
        let jogo = j(1, a, false, false); let nav = j(2, RECT { left: 2000, top: 300, right: 2800, bottom: 800 }, false, false); let solta = j(3, RECT { left: 100, top: 100, right: 900, bottom: 700 }, false, false); let camada = j(9, a, false, true); let mini = j(8, RECT { left: 1500, top: 800, right: 1900, bottom: 1000 }, false, true); let maxi = j(4, RECT { left: -8, top: -8, right: 1928, bottom: 1088 }, true, false);
        // camada invisivel por cima nunca esconde; jogo em uso esconde so no monitor dele
        assert!(!cheia_em(&[camada, solta], 3, &a, &mut g)); assert!(cheia_em(&[camada, jogo, nav], 1, &a, &mut g)); assert!(!cheia_em(&[camada, jogo, nav], 1, &b, &mut g));
        // usando o outro monitor, com um video pequeno por cima do jogo, continua escondida
        assert!(cheia_em(&[mini, nav, jogo], 2, &a, &mut g)); assert!(!cheia_em(&[mini, nav, jogo], 2, &b, &mut g));
        // outra janela por cima do jogo, ou uma so maximizada: a barra volta
        assert!(!cheia_em(&[solta, jogo], 3, &a, &mut g)); assert!(!cheia_em(&[maxi, jogo], 4, &a, &mut g)); assert!(!cheia_em(&[], 0, &a, &mut g));
        // jogo em uso: nada por cima dele traz a barra; nem um aviso do proprio jogo, uma janela apagada ou uma sobra pequena
        assert!(cheia_em(&[solta, jogo], 1, &a, &mut g)); let aviso = Camada { raiz: 1, ..solta }; assert!(cheia_em(&[aviso, jogo], 3, &a, &mut g)); assert!(!cheia_em(&[aviso, jogo], 3, &b, &mut g));
        assert!(cheia_em(&[Camada { some: true, ..solta }, jogo], 2, &a, &mut g)); let sobra = j(7, RECT { left: 900, top: 500, right: 960, bottom: 540 }, false, false); assert!(cheia_em(&[nav, sobra, jogo], 2, &a, &mut g)); assert!(!cheia_em(&[solta, sobra, jogo], 2, &a, &mut g));
        // o aviso de um programa que nao esta em tela cheia nao conta
        assert!(!cheia_em(&[Camada { raiz: 4, ..solta }, maxi], 3, &a, &mut g));
    }
    use super::*;
    /// Minimizar e voltar nao pode mudar o tamanho da janela.
    #[test] fn volta_maximizada() { unsafe {
        let (tx, rx) = std::sync::mpsc::channel(); std::thread::spawn(move || { let j = CreateWindowExW(WS_EX_NOACTIVATE, w!("STATIC"), w!("teste"), WS_OVERLAPPEDWINDOW, 2100, 300, 300, 200, None, None, None, None).unwrap(); tx.send(j.0 as isize).unwrap(); let mut m = MSG::default(); while GetMessageW(&mut m, None, 0, 0).as_bool() { DispatchMessageW(&m); } });
        let j = h(rx.recv().unwrap()); let pausa = || std::thread::sleep(std::time::Duration::from_millis(250));
        for (abre, cheia) in [(SW_SHOWMAXIMIZED, true), (SW_SHOWNORMAL, false)] { let _ = ShowWindowAsync(j, abre); pausa(); for _ in 0..2 { minimizar(j); pausa(); assert!(IsIconic(j).as_bool()); ativar(j); pausa(); assert!(!IsIconic(j).as_bool() && IsZoomed(j).as_bool() == cheia, "cheia {cheia}"); } }
        let _ = PostMessageW(Some(j), WM_CLOSE, WPARAM(0), LPARAM(0));
    } }
    #[test] fn borda_transparente_nao_fica_branca() { let mut a = [255, 255, 255, 0, 200, 100, 50, 255]; super::premultiplicar(&mut a); assert_eq!(a, [0, 0, 0, 0, 200, 100, 50, 255]); let mut b = [10, 10, 10, 20]; super::premultiplicar(&mut b); assert_eq!(b, [10, 10, 10, 20]); }
    #[test] fn linha_de_comando() { assert_eq!(super::aspas(&["C:\\a b.txt".into(), "D:\\".into()]), "\"C:\\a b.txt\" \"D:\\\\\""); }
}

/// Como o PC esta na internet: 0 sem rede, 1 Wi-Fi, 2 cabo (ou outra).
pub fn rede() -> u8 {
    use windows::Win32::NetworkManagement::IpHelper::*; let mut n = 0u32;
    unsafe { if GetBestInterface(0x0808_0808, &mut n) != 0 { return 0; } let mut r = MIB_IF_ROW2 { InterfaceIndex: n, ..Default::default() }; if GetIfEntry2(&mut r).is_ok() && r.Type == 71 { 1 } else { 2 } }
}
/// "terça-feira, 29 de dezembro de 2026", no jeito da pessoa.
pub fn data_por_extenso() -> String { use windows::Win32::Globalization::*; let mut b = [0u16; 128]; let n = unsafe { GetDateFormatEx(PCWSTR::null(), ENUM_DATE_FORMATS_FLAGS(DATE_LONGDATE.0), None, PCWSTR::null(), Some(&mut b), PCWSTR::null()) }; String::from_utf16_lossy(&b[..(n as usize).saturating_sub(1)]) }
/// A data curta do relogio, na ordem que a pessoa usa no Windows.
pub fn data_curta() -> String { use windows::Win32::Globalization::*; let mut b = [0u16; 64]; let n = unsafe { GetDateFormatEx(PCWSTR::null(), ENUM_DATE_FORMATS_FLAGS(DATE_SHORTDATE.0), None, PCWSTR::null(), Some(&mut b), PCWSTR::null()) }; String::from_utf16_lossy(&b[..(n as usize).saturating_sub(1)]) }
/// 0 cascata, 1 lado a lado, 2 empilhadas. Numa linha a parte: um programa travado seguraria a barra.
pub fn organizar(n: usize) { std::thread::spawn(move || unsafe { match n { 0 => { CascadeWindows(None, MDITILE_SKIPDISABLED, None, None); } 1 => { TileWindows(None, MDITILE_VERTICAL, None, None); } _ => { TileWindows(None, MDITILE_HORIZONTAL, None, None); } } }); }
