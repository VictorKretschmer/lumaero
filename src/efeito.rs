//! Animacoes de minimizar e de voltar. A placa de video monta a janela viva em tiras, sem arredondar pixels.
use crate::{composto::{Composto, Trapezio}, tema::AoMinimizar, win};
use std::{cell::{Cell, RefCell}, collections::HashMap, ffi::c_void, sync::{atomic::{AtomicBool, Ordering::Relaxed}, Arc}, time::{Duration, Instant}};
use windows::{
    core::w,
    Win32::{Foundation::*, Graphics::{Dwm::*, Gdi::*}, System::{LibraryLoader::GetModuleHandleW, Registry::*}, UI::WindowsAndMessaging::*},
};

/// Em quantas tiras cada efeito corta a janela.
fn fatias(t: AoMinimizar) -> usize { match t { AoMinimizar::Genio => 40, AoMinimizar::Liquido => 36, AoMinimizar::Persiana => 22, AoMinimizar::Tiras => 18, AoMinimizar::Xp => 32, _ => 1 } }
const TIQUE: u32 = WM_APP + 9;

/// Para onde a janela vai: icone na tela, monitor e o efeito de ir e o de voltar.
#[derive(Clone, Copy)]
pub struct Destino { pub icone: RECT, pub monitor: RECT, pub tipo: AoMinimizar, pub volta: AoMinimizar,
    /// A janela mais baixa das barras: a animacao passa por tras dela, como as janelas de verdade.
    pub barra: isize }
/// `depois`: a janela ja estava chegando quando pediram para minimizar de novo.
struct Efeito { foto: Option<Foto>, parado: u8, destino: Destino, depois: bool, hwnd: HWND, comp: Option<Composto>, de: [f32; 4], ic: [f32; 4], tipo: AoMinimizar, volta: bool, janela: isize, ini: Instant, tempo: f32, chamou: Option<Instant>, pronta: Option<Instant>, fim: Arc<AtomicBool>, pendente: Arc<AtomicBool> }
thread_local! {
    /// Cada janela tem a sua animacao; mexer em um app nao corta a de outro.
    static ATUAIS: RefCell<Vec<Efeito>> = const { RefCell::new(vec![]) }; static NATIVA: Cell<(u32, i32)> = const { Cell::new((0, 0)) }; static BAIXADA: Cell<isize> = const { Cell::new(0) }; pub static DESTINO: Cell<Option<Destino>> = const { Cell::new(None) };
    /// Ultimo lugar de cada janela aberta e se estava maximizada: e para la que ela volta.
    static LUGARES: RefCell<HashMap<isize, (RECT, bool)>> = RefCell::new(HashMap::new());
}

/// Anota onde as janelas estao; as que fecharam saem da lista.
pub fn lembrar(js: &[isize]) { LUGARES.with_borrow_mut(|l| { l.retain(|j, _| js.contains(j)); for j in js { anotar(l, *j) } }) }
fn anotar(l: &mut HashMap<isize, (RECT, bool)>, j: isize) { let w = win::h(j); unsafe { if !IsIconic(w).as_bool() { if let Some(r) = visivel(w).filter(|r| r.left > -30000) { l.insert(j, (r, IsZoomed(w).as_bool())); } } } }
/// Onde a janela aparece aberta: o lugar anotado, se ela ainda vai voltar do mesmo jeito.
pub fn lugar(j: isize) -> Option<RECT> { let w = win::h(j); LUGARES.with_borrow_mut(|l| { anotar(l, j); if !unsafe { IsIconic(w) }.as_bool() { return visivel(w); } let cheia = win::volta_cheia(w); l.get(&j).filter(|x| x.1 == cheia).map(|x| x.0).or_else(|| visivel(w)) }) }
/// So o que se ve da janela. O Windows poe em volta uma borda transparente, que a copia viva nao tem; com ela a copia sairia maior e daria um pulo.
fn visivel(w: HWND) -> Option<RECT> { unsafe {
    let r = win::lugar_real(w)?; if !IsIconic(w).as_bool() { let mut v = RECT::default(); return Some(if DwmGetWindowAttribute(w, DWMWA_EXTENDED_FRAME_BOUNDS, &mut v as *mut _ as *mut c_void, size_of::<RECT>() as u32).is_ok() && v.right > v.left { v } else { r }); }
    if GetWindowLongPtrW(w, GWL_STYLE) as u32 & WS_THICKFRAME.0 == 0 { return Some(r); } let m = GetSystemMetrics(SM_CXSIZEFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER); let cheia = win::volta_cheia(w); let m = if cheia { m } else { m - 1 };
    Some(RECT { left: r.left + m, top: r.top + if cheia { m } else { 0 }, right: r.right - m, bottom: r.bottom - m })
} }

/// Animacao do proprio Windows, desligada so enquanto a nossa roda.
fn animacao_do_windows(nova: Option<i32>) -> i32 {
    let mut a = ANIMATIONINFO { cbSize: size_of::<ANIMATIONINFO>() as u32, iMinAnimate: nova.unwrap_or(0) };
    unsafe { let _ = SystemParametersInfoW(if nova.is_some() { SPI_SETANIMATION } else { SPI_GETANIMATION }, a.cbSize, Some(&mut a as *mut _ as *mut c_void), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); } a.iMinAnimate
}

