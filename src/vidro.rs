//! Vidro proprio, igual em todos os monitores: o fundo nitido misturado com o borrado, na medida escolhida, e a cor do tema por cima.
//! O desfoque do Windows tem uma forca so, tao alta que o fundo vira uma cor lisa; misturar e o que permite escolher.
//! Os temas que imitam um sistema usam a `Lente`: uma copia ao vivo do que esta atras, borrada na medida certa e colorida com a conta do sistema.
//! Essa copia usa uma parte interna do Windows; se ela faltar, fica o vidro misturado.
use crate::{tema::Cor, win};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromRect, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use std::{collections::HashSet, cell::{Cell, RefCell}, ffi::c_void, rc::{Rc, Weak}, time::Instant};
/// Usar a copia ao vivo? Em alguns monitores ela pisca com janelas passando atras; sem ela, o borrao e o do proprio Windows.
pub static VIVO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(cfg!(test));
thread_local! { static VIVAS: RefCell<Vec<Weak<Copia>>> = const { RefCell::new(vec![]) }; }
// Cada janela atras do vidro e uma imagem viva, mas o lugar dela somos nos que damos.
thread_local! { static PERTO: RefCell<HashSet<(isize, isize)>> = RefCell::default(); static FALTA: RefCell<HashSet<isize>> = RefCell::default(); static ULTIMA: Cell<Option<Instant>> = const { Cell::new(None) }; static RELOGIO: Cell<(usize, bool)> = const { Cell::new((0, false)) }; }
/// Avisa o vidro quando uma janela de outro programa se move, aparece ou some perto dele. Parado, nao gasta nada.
pub fn vigiar() { #[cfg(not(test))] let f = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS; #[cfg(test)] let f = WINEVENT_OUTOFCONTEXT; for (a, b) in [(EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE), (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE), (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED)] { let _ = unsafe { SetWinEventHook(a, b, None, Some(mexeu), 0, 0, f) }; } }
/// O mesmo para uma janela nossa que aparece no vidro das outras.
pub fn nossa_mexeu(w: HWND) { unsafe { mexeu(HWINEVENTHOOK::default(), 0, w, 0, 0, 0, 0) } }
unsafe extern "system" fn mexeu(_: HWINEVENTHOOK, _: u32, w: HWND, obj: i32, filho: i32, _: u32, _: u32) {
    if obj != 0 || filho != 0 || GetAncestor(w, GA_ROOT) != w && IsWindow(Some(w)).as_bool() { return; } let areas: Vec<(isize, RECT)> = VIVAS.with_borrow(|v| v.iter().filter_map(Weak::upgrade).map(|c| (c.hwnd.0 as isize, c.area.get())).filter(|(_, a)| a.right > a.left).collect()); if areas.is_empty() { return; }
    let mut r = RECT::default(); let vale = IsWindowVisible(w).as_bool() && !IsIconic(w).as_bool() && GetWindowRect(w, &mut r).is_ok(); let mut algum = false;
    // primeiro desliza, na hora, para sair no mesmo quadro que a janela; a conferencia completa vem depois
    if vale { let v: Vec<Rc<Copia>> = VIVAS.with_borrow(|v| v.iter().filter_map(Weak::upgrade).collect()); for c in v { c.desliza(w, r) } }
    for (c, a) in areas { let toca = vale && r.left < a.right && r.right > a.left && r.top < a.bottom && r.bottom > a.top; let k = (w.0 as isize, c); if PERTO.with_borrow_mut(|p| if toca { p.insert(k); true } else { p.remove(&k) }) { FALTA.with_borrow_mut(|f| f.insert(c)); algum = true } } if algum { marcar() }
}
/// No maximo uma vez por quadro; o relogio garante a ultima posicao e confere de novo quando a animacao do Windows acaba.
pub fn acompanhar() { VIVAS.with_borrow(|v| FALTA.with_borrow_mut(|f| f.extend(v.iter().filter_map(Weak::upgrade).map(|c| c.hwnd.0 as isize)))); marcar() }
fn marcar() { let livre = ULTIMA.get().is_none_or(|t| t.elapsed().as_millis() >= 7); if livre { reenviar(false) } let (id, fim) = RELOGIO.get(); if id == 0 || fim { if id != 0 { let _ = unsafe { KillTimer(None, id) }; } RELOGIO.set((unsafe { SetTimer(None, 0, 10, Some(tique)) }, false)) } }
unsafe extern "system" fn tique(_: HWND, _: u32, id: usize, _: u32) { let _ = KillTimer(None, id); let (meu, fim) = RELOGIO.get(); if meu != id { return; } RELOGIO.set(if fim { (0, false) } else { (SetTimer(None, 0, 300, Some(tique)), true) }); reenviar(fim) }
fn reenviar(todas: bool) { ULTIMA.set(Some(Instant::now())); let falta = FALTA.take(); let v: Vec<Rc<Copia>> = VIVAS.with_borrow(|v| v.iter().filter_map(Weak::upgrade).collect()); for c in v { let r = c.feito.get().0; if (todas || falta.contains(&(c.hwnd.0 as isize))) && r.right > r.left && unsafe { IsWindowVisible(c.hwnd) }.as_bool() { c.reenviar() } } }
/// Abriu ou fechou uma janela nossa: ela nao pode aparecer no vidro das outras.
pub fn conferir() { VIVAS.with_borrow_mut(|v| v.retain(|c| c.strong_count() > 0)); reenviar(true) }
use windows::{
    core::{w, Interface, Result, BOOL, HRESULT, PCSTR},
    System::DispatcherQueueController,
    UI::{Color, Composition::{CompositionRoundedRectangleGeometry, Compositor, Desktop::DesktopWindowTarget, SpriteVisual}},
    Win32::{Foundation::*, Graphics::{Direct2D::Common::*, DirectComposition::*, Dwm::*}, System::{LibraryLoader::*, Threading::GetCurrentProcessId, WinRT::{Composition::ICompositorDesktopInterop, *}}, UI::WindowsAndMessaging::*},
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
pub struct Receita { pub cor: Cor, pub borrao: f32, pub lente: Option<Lente> }
impl Receita {
    /// O mesmo vidro ainda aparecendo: 0 = invisivel, 1 = inteiro.
    pub fn em(self, q: f32) -> Receita { Receita { cor: self.cor.com(self.cor.a * q), borrao: self.borrao * q, lente: self.lente.map(|l| Lente { forca: l.forca * q, ..l }) } }
}

/// Borrao gaussiano de `sigma` pixels e depois uma conta de cor: cada saida = soma das entradas vezes a linha dela, mais a ultima coluna.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lente { pub sigma: f32, pub m: [[f32; 4]; 3], pub forca: f32 }
const CINZA: [f32; 3] = [0.2126, 0.7152, 0.0722];
fn tres(c: Cor) -> [f32; 3] { [c.r, c.g, c.b] }
fn brilho(c: Cor) -> f32 { c.r * CINZA[0] + c.g * CINZA[1] + c.b * CINZA[2] }
impl Lente {
    /// out = fundo * f + claridade do fundo * l + soma, por canal.
    fn conta(sigma: f32, f: f32, l: [f32; 3], soma: [f32; 3]) -> Lente { let mut m = [[0.; 4]; 3]; for s in 0..3 { for e in 0..3 { m[s][e] = CINZA[e] * l[s] + if s == e { f } else { 0. } } m[s][3] = soma[s] } Lente { sigma, m, forca: 1. } }
    /// Aero do Windows 7. Os pesos vem da intensidade da cor (o alfa), como no Painel de Controle dele: cor, brilho residual e fundo.
    pub fn aero7(c: Cor) -> Lente {
        let b = ((240. * c.a * 255. - 1530.) / 459.).clamp(5., 125.).floor(); let (cor, resto, fundo) = if b < 50. { (5., b - 5., 100. - b) } else if b >= 95. { (b - 25., 0., 125. - b) } else { let (r, f) = (95. - b, 50. - ((b - 50.) / 2.).floor()); (100. - r - f, r, f) };
        Lente::conta(3., fundo / 100., tres(c).map(|v| v * resto / 100.), tres(c).map(|v| v * cor / 100.))
    }
    /// O 7 com a transparencia desligada: a mesma cor sobre um cinza claro, sem nada do fundo.
    pub fn liso(c: Cor) -> Lente { Lente::conta(3., 0., [0.; 3], tres(c).map(|v| v * c.a + 0.88 * (1. - c.a))) }
    /// Vista e vidros simples: a cor por cima do borrao.
    pub fn cor(sigma: f32, c: Cor) -> Lente { Lente::conta(sigma, 1. - c.a, [0.; 3], tres(c).map(|v| v * c.a)) }
    /// Acrilico do Windows: a claridade vem quase toda do material e so o tom do fundo atravessa. `claro` = quanto da claridade e do material, `tinta` = quanto do tom, `vida` = quanto da cor do fundo sobra (o Windows corta o que passaria do branco ou do preto).
    pub fn acrilico(c: Cor, tinta: f32, claro: f32, vida: f32) -> Lente { let (l, k) = (brilho(c), vida); Lente::conta(30., k, [1. - claro - k; 3], tres(c).map(|v| l * claro + tinta * (v - l))) }
    /// Mac: saturacao alta antes da cor.
    pub fn vivo(sigma: f32, satura: f32, c: Cor) -> Lente { let f = 1. - c.a; Lente::conta(sigma, satura * f, [(1. - satura) * f; 3], tres(c).map(|v| v * c.a)) }
    /// A cor de cobertura que mais se parece com esta conta, para o borrao do proprio Windows. Num fundo cinza medio as duas dao o mesmo.
    pub fn mistura(&self) -> Cor { let g = [0, 1, 2].map(|s| self.m[s][0] + self.m[s][1] + self.m[s][2]); let a = (1. - (g[0] + g[1] + g[2]) / 3.).clamp(0., 1.); let v = |s: usize| if a < 0.01 { 0. } else { ((self.m[s][3] + (g[s] - 1. + a) * 0.5) / a).clamp(0., 1.) }; Cor { r: v(0), g: v(1), b: v(2), a: a * self.forca.clamp(0., 1.) } }
    pub fn aplicar(&self, c: Cor) -> Cor { let v = |s: usize| (self.m[s][0] * c.r + self.m[s][1] * c.g + self.m[s][2] * c.b + self.m[s][3]).clamp(0., 1.); Cor { r: v(0), g: v(1), b: v(2), a: 1. } }
}

fn falhou(q: &str, e: windows::core::Error) -> windows::core::Error { if cfg!(test) { println!("vidro: {q}: {e:?}") } e }
type CriarMini = unsafe extern "system" fn(HWND, HWND, u32, *const DWM_THUMBNAIL_PROPERTIES, *mut c_void, *mut *mut c_void, *mut isize) -> HRESULT;
/// Uma janela que esta atras do vidro (ou o papel de parede), ao vivo, inclusive o do Wallpaper Engine.
/// O Windows tem uma copia pronta de todas juntas, mas ela larga por um quadro toda janela que se mexe, e o vidro pisca.
struct Imagem { de: HWND, r: RECT, alfa: u8, visual: IDCompositionVisual, mini: isize }
impl Drop for Imagem { fn drop(&mut self) { unsafe { let _ = DwmUnregisterThumbnail(self.mini); } } }
type Atras = (HWND, RECT, u8);
fn tam(r: &RECT) -> (i32, i32) { (r.right - r.left, r.bottom - r.top) }
/// As janelas atras do vidro que tocam `q`, da frente para o fundo.
fn atras(vidro: HWND, q: RECT) -> Vec<Atras> {
    struct Busca { vidro: HWND, q: RECT, passou: bool, sobra: usize, v: Vec<Atras> }
    unsafe extern "system" fn uma(h: HWND, l: LPARAM) -> BOOL {
        let b = &mut *(l.0 as *mut Busca); if h == b.vidro { b.passou = true; return TRUE; } let mut r = RECT::default();
        if !b.passou || !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || GetWindowRect(h, &mut r).is_err() || r.left >= b.q.right || r.right <= b.q.left || r.top >= b.q.bottom || r.bottom <= b.q.top || !entra(h) { return TRUE; }
        let mut longe = 0u32; let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut longe as *mut _ as *mut c_void, 4); if longe != 0 { return TRUE; }
        let mut alfa = 255; let camada = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_LAYERED.0 != 0; if camada { let mut f = LAYERED_WINDOW_ATTRIBUTES_FLAGS(0); if GetLayeredWindowAttributes(h, None, Some(&mut alfa), Some(&mut f)).is_err() || f.0 & LWA_ALPHA.0 == 0 { alfa = 255 } if alfa == 0 { return TRUE; } }
        b.v.push((h, r, alfa)); if b.v.len() >= 16 || b.sobra == 1 { return FALSE; } if b.sobra > 1 { b.sobra -= 1; return TRUE; }
        // uma janela comum que tapa tudo esconde o resto; as duas seguintes ficam prontas para quando ela sair da frente
        let mut f = RECT::default(); let tapa = !camada && DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut f as *mut _ as *mut c_void, 16).is_ok() && f.left <= b.q.left && f.top <= b.q.top && f.right >= b.q.right && f.bottom >= b.q.bottom; if tapa { b.sobra = 2 } TRUE
    }
    let mut b = Busca { vidro, q, passou: false, sobra: 0, v: vec![] }; unsafe { let _ = EnumWindows(Some(uma), LPARAM(&mut b as *mut _ as isize)); } b.v
}
/// Nem as nossas janelas (fora a Personalizar, que e uma janela como as outras), nem a mesa, que ja vai por baixo de todas.
fn entra(h: HWND) -> bool {
    let mut n = [0u16; 32]; let q = unsafe { GetClassNameW(h, &mut n) } as usize; let n = String::from_utf16_lossy(&n[..q]);
    #[cfg(test)] if n.starts_with("Lumaero") { return n == "LumaeroAjustes" || n == "LumaeroProva" || n == "LumaeroArrasto"; } // aqui o papel de parede de mentira e nosso
    let mut p = 0; unsafe { GetWindowThreadProcessId(h, Some(&mut p)); } n == "LumaeroAjustes" || p != unsafe { GetCurrentProcessId() } && !matches!(n.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd")
}
fn pedaco(d: RECT, m: RECT, alfa: u8) -> DWM_THUMBNAIL_PROPERTIES { DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | DWM_TNP_OPACITY | DWM_TNP_VISIBLE | DWM_TNP_SOURCECLIENTAREAONLY | 0x4000000, rcDestination: RECT { left: 0, top: 0, right: m.right - m.left, bottom: m.bottom - m.top }, rcSource: RECT { left: m.left - d.left, top: m.top - d.top, right: m.right - d.left, bottom: m.bottom - d.top }, opacity: alfa, fVisible: TRUE, fSourceClientAreaOnly: FALSE } }
struct Copia { hwnd: HWND, curva: Cell<f32>, dev: IDCompositionDevice3, alvo: IDCompositionTarget, raiz: IDCompositionVisual3, forma: IDCompositionVisual2, caixa: IDCompositionVisual2, criar: CriarMini, area: Cell<RECT>, mesa: RefCell<Option<Imagem>>, janelas: RefCell<Vec<Imagem>>, borra: IDCompositionGaussianBlurEffect, pinta: IDCompositionColorMatrixEffect, sigma: Cell<f32>, vez: Cell<bool>, feito: Cell<(RECT, f32)> }
impl Copia {
    fn nova(hw: HWND) -> Option<Copia> { unsafe {
        let criar: CriarMini = std::mem::transmute(GetProcAddress(LoadLibraryW(w!("dwmapi.dll")).ok()?, PCSTR(147 as *const u8))?);
        let dev: IDCompositionDesktopDevice = DCompositionCreateDevice3(None::<&windows::core::IUnknown>).ok()?; let alvo = dev.CreateTargetForHwnd(hw, true).map_err(|e| falhou("alvo", e)).ok()?;
        let dev3: IDCompositionDevice3 = dev.cast().map_err(|e| falhou("dev3", e)).ok()?; let borra = dev3.CreateGaussianBlurEffect().map_err(|e| falhou("borra", e)).ok()?; let pinta = dev3.CreateColorMatrixEffect().ok()?; borra.SetBorderMode(D2D1_BORDER_MODE_HARD).ok()?; pinta.SetInput(0, &borra, 0).map_err(|e| falhou("entrada", e)).ok()?; pinta.SetClampOutput(true).ok()?;
        let raiz: IDCompositionVisual3 = dev.CreateVisual().ok()?.cast().ok()?; let forma = dev.CreateVisual().ok()?; let caixa = dev.CreateVisual().ok()?; forma.AddVisual(&caixa, false, None).ok()?; forma.SetEffect(&pinta).map_err(|e| falhou("efeito", e)).ok()?; raiz.AddVisual(&forma, false, None).ok()?; alvo.SetRoot(&raiz).ok()?;
        let c = Copia { hwnd: hw, curva: Cell::new(0.), dev: dev3, alvo, raiz, forma, caixa, criar, area: Default::default(), mesa: RefCell::new(None), janelas: RefCell::default(), borra, pinta, sigma: Cell::new(0.), vez: Cell::new(false), feito: Default::default() };
        // sem essa parte do Windows, fica o vidro misturado
        let m = c.papel(RECT { left: 0, top: 0, right: 8, bottom: 8 })?; drop(m); Some(c)
    } }
    fn ajustar(&self, l: &Lente) { unsafe {
        self.sigma.set(l.sigma); let _ = self.borra.SetStandardDeviation2(l.sigma); let m = &l.m; let c = |e: usize| [m[0][e], m[1][e], m[2][e], 0.]; let v = [c(0), c(1), c(2), [0.; 4], [m[0][3], m[1][3], m[2][3], 1.]]; let v: D2D_MATRIX_5X4_F = std::mem::transmute(v);
        let _ = self.pinta.SetMatrix(&v); let _ = self.raiz.SetOpacity2(l.forca.clamp(0., 1.)); let _ = self.dev.Commit();
    } }
    /// O pedaco `r` da tela, como aparece na janela `de`.
    fn imagem(&self, de: HWND, inteira: RECT, r: RECT, alfa: u8) -> Option<Imagem> { unsafe {
        let (mut v, mut mini) = (std::ptr::null_mut(), 0isize); (self.criar)(self.hwnd, de, 2, &pedaco(inteira, r, alfa), self.dev.as_raw(), &mut v, &mut mini).ok().map_err(|e| falhou("imagem", e)).ok()?; if v.is_null() { return None; } Some(Imagem { de, r, alfa, visual: IDCompositionVisual::from_raw(v), mini })
    } }
    fn papel(&self, tela: RECT) -> Option<Imagem> { let mut d = RECT::default(); unsafe { let p = FindWindowW(w!("Progman"), None).ok()?; GetWindowRect(p, &mut d).ok()?; self.imagem(p, d, tela, 255) } }
    /// Poe cada janela no lugar em que ela esta agora. Quem so se mexeu desliza; ninguem sai de cena no meio.
    fn arrumar(&self, q: RECT, tela: RECT) { unsafe {
        let mut mudou = false; let mut velhas: Vec<Imagem> = vec![]; let mut mesa = self.mesa.borrow_mut(); let mut tem = self.janelas.borrow_mut();
        if mesa.as_ref().is_none_or(|d| d.r != tela || !IsWindow(Some(d.de)).as_bool()) { velhas.extend(mesa.take()); *mesa = self.papel(tela); mudou = true }
        let antes: Vec<isize> = tem.iter().map(|j| j.mini).collect(); let mut novas: Vec<Imagem> = vec![];
        for (h, r, alfa) in atras(self.hwnd, q) { if let Some(i) = tem.iter().position(|j| j.de == h && tam(&j.r) == tam(&r) && j.alfa == alfa) { let mut j = tem.remove(i); j.r = r; novas.push(j) } else if let Some(i) = tem.iter().position(|j| j.de == h && DwmUpdateThumbnailProperties(j.mini, &pedaco(r, r, alfa)).is_ok()) { let mut j = tem.remove(i); (j.r, j.alfa) = (r, alfa); novas.push(j) } else if let Some(j) = self.imagem(h, r, r, alfa) { novas.push(j) } }
        velhas.append(&mut tem); *tem = novas; mudou |= !tem.iter().map(|j| j.mini).eq(antes.iter().copied());
        if mudou { let _ = self.caixa.RemoveAllVisuals(); for j in mesa.iter().chain(tem.iter().rev()) { let _ = self.caixa.AddVisual(&j.visual, false, None); } }
        for j in mesa.iter().chain(tem.iter()) { let _ = (j.visual.SetOffsetX2((j.r.left - q.left) as f32), j.visual.SetOffsetY2((j.r.top - q.top) as f32)); }
        self.mandar(); drop(velhas)
    } }
    /// Manda para a tela. O Windows refaz so o pedaco que mudou, sem contar o alcance do borrao, e sobram rastros; mexer um nada no borrao faz refazer o vidro inteiro.
    fn mandar(&self) { unsafe { #[cfg(test)] let mexe = std::env::var("RASTRO").is_err(); #[cfg(not(test))] let mexe = true; if mexe { let v = !self.vez.get(); self.vez.set(v); let _ = self.borra.SetStandardDeviation2(self.sigma.get() + if v { 0.004 } else { 0. }); } let _ = self.dev.Commit(); } }
    /// A janela so mudou de lugar: leva a imagem dela junto, sem procurar as outras.
    fn desliza(&self, w: HWND, r: RECT) {
        let q = self.area.get(); if let Ok(mut l) = self.janelas.try_borrow_mut() { if let Some(j) = l.iter_mut().find(|j| j.de == w && j.r != r && tam(&j.r) == tam(&r)) { j.r = r; unsafe { let _ = (j.visual.SetOffsetX2((r.left - q.left) as f32), j.visual.SetOffsetY2((r.top - q.top) as f32)); } self.mandar() } }
    }
    /// O proprio vidro andou, sem mudar de tamanho nem de tela: o fundo fica parado enquanto ele passa.
    fn anda(&self, r: RECT) -> bool { unsafe {
        let (velho, curva) = self.feito.get(); if tam(&velho) != tam(&r) || velho == r || velho.right <= velho.left { return false; } let (dx, dy) = (r.left - velho.left, r.top - velho.top); let a = self.area.get(); let q = RECT { left: a.left + dx, top: a.top + dy, right: a.right + dx, bottom: a.bottom + dy }; let (Ok(mesa), Ok(l)) = (self.mesa.try_borrow(), self.janelas.try_borrow()) else { return false };
        for j in mesa.iter().chain(l.iter()) { let _ = (j.visual.SetOffsetX2((j.r.left - q.left) as f32), j.visual.SetOffsetY2((j.r.top - q.top) as f32)); } self.area.set(q); self.feito.set((r, curva)); self.mandar(); true
    } }
    fn reenviar(&self) { let (r, curva) = self.feito.get(); self.mover(r, curva, true) }
    /// Mostra o que esta sob `r`, com uma sobra em volta para a borda nao escurecer.
    fn mover(&self, r: RECT, curva: f32, sempre: bool) { unsafe {
        let mesmo = self.feito.replace((r, curva)) == (r, curva); self.curva.set(curva); if mesmo && !sempre { return; }
        let s = (self.sigma.get() * 3.).ceil() as i32; let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() }; let _ = GetMonitorInfoW(MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST), &mut mi); let t = mi.rcMonitor;
        // fora da tela so ha preto, que escureceria a borda do vidro
        let q = RECT { left: (r.left - s).max(t.left).min(r.left), top: (r.top - s).max(t.top).min(r.top), right: (r.right + s).min(t.right).max(r.right), bottom: (r.bottom + s).min(t.bottom).max(r.bottom) };
        if !mesmo || self.area.replace(q) != q { let (l, a) = tam(&q); let _ = self.caixa.SetClip2(&D2D_RECT_F { left: 0., top: 0., right: l as f32, bottom: a as f32 }); let _ = (self.forma.SetOffsetX2((q.left - r.left) as f32), self.forma.SetOffsetY2((q.top - r.top) as f32));
            if curva > 0. { if let Ok(c) = self.dev.CreateRectangleClip() { let _ = (c.SetLeft2(0.), c.SetTop2(0.), c.SetRight2((r.right - r.left) as f32), c.SetBottom2((r.bottom - r.top) as f32), c.SetTopLeftRadiusX2(curva), c.SetTopLeftRadiusY2(curva), c.SetTopRightRadiusX2(curva), c.SetTopRightRadiusY2(curva), c.SetBottomLeftRadiusX2(curva), c.SetBottomLeftRadiusY2(curva), c.SetBottomRightRadiusX2(curva), c.SetBottomRightRadiusY2(curva)); let _ = self.raiz.SetClip(&c); } } else { let _ = self.raiz.SetClip(None::<&IDCompositionClip>); } }
        self.area.set(q); self.arrumar(q, t)
    } }
}
impl Drop for Copia { fn drop(&mut self) { unsafe { let _ = self.alvo.SetRoot(None::<&IDCompositionVisual>); let _ = self.dev.Commit(); } } }

pub struct Vidro { pub hwnd: HWND, copia: RefCell<Option<Rc<Copia>>>, agora: Cell<RECT>, redondo: Cell<f32>, tentou: Cell<bool>, liso: Cell<bool>, comp: Option<(DesktopWindowTarget, SpriteVisual, SpriteVisual)>,
    /// Cantos maiores que os 8 pixels do Windows: (raio, recorte).
    curva: RefCell<Option<(f32, CompositionRoundedRectangleGeometry)>> }
impl Vidro {
    /// Recorta o vidro com cantos de `raio` pixels; 0 = volta aos do Windows.
    pub fn curvar(&self, raio: f32) {
        if self.redondo.replace(raio.max(0.)) != raio.max(0.) { if self.copia.borrow().is_some() { win::cantos(self.hwnd, raio <= 0. && self.liso.get()); } self.lugar(true) }
        let Some((alvo, ..)) = &self.comp else { return }; let mut k = self.curva.borrow_mut(); if raio <= 0. { if k.take().is_some() { let _ = alvo.Root().and_then(|r| r.SetClip(None)); } return; }
        let r = (|| -> Result<CompositionRoundedRectangleGeometry> { let c = compositor()?; let g = c.CreateRoundedRectangleGeometry()?; g.SetCornerRadius(Vector2 { X: raio, Y: raio })?; alvo.Root()?.SetClip(&c.CreateGeometricClipWithGeometry(&g)?)?; Ok(g) })();
        if let Ok(g) = r { win::cantos(self.hwnd, false); *k = Some((raio, g)) }
    }
    pub fn novo(dono: Option<HWND>, topo: bool, redondo: bool, r: Receita) -> Result<Vidro> {
        unsafe {
            let ex = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_NOREDIRECTIONBITMAP | if topo { WS_EX_TOPMOST } else { WINDOW_EX_STYLE(0) }; let hw = CreateWindowExW(ex, w!("LumaeroVidro"), w!("Lumaero"), WS_POPUP, 0, 0, 1, 1, dono, None, Some(GetModuleHandleW(None)?.into()), None)?;
            win::fora_da_espiada(hw); let comp = Self::montar(hw).ok(); let mut v = Vidro::vazio(); (v.hwnd, v.comp) = (hw, comp); v.ajustar(r, redondo); Ok(v)
        }
    }
    pub fn vazio() -> Vidro { Vidro { hwnd: HWND::default(), comp: None, curva: RefCell::new(None), copia: RefCell::new(None), agora: Default::default(), redondo: Default::default(), tentou: Default::default(), liso: Default::default() } }
    /// Refaz a copia do fundo se a janela andou ou se abriu outra janela nossa.
    pub fn lugar(&self, sempre: bool) { if let Some(c) = &*self.copia.borrow() { let r = self.agora.get(); if r.right > r.left { c.mover(r, self.redondo.get(), sempre) } } }
    fn montar(hw: HWND) -> Result<(DesktopWindowTarget, SpriteVisual, SpriteVisual)> {
        let c = compositor()?; let alvo = unsafe { c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(hw, false)? }; let raiz = c.CreateContainerVisual()?; let (fundo, cor) = (c.CreateSpriteVisual()?, c.CreateSpriteVisual()?);
        let tudo = Vector2 { X: 1., Y: 1. }; raiz.SetRelativeSizeAdjustment(tudo)?; for v in [&fundo, &cor] { v.SetRelativeSizeAdjustment(tudo)?; raiz.Children()?.InsertAtTop(v)? }
        let sim = TRUE; unsafe { DwmSetWindowAttribute(hw, DWMWA_USE_HOSTBACKDROPBRUSH, &sim as *const _ as *const c_void, 4)? } fundo.SetBrush(&c.CreateHostBackdropBrush()?)?; alvo.SetRoot(&raiz)?; Ok((alvo, fundo, cor))
    }
    pub fn ajustar(&self, r: Receita, redondo: bool) {
        let r = match r.lente { Some(l) if !VIVO.load(std::sync::atomic::Ordering::Relaxed) => Receita { cor: l.mistura(), lente: None, ..r }, _ => r };
        self.liso.set(redondo);
        if r.lente.is_some() && self.copia.borrow().is_none() && !self.tentou.replace(true) { *self.copia.borrow_mut() = Copia::nova(self.hwnd).map(Rc::new); if let Some(c) = &*self.copia.borrow() { VIVAS.with_borrow_mut(|v| v.push(Rc::downgrade(c))) } } if r.lente.is_none() { *self.copia.borrow_mut() = None; self.tentou.set(false) }
        let com = self.copia.borrow().is_some(); if let (Some(c), Some(l)) = (&*self.copia.borrow(), &r.lente) { c.ajustar(l); } if com { self.lugar(true) }
        if let Some((alvo, ..)) = &self.comp { let _ = alvo.Root().and_then(|v| v.SetIsVisible(!com)); }
        win::cantos(self.hwnd, redondo && self.curva.borrow().is_none() && (!com || self.redondo.get() <= 0.)); let q = |v: f32| (v.clamp(0., 1.) * 255.) as u8;
        if let Some((_, fundo, cor)) = &self.comp { let _ = fundo.SetOpacity(r.borrao.clamp(0., 1.)); if let Ok(b) = compositor().and_then(|k| k.CreateColorBrushWithColor(Color { A: q(r.cor.a), R: q(r.cor.r), G: q(r.cor.g), B: q(r.cor.b) })) { let _ = cor.SetBrush(&b); } }
    }
    pub fn mover(&self, r: RECT) {
        let nova = self.agora.replace(r).right == 0; let lugar = || unsafe { let _ = SetWindowPos(self.hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW); };
        if let Some((_, g)) = &*self.curva.borrow() { let _ = g.SetSize(Vector2 { X: (r.right - r.left) as f32, Y: (r.bottom - r.top) as f32 }); }
        // andando, primeiro sai do lugar junto com a janela e so depois confere quem ficou atras
        let c = self.copia.borrow().clone(); if !nova && c.as_ref().is_some_and(|c| c.anda(r)) { lugar(); FALTA.with_borrow_mut(|f| f.insert(self.hwnd.0 as isize)); return marcar(); }
        self.lugar(false); if nova { conferir() } lugar()
    }
    pub fn esconder(&self) { unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); } }
}
impl Drop for Vidro { fn drop(&mut self) { *self.copia.borrow_mut() = None; self.comp = None; if !self.hwnd.is_invalid() { unsafe { let _ = DestroyWindow(self.hwnd); } } } }