/// Abrir, fechar e maximizar usam a animacao do Windows, que muita gente tem desligada. Com o Lumaero ativo ela fica ligada,
/// so na memoria: nada e gravado, e ao desligar volta a escolha da pessoa.
pub fn animar_janelas(sim: bool) { let v = if sim { 1 } else { escolha_da_pessoa() }; let (n, _) = NATIVA.get(); if n > 0 { NATIVA.set((n, v)) } else if animacao_do_windows(None) != v { animacao_do_windows(Some(v)); } }
/// O que esta gravado no Windows, e nao o que vale agora: serve ate se o Lumaero cair no meio de uma animacao.
fn escolha_da_pessoa() -> i32 { let mut t = [0u16; 8]; let mut n = 16u32; let ok = unsafe { RegGetValueW(HKEY_CURRENT_USER, w!("Control Panel\\Desktop\\WindowMetrics"), w!("MinAnimate"), RRF_RT_REG_SZ, None, Some(t.as_mut_ptr() as *mut _), Some(&mut n)) }.is_ok(); (!ok || t[0] != b'0' as u16) as i32 }

/// Desligada na primeira animacao nossa e devolvida quando a ultima acaba.
fn segurar_nativa() { let (n, v) = NATIVA.get(); let v = if n == 0 { let v = animacao_do_windows(None); if v != 0 { animacao_do_windows(Some(0)); } v } else { v }; NATIVA.set((n + 1, v)) }
fn soltar_nativa() { let (n, v) = NATIVA.get(); NATIVA.set((n.saturating_sub(1), v)); if n == 1 && v != 0 { animacao_do_windows(Some(v)); } }
const JUNTAS: usize = 4;

fn duracao(t: AoMinimizar) -> f32 { match t { AoMinimizar::Genio => 0.5, AoMinimizar::Elastico | AoMinimizar::Liquido => 0.46, AoMinimizar::Tv | AoMinimizar::Arco | AoMinimizar::Tiras => 0.42, AoMinimizar::Win7 | AoMinimizar::Dissolver | AoMinimizar::Win10 => 0.25, AoMinimizar::Win11 => 0.3, AoMinimizar::Xp => 0.24, _ => 0.32 } }
fn suave(k: f32) -> f32 { let k = k.clamp(0., 1.); k * k * (3. - 2. * k) }
fn entre(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }

/// Forma de uma tira da janela (de `v0` a `v1`, do topo para a base). `k` 0 = aberta, 1 = dentro do icone.
fn fatia(tipo: AoMinimizar, de: [f32; 4], ic: [f32; 4], v0: f32, v1: f32, k: f32) -> Trapezio {
    let reto = |r: [f32; 4]| [(r[0], r[2], r[1]), (r[0], r[2], r[3])]; let tira = |r: [f32; 4]| [r[0], entre(r[1], r[3], v0), r[2], entre(r[1], r[3], v1)]; let todo = |q: f32| -> [f32; 4] { std::array::from_fn(|i| entre(de[i], ic[i], q)) }; let (cx, cy) = ((de[0] + de[2]) / 2., (de[1] + de[3]) / 2.);
    match tipo {
        AoMinimizar::Liquido => { let r = todo(suave(k)); [v0, v1].map(|v| { let d = (v * 7. + k * 11.).sin() * (std::f32::consts::PI * k).sin() * (r[2] - r[0]) * 0.07; (r[0] + d, r[2] + d, entre(r[1], r[3], v)) }) }
        // recua um pouco antes de ir, como um elastico
        AoMinimizar::Elastico => reto(tira(todo(k * k * (2.9 * k - 1.9)))),
        // TV antiga: vira uma linha de luz e depois um ponto
        AoMinimizar::Tv => { let (a, l) = (1. - suave(k / 0.55), 1. - suave((k - 0.5) / 0.5)); let (mw, mh) = ((de[2] - de[0]) / 2. * l, ((de[3] - de[1]) / 2. * a).max(1.5)); reto(tira([cx - mw, cy - mh, cx + mw, cy + mh])) }
        AoMinimizar::Persiana => { let r = tira(de); let d = 60. * k * k; reto([r[0], r[1] + d, r[2], r[1] + d + (r[3] - r[1]) * (1. - suave(k))]) }
        AoMinimizar::Tiras => { let r = tira(de); let par = (v0 / (v1 - v0).max(0.001)).round() as i32 % 2 == 0; let d = (de[2] - de[0]) * 1.1 * k * k * if par { 1. } else { -1. }; reto([r[0] + d, r[1], r[2] + d, r[3]]) }
        AoMinimizar::Arco => { let r = todo(suave(k)); let d = -4. * k * (1. - k) * 170.; reto(tira([r[0], r[1] + d, r[2], r[3] + d])) }
        AoMinimizar::Dissolver => { let q = 1. - 0.09 * suave(k); let (mw, mh) = ((de[2] - de[0]) / 2. * q, (de[3] - de[1]) / 2. * q); reto(tira([cx - mw, cy - mh, cx + mw, cy + mh])) }
        AoMinimizar::Genio => {
            // no Mac o funil se forma na primeira metade e a janela comeca a descer um pouco antes de ele acabar
            let topo = entre(de[1], ic[1], suave((k - 0.4) / 0.6)); let base = entre(de[3], ic[3], suave(k / 0.5)); let abre = suave(k / 0.5);
            [v0, v1].map(|v| { let y = entre(topo, base, v); let f = abre * suave((y - de[1]) / (ic[1] - de[1]).max(1.)); (entre(de[0], ic[0], f), entre(de[2], ic[2], f), y) })
        }
        // deita um pouco para tras, encolhe em direcao ao botao e some antes de chegar
        AoMinimizar::Win7 => { let q = 0.6 * (1. - (1. - k.clamp(0., 1.)).powi(2)); let r = todo(q); let d = (r[2] - r[0]) * 0.07 * q / 0.6; [v0, v1].map(|v| (r[0] + d * (1. - v), r[2] - d * (1. - v), entre(r[1], r[3], v))) }
        // 10: encolhe depressa rumo a barra e apaga no caminho. 11: vai ate o icone, saindo rapido e chegando devagar
        // XP: a janela some e so a faixa do titulo voa ate o botao
        AoMinimizar::Xp => if k <= 0. { reto(tira(de)) } else { let k = k.min(1.); let a = (de[3] - de[1]) * v1; let r = [entre(de[0], ic[0], k), entre(de[1], ic[1], k), entre(de[2], ic[2], k)]; if v0 <= 0. { reto([r[0], r[1], r[2], r[1] + entre(a, ic[3] - ic[1], k)]) } else { reto([r[0], r[1], r[0] + 0.5, r[1] + 0.01]) } },
        AoMinimizar::Win10 => reto(tira(todo(0.72 * (1. - (1. - k.clamp(0., 1.)).powi(3))))),
        AoMinimizar::Win11 => { let q = 1. - (1. - k.clamp(0., 1.)).powi(3); let mut r = todo(q); let m = (ic[0] + ic[2]) / 2.; let f = (r[2] - r[0]) * 0.04 * (std::f32::consts::PI * k).sin(); r[0] += f * if cx < m { 1. } else { 0. }; r[2] -= f * if cx < m { 0. } else { 1. }; reto(tira(r)) }
        AoMinimizar::Queda => { let d = (ic[3] - de[1]) * k * k; reto(tira([de[0], de[1] + d, de[2], de[3] + d])) }
        _ => reto(tira(todo(suave(k)))),
    }
}
fn alfa(t: AoMinimizar, k: f32) -> f32 { match t { AoMinimizar::Genio => 1. - suave((k - 0.95) / 0.05), AoMinimizar::Tv => 1. - suave((k - 0.88) / 0.12), AoMinimizar::Elastico | AoMinimizar::Arco | AoMinimizar::Liquido => 1. - suave((k - 0.7) / 0.3), AoMinimizar::Xp => 1. - suave((k - 0.96) / 0.04), AoMinimizar::Win7 => 1. - suave(k / 0.9), AoMinimizar::Win10 => 1. - suave(k / 0.8), AoMinimizar::Win11 => 1. - suave((k - 0.25) / 0.6), AoMinimizar::Dissolver => 1. - k, _ => 1. - k * k } }

fn iniciar(j: isize, volta: bool) -> bool {
    encerrar(|v| v.iter().position(|e| e.janela == j)); encerrar(|v| (v.len() >= JUNTAS).then_some(0)); if nossa(j) && !crate::ajustes::firmar(win::h(j)) { return false; }
    montar(j, volta).map(Efeito::comecar).is_some()
}
/// O primeiro quadro pronto, sem mostrar nada ainda.
fn montar(j: isize, volta: bool) -> Option<Efeito> {
    let d = DESTINO.get()?; let tipo = if volta { d.volta } else { d.tipo }; if tipo == AoMinimizar::Nada { return None; }
    unsafe {
        let alvo = win::h(j); let de = lugar(j)?;
        // o quadro cobre a janela e o caminho ate o icone
        let q = RECT { left: de.left.min(d.monitor.left), top: de.top.min(d.monitor.top), right: de.right.max(d.monitor.right), bottom: de.bottom.max(d.monitor.bottom) }; let m = GetModuleHandleW(None).ok()?;
        let ex = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_NOREDIRECTIONBITMAP; let Ok(hw) = CreateWindowExW(ex, w!("LumaeroEfeito"), None, WS_POPUP, q.left, q.top, q.right - q.left, q.bottom - q.top, None, None, Some(m.into()), None) else { return None }; let _ = SetLayeredWindowAttributes(hw, COLORREF(0), 255, LWA_ALPHA);
        let Some(comp) = Composto::novo(hw, alvo, fatias(tipo)) else { let _ = DestroyWindow(hw); return None }; let l = |r: RECT| [r.left - q.left, r.top - q.top, r.right - q.left, r.bottom - q.top].map(|v| v as f32);
        segurar_nativa(); let e = Efeito { foto: None, parado: 0, destino: d, depois: false, hwnd: hw, comp: Some(comp), de: l(de), ic: l(d.icone), tipo, volta, janela: j, ini: Instant::now(), tempo: duracao(tipo), chamou: None, pronta: None, fim: Arc::default(), pendente: Arc::default() };
        e.quadro(0.); Some(e)
    }
}
impl Efeito { fn comecar(mut self) {
    unsafe {
        let (hw, d) = (self.hwnd, self.destino); let _ = SetWindowPos(hw, Some(if d.barra != 0 { win::h(d.barra) } else { HWND_TOPMOST }), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW); let _ = DwmFlush(); self.ini = Instant::now();
        // outra linha espera a tela e avisa: um quadro por atualizacao do monitor, sem fila
        let (fim, pendente, h) = (self.fim.clone(), self.pendente.clone(), hw.0 as isize); std::thread::spawn(move || while !fim.load(Relaxed) { if DwmFlush().is_err() { std::thread::sleep(Duration::from_millis(8)) } if !pendente.swap(true, Relaxed) && PostMessageW(Some(win::h(h)), TIQUE, WPARAM(0), LPARAM(0)).is_err() { break } });
        ATUAIS.with_borrow_mut(|v| v.push(self))
    }
} }
thread_local! { static QUENTE: RefCell<Option<Efeito>> = const { RefCell::new(None) }; }
/// O mouse chegou no botao de minimizar da janela: a animacao fica montada atras dela, no mesmo lugar. Quando a janela some, a copia ja esta la, sem buraco.
pub fn aquecer(j: isize) {
    if quente() == j || animando(j) || nossa(j) { return; } esfriar(); let Some(e) = montar(j, false) else { return }; unsafe { let _ = SetWindowPos(e.hwnd, Some(win::h(j)), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW); } QUENTE.set(Some(e))
}
pub fn quente() -> isize { QUENTE.with_borrow(|q| q.as_ref().map_or(0, |e| e.janela)) }
pub fn esfriar() { let q = QUENTE.take(); drop(q) }
fn nossa(j: isize) -> bool { win::classe(win::h(j)) == "LumaeroAjustes" }
pub fn animando(j: isize) -> bool { ATUAIS.with_borrow(|v| v.iter().any(|e| e.janela == j)) }
/// Para onde vai a janela destas que esta em movimento: true = voltando para a tela.
pub fn rumo(js: &[isize]) -> Option<(isize, bool)> { ATUAIS.with_borrow(|v| v.iter().rev().find(|e| js.contains(&e.janela)).map(|e| (e.janela, e.volta && !e.depois))) }
/// A ultima que foi minimizada por aqui: clicar de novo traz a mesma de volta.
pub fn baixada() -> isize { BAIXADA.get() }
fn trazer(j: isize) { std::thread::spawn(move || win::ativar(win::h(j))); }
/// Termina na hora a que estiver rodando, sem perder a janela que estava voltando.
fn encerrar(qual: impl Fn(&[Efeito]) -> Option<usize>) { let e = ATUAIS.with_borrow_mut(|v| qual(v).map(|i| v.remove(i))); if let Some(e) = e { if nossa(e.janela) { crate::ajustes::soltar(win::h(e.janela)) } if e.volta && e.chamou.is_none() { trazer(e.janela) } } }
/// Quanto a foto espera depois que a janela real voltou (para ela se pintar inteira) e quanto leva para se apagar.
const ESPERA: u128 = 110; const APAGA: f32 = 0.12;