#[cfg(test)]
mod testes {
    use super::*; use crate::composto::prova::{bombear, cria, foto};
    /// Uma janela passa por tras do vidro: nenhum quadro pode piscar longe dela.
    #[test] #[ignore] fn janela_passando() { unsafe {
        use windows::Win32::Graphics::Gdi::*; let _ = windows::Win32::System::Ole::OleInitialize(None); unsafe extern "system" fn d(h: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(h, m, a, l) } RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(d), lpszClassName: w!("LumaeroVidro"), ..Default::default() });
        vigiar(); let r = RECT { left: 1920, top: 923, right: 3286, bottom: 963 }; let anda = cria(WINDOW_EX_STYLE(0), 2100, 860, 260, 110, 0); let mut piores = vec![];
        for visivel in [false, true] { let v = Vidro::novo(None, true, false, Receita { cor: Cor { r: 0., g: 0., b: 0., a: 0. }, borrao: 0., lente: Some(Lente { sigma: 3., m: [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]], forca: 1. }) }).unwrap(); v.mover(r); let _ = SetWindowPos(anda, Some(if visivel { v.hwnd } else { HWND_NOTOPMOST }), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); bombear(300);
            let s = win::Superficie::nova(1366, 1).unwrap(); let (mut coberto, mut ditos, mut ultima) = (0, 0, String::new()); let i = Instant::now(); let (mut ve, mut resta, mut n) = (String::new(), 0, 0); while i.elapsed().as_millis() < 2600 { n += 1; let k = i.elapsed().as_secs_f32() / 2.6; let x = 1960 + (k * 900.) as i32; let _ = SetWindowPos(anda, None, x, 860, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); bombear(1); let _ = DwmFlush(); let _ = DwmFlush(); let t = GetDC(None); let _ = BitBlt(s.dc, 0, 0, 1366, 1, Some(t), 1920, 950, SRCCOPY); ReleaseDC(None, t); let p = s.pixels(); let cinza = |x: i32| { let o = (x - 1920) as usize * 4; p[o].abs_diff(48) < 5 && p[o + 2].abs_diff(48) < 5 };
                let (certo, sobra) = (cinza(x + 130) && cinza(x + 220), cinza(x - 40)); let mut dona = None; let mut w = GetWindow(v.hwnd, GW_HWNDPREV).unwrap_or_default(); while !w.is_invalid() { let mut q = RECT::default(); let _ = GetWindowRect(w, &mut q); if IsWindowVisible(w).as_bool() && q.left < x + 220 && q.right > x + 130 && q.top <= 950 && q.bottom > 950 { let mut n = [0u16; 40]; let k = GetClassNameW(w, &mut n) as usize; dona = Some(String::from_utf16_lossy(&n[..k])) } w = GetWindow(w, GW_HWNDPREV).unwrap_or_default(); }
                if dona.is_some() { coberto += 1; ve.push('c') } else { ve.push(if certo { '#' } else { '.' }); resta += sobra as i32; if !certo && ditos < 6 { ditos += 1; println!("  q{n} {}ms", i.elapsed().as_millis()) } } if let Some(d) = dona { ultima = d } }
            println!("visivel {visivel}: rastro {resta} de {n}, coberto {coberto} por {ultima:?} {ve}"); piores.push((ve.matches('.').count(), resta, n)); let c = v.copia.borrow().clone().unwrap(); let i = Instant::now(); for _ in 0..50 { c.reenviar() } println!("custo de cada aviso {:?}", i.elapsed() / 50); drop(v); bombear(40)
        } let _ = DestroyWindow(anda); assert!(piores.iter().all(|(f, r, n)| *f <= 2 && *r <= 2 && *n > 40), "{piores:?}");
    } }
    /// O mesmo com a barra que esta rodando agora, no segundo monitor: SAIDA=pasta cargo test na_barra_de_verdade -- --ignored --nocapture
    #[test] #[ignore] fn na_barra_de_verdade() { unsafe {
        use windows::Win32::Graphics::Gdi::*; let _ = windows::Win32::System::Ole::OleInitialize(None); let limpa = { let s = win::Superficie::nova(1366, 40).unwrap(); let t = GetDC(None); let _ = BitBlt(s.dc, 0, 0, 1366, 40, Some(t), 1920, 923, SRCCOPY); ReleaseDC(None, t); s.pixels().to_vec() }; let anda = cria(WINDOW_EX_STYLE(0), 2500, 820, 260, 90, 0); let _ = SetWindowPos(anda, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); bombear(300);
        const L: usize = 1366; const A: usize = 40; let mut filme: Vec<(u128, i32, Vec<u8>)> = vec![]; let mut ve: Vec<(i32, bool)> = vec![]; let s = win::Superficie::nova(L as i32, A as i32).unwrap(); let i = Instant::now();
        while i.elapsed().as_millis() < 7000 { let k = i.elapsed().as_secs_f32() / 7.; let x = 2100 + (k * 850.) as i32; let y = 890 - ((k * 12.).cos() * 60.) as i32; let _ = SetWindowPos(anda, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); let _ = DwmFlush(); bombear(0); let t = GetDC(None); let _ = BitBlt(s.dc, 0, 0, L as i32, A as i32, Some(t), 1920, 923, SRCCOPY); ReleaseDC(None, t); let p = s.pixels(); if x - 1920 > 300 && y + 90 > 962 { let muda = |c: i32| { let mut m = 0; for l in [3usize, 36] { let o = (l * L + c.clamp(0, L as i32 - 1) as usize) * 4; m = m.max((0..3).map(|k| p[o + k].abs_diff(limpa[o + k])).max().unwrap()) } m }; let x0 = x - 1920; let d = [muda(x0 + 60), muda(x0 + 130), muda(x0 + 200)]; let f = [muda(x0 - 60), muda(x0 + 320)]; if ve.len() % 12 == 0 { println!("  x{x0} dentro {d:?} fora {f:?}") } ve.push((y, d.iter().filter(|v| **v > 5).count() >= 2)) } filme.push((i.elapsed().as_millis(), x - 1920, p.to_vec())) }
        println!("com a janela atras: vista em {} de {}; {}", ve.iter().filter(|v| v.1).count(), ve.len(), ve.iter().map(|v| if v.1 { '#' } else { '.' }).collect::<String>());
        let _ = DestroyWindow(anda); let mut fita = vec![]; let mut n = 0; let mut antes = 0;
        for j in 1..filme.len() { let (t, x, p) = &filme[j]; let q = &filme[j - 1].2; let muda = |a: usize, b: usize| { let (mut s, mut n) = (0u64, 0u64); for c in (a..b).step_by(3) { for l in [6usize, 34] { let o = (l * L + c) * 4; s += p[o].abs_diff(q[o]) as u64; n += 1 } } s as f32 / n.max(1) as f32 }; let x = *x as usize; let longe = muda(0, x.saturating_sub(40)).max(if x + 300 < 1040 { muda(x + 300, 1040) } else { 0. }); if longe > 2. { n += 1; if n < 40 { println!("{t}ms janela em {x}: salto {longe:.1}") } if antes < 12 { antes += 1; fita.extend_from_slice(q); fita.extend_from_slice(p) } } }
        println!("{} quadros, {n} saltos longe da janela", filme.len()); for j in (0..filme.len()).step_by((filme.len() / 14).max(1)) { fita.extend_from_slice(&filme[j].2) } fita.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); let h = fita.len() / L / 4; win::salvar_png(std::path::Path::new(&format!("{}/fita.png", std::env::var("SAIDA").unwrap())), &fita, L as u32, h as u32).unwrap();
    } }
    /// Filma a faixa da barra do segundo monitor, quadro a quadro como sai na tela, por `ms`.
    unsafe fn filmar(ms: u128) -> Vec<(u128, i32, Vec<u8>)> { filmar_de(ms, 923, 40) }
    unsafe fn filmar_de(ms: u128, y0: u32, alt: u32) -> Vec<(u128, i32, Vec<u8>)> { filmar_em(ms, 1920, y0, 1366, alt) }
    unsafe fn filmar_em(ms: u128, tela: i32, y0: u32, larg: u32, alt: u32) -> Vec<(u128, i32, Vec<u8>)> {
        use windows::Win32::Graphics::{Direct3D::*, Direct3D11::*, Dxgi::{Common::*, *}}; let fab: IDXGIFactory1 = CreateDXGIFactory1().unwrap(); let mut filme = vec![]; let mut a = 0;
        while let Ok(placa) = fab.EnumAdapters1(a) { a += 1; let mut o = 0; while let Ok(saida) = placa.EnumOutputs(o) { o += 1; let d = saida.GetDesc().unwrap(); if d.DesktopCoordinates.left != tela { continue; }
            let (mut dev, mut ctx) = (None, None); D3D11CreateDevice(&placa, D3D_DRIVER_TYPE_UNKNOWN, Default::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx)).unwrap(); let (dev, ctx) = (dev.unwrap(), ctx.unwrap());
            let copia = saida.cast::<IDXGIOutput1>().unwrap().DuplicateOutput(&dev).unwrap(); let mut fila = None; dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Width: larg, Height: alt, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, MiscFlags: 0 }, None, Some(&mut fila)).unwrap(); let fila = fila.unwrap();
            let topo = y0 - d.DesktopCoordinates.top as u32; let i = Instant::now(); while i.elapsed().as_millis() < ms { let (mut info, mut r) = (DXGI_OUTDUPL_FRAME_INFO::default(), None); if copia.AcquireNextFrame(100, &mut info, &mut r).is_err() { continue; } let t: ID3D11Texture2D = r.unwrap().cast().unwrap(); let b = D3D11_BOX { left: 0, top: topo, front: 0, right: larg, bottom: topo + alt, back: 1 }; ctx.CopySubresourceRegion(&fila, 0, 0, 0, 0, &t, 0, Some(&b)); let mut m = D3D11_MAPPED_SUBRESOURCE::default(); ctx.Map(&fila, 0, D3D11_MAP_READ, 0, Some(&mut m)).unwrap(); let mut p = Vec::with_capacity((larg * alt * 4) as usize); for l in 0..alt as usize { p.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(l * m.RowPitch as usize), larg as usize * 4)) } ctx.Unmap(&fila, 0); let _ = copia.ReleaseFrame(); if info.AccumulatedFrames > 0 { filme.push((i.elapsed().as_millis(), info.AccumulatedFrames as i32, p)) } } return filme; } } filme
    }
    /// O segundo monitor inteiro, um ponto a cada 4: (ms, 342x192).
    unsafe fn filmar_mini(ms: u128, i: Instant) -> Vec<(u128, i32, Vec<u8>)> {
        let (tela, y0, larg, alt) = (1920, 195u32, 1366u32, 768u32); use windows::Win32::Graphics::{Direct3D::*, Direct3D11::*, Dxgi::{Common::*, *}}; let fab: IDXGIFactory1 = CreateDXGIFactory1().unwrap(); let mut filme = vec![]; let mut a = 0;
        while let Ok(placa) = fab.EnumAdapters1(a) { a += 1; let mut o = 0; while let Ok(saida) = placa.EnumOutputs(o) { o += 1; let d = saida.GetDesc().unwrap(); if d.DesktopCoordinates.left != tela { continue; }
            let (mut dev, mut ctx) = (None, None); D3D11CreateDevice(&placa, D3D_DRIVER_TYPE_UNKNOWN, Default::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx)).unwrap(); let (dev, ctx) = (dev.unwrap(), ctx.unwrap());
            let copia = saida.cast::<IDXGIOutput1>().unwrap().DuplicateOutput(&dev).unwrap(); let mut fila = None; dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Width: larg, Height: alt, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, MiscFlags: 0 }, None, Some(&mut fila)).unwrap(); let fila = fila.unwrap();
            let topo = y0 - d.DesktopCoordinates.top as u32; while i.elapsed().as_millis() < ms { let (mut info, mut r) = (DXGI_OUTDUPL_FRAME_INFO::default(), None); if copia.AcquireNextFrame(100, &mut info, &mut r).is_err() { continue; } let t: ID3D11Texture2D = r.unwrap().cast().unwrap(); let b = D3D11_BOX { left: 0, top: topo, front: 0, right: larg, bottom: topo + alt, back: 1 }; ctx.CopySubresourceRegion(&fila, 0, 0, 0, 0, &t, 0, Some(&b)); let mut m = D3D11_MAPPED_SUBRESOURCE::default(); ctx.Map(&fila, 0, D3D11_MAP_READ, 0, Some(&mut m)).unwrap(); let mut p = Vec::with_capacity((larg * alt * 4) as usize); for l in (0..alt as usize).step_by(4) { let q = std::slice::from_raw_parts((m.pData as *const u8).add(l * m.RowPitch as usize), larg as usize * 4); for c in (0..1364).step_by(4) { p.extend_from_slice(&q[c * 4..c * 4 + 4]) } } ctx.Unmap(&fila, 0); let _ = copia.ReleaseFrame(); if info.AccumulatedFrames > 0 { filme.push((i.elapsed().as_millis(), info.AccumulatedFrames as i32, p)) } } return filme; } } filme
    }
    /// Clica no icone da barra que esta rodando (a janela de teste ja aberta por forma.ps1) e filma a tela toda. X=meio do icone, CLIQUES=ms de cada clique.
    #[test] #[ignore] fn cinema() { unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None);
        let x: i32 = std::env::var("X").unwrap().parse().unwrap(); let nome = std::env::var("NOME").unwrap_or("cena".into()); let cl: Vec<u128> = std::env::var("CLIQUES").unwrap_or("400,1900,3400,4900".into()).split(',').map(|v| v.parse().unwrap()).collect(); let fim = cl.last().unwrap() + 1400;
        unsafe extern "system" fn ve(h: HWND, l: LPARAM) -> windows::core::BOOL { let mut c = [0u16; 40]; let n = GetClassNameW(h, &mut c); let mut r = RECT::default(); let _ = GetWindowRect(h, &mut r); if String::from_utf16_lossy(&c[..n as usize]) == "LumaeroBarra" && r.left == 1920 && r.bottom == 963 { *(l.0 as *mut HWND) = h } true.into() }
        let mut barra = HWND::default(); let _ = EnumWindows(Some(ve), LPARAM(&mut barra as *mut _ as isize)); let mut r = RECT::default(); GetWindowRect(barra, &mut r).unwrap();
        if !win::janelas().iter().any(|j| win::titulo(win::h(*j)).starts_with("Teste do Lumaero")) { println!("sem janela de teste"); return; }
        // FECHA=ms: nesses instantes fecha uma janela de teste em vez de clicar
        let fecha: Vec<u128> = std::env::var("FECHA").unwrap_or_default().split(',').filter_map(|v| v.parse().ok()).collect();
        let botao: Vec<u128> = std::env::var("BOTAO").unwrap_or_default().split(',').filter_map(|v| v.parse().ok()).collect();
        if std::env::var("SEM").is_ok() { if let Some(j) = win::janelas().into_iter().find(|j| win::titulo(win::h(*j)).starts_with("Teste do Lumaero")) { let v = 1i32; println!("sem transicao: {:?}", DwmSetWindowAttribute(win::h(j), DWMWA_TRANSITIONS_FORCEDISABLED, &v as *const _ as *const _, 4)); } }
        // F24 como atalho da ao teste o direito de um clique de verdade, que ele passa para a barra; o mouse da pessoa fica em paz
        use windows::Win32::UI::Input::KeyboardAndMouse::*; let p = LPARAM((x | (938 - r.top) << 16) as isize); RegisterHotKey(None, 1, MOD_NOREPEAT, VK_F24.0 as u32).unwrap(); let tecla = |f: KEYBD_EVENT_FLAGS| { SendInput(&[INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_F24, dwFlags: f, ..Default::default() } } }], size_of::<INPUT>() as i32); };
        let antes = GetForegroundWindow(); let i = Instant::now(); let f = std::thread::spawn(move || filmar_mini(fim, i)); let mut m = MSG::default(); let mut falhou = 0;
        // o dock precisa ser sempre a primeira janela no meio dele, e a animacao vir logo abaixo
        std::thread::spawn(move || { let (mut n, mut ruins, mut u) = (0, 0, String::new()); while i.elapsed().as_millis() < fim { let mut h = GetTopWindow(None).unwrap_or_default(); let mut dono = String::new(); while !h.is_invalid() { let mut r = RECT::default(); let _ = GetWindowRect(h, &mut r); if IsWindowVisible(h).as_bool() && r.left <= 2600 && r.right > 2600 && r.top <= 940 && r.bottom > 940 && !win::sumida(h) && !win::apagada(h) { let c = win::classe(h); if c != "LumaeroIlha" { dono = c; break } } h = GetWindow(h, GW_HWNDNEXT).unwrap_or_default(); } n += 1; if !matches!(dono.as_str(), "LumaeroBarra" | "LumaeroVidro" | "LumaeroMenu" | "LumaeroPrevia") { ruins += 1; if dono != u { println!("{}ms por cima do dock: {dono}", i.elapsed().as_millis()) } } u = dono; std::thread::sleep(std::time::Duration::from_millis(3)) } println!("dock por cima em {} de {n} conferencias", n - ruins) });
        // quem esta na frente, e o que cobre o meio da tela, a cada mudanca
        std::thread::spawn(move || { let mut u = String::new(); while i.elapsed().as_millis() < fim { let n = |h: HWND| { let mut c = [0u16; 40]; let k = GetClassNameW(h, &mut c); String::from_utf16_lossy(&c[..k as usize]).chars().take(22).collect::<String>() }; let topo = { let mut h = GetTopWindow(None).unwrap_or_default(); let mut o = String::new(); while !h.is_invalid() { let mut r = RECT::default(); let _ = GetWindowRect(h, &mut r); let c = n(h); if IsWindowVisible(h).as_bool() && r.left <= 2600 && r.right > 2600 && r.top <= 500 && r.bottom > 500 && !win::sumida(h) { o += &format!(" {c}"); if o.len() > 60 { break } } h = GetWindow(h, GW_HWNDNEXT).unwrap_or_default(); } o }; let v = format!("frente {} | pilha{topo}", n(GetForegroundWindow())); if v != u { println!("{:>5}ms {v}", i.elapsed().as_millis()); u = v } std::thread::sleep(std::time::Duration::from_millis(3)) } });
        // ALT=ms: Alt+Tab ate a janela de teste. ABRE=ms: abre outra janela de teste e anota quando ela aparece.
        let lista = |v: &str| -> Vec<u128> { std::env::var(v).unwrap_or_default().split(',').filter_map(|v| v.parse().ok()).collect() }; let (alt, abre) = (lista("ALT"), lista("ABRE")); let mut quando = vec![];
        for c in &cl { if alt.contains(c) { while i.elapsed().as_millis() < *c { std::thread::sleep(std::time::Duration::from_millis(1)) } let Some(n) = crate::troca::em_ordem().iter().position(|j| win::titulo(win::h(*j)).starts_with("Teste do Lumaero")) else { println!("fora da lista"); quando.push(*c); continue }; let na = win::em_uso() == crate::troca::em_ordem()[0]; let _ = (na, n); let vezes = 1;
                let t = |k: VIRTUAL_KEY, f: KEYBD_EVENT_FLAGS| { SendInput(&[INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: k, dwFlags: f, ..Default::default() } } }], size_of::<INPUT>() as i32); std::thread::sleep(std::time::Duration::from_millis(25)); }; t(VK_MENU, Default::default()); for _ in 0..vezes { t(VK_TAB, Default::default()); t(VK_TAB, KEYEVENTF_KEYUP) } std::thread::sleep(std::time::Duration::from_millis(200)); quando.push(i.elapsed().as_millis()); t(VK_MENU, KEYEVENTF_KEYUP); println!("alt+tab {vezes} vezes"); continue; }
            if abre.contains(c) { while i.elapsed().as_millis() < *c { std::thread::sleep(std::time::Duration::from_millis(1)) } let n = win::janelas().len(); if let Ok(q) = std::env::var("PROG") { let _ = std::process::Command::new(q).args(std::env::var("ARGS").unwrap_or_default().split(' ')).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn(); } else { let _ = std::process::Command::new("powershell").args(["-NoProfile", "-WindowStyle", "Hidden", "-ExecutionPolicy", "Bypass", "-File", &format!("{}/forma.ps1", std::env::var("SAIDA").unwrap()), "-Seg", "3", "-N", "1"]).spawn(); } while win::janelas().len() <= n && i.elapsed().as_millis() < fim - 500 { std::thread::sleep(std::time::Duration::from_millis(2)) } quando.push(i.elapsed().as_millis().saturating_sub(40)); println!("abriu em {}ms", i.elapsed().as_millis()); continue; }
            quando.push(*c); while i.elapsed().as_millis() < *c - 25 { std::thread::sleep(std::time::Duration::from_millis(1)) } tecla(Default::default()); tecla(KEYEVENTF_KEYUP); let t = Instant::now(); while !PeekMessageW(&mut m, None, WM_HOTKEY, WM_HOTKEY, PM_REMOVE).as_bool() && t.elapsed().as_millis() < 100 { std::thread::sleep(std::time::Duration::from_millis(1)) } if AllowSetForegroundWindow(u32::MAX).is_err() { falhou += 1 }
            while i.elapsed().as_millis() < *c { std::thread::sleep(std::time::Duration::from_millis(1)) } if botao.contains(c) { if let Some(j) = win::janelas().into_iter().find(|j| win::titulo(win::h(*j)).starts_with("Teste do Lumaero")) { // so encosta o mouse no botao, sem clicar, e devolve; e so se a pessoa estiver parada
                let mut q = POINT::default(); let _ = GetCursorPos(&mut q); let mut r = RECT::default(); let _ = GetWindowRect(win::h(j), &mut r); if std::env::var("ENCOSTA").is_ok() { let _ = SetCursorPos(r.right - 120, r.top + 14); std::thread::sleep(std::time::Duration::from_millis(330)); println!("achou o botao: {}", win::no_minimizar() == Some(j)) }
                println!("minimiza em {}ms", i.elapsed().as_millis()); win::comando(win::h(j), SC_MINIMIZE); if std::env::var("ENCOSTA").is_ok() { std::thread::sleep(std::time::Duration::from_millis(60)); let _ = SetCursorPos(q.x, q.y); } } continue; } if std::env::var("MOSTRA").is_ok() { for b in win::barras_do_windows() { let _ = ShowWindow(b, SW_SHOWNA); } continue; } if fecha.contains(c) { if let Some(j) = win::janelas().into_iter().find(|j| win::titulo(win::h(*j)).starts_with("Teste do Lumaero")) { println!("{c}ms fecha {}", win::titulo(win::h(j))); win::fechar(win::h(j)) } } else { let _ = PostMessageW(Some(barra), WM_LBUTTONDOWN, WPARAM(1), p); let _ = PostMessageW(Some(barra), WM_LBUTTONUP, WPARAM(0), p); } }
        let f = f.join().unwrap(); std::thread::sleep(std::time::Duration::from_millis(30)); let _ = UnregisterHotKey(None, 1); if falhou > 0 { println!("sem direito em {falhou} cliques") } let _ = SetForegroundWindow(antes); const L: usize = 341; const A: usize = 192;
        // clarao: um bloco que muda e volta em ate 6 quadros
        let m: Vec<Vec<i32>> = f.iter().map(|q| (0..12).flat_map(|b| (0..17).map(move |c| (b, c))).map(|(b, c)| { let mut s = 0; for y in (0..16).step_by(3) { for x in (0..20).step_by(4) { let o = ((b * 16 + y) * L + c * 20 + x) * 4; s += q.2[o] as i32 + q.2[o + 1] as i32 + q.2[o + 2] as i32 } } s / 90 }).collect()).collect();
        for j in 1..m.len() { let n: Vec<usize> = (0..204).filter(|c| (1..=6).any(|d| j + d < m.len() && { let (x, y, z) = (m[j - 1][*c], m[j][*c], m[j + d][*c]); (y - x).abs() > 14 && (y - z).abs() > 14 && (x - z).abs() < 6 })).collect(); let dock = n.iter().filter(|b| **b >= 187).count(); if n.len() >= 25 || dock >= 3 { println!("clarao em {}ms: {} blocos, linhas {}..{}", f[j].0, n.len(), n[0] / 17, n[n.len() - 1] / 17) } }
        for (k, c) in quando.iter().enumerate() { let q: Vec<_> = f.iter().filter(|q| q.0 >= *c && q.0 < c + 1000).collect(); println!("clique {k} em {c}ms: {} quadros, tempos {:?}", q.len(), q.iter().map(|q| q.0 - c).collect::<Vec<_>>());
            let n = q.len().min(48); let cols = 6; let lin = n.div_ceil(cols); let mut t = vec![0u8; L * cols * A * lin * 4]; for (z, q) in q.iter().take(n).enumerate() { for y in 0..A - 2 { let d = ((z / cols * A + y) * L * cols + z % cols * L) * 4; t[d..d + (L - 2) * 4].copy_from_slice(&q.2[y * L * 4..(y * L + L - 2) * 4]) } } t.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); if n > 0 { win::salvar_png(std::path::Path::new(&format!("{}/{nome}{k}.png", std::env::var("SAIDA").unwrap())), &t, (L * cols) as u32, (A * lin) as u32).unwrap(); } }
    } }
    /// Passa o mouse de DE ate ATE (x no segundo monitor) pelo dock que esta rodando, sem clicar, e devolve. Mede se a miniatura fica no meio do icone.
    #[test] #[ignore] fn passeio() { unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None);
        let n = |v: &str| std::env::var(v).unwrap().parse::<i32>().unwrap(); let (a, b) = (n("DE"), n("ATE")); let mut q = POINT::default(); let _ = GetCursorPos(&mut q); let f = std::thread::spawn(|| filmar_em(2600, 1920, 195 + 768 - 270, 1366, 270)); let i = Instant::now(); let mut u = (0, 0); let mut lista = vec![];
        while i.elapsed().as_millis() < 2500 { let t = i.elapsed().as_secs_f32(); let k = ((t - 1.) / 0.9).clamp(0., 1.); let k = k * k * (3. - 2. * k); let x = 1920 + a + ((b - a) as f32 * k) as i32 + if t < 1. { ((t * 9.).sin() * 14.) as i32 } else { 0 }; let _ = SetCursorPos(x, 943);
            let v = FindWindowW(w!("LumaeroPrevia"), None).unwrap_or_default(); if !v.is_invalid() { let mut r = RECT::default(); let _ = GetWindowRect(v, &mut r); let c = ((r.left + r.right) / 2 - 1920, r.right - r.left); if c != u { lista.push((i.elapsed().as_millis(), x - 1920, c.0, c.1)); u = c } } std::thread::sleep(std::time::Duration::from_millis(8)) }
        let _ = SetCursorPos(q.x, q.y); println!("(ms, mouse, meio da miniatura, largura) {lista:?}"); let f = f.join().unwrap(); let q: Vec<_> = f.iter().filter(|q| q.0 > 900).collect(); println!("{} quadros", q.len()); let (x0, w, h) = (500usize, 680usize, 270usize); let v: Vec<_> = q.iter().step_by(4).take(18).collect(); let mut t = vec![255u8; w * 3 * h * v.len().div_ceil(3) * 4];
        for (z, q) in v.iter().enumerate() { for y in 0..h { let d = ((z / 3 * h + y) * w * 3 + z % 3 * w) * 4; t[d..d + (w - 3) * 4].copy_from_slice(&q.2[(y * 1366 + x0) * 4..(y * 1366 + x0 + w - 3) * 4]) } } t.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); win::salvar_png(std::path::Path::new(&format!("{}/passeio.png", std::env::var("SAIDA").unwrap())), &t, w as u32 * 3, (h * v.len().div_ceil(3)) as u32).unwrap();
    } }
    /// Ritmo e peso da barra que esta rodando, com o mouse indo e voltando no dock do segundo monitor (sem clicar). DE, ATE.
    #[test] #[ignore] fn ritmo_ao_vivo() { unsafe {
        use windows::Win32::System::Threading::*; let n = |v: &str| std::env::var(v).unwrap().parse::<i32>().unwrap(); let (a, b) = (n("DE"), n("ATE")); let mut q = POINT::default(); let _ = GetCursorPos(&mut q);
        let hw = FindWindowW(w!("LumaeroBarra"), None).unwrap(); let mut pid = 0; GetWindowThreadProcessId(hw, Some(&mut pid)); let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).unwrap(); let gasto = || { let mut t = [windows::Win32::Foundation::FILETIME::default(); 4]; let [c, s, k, u] = &mut t; let _ = GetProcessTimes(p, c, s, k, u); let v = |f: &windows::Win32::Foundation::FILETIME| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 1e4; (v(k), v(u)) };
        let f = std::thread::spawn(|| filmar_em(5200, 1920, 195 + 768 - 80, 1366, 78)); let i = Instant::now(); let mut c0 = (0., 0.); let mut t0 = 0.;
        while i.elapsed().as_secs_f32() < 5.2 { let t = i.elapsed().as_secs_f32(); if t > 1. && t0 == 0. { c0 = gasto(); t0 = t } let x = 1920 + (a + b) / 2 + ((b - a) as f32 / 2. * (t * 2.6).sin()) as i32; let _ = SetCursorPos(x, 943); let _ = DwmFlush(); }
        let c1 = gasto(); let dt = (i.elapsed().as_secs_f32() - t0) as f64 * 10.; let _ = SetCursorPos(q.x, q.y); println!("peso: {:.1}% de um nucleo (sistema {:.1}, nosso {:.1})", (c1.0 + c1.1 - c0.0 - c0.1) / dt, (c1.0 - c0.0) / dt, (c1.1 - c0.1) / dt);
        let f = f.join().unwrap(); let mut difs = vec![]; let mut antes: Option<(u32, &Vec<u8>)> = None; for q in f.iter().filter(|q| q.0 > 1000) { let (t, px) = (q.0 as u32, &q.2); if let Some((u, v)) = antes { if v == px { continue; } difs.push(t - u) } antes = Some((t, px)) }
        difs.sort(); let s: u32 = difs.iter().sum(); if !difs.is_empty() { println!("imagens novas: {} em {} ms = {:.1} por segundo; intervalo meio {} ms, 95% ate {}, pior {}; atrasos (>25 ms): {}", difs.len(), s, difs.len() as f32 * 1000. / s as f32, difs[difs.len() / 2], difs[difs.len() * 95 / 100], difs[difs.len() - 1], difs.iter().filter(|d| **d > 25).count()) }
    } }
    #[test] fn mistura_parecida() { for t in crate::tema::Tema::todos() { for l in [t.receita().lente, t.receita_painel().lente].into_iter().flatten() { let m = l.mistura(); let f = |v: f32| { let c = Cor { r: v, g: v, b: v, a: 1. }; let (a, b) = (l.aplicar(c), Cor { r: v + (m.r - v) * m.a, g: v + (m.g - v) * m.a, b: v + (m.b - v) * m.a, a: 1. }); (a.r - b.r).abs().max((a.g - b.g).abs()).max((a.b - b.b).abs()) }; assert!(f(0.5) < 0.06 && f(0.2) < 0.16 && f(0.8) < 0.16, "{} {} {} {} {m:?}", t.nome, f(0.2), f(0.5), f(0.8)) } } }
    /// So olha: filma as barras que estao rodando enquanto a pessoa usa o PC e guarda os clarões (um pedaco muda e volta em ate 3 quadros).
    #[test] #[ignore] fn espiao() { unsafe {
        let pasta = std::env::var("SAIDA").unwrap(); let seg: u128 = std::env::var("SEG").map_or(12, |s| s.parse().unwrap()); let v: Vec<_> = [(0i32, 1040u32, 1920u32), (1920, 923, 1366)].map(|(t, y, l)| std::thread::spawn(move || (l as usize, filmar_em(seg * 1000, t, y, l, 40)))).into_iter().map(|t| t.join().unwrap()).collect();
        for (k, (l, f)) in v.iter().enumerate() { clarao(f, *l, &format!("{pasta}/clarao{k}.png")); }
    } }
    fn clarao(f: &[(u128, i32, Vec<u8>)], l: usize, sai: &str) -> usize {
        let m: Vec<Vec<i32>> = f.iter().map(|q| (0..l / 20).map(|c| { let mut s = 0; for y in [3usize, 20, 37] { for x in (0..20).step_by(4) { let o = (y * l + c * 20 + x) * 4; s += q.2[o] as i32 + q.2[o + 1] as i32 + q.2[o + 2] as i32 } } s / 45 }).collect()).collect(); let mut ruins = vec![];
        for j in 1..m.len() { let n = (0..l / 20).filter(|c| (1..=3).any(|d| j + d < m.len() && { let (x, y, z) = (m[j - 1][*c], m[j][*c], m[j + d][*c]); (y - x).abs() > 14 && (y - z).abs() > 14 && (x - z).abs() < 7 })).count(); if n >= 4 { ruins.push((j, n)) } }
        println!("{} quadros, {} com clarao; {:?}", f.len(), ruins.len(), ruins.iter().take(16).map(|(j, n)| (f[*j].0, *n)).collect::<Vec<_>>());
        let mut t = vec![]; for (j, _) in ruins.iter().take(8) { for q in [j - 1, *j, (j + 1).min(f.len() - 1), (j + 2).min(f.len() - 1)] { t.extend_from_slice(&f[q].2) } t.extend(std::iter::repeat_n(0u8, l * 16)) } if !t.is_empty() { t.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); let h = t.len() / l / 4; win::salvar_png(std::path::Path::new(sai), &t, l as u32, h as u32).unwrap(); } ruins.len()
    }
    /// Como a pessoa arrasta: uma janela grande com desenho entra e sai de tras do vidro, em curvas, com outra janela no fundo.
    #[test] #[ignore] fn entra_e_sai() { unsafe {
        let _ = windows::Win32::System::Ole::OleInitialize(None); let viva = std::env::var("VIVA").is_ok(); let base = if viva { 923 } else { 780 }; let largo = std::env::var("LARGO").is_ok(); unsafe extern "system" fn d(h: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(h, m, a, l) } RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(d), lpszClassName: w!("LumaeroVidro"), ..Default::default() }); vigiar();
        let topo = |h: HWND| { let _ = SetWindowPos(h, Some(if viva { HWND_NOTOPMOST } else { HWND_TOPMOST }), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }; let fundo = cria(WINDOW_EX_STYLE(0), 1920, base - 330, 1366, 370, 0); topo(fundo);
        let (tx, rx) = std::sync::mpsc::channel(); let anda = std::thread::spawn(move || { let h = cria(WINDOW_EX_STYLE(0), 2100, base - 320, 800, 300, 1); let _ = SetWindowPos(h, Some(if viva { HWND_NOTOPMOST } else { HWND_TOPMOST }), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); bombear(200); tx.send(()).unwrap(); let i = Instant::now();
            while i.elapsed().as_millis() < 8000 { let k = i.elapsed().as_secs_f32(); let _ = SetWindowPos(h, None, 2200 + ((k * 2.3).sin() * 200.) as i32, base - 290 + ((k * 7.).sin() * 45.) as i32, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); bombear(4) } let _ = DestroyWindow(h); }); rx.recv().unwrap();
        let v = (!viva).then(|| { let v = Vidro::novo(None, true, false, Receita { cor: Cor { r: 0., g: 0., b: 0., a: 0. }, borrao: 0., lente: Some(Lente { sigma: if largo { 30. } else { 3. }, m: [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]], forca: 1. }) }).unwrap(); v.mover(RECT { left: 1920, top: base, right: 3286, bottom: base + 40 }); v });
        let filma = std::thread::spawn(move || filmar_de(7000, base as u32, 40)); let mut m = MSG::default(); while !filma.is_finished() { let _ = MsgWaitForMultipleObjects(None, false, 20, QS_ALLINPUT); while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); } } let f = filma.join().unwrap(); anda.join().unwrap(); drop(v); let _ = DestroyWindow(fundo);
        // a direita, longe da janela, nada pode mudar nunca
        let longe = f.windows(2).skip(5).filter(|q| (1290usize..1360).step_by(6).any(|x| { let o = (20 * 1366 + x) * 4 + 1; q[0].2[o].abs_diff(q[1].2[o]) > 6 })).count(); println!("mudou longe da janela em {longe} quadros"); clarao(&f, 1366, &format!("{}/entra.png", std::env::var("SAIDA").unwrap()));
    } }
    /// A borda da janela no vidro contra a borda dela de verdade, logo acima, no mesmo quadro. VIVA=1 mede a barra que esta rodando.
    #[test] #[ignore] fn sincronia() { unsafe {
        let _ = windows::Win32::System::Ole::OleInitialize(None); let viva = std::env::var("VIVA").is_ok(); let ritmo = viva || std::env::var("RITMO").is_ok(); let base = if viva { 923 } else { 780 }; unsafe extern "system" fn d(h: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(h, m, a, l) }
        use windows::Win32::Graphics::Gdi::*; RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(d), lpszClassName: w!("LumaeroVidro"), ..Default::default() }); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(d), lpszClassName: w!("LumaeroArrasto"), hbrBackground: HBRUSH(GetStockObject(WHITE_BRUSH).0), ..Default::default() }); vigiar();
        let fundo = cria(WINDOW_EX_STYLE(0), 1920, base - 60, 1366, if viva { 100 } else { 130 }, 0); if viva { let _ = SetWindowPos(fundo, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
        let (tx, rx) = std::sync::mpsc::channel(); let anda = std::thread::spawn(move || { let ex = WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | if viva { WINDOW_EX_STYLE(0) } else { WS_EX_TOPMOST }; let h = CreateWindowExW(ex, w!("LumaeroArrasto"), w!("Lumaero"), WS_POPUP, 2300, base - 40, 420, 90, None, None, None, None).unwrap(); let _ = ShowWindow(h, SW_SHOWNOACTIVATE); if viva { let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); let _ = SetWindowPos(h, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } bombear(200); tx.send(()).unwrap();
            let i = Instant::now(); while i.elapsed().as_millis() < 6200 { let k = i.elapsed().as_secs_f32(); let _ = SetWindowPos(h, None, if ritmo { 2920 + ((k * 11.).sin() * 65.) as i32 } else { 2350 + ((k * 3.).sin() * 330.) as i32 }, base - 40, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); bombear(1) } let _ = DestroyWindow(h); }); rx.recv().unwrap();
        let v = (!viva).then(|| { let v = Vidro::novo(None, true, false, Receita { cor: Cor { r: 0., g: 0., b: 0., a: 0. }, borrao: 0., lente: Some(Lente { sigma: if std::env::var("LARGO").is_ok() { 30. } else { 3. }, m: [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]], forca: 1. }) }).unwrap(); v.mover(RECT { left: 1920, top: base, right: 3286, bottom: base + 40 }); v });
        let filma = std::thread::spawn(move || filmar_de(5500, base as u32 - 20, 60)); let mut m = MSG::default(); while !filma.is_finished() { let _ = MsgWaitForMultipleObjects(None, false, 20, QS_ALLINPUT); while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); } } let f = filma.join().unwrap(); anda.join().unwrap(); drop(v); let _ = DestroyWindow(fundo);
        if std::env::var("FITA").is_ok() { let mut t = vec![]; for q in f.iter().skip(40).take(20) { for l in 0..60 { t.extend_from_slice(&q.2[(l * 1366 + 850) * 4..(l * 1366 + 1250) * 4]) } } t.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); win::salvar_png(std::path::Path::new(&std::env::var("FITA").unwrap()), &t, 400, 1200).unwrap(); }
        // com borrao largo, nenhuma mudanca pode ser brusca; se for, e rastro
        if std::env::var("LARGO").is_ok() { let duro: Vec<i32> = f.iter().skip(5).map(|q| [30usize, 40, 50].iter().flat_map(|l| (4..1090).map(move |x| (l, x))).map(|(l, x)| { let g = |x: usize| q.2[(l * 1366 + x) * 4 + 1] as i32; (g(x + 3) - g(x)).abs() }).max().unwrap()).collect(); let ruins = duro.iter().filter(|v| **v > 12).count(); println!("rastro em {ruins} de {} quadros, pior degrau {}", duro.len(), duro.iter().max().unwrap()); return; }
        // onde comeca o claro em cada linha: a de cima e a janela, a de baixo e o vidro
        let borda = |p: &[u8], l: usize| { let g = |x: usize| p[(l * 1366 + x) * 4 + 1] as i32; let (a, b) = (g(if ritmo { 926 } else { 2 }), (0..12).map(|k| g(if ritmo { 930 + k * 14 } else { k * 86 })).max().unwrap()); if b - a < 25 { return None; } (if ritmo { 926 } else { 0 }..1100).find(|x| g(*x) > (a + b) / 2 && g(*x + 8) > (a + b) / 2).map(|x| x as i32) }; let mut d: Vec<i32> = f.iter().filter_map(|q| Some((borda(&q.2, 6)? - borda(&q.2, if viva { 57 } else { 40 })?).abs())).collect(); let n = d.len().max(1); let juntos = d.iter().filter(|v| **v <= 2).count(); println!("{}", d.iter().map(|v| match v { 0..=2 => '.', 3..=14 => '1', 15..=28 => '2', _ => '#' }).collect::<String>()); d.sort(); println!("{} quadros, {n} medidos; juntos {}%; meio {} px, 90% ate {} px, pior {} px", f.len(), juntos * 100 / n, d[n / 2], d[n * 9 / 10], d[n - 1]);
    } }
    /// Uma janela grande e branca, com moldura, arrastada depressa por baixo da barra que esta rodando agora.
    #[test] #[ignore] fn arrasto_rapido() { unsafe {
        let _ = windows::Win32::System::Ole::OleInitialize(None);
        let anda = std::thread::spawn(|| { use windows::Win32::Graphics::Gdi::*; unsafe extern "system" fn d(h: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(h, m, a, l) } RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(d), lpszClassName: w!("LumaeroArrasto"), hbrBackground: HBRUSH(GetStockObject(WHITE_BRUSH).0), ..Default::default() });
            let h = CreateWindowExW(WS_EX_NOACTIVATE, w!("LumaeroArrasto"), w!("Lumaero teste"), WS_OVERLAPPEDWINDOW, 2200, 560, 600, 500, None, None, None, None).unwrap(); let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW); let _ = SetWindowPos(h, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            let i = Instant::now(); while i.elapsed().as_millis() < 6500 { let k = i.elapsed().as_secs_f32(); let _ = SetWindowPos(h, None, 2300 + ((k * 4.).sin() * 260.) as i32, 560 + ((k * 3.).cos() * 60.) as i32, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); bombear(1) } let _ = DestroyWindow(h); });
        std::thread::sleep(std::time::Duration::from_millis(600)); let f = filmar(5400); anda.join().unwrap(); assert!(f.len() > 60, "so {} quadros", f.len());
        // piscada: um trecho que muda de repente e volta logo depois. A borda da janela passando muda uma vez so
        let ponto = |p: &[u8], c: usize| (0..16).map(|k| p[(3 * 1366 + c + k) * 4 + 1] as i32 + p[(36 * 1366 + c + k) * 4 + 1] as i32).sum::<i32>() / 32; let m: Vec<Vec<i32>> = f.iter().map(|q| (0..1040 / 16).map(|c| ponto(&q.2, c * 16)).collect()).collect();
        let pisca = |j: usize| (0..m[0].len()).filter(|c| (1..=3).any(|d| j + d < m.len() && { let (x, y, z) = (m[j - 1][*c], m[j][*c], m[j + d][*c]); (y - x).abs() > 8 && (y - z).abs() > 8 && (x - z).abs() < 5 })).count(); let quantos: Vec<usize> = (1..m.len()).map(pisca).collect(); let ruins: Vec<usize> = (1..m.len()).filter(|j| quantos[*j - 1] > 0).collect();
        println!("{} quadros, {} piscadas; perdidos {}; mudou de verdade em {} quadros", f.len(), ruins.len(), f.iter().map(|q| q.1 - 1).sum::<i32>(), (1..m.len()).filter(|j| m[*j] != m[*j - 1]).count()); println!("trechos piscando em cada: {:?}", ruins.iter().take(20).map(|j| (f[*j].0, quantos[*j - 1])).collect::<Vec<_>>());
        for j in ruins.iter().take(6) { for c in 0..m[0].len() { let v: Vec<i32> = (j.saturating_sub(3)..(j + 5).min(m.len())).map(|k| m[k][c]).collect(); let (x, y) = (m[j - 1][c], m[*j][c]); if (x - y).abs() > 8 { println!("  quadro {j} x={} valores {v:?}", c * 16) } } }
        let mut fita: Vec<u8> = vec![]; let quais: Vec<usize> = if ruins.is_empty() { (0..12).map(|k| k * f.len() / 12).collect() } else { ruins.iter().take(5).flat_map(|j| [j.saturating_sub(1), *j, (*j + 1).min(f.len() - 1)]).collect() }; for j in quais { fita.extend_from_slice(&f[j].2) } fita.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); let h = fita.len() / 1366 / 4; win::salvar_png(std::path::Path::new(&format!("{}/rapido.png", std::env::var("SAIDA").unwrap())), &fita, 1366, h as u32).unwrap();
    } }
    #[test] #[ignore] fn quantas_apagam() { unsafe {
        let _ = windows::Win32::System::Ole::OleInitialize(None); unsafe extern "system" fn d(h: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(h, m, a, l) } RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(d), lpszClassName: w!("LumaeroVidro"), ..Default::default() });
        let fundo = cria(WINDOW_EX_STYLE(0), 2100, 600, 1170, 200, 0); // cinza 0x303030 = 48
        { let mut falhas = [0u32; 6]; for _ in 0..7 {
            let v: Vec<_> = (0..6).map(|i| { let p = Lente { sigma: if i < 3 { 3. } else { 30. }, m: [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]], forca: 1. }; let v = Vidro::novo(None, true, false, Receita { cor: Cor { r: 0., g: 0., b: 0., a: 0. }, borrao: 0., lente: Some(p) }).unwrap(); let x = 2110 + i * 192; v.mover(RECT { left: x, top: 660, right: x + 182, bottom: 760 }); v }).collect();
            bombear(220); let t = windows::Win32::Graphics::Gdi::GetDC(None); for i in 0..6 { let c = windows::Win32::Graphics::Gdi::GetPixel(t, 2110 + i * 192 + 90, 710).0 & 255; if c < 40 { falhas[i as usize] += 1 } } windows::Win32::Graphics::Gdi::ReleaseDC(None, t); drop(v); bombear(30)
        } println!("apagadas por vidro {falhas:?} de 7"); assert_eq!(falhas, [0; 6]) } let _ = DestroyWindow(fundo);
    } }
    /// O vidro de cada sistema sobre listras, no segundo monitor: SAIDA=pasta cargo test lentes_ao_vivo -- --ignored --nocapture
    #[test] #[ignore] fn lentes_ao_vivo() { unsafe {
        let _ = windows::Win32::System::Ole::OleInitialize(None); unsafe extern "system" fn d(h: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(h, m, a, l) } RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(d), lpszClassName: w!("LumaeroVidro"), ..Default::default() });
        let fundo = cria(WINDOW_EX_STYLE(0), 2100, 600, 1170, 200, 1); let c = |h: u32| { let f = |d: u32| ((h >> d) & 255) as f32 / 255.; Cor { r: f(16), g: f(8), b: f(0), a: f(24) } };
        let l = [Lente::aero7(c(0x6B74B8FC)), Lente::cor(3., c(0x45409EFE)), Lente::acrilico(c(0xFF202020), 0.5, 0.96, 0.2), Lente::acrilico(c(0xFFF3F3F3), 0., 0.9, 0.22), Lente::vivo(30., 1.8, c(0x66F6F7FA)), Lente::cor(4., c(0x08FFFFFF))];
        let v: Vec<_> = l.iter().enumerate().map(|(i, l)| { let v = Vidro::novo(None, true, true, Receita { cor: c(0x40FF0000), borrao: 0.3, lente: Some(*l) }).unwrap(); println!("{i}: copia {}", v.copia.borrow().is_some()); if i == 4 { v.curvar(24.) } let x = 2110 + i as i32 * 192; v.mover(RECT { left: x, top: 660, right: x + 182, bottom: 760 }); v }).collect();
        bombear(500); foto(2100, 600, 1170, 200, "lentes"); let le = |x: i32| { let s = win::Superficie::nova(182, 100).unwrap(); let t = windows::Win32::Graphics::Gdi::GetDC(None); let _ = windows::Win32::Graphics::Gdi::BitBlt(s.dc, 0, 0, 182, 100, Some(t), x, 690, windows::Win32::Graphics::Gdi::SRCCOPY); windows::Win32::Graphics::Gdi::ReleaseDC(None, t); s.pixels().to_vec() };
        let x = 2110 + 5 * 192; let alvo = RECT { left: x, top: 690, right: x + 182, bottom: 790 }; for y in [667, 673, 681, 690] { v[5].mover(RECT { top: y, bottom: y + 100, ..alvo }); bombear(40) } bombear(200); let andou = le(x); let nova = Vidro::novo(None, true, true, Receita { cor: c(0x40FF0000), borrao: 0.3, lente: Some(l[5]) }).unwrap(); v[5].esconder(); nova.mover(alvo); bombear(400); let nasceu = le(x);
        let dif = andou.iter().zip(&nasceu).filter(|(a, b)| a.abs_diff(**b) > 16).count() * 100 / andou.len(); println!("diferenca {dif}%"); assert!(dif < 3); drop(v); let _ = DestroyWindow(fundo);
    } }
    #[test] fn contas_dos_vidros() {
        let c = Cor { r: 0.4549, g: 0.7216, b: 0.9882, a: 0.4196 }; let l = Lente::aero7(c); let v = l.aplicar(Cor { r: 1., g: 1., b: 1., a: 1. }); assert!((v.r - (0.49 + 0.51 * 0.4549)).abs() < 0.002 && (v.b - (0.49 + 0.51 * 0.9882)).abs() < 0.002);
        let p = l.aplicar(Cor { r: 0., g: 0., b: 0., a: 1. }); assert!((p.g - 0.08 * 0.7216).abs() < 0.002); let a = Lente::acrilico(Cor { r: 0.125, g: 0.125, b: 0.125, a: 1. }, 0.5, 0.96, 0.2); for f in [0., 1.] { let v = a.aplicar(Cor { r: f, g: f, b: f, a: 1. }); assert!((v.r - (0.12 + 0.04 * f)).abs() < 0.002, "{v:?}") }
    }
}