/// O que esta na tela no fim da animacao, parado. A copia viva pisca no instante em que o Windows restaura a janela; a foto nao.
struct Foto { hwnd: HWND, sup: win::Superficie, r: RECT }
impl Foto {
    /// Fica logo abaixo de `acima`, no mesmo lugar do quadro da animacao.
    fn tirar(r: RECT, acima: HWND) -> Option<Foto> { unsafe {
        let (w, a) = (r.right - r.left, r.bottom - r.top); if w < 1 || a < 1 { return None; } let mut sup = win::Superficie::nova(w, a).ok()?; let tela = GetDC(None); let ok = BitBlt(sup.dc, 0, 0, w, a, Some(tela), r.left, r.top, SRCCOPY).is_ok(); ReleaseDC(None, tela); if !ok { return None; }
        sup.pixels_mut().iter_mut().skip(3).step_by(4).for_each(|p| *p = 255); let m = GetModuleHandleW(None).ok()?;
        let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TRANSPARENT | WS_EX_LAYERED, w!("LumaeroEfeito"), None, WS_POPUP, r.left, r.top, w, a, None, None, Some(m.into()), None).ok()?; let f = Foto { hwnd, sup, r }; f.alfa(1.);
        let _ = SetWindowPos(hwnd, Some(acima), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW); Some(f)
    } }
    fn alfa(&self, q: f32) { self.sup.mostrar_com(self.hwnd, self.r.left, self.r.top, (q.clamp(0., 1.) * 255.) as u8) }
}
impl Drop for Foto { fn drop(&mut self) { unsafe { let _ = DestroyWindow(self.hwnd); } } }

impl Efeito {
    fn quadro(&self, t: f32) { let k = if self.volta { 1. - t } else { t }; #[cfg(test)] testes::ANDOU.with_borrow_mut(|v| v.push((self.janela, k, Instant::now()))); if let Some(c) = &self.comp { c.quadro(alfa(self.tipo, k), |v0, v1| fatia(self.tipo, self.de, self.ic, v0, v1, k)) } }
    /// true quando ja pode sumir.
    fn passo(&mut self) -> bool {
        self.pendente.store(false, Relaxed); if !unsafe { IsWindow(Some(win::h(self.janela))) }.as_bool() { return true; } let t = self.ini.elapsed().as_secs_f32() / self.tempo; if self.chamou.is_none() { self.quadro(t.min(1.)) } if t < 1. { return false; } if !self.volta { return true; }
        // um quadro para a tela mostrar a janela inteira, outro para a foto cobrir; so entao a janela de verdade volta, por baixo dela
        let Some(c) = self.chamou else { self.parado += 1; match self.parado { 2 => self.fotografar(), 4.. => { self.chamou = Some(Instant::now()); trazer(self.janela) } _ => {} } return false };
        if self.foto.is_some() { self.comp = None } if self.pronta.is_none() && (!unsafe { IsIconic(win::h(self.janela)) }.as_bool() || c.elapsed().as_millis() > 450) { self.pronta = Some(Instant::now()) }
        let Some(p) = self.pronta.map(|p| p.elapsed()).filter(|p| p.as_millis() > ESPERA) else { return false }; let q = (p.as_secs_f32() - ESPERA as f32 / 1000.) / APAGA; if q >= 1. || self.depois { return true; } if let Some(f) = &self.foto { f.alfa(1. - suave(q)) } false
    }
    fn fotografar(&mut self) { unsafe {
        let mut q = RECT::default(); let _ = GetWindowRect(self.hwnd, &mut q); let d = self.de.map(|v| v as i32); let m = self.destino.monitor; let r = RECT { left: (q.left + d[0]).max(m.left), top: (q.top + d[1]).max(m.top), right: (q.left + d[2]).min(m.right), bottom: (q.top + d[3]).min(m.bottom) };
        self.foto = Foto::tirar(r, GetWindow(self.hwnd, GW_HWNDPREV).unwrap_or(HWND_TOPMOST));
    } }
    /// Mudou de ideia no meio: volta do ponto em que estava.
    fn inverter(&mut self) { (self.foto, self.parado) = (None, 0); let t = (self.ini.elapsed().as_secs_f32() / self.tempo).min(1.); self.volta ^= true; self.ini = Instant::now() - Duration::from_secs_f32((1. - t) * self.tempo) }
}
impl Drop for Efeito { fn drop(&mut self) { self.fim.store(true, Relaxed); soltar_nativa(); self.comp = None; unsafe { let _ = DestroyWindow(self.hwnd); } } }
/// O que fazer com um pedido no meio de uma animacao da mesma janela.
#[derive(Debug, PartialEq)]
enum Ajuste { Segue, Inverte, Depois(bool) }
fn ajuste(volta: bool, chegando: bool, quer: bool) -> Ajuste { if chegando { Ajuste::Depois(!quer) } else if volta == quer { Ajuste::Segue } else { Ajuste::Inverte } }
/// true = a animacao que ja roda cuida do pedido, sem recomecar.
fn pedido(j: isize, quer: bool) -> bool { ATUAIS.with_borrow_mut(|v| v.iter_mut().find(|e| e.janela == j).map(|e| match ajuste(e.volta, e.chamou.is_some(), quer) { Ajuste::Segue => {} Ajuste::Inverte => e.inverter(), Ajuste::Depois(d) => e.depois = d }).is_some()) }

pub fn minimizar(j: isize) { crate::sons::tocar(crate::sons::Som::Baixar); BAIXADA.set(j); if pedido(j, false) { return; } iniciar(j, false); win::minimizar(win::h(j)) }
/// A janela foi minimizada por outro caminho (o botao dela, um atalho).
/// Muitas de uma vez (mostrar a area de trabalho) somem sem fila de animacoes.
/// Se a do Windows ja comecou, a nossa por cima piscaria: fica so a dele.
pub fn sumiu(j: isize) { if quente() == j { if let Some(e) = QUENTE.take() { return e.comecar(); } } if !animando(j) && animacao_do_windows(None) == 0 && ATUAIS.with_borrow(|v| v.len() + 1 < JUNTAS) { iniciar(j, false); } }
pub fn ativar(j: isize) { if unsafe { IsIconic(win::h(j)) }.as_bool() { crate::sons::tocar(crate::sons::Som::Voltar) } if pedido(j, true) { return; } if confirmar(j) { return trazer(j); } if !unsafe { IsIconic(win::h(j)) }.as_bool() || !iniciar(j, true) { win::ativar(win::h(j)) } }

pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        TIQUE => {
            // sai da lista antes de ser destruida, porque destruir a janela chama este procedimento de novo
            let e = ATUAIS.with_borrow_mut(|v| { let i = v.iter().position(|e| e.hwnd == hw)?; if v[i].passo() { Some(v.remove(i)) } else { None } });
            if let Some(e) = e { let (j, d, depois) = (e.janela, e.destino, e.depois); if nossa(j) { crate::ajustes::soltar(win::h(j)) } drop(e); if depois { DESTINO.set(Some(d)); minimizar(j) } }
        }
        WM_TIMER => { if ESPIA.with_borrow(|e| e.as_ref().is_some_and(|e| e.hwnd == hw)) && ESPIA.with_borrow_mut(|e| e.as_mut().is_some_and(Espiada::passo)) { drop(ESPIA.take()) } }
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}

// ---------- espiar: a miniatura cresce ate o lugar da janela ----------
struct Espiada { hwnd: HWND, sombra: HWND, mini: isize, de: RECT, para: RECT, k: f32, escuro: f32, meta: f32, antes: Instant, janela: isize, fim: Option<Instant> }
thread_local! { static ESPIA: RefCell<Option<Espiada>> = const { RefCell::new(None) }; }
impl Espiada {
    /// true quando acabou.
    fn passo(&mut self) -> bool {
        if self.fim.is_some_and(|t| t.elapsed().as_millis() > 160) { return true; } let dt = self.antes.elapsed().as_secs_f32().min(0.05); self.antes = Instant::now(); let q = 1. - (-dt * 15.).exp();
        self.k += (self.meta - self.k) * q; let sombra = if self.fim.is_some() { 0. } else { self.meta }; self.escuro += (sombra - self.escuro) * q; self.aplicar(); if self.meta == 0. { return self.k < 0.015; }
        if self.fim.is_none() && (1. - self.k).abs() < 0.002 { self.k = 1.; self.aplicar(); { win::parar(self.hwnd, 1); } } false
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
    if ESPIA.with_borrow_mut(|e| e.as_mut().filter(|e| e.janela == j && e.fim.is_none()).map(|e| { e.meta = 1.; { win::relogio(e.hwnd, 1, 10); } }).is_some()) { return; }
    let (mut sombra, mut escuro) = (HWND::default(), 0.); if let Some(mut v) = ESPIA.take() { sombra = std::mem::take(&mut v.sombra); escuro = v.escuro }
    unsafe {
        let alvo = win::h(j); let Some(real) = lugar(j) else { let _ = DestroyWindow(sombra); return }; let area = win::monitor_de(&real).1;
        // janela maximizada passa uns pixels da tela: corta, para nunca cobrir a barra
        let para = RECT { left: real.left.max(area.left - 8), top: real.top.max(area.top - 8), right: real.right, bottom: real.bottom.min(area.bottom) }; let q = RECT { left: para.left.min(cartao.left), top: para.top.min(cartao.top), right: para.right.max(cartao.right), bottom: para.bottom.max(cartao.bottom) };
        let Ok(m) = GetModuleHandleW(None) else { return }; let criar = |ex: WINDOW_EX_STYLE, r: RECT| CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TRANSPARENT | ex, w!("LumaeroEfeito"), None, WS_POPUP, r.left, r.top, r.right - r.left, r.bottom - r.top, None, None, Some(m.into()), None);
        if sombra.is_invalid() { sombra = criar(WS_EX_LAYERED, area).unwrap_or_default(); let _ = SetLayeredWindowAttributes(sombra, COLORREF(0), 0, LWA_ALPHA); }
        let Ok(hw) = criar(WINDOW_EX_STYLE(0), q) else { let _ = DestroyWindow(sombra); return }; let vazio = CreateRectRgn(0, 0, -1, -1); let _ = DwmEnableBlurBehindWindow(hw, &DWM_BLURBEHIND { dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION, fEnable: TRUE, hRgnBlur: vazio, ..Default::default() }); let _ = DeleteObject(vazio.into());
        let Ok(mini) = DwmRegisterThumbnail(hw, alvo) else { let _ = DestroyWindow(hw); let _ = DestroyWindow(sombra); return };
        let l = |r: RECT| RECT { left: r.left - q.left, top: r.top - q.top, right: r.right - q.left, bottom: r.bottom - q.top }; let v = Espiada { hwnd: hw, sombra, mini, de: l(cartao), para: l(para), k: 0., escuro, meta: 1., antes: Instant::now(), janela: j, fim: None }; v.aplicar();
        let mostra = SWP_NOACTIVATE | SWP_SHOWWINDOW; let _ = SetWindowPos(hw, Some(acima), 0, 0, 0, 0, mostra | SWP_NOMOVE | SWP_NOSIZE); let _ = SetWindowPos(sombra, Some(hw), area.left, area.top, area.right - area.left, area.bottom - area.top, mostra); win::relogio(hw, 1, 10); ESPIA.set(Some(v));
    }
}
pub fn parar_de_espiar() { ESPIA.with_borrow_mut(|e| if let Some(e) = e { if e.fim.is_none() { e.meta = 0.; { win::relogio(e.hwnd, 1, 10); } } }) }
/// Clicou na janela que esta espiando: ela ja esta no lugar, so falta trocar pela de verdade.
fn confirmar(j: isize) -> bool { ESPIA.with_borrow_mut(|e| e.as_mut().filter(|e| e.janela == j && e.k > 0.5).map(|e| { e.fim = Some(Instant::now()); e.meta = 1.; { win::relogio(e.hwnd, 1, 10); } }).is_some()) }

#[cfg(test)]
mod testes {
    use super::*;
    thread_local! { pub static ANDOU: RefCell<Vec<(isize, f32, Instant)>> = const { RefCell::new(vec![]) }; }
    const DE: [f32; 4] = [100., 50., 900., 650.]; const IC: [f32; 4] = [400., 1040., 440., 1070.];
    /// Cliques repetidos: no meio inverte, chegando fica para depois, e repetir o mesmo pedido nao recomeca nada.
    #[test] fn pedidos_no_meio() { assert_eq!(ajuste(false, false, true), Ajuste::Inverte); assert_eq!(ajuste(true, false, false), Ajuste::Inverte); assert_eq!(ajuste(true, false, true), Ajuste::Segue); assert_eq!(ajuste(true, true, false), Ajuste::Depois(true)); assert_eq!(ajuste(true, true, true), Ajuste::Depois(false)) }
    #[test] fn comeca_na_janela_e_termina_no_icone() {
        for t in [AoMinimizar::Genio, AoMinimizar::Encolher, AoMinimizar::Elastico, AoMinimizar::Arco, AoMinimizar::Liquido] { let c = |k| { let [a, b] = fatia(t, DE, IC, 0., 1., k); [a.0, a.2, b.1, b.2] }; let (a, b) = (c(0.), c(1.)); for i in 0..4 { assert!((a[i] - DE[i]).abs() < 0.1 && (b[i] - IC[i]).abs() < 0.1, "{t:?} {a:?} {b:?}") } }
    }
    #[test] fn todo_efeito_comeca_no_lugar() { for (t, _) in AoMinimizar::TODOS { let n = fatias(t); for i in 0..n { let v = |i: usize| i as f32 / n as f32; let (v0, v1) = (v(i), v(i + 1)); for (c, q) in fatia(t, DE, IC, v0, v1, 0.).into_iter().zip([v0, v1]) { assert!((c.0 - 100.).abs() < 0.1 && (c.1 - 900.).abs() < 0.1 && (c.2 - 50. - 600. * q).abs() < 0.1, "{t:?} {c:?}") } for p in 0..=20 { assert!(fatia(t, DE, IC, v0, v1, p as f32 / 20.).iter().all(|x| x.0.is_finite() && x.1.is_finite() && x.2.is_finite())) } } } }
    /// A emenda entre duas tiras e o mesmo segmento, em todo quadro: nao abre fresta nem serrilha.
    #[test] fn tiras_ficam_coladas() { for t in [AoMinimizar::Genio, AoMinimizar::Liquido] { for p in 0..=20 { let k = p as f32 / 20.; for i in 0..9 { let v = |n: i32| n as f32 / 10.; let a = fatia(t, DE, IC, v(i), v(i + 1), k)[1]; let b = fatia(t, DE, IC, v(i + 1), v(i + 2), k)[0]; assert!((a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01 && (a.2 - b.2).abs() < 0.01 && a.1 > a.0) } } } }

    unsafe extern "system" fn listras(hw: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { if m != WM_PAINT { return DefWindowProcW(hw, m, a, l); } let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(hw, &mut ps); for i in 0..12 { let b = CreateSolidBrush(COLORREF(if i % 2 == 0 { 0xE0A030 } else { 0xF8F0E0 })); FillRect(dc, &RECT { left: 0, top: i * 50, right: 900, bottom: i * 50 + 50 }, b); let _ = DeleteObject(b.into()); } let _ = EndPaint(hw, &ps); LRESULT(0) }
    /// Janela de teste em outra linha de execucao, como a de outro programa. `cor` lisa vira um fundo opaco, para a foto nunca pegar a tela da pessoa.
    fn janela(x: i32, y: i32, w: i32, a: i32, fundo: bool) -> HWND {
        let (tx, rx) = std::sync::mpsc::channel(); std::thread::spawn(move || unsafe { RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(if fundo { liso } else { listras }), hbrBackground: HBRUSH(GetStockObject(DKGRAY_BRUSH).0), lpszClassName: if fundo { w!("LumaeroFundo") } else { w!("LumaeroListras") }, ..Default::default() }); let j = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW, if fundo { w!("LumaeroFundo") } else { w!("LumaeroListras") }, w!("Lumaero"), WS_POPUP, x, y, w, a, None, None, None, None).unwrap(); let _ = ShowWindow(j, SW_SHOWNOACTIVATE); let _ = UpdateWindow(j); tx.send(j.0 as isize).unwrap(); let mut m = MSG::default(); while GetMessageW(&mut m, None, 0, 0).as_bool() { DispatchMessageW(&m); } });
        let h = win::h(rx.recv().unwrap()); std::thread::sleep(Duration::from_millis(120)); h
    }
    unsafe extern "system" fn liso(hw: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(hw, m, a, l) }
    /// Roda cada animacao, ida e volta, com janelas de teste. SAIDA=arquivo.png cargo test animacoes_ao_vivo -- --ignored
    #[test] #[ignore] fn animacoes_ao_vivo() { unsafe {
        let _ = windows::Win32::System::Ole::OleInitialize(None); let m = GetModuleHandleW(None).unwrap(); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedimento), hInstance: m.into(), lpszClassName: w!("LumaeroEfeito"), ..Default::default() });
        let (w, h) = (900, 860); let (cw, ch) = (w / 3, h / 3); let ts: Vec<AoMinimizar> = AoMinimizar::TODOS.iter().map(|t| t.0).filter(|t| !matches!(t, AoMinimizar::Original | AoMinimizar::Nada)).collect(); let folha = win::Superficie::nova(cw * 6, ch * ts.len() as i32).unwrap(); let tela = GetDC(None); SetStretchBltMode(folha.dc, HALFTONE); let fundo = janela(0, 0, w, h, true); let original = animacao_do_windows(None);
        for (l, t) in ts.iter().enumerate() {
            let j = janela(100, 80, 700, 500, false); let k = j.0 as isize; DESTINO.set(Some(Destino { barra: 0, icone: RECT { left: 500, top: 830, right: 528, bottom: 858 }, monitor: RECT { left: 0, top: 0, right: w, bottom: h }, tipo: *t, volta: *t }));
            for volta in [false, true] {
                let i = Instant::now(); if volta { assert!(iniciar(k, true), "{t:?}") } else { assert!(iniciar(k, false), "{t:?}"); win::minimizar(j) } let montou = i.elapsed(); let (ini, mut foto, mut quadros, mut maior, mut msg) = (Instant::now(), 0, 0, Duration::ZERO, MSG::default()); let mut antes = ini;
                while ATUAIS.with_borrow(|a| !a.is_empty()) && ini.elapsed().as_secs() < 3 { if GetMessageW(&mut msg, None, 0, 0).as_bool() { DispatchMessageW(&msg); if msg.message == TIQUE { quadros += 1; maior = maior.max(antes.elapsed()); antes = Instant::now() } } let k = ini.elapsed().as_secs_f32() / duracao(*t); if foto < 3 && k >= [0.25, 0.5, 0.75][foto] { let _ = StretchBlt(folha.dc, (foto as i32 + if volta { 3 } else { 0 }) * cw, l as i32 * ch, cw, ch, Some(tela), 0, 0, w, h, SRCCOPY); foto += 1; antes = Instant::now() } }
                println!("{t:?} volta={volta}: montou em {montou:?}, {:.0} quadros/s, maior intervalo {maior:?}", quadros as f32 / ini.elapsed().as_secs_f32());
            }
            let mut r = RECT::default(); let _ = GetWindowRect(j, &mut r); assert_eq!((r.left, r.top, r.right, r.bottom), (100, 80, 800, 580), "{t:?}"); let _ = PostMessageW(Some(j), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
        assert_eq!(animacao_do_windows(None), original); let _ = PostMessageW(Some(fundo), WM_CLOSE, WPARAM(0), LPARAM(0)); ReleaseDC(None, tela); let mut px = folha.pixels().to_vec(); px.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); if let Ok(s) = std::env::var("SAIDA") { win::salvar_png(std::path::Path::new(&s), &px, folha.w as u32, folha.a as u32).unwrap() }
    } }

    /// Cliques em varias horas, em duas janelas de teste no segundo monitor: nada salta e cada uma acaba como o ultimo clique pediu.
    #[test] #[ignore] fn cliques_ao_vivo() { unsafe {
        let _ = windows::Win32::System::Ole::OleInitialize(None); let m = GetModuleHandleW(None).unwrap(); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedimento), hInstance: m.into(), lpszClassName: w!("LumaeroEfeito"), ..Default::default() }); let antes = GetForegroundWindow(); let nativa = animacao_do_windows(None);
        let bombear = |ms: u64| { let i = Instant::now(); let mut m = MSG::default(); while i.elapsed() < Duration::from_millis(ms) { while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); } std::thread::sleep(Duration::from_millis(1)) } };
        let js = [janela(2000, 300, 420, 300, false), janela(2500, 340, 420, 300, false)]; let k = js.map(|j| j.0 as isize); let tela = RECT { left: 1920, top: 195, right: 3286, bottom: 963 }; let mut falhas = vec![];
        for tipo in [AoMinimizar::Genio, AoMinimizar::Win7, AoMinimizar::Win11, AoMinimizar::Encolher] {
            let clica = |n: usize| { let x = 2400 + n as i32 * 60; DESTINO.set(Some(Destino { barra: 0, icone: RECT { left: x, top: 925, right: x + 28, bottom: 953 }, monitor: tela, tipo, volta: tipo })); let uso = if IsIconic(js[n]).as_bool() { 0 } else { k[n] }; let (volta, baixa) = rumo(&[k[n]]).map_or((false, uso != 0), |r| (true, r.1)); if baixa { minimizar(k[n]) } else { ativar(k[n]) } let _ = volta; baixa };
            // esperas entre um clique e outro, e em qual janela
            for (nome, seq) in [("duplo", vec![(0, 90), (0, 0)]), ("rajada", vec![(0, 70), (0, 80), (0, 60), (0, 120), (0, 0)]), ("chegando", vec![(0, 900), (0, (duracao(tipo) * 1000.) as u64 + 25), (0, 0)]), ("duas", vec![(0, 60), (1, 200), (0, 90), (1, 0)])] {
                ANDOU.with_borrow_mut(|v| v.clear()); let mut quer = [false; 2]; for (n, ms) in &seq { quer[*n] = clica(*n); bombear(*ms) } bombear(1500);
                for n in 0..2 { if IsIconic(js[n]).as_bool() != quer[n] { falhas.push(format!("{tipo:?} {nome}: janela {n} minimizada={} queria {}", !quer[n], quer[n])) } }
                let salto = ANDOU.with_borrow(|v| k.iter().map(|j| { let q: Vec<_> = v.iter().filter(|x| x.0 == *j).collect(); q.windows(2).map(|p| ((p[1].1 - p[0].1).abs() - (p[1].2 - p[0].2).as_secs_f32() / duracao(tipo)).max(0.)).fold(0., f32::max) }).fold(0., f32::max)); if salto > 0.08 { falhas.push(format!("{tipo:?} {nome}: salto {salto:.2}")) }
                println!("{tipo:?} {nome}: salto {salto:.3}, quadros {}", ANDOU.with_borrow(|v| v.len())); if !ATUAIS.with_borrow(|v| v.is_empty()) { falhas.push(format!("{nome}: sobrou animacao")) }
                for n in 0..2 { if quer[n] { let _ = ShowWindow(js[n], SW_SHOWNOACTIVATE); } } bombear(60)
            }
        }
        for j in js { let _ = PostMessageW(Some(j), WM_CLOSE, WPARAM(0), LPARAM(0)); } let _ = SetForegroundWindow(antes); assert_eq!(animacao_do_windows(None), nativa); assert!(falhas.is_empty(), "{falhas:#?}");
    } }
}
