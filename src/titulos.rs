//! Experimental: botoes de fechar, maximizar e minimizar no estilo do tema, por cima dos do Windows.
//! Nada e colocado dentro dos outros programas: e uma janelinha nossa que segue a janela em uso e manda os comandos comuns.
use crate::{desenho::{Pincel, Ret}, tema::{Cor, Estilo, Tema}, win};
use std::{cell::RefCell, ffi::c_void};
use windows::{
    core::w,
    Win32::{Foundation::*, Graphics::{Dwm::*, Gdi::ClientToScreen}, System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentProcessId}, UI::{Accessibility::*, Controls::WM_MOUSELEAVE, HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}},
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Botao { Minimizar, Maximizar, Fechar }

fn cor(h: u32) -> Cor { let c = |d: u32| ((h >> d) & 255) as f32 / 255.; Cor { r: c(16), g: c(8), b: c(0), a: 1. } }
/// Cor da barra de titulo, opaca, e a da letra que se le em cima dela. A do vidro da barra de tarefas nao serve pura: sem transparencia ela fica
/// forte demais. Cada sistema usa a cor de janela dele; os de vidro, a tinta clareada como ela aparece sobre a tela.
fn cores(t: &Tema) -> (Cor, Cor) {
    let v = t.vidro.com(1.); let luz = |c: Cor| c.r * 0.3 + c.g * 0.59 + c.b * 0.11; let clara = luz(t.letra()) < 0.5; let mistura = |c: Cor, k: f32| Cor { r: v.r + (c.r - v.r) * k, g: v.g + (c.g - v.g) * k, b: v.b + (c.b - v.b) * k, a: 1. };
    let c = match t.estilo {
        Estilo::Mac => cor(if clara { 0xECECEE } else { 0x2D2D30 }), Estilo::Win10 | Estilo::Novo10 => cor(if clara { 0xFFFFFF } else { 0x1F1F1F }), Estilo::Win11 | Estilo::Novo11 => cor(if clara { 0xF3F3F3 } else { 0x202020 }),
        Estilo::Xp => cor(0x0A58E2), Estilo::Win8 => v, Estilo::Metal => cor(0xC4C9D0), Estilo::Neon => mistura(t.luz.com(1.), 0.1),
        _ => if luz(v) > 0.3 { mistura(Cor::BRANCO, 0.5) } else { mistura(Cor::BRANCO, 0.06) },
    };
    (c, if luz(c) > 0.55 { cor(0x101820) } else { Cor::BRANCO })
}

fn luz_clara(t: &Tema) -> bool { cores(t).1.r < 0.5 }
/// Um botao de janela. `q` = mouse em cima (0 a 1).
pub fn botao(p: &Pincel, k: Botao, r: Ret, q: f32, aperta: bool, cheia: bool, t: &Tema) {
    let (b, n) = (|a: f32| Cor::BRANCO.com(a), |a: f32| Cor::PRETO.com(a)); let (cx, cy) = (r.x + r.w / 2., r.y + r.a / 2.); let fecha = k == Botao::Fechar; let escurece = if aperta { 0.3 } else { 0. };
    let traco = |c: Cor, esp: f32, s: f32| match k { Botao::Fechar => { p.linha(cx - s, cy - s, cx + s, cy + s, c, esp); p.linha(cx + s, cy - s, cx - s, cy + s, c, esp) } Botao::Minimizar => p.linha(cx - s, cy + s * 0.5, cx + s, cy + s * 0.5, c, esp), Botao::Maximizar if cheia => { p.borda(Ret::novo(cx - s * 0.5, cy - s, s * 1.5, s * 1.4), 0., c, c, esp * 0.75); p.borda(Ret::novo(cx - s, cy - s * 0.4, s * 1.5, s * 1.4), 0., c, c, esp * 0.75) } Botao::Maximizar => p.borda(Ret::novo(cx - s, cy - s * 0.85, s * 2., s * 1.7), 0., c, c, esp * 0.85) };
    match t.estilo {
        // retangulos lisos do tamanho dos originais; o de fechar fica vermelho
        Estilo::Win10 | Estilo::Win11 | Estilo::Novo10 | Estilo::Novo11 => { let (_, l) = cores(t); let f = if fecha { if t.estilo.base() == Estilo::Win10 { cor(0xE81123) } else { cor(0xC42B1C) } } else { l.com(1.) }; let v = q * if fecha { 1. } else { 0.12 }; p.cheio(r, 0., f.com(v), f.com(v)); if aperta { p.cheio(r, 0., n(escurece * 0.5), n(escurece * 0.5)) } traco(if fecha && q > 0.5 { b(1.) } else { l }, 1., 5.) }
        // 8: so o de fechar tem cor. XP: quadradinhos brilhantes com moldura branca
        Estilo::Win8 => { let (_, l) = cores(t); let c = if fecha { cor(if q > 0.5 { 0xE04343 } else { 0xC75050 }) } else { cor(0x3665B3).com(0.8 * q) }; p.cheio(r, 0., c, c); if aperta { p.cheio(r, 0., n(escurece), n(escurece)) } traco(if fecha { b(1.) } else { l }, 1.4, 4.) }
        Estilo::Xp => { let (c1, c2) = if fecha { (cor(0xF0997F), cor(0xC8330D)) } else { (cor(0x7FA8F5), cor(0x1F4FD0)) }; p.cheio(r, 3., c1, c2); p.dentro(r, 3., || p.halo(cx, cy, r.w * 0.6, r.a * 0.6, Cor::BRANCO, 0.45 * q)); if aperta { p.cheio(r, 3., n(escurece), n(escurece)) } p.borda(r, 3., b(0.95), b(0.8), 1.); traco(b(1.), 2., 4.) }
        Estilo::Win7 | Estilo::Vista => {
            // vidro em duas metades; o de fechar e vermelho e brilha por baixo
            let (c1, c2, c3, c4) = if fecha { (cor(0xE9A99C), cor(0xD0644F), cor(0xAE2B12), cor(0xD96A3C)) } else { (cor(0xD9E8F6), cor(0xA9C6E2), cor(0x7FA5CB), cor(0xA5CBEB)) }; let f = if fecha { 0.92 } else { 0.5 + 0.42 * q }; let m = r.a * 0.47;
            p.dentro(r, 4., || { p.cheio(Ret { a: m, ..r }, 0., c1.com(f), c2.com(f)); p.cheio(Ret { y: r.y + m, a: r.a - m, ..r }, 0., c3.com(f), c4.com(f)); p.halo(cx, r.base(), r.w * 0.6, r.a * 0.75, if fecha { cor(0xFFC070) } else { cor(0xA8F0FF) }, 0.95 * q); if aperta { p.cheio(r, 0., n(escurece), n(escurece)) } }); p.borda(r, 4., n(0.6), n(0.6), 1.); p.borda(Ret::novo(r.x + 1., r.y + 1., r.w - 2., r.a - 2.), 3., b(0.6), b(0.35), 1.); traco(n(0.55), 3.4, 4.2); traco(b(1.), 2., 4.2)
        }
        Estilo::Metal | Estilo::Neon => { let neon = t.estilo == Estilo::Neon; let c = if fecha { cor(0xFF4060) } else { t.luz }; if neon { p.cheio(r, 0., c.com(0.12 + 0.4 * q), c.com(0.04 + 0.2 * q)); p.borda(r, 0., c.com(0.8), c.com(0.8), 1.); traco(if q > 0.5 { b(1.) } else { c.com(1.) }, 1.5, 4.2) } else { let v = if fecha && q > 0. { [cor(0xF29A8E), cor(0xB5281A)] } else { [cor(0xFFFFFF), cor(0xA9B2BE)] }; p.cheio(r, 3., v[0], v[1]); p.borda(r, 3., n(0.5), n(0.5), 1.); traco(n(0.75), 1.6, 4.) } if aperta { p.cheio(r, 0., n(escurece), n(escurece)) } }
        _ => {
            // bolinhas: gel no Frutiger, vidro no Liquid, lisas no Mac
            let raio = (r.a / 2. - 0.5).min(9.); let [claro, escuro] = match k { Botao::Fechar => [cor(0xFF9A8A), cor(0xD4281A)], Botao::Maximizar => [cor(0x9CF09A), cor(0x1F9A30)], Botao::Minimizar => [cor(0xFFE79A), cor(0xE09A10)] };
            match t.estilo { Estilo::Mac => { let c = [cor(0xFF5F57), cor(0x28C840), cor(0xFEBC2E)][match k { Botao::Fechar => 0, Botao::Maximizar => 1, _ => 2 }]; p.disco(cx, cy, raio * 0.75, raio * 0.75, c, c); p.elipse(cx, cy, raio * 0.75, raio * 0.75, n(0.18), 1.); traco(n(0.6 * q), 1.3, 2.6) } Estilo::Liquid => { p.halo(cx, cy, raio + 5., raio + 5., claro, 0.8 * q); p.disco(cx, cy, raio, raio, if luz_clara(t) { b(0.1 + 0.2 * q) } else { claro.com(0.6 + 0.3 * q) }, claro.com(0.8 + 0.2 * q)); p.disco_em(cx, cy - raio * 0.4, raio * 0.7, raio * 0.4, b(0.7), b(0.05)); p.elipse(cx, cy, raio, raio, escuro.com(0.75), 1.); traco(escuro.com(1.), 1.6, 3.2) } _ => { p.halo(cx, cy, raio + 6., raio + 6., claro, q); p.bola(cx, cy, raio, raio, raio * 0.6, claro, escuro); p.disco_em(cx, cy - raio * 0.42, raio * 0.75, raio * 0.45, b(0.85), b(0.08)); p.elipse(cx, cy, raio, raio, escuro.com(0.9), 1.); traco(b(0.95), 1.6, 3.2) } }
            if aperta { p.disco(cx, cy, raio, raio, n(escurece), n(escurece)) }
        }
    }
}
/// Onde cada botao fica dentro da area dos botoes do Windows.
fn lugares(e: Estilo, w: f32, h: f32, quais: &[Botao]) -> Vec<Ret> {
    if e.liso() { let l = (w / quais.len().max(1) as f32).min(46.); let ini = w - l * quais.len() as f32; return (0..quais.len()).map(|i| Ret::novo(ini + i as f32 * l, 0., l, h)).collect(); }
    let classico = matches!(e, Estilo::Win7 | Estilo::Vista | Estilo::Win8); let larg = |k: &Botao| if classico { match k { Botao::Fechar => 45., Botao::Maximizar => 27., _ => 29. } } else if matches!(e, Estilo::Metal | Estilo::Neon) { 32. } else { 24. };
    let mut x = w - 6.; let mut v: Vec<Ret> = quais.iter().rev().map(|k| { let l = larg(k); x -= l; let r = if classico { Ret::novo(x, 0.5, l, 19f32.min(h - 3.)) } else { let a = 20f32.min(h - 6.); Ret::novo(x, (h - a) / 2., l - 3., a) }; if classico { x -= 1. } r }).collect(); v.reverse(); v
}

struct Capa { hwnd: HWND, p: Option<Pincel>, alvo: HWND, area: RECT, e: f32, quais: Vec<Botao>, sobre: Option<usize>, aperta: Option<usize>, tema: Tema, pintadas: Vec<isize>, /// Maximizar e restaurar tem animacao do Windows: a capa espera ela acabar.
    cheia: bool, espera: bool, geral: Vec<HWINEVENTHOOK>, perto: Vec<HWINEVENTHOOK>, movendo: bool }
thread_local! { static C: RefCell<Option<Capa>> = const { RefCell::new(None) }; }
fn com<R>(f: impl FnOnce(&mut Capa) -> R) -> Option<R> { C.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.as_mut().map(f))) }

pub fn ligar(sim: bool, t: &Tema) {
    if !sim { let c = C.take(); drop(c); return; }
    if com(|c| { c.tema = t.clone(); for j in c.pintadas.clone() { c.colorir(win::h(j)) } c.arrumar() }).is_some() { return; }
    unsafe {
        let Ok(m) = GetModuleHandleW(None) else { return }; let Ok(hw) = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("LumaeroTitulo"), None, WS_POPUP, 0, 0, 1, 1, None, None, Some(m.into()), None) else { return };
        let geral = vec![SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(evento), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS)];
        C.set(Some(Capa { hwnd: hw, p: None, alvo: HWND::default(), area: RECT::default(), e: 1., quais: vec![], sobre: None, aperta: None, tema: t.clone(), pintadas: vec![], cheia: false, espera: false, geral, perto: vec![], movendo: false })); com(|c| c.seguir(GetForegroundWindow()));
    }
}

/// Area dos botoes na tela, se a janela usa a barra de titulo comum do Windows.
fn area_dos_botoes(w: HWND) -> Option<RECT> {
    unsafe {
        let est = GetWindowLongPtrW(w, GWL_STYLE) as u32; if est & WS_CAPTION.0 != WS_CAPTION.0 || est & WS_SYSMENU.0 == 0 || GetWindowLongPtrW(w, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0 || !IsWindowVisible(w).as_bool() || IsIconic(w).as_bool() { return None; }
        let mut pid = 0; GetWindowThreadProcessId(w, Some(&mut pid)); if pid == GetCurrentProcessId() { return None; } let (mut r, mut o, mut b) = (RECT::default(), POINT::default(), RECT::default()); GetWindowRect(w, &mut r).ok()?;
        // quem desenha a propria barra ocupa o topo da janela com o conteudo
        if !ClientToScreen(w, &mut o).as_bool() || o.y - r.top < 24 { return None; } DwmGetWindowAttribute(w, DWMWA_CAPTION_BUTTON_BOUNDS, &mut b as *mut _ as *mut c_void, 16).ok()?;
        let mut v = RECT::default(); DwmGetWindowAttribute(w, DWMWA_EXTENDED_FRAME_BOUNDS, &mut v as *mut _ as *mut c_void, 16).ok()?;
        encaixar(RECT { left: r.left + b.left, top: r.top + b.top, right: r.left + b.right, bottom: r.top + b.bottom }, v, o.y, IsZoomed(w).as_bool())
    }
}
/// Maximizada, a borda de cima fica fora da tela, mas o Windows conta os botoes a partir dela: sem isto a capa subia 8 pixels e saia cortada.
fn encaixar(b: RECT, visto: RECT, conteudo: i32, cheia: bool) -> Option<RECT> { let r = if cheia { RECT { left: b.left, top: visto.top, right: visto.right, bottom: conteudo } } else { RECT { bottom: b.bottom.min(conteudo), ..b } }; (r.right - r.left > 30 && r.bottom - r.top > 12).then_some(r) }
impl Capa {
    fn colorir(&self, w: HWND) { let (c, l) = cores(&self.tema); let q = |c: Cor| (c.r * 255.) as u32 | ((c.g * 255.) as u32) << 8 | ((c.b * 255.) as u32) << 16; pintar_titulo(w, q(c), q(l)) }
    fn soltar_ganchos(l: &mut Vec<HWINEVENTHOOK>) { for h in l.drain(..) { if !h.is_invalid() { unsafe { let _ = UnhookWinEvent(h); } } } }
    fn seguir(&mut self, w: HWND) {
        if w == self.hwnd { return; } Self::soltar_ganchos(&mut self.perto); self.movendo = false; self.sobre = None; self.aperta = None; self.alvo = HWND::default(); self.espera = false; self.cheia = unsafe { IsZoomed(w) }.as_bool();
        unsafe {
            if !w.is_invalid() && area_dos_botoes(w).is_some() {
                self.alvo = w; let mut pid = 0; let t = GetWindowThreadProcessId(w, Some(&mut pid)); let g = |a, b| SetWinEventHook(a, b, None, Some(evento), pid, t, WINEVENT_OUTOFCONTEXT); self.perto = vec![g(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE), g(EVENT_SYSTEM_MOVESIZESTART, EVENT_SYSTEM_MOVESIZEEND), g(EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE)];
                let j = w.0 as isize; self.pintadas.retain(|j| IsWindow(Some(win::h(*j))).as_bool()); if !self.pintadas.contains(&j) { self.pintadas.push(j); anotar(&self.pintadas) } self.colorir(w)
            }
        }
        self.arrumar()
    }
    /// Poe a capa logo acima da janela, sem passar na frente das outras.
    fn arrumar(&mut self) {
        let z = !self.alvo.is_invalid() && unsafe { IsZoomed(self.alvo) }.as_bool(); if z != self.cheia { self.cheia = z; self.espera = true; self.sobre = None; unsafe { SetTimer(Some(self.hwnd), 1, 260, None); } }
        let a = if self.movendo || self.espera || self.alvo.is_invalid() { None } else { area_dos_botoes(self.alvo) }; let Some(a) = a else { unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); } return };
        unsafe {
            let est = GetWindowLongPtrW(self.alvo, GWL_STYLE) as u32; self.quais = if est & (WS_MINIMIZEBOX.0 | WS_MAXIMIZEBOX.0) == 0 { vec![Botao::Fechar] } else { vec![Botao::Minimizar, Botao::Maximizar, Botao::Fechar] }; self.e = GetDpiForWindow(self.alvo).max(96) as f32 / 96.;
            let (w, h) = (a.right - a.left, a.bottom - a.top); if self.p.as_ref().is_none_or(|p| p.sup.w != w || p.sup.a != h) { self.p = Pincel::novo(w, h, self.e).ok() } self.area = a; self.pintar();
            let acima = GetWindow(self.alvo, GW_HWNDPREV).unwrap_or_default(); if acima != self.hwnd || !IsWindowVisible(self.hwnd).as_bool() { let _ = SetWindowPos(self.hwnd, Some(if acima.is_invalid() { HWND_TOP } else { acima }), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW); }
        }
    }
    fn lugares(&self) -> Vec<Ret> { let f = |v: i32| v as f32 / self.e; lugares(self.tema.estilo, f(self.area.right - self.area.left), f(self.area.bottom - self.area.top), &self.quais) }
    fn pintar(&self) {
        let Some(p) = &self.p else { return }; let c = cores(&self.tema).0; let cheia = unsafe { IsZoomed(self.alvo) }.as_bool(); p.comecar();
        // fora do maximizado, a capa respeita a bordinha e o canto arredondado da janela
        let w = (self.area.right - self.area.left) as f32 / self.e; let px = 1. / self.e; let (z, raio) = if cheia { (Ret::novo(0., 0., 4000., 400.), 0.) } else { (Ret::novo(-40., px, w + 40. - px, 400.), 7.) };
        p.dentro(z, raio, || { p.cheio(z, raio, c, c); for (i, r) in self.lugares().into_iter().enumerate() { let q = if self.sobre == Some(i) { 1. } else { 0. }; botao(p, self.quais[i], r, q, self.aperta == Some(i) && q > 0., cheia, &self.tema) } }); p.terminar(); p.sup.mostrar(self.hwnd, self.area.left, self.area.top, None)
    }
    fn qual(&self, l: LPARAM) -> Option<usize> { let (x, y) = ((l.0 & 0xffff) as i16 as f32 / self.e, (l.0 >> 16 & 0xffff) as i16 as f32 / self.e); self.lugares().iter().position(|r| r.tem(x, y)) }
}
fn pintar_titulo(w: HWND, fundo: u32, letra: u32) { unsafe { for (a, c) in [(DWMWA_CAPTION_COLOR, fundo), (DWMWA_TEXT_COLOR, letra)] { let _ = DwmSetWindowAttribute(w, a, &c as *const _ as *const c_void, 4); } } }
fn anotadas() -> std::path::PathBuf { crate::tema::pasta().join("janelas-pintadas.txt") }
/// Quais janelas estao com a nossa cor. Fica em arquivo porque, se o programa cair, ninguem mais saberia tirar a cor delas.
fn anotar(l: &[isize]) { let a = anotadas(); if l.is_empty() { let _ = std::fs::remove_file(a); } else { let _ = std::fs::write(a, l.iter().map(|j| format!("{j}\n")).collect::<String>()); } }
/// Tira a cor que uma copia anterior deixou nas janelas ao cair ou ser encerrada.
pub fn limpar_restos() { let Ok(s) = std::fs::read_to_string(anotadas()) else { return }; for j in s.lines().filter_map(|l| l.trim().parse::<isize>().ok()) { if unsafe { IsWindow(Some(win::h(j))) }.as_bool() { pintar_titulo(win::h(j), DWMWA_COLOR_DEFAULT, DWMWA_COLOR_DEFAULT) } } anotar(&[]) }
/// Ao desligar, todas as janelas voltam para a cor do Windows.
impl Drop for Capa { fn drop(&mut self) { Self::soltar_ganchos(&mut self.perto); Self::soltar_ganchos(&mut self.geral); for j in &self.pintadas { pintar_titulo(win::h(*j), DWMWA_COLOR_DEFAULT, DWMWA_COLOR_DEFAULT) } anotar(&[]); unsafe { let _ = DestroyWindow(self.hwnd); } } }

unsafe extern "system" fn evento(_: HWINEVENTHOOK, ev: u32, w: HWND, obj: i32, _: i32, _: u32, _: u32) {
    if obj != 0 { return; } com(|c| match ev { EVENT_SYSTEM_FOREGROUND => c.seguir(w), _ if w != c.alvo => {} EVENT_SYSTEM_MOVESIZESTART => { c.movendo = true; c.arrumar() } EVENT_SYSTEM_MOVESIZEEND => { c.movendo = false; c.arrumar() } _ => c.arrumar() });
}
pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE => { com(|c| { let q = c.qual(l); if q != c.sobre { c.sobre = q; let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 }); c.pintar() } }); }
        WM_TIMER => { let _ = KillTimer(Some(hw), 1); com(|c| { c.espera = false; c.arrumar() }); }
        WM_MOUSELEAVE => { com(|c| { c.sobre = None; c.aperta = None; c.pintar() }); }
        WM_LBUTTONDOWN => { com(|c| { c.aperta = c.qual(l); c.pintar() }); }
        WM_LBUTTONUP => { let r = com(|c| { let i = c.qual(l); let a = c.aperta.take(); c.pintar(); i.filter(|_| i == a).map(|i| (c.alvo, c.quais[i])) }).flatten(); if let Some((w, b)) = r { win::comando(w, match b { Botao::Fechar => SC_CLOSE, Botao::Minimizar => SC_MINIMIZE, Botao::Maximizar if IsZoomed(w).as_bool() => SC_RESTORE, _ => SC_MAXIMIZE }) } }
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn maximizada_nao_sobe() {
        let r = |a, b, c, d| RECT { left: a, top: b, right: c, bottom: d }; // medidas de uma janela de verdade no segundo monitor
        assert_eq!(encaixar(r(3139, 215, 3285, 245), r(1920, 223, 3286, 913), 246, true), Some(r(3139, 223, 3286, 246))); assert_eq!(encaixar(r(2747, 350, 2893, 380), r(2207, 350, 2893, 643), 381, false), Some(r(2747, 350, 2893, 380))); assert_eq!(encaixar(r(0, 0, 146, 30), r(0, 8, 146, 100), 8, true), None)
    }
    /// A barra de titulo em cada tema: normal e com o mouse no de fechar.
    #[test] #[ignore] fn barras_dos_temas() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let (w, a) = (720i32, 36i32); let mut out = vec![];
        for t in Tema::todos() { let p = Pincel::novo(w, a, 1.).unwrap(); p.comecar(); let (c, l) = cores(&t); p.cheio(Ret::novo(0., 0., w as f32, a as f32), 0., Cor::PRETO, Cor::PRETO); for (k, (x, h)) in [(0., 30.), (362., 23.)].into_iter().enumerate() { p.cheio(Ret::novo(x, 2., 358., h), 0., c, c); p.texto(&t.nome, Ret::novo(x + 10., 2., 200., h), 12., false, false, l); let q = [Botao::Minimizar, Botao::Maximizar, Botao::Fechar]; for (i, r) in lugares(t.estilo, 146., h, &q).into_iter().enumerate() { botao(&p, q[i], Ret { x: r.x + x + 212., y: r.y + 2., ..r }, if k == 1 && i == 2 { 1. } else { 0. }, false, k == 1, &t) } } p.terminar(); out.extend_from_slice(p.sup.pixels()) }
        win::salvar_png(std::path::Path::new(&format!("{}/titulos.png", std::env::var("SAIDA").unwrap())), &out, w as u32, (out.len() / 4) as u32 / w as u32).unwrap();
    }
    /// JANELA=janela-teste.ps1: maximiza uma janela de outro programa no segundo monitor e confere a capa em cima dos botoes.
    #[test] #[ignore] fn capa_maximizada() { unsafe {
        use windows::Win32::Graphics::Gdi::*; use std::time::{Duration, Instant}; let _ = windows::Win32::System::Ole::OleInitialize(None); let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedimento), hInstance: GetModuleHandleW(None).unwrap().into(), lpszClassName: w!("LumaeroTitulo"), ..Default::default() });
        let bombear = |ms: u64| { let i = Instant::now(); let mut m = MSG::default(); while i.elapsed() < Duration::from_millis(ms) { while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); } std::thread::sleep(Duration::from_millis(4)) } };
        let mut filho = std::process::Command::new("powershell").args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", &std::env::var("JANELA").unwrap()]).spawn().unwrap(); let mut w = HWND::default(); for _ in 0..80 { bombear(100); if let Ok(j) = FindWindowW(None, w!("Teste de barra")) { w = j; break } } assert!(!w.is_invalid()); bombear(500);
        let temas = Tema::todos(); let nomes = ["Mac Claro", "Windows 7 Raiz", "Windows 10", "Windows XP"]; let (lw, la) = (460, 80); let folha = win::Superficie::nova(lw * 3, la * 4).unwrap(); let tela = GetDC(None); let foto = |c: i32, n: i32, y: i32, dir: i32| { let _ = BitBlt(folha.dc, c * lw, n * la, lw - 4, la - 4, Some(tela), dir - lw + 4, y, SRCCOPY); };
        for (n, nome) in nomes.iter().enumerate() { let n = n as i32; ligar(true, temas.iter().find(|t| t.nome == *nome).unwrap()); com(|c| c.seguir(w)); bombear(350); com(|c| { c.sobre = Some(2); c.pintar() }); bombear(60); foto(0, n, 340, 2910); win::comando(w, SC_MAXIMIZE); bombear(120); foto(1, n, 195, 3286); assert!(!IsWindowVisible(com(|c| c.hwnd).unwrap()).as_bool(), "espera a animacao"); bombear(700); com(|c| { c.sobre = Some(2); c.pintar() }); bombear(60); foto(2, n, 195, 3286);
            let mut v = RECT::default(); let _ = DwmGetWindowAttribute(w, DWMWA_EXTENDED_FRAME_BOUNDS, &mut v as *mut _ as *mut c_void, 16); let a = com(|c| c.area).unwrap(); println!("{nome}: capa {a:?} janela {v:?}"); assert!(a.top == v.top && a.right == v.right && a.bottom - a.top < 40); win::comando(w, SC_RESTORE); bombear(700) }
        let mut px = folha.pixels().to_vec(); px.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); win::salvar_png(std::path::Path::new(&format!("{}/capa-max.png", std::env::var("SAIDA").unwrap())), &px, lw as u32 * 3, la as u32 * 4).unwrap(); ReleaseDC(None, tela); ligar(false, &temas[0]); let _ = filho.kill(); let _ = filho.wait();
    } }
    #[test] fn botoes_cabem_e_nao_se_cobrem() { let t = [Botao::Minimizar, Botao::Maximizar, Botao::Fechar]; for (e, _) in Estilo::TODOS { for (w, h) in [(138., 30.), (146., 32.), (138., 22.)] { let v = lugares(e, w, h, &t); for i in 0..3 { assert!(v[i].x >= 0. && v[i].dir() <= w && v[i].y >= 0. && v[i].base() <= h, "{e:?} {:?}", v[i]); if i > 0 { assert!(v[i].x >= v[i - 1].dir() - 0.01) } } } } }
    /// Liga nos sete estilos sobre o Mapa de Caracteres e clica em maximizar e fechar. So fotografa o topo dele. SAIDA=pasta cargo test capa_ao_vivo -- --ignored
    #[test] #[ignore] fn capa_ao_vivo() { unsafe {
        use windows::Win32::Graphics::Gdi::*; use std::time::{Duration, Instant}; let _ = windows::Win32::System::Ole::OleInitialize(None); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedimento), hInstance: GetModuleHandleW(None).unwrap().into(), lpszClassName: w!("LumaeroTitulo"), ..Default::default() });
        let bombear = |ms: u64| { let i = Instant::now(); let mut m = MSG::default(); while i.elapsed() < Duration::from_millis(ms) { while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); } std::thread::sleep(Duration::from_millis(5)) } };
        let mut filho = std::process::Command::new(crate::modelo::sistema("charmap.exe")).spawn().unwrap(); let pid = filho.id(); let mut w = HWND::default(); for _ in 0..40 { bombear(100); if let Some(j) = win::janelas().into_iter().find(|j| { let mut p = 0; GetWindowThreadProcessId(win::h(*j), Some(&mut p)); p == pid }) { w = win::h(j); break } } assert!(!w.is_invalid()); let _ = SetWindowPos(w, Some(HWND_TOPMOST), 2100, 300, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE); bombear(300);
        println!("area {:?}", area_dos_botoes(w)); let temas = Tema::todos(); let (lw, la) = (460, 60); let folha = win::Superficie::nova(lw, la * 7).unwrap(); let tela = GetDC(None);
        for (n, (e, _)) in Estilo::TODOS.iter().enumerate() { ligar(true, temas.iter().find(|t| t.estilo == *e).unwrap()); com(|c| { c.seguir(w); c.sobre = Some(c.quais.len() - 1); c.pintar() }); bombear(250); let mut r = RECT::default(); let _ = GetWindowRect(w, &mut r); let _ = BitBlt(folha.dc, 0, n as i32 * la, lw, la - 4, Some(tela), r.right - lw, r.top, SRCCOPY); }
        let mut px = folha.pixels().to_vec(); px.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); win::salvar_png(std::path::Path::new(&format!("{}/capa.png", std::env::var("SAIDA").unwrap())), &px, lw as u32, la as u32 * 7).unwrap(); ReleaseDC(None, tela);
        let clica = |k: Botao| { let q = com(|c| c.quais.iter().position(|b| *b == k).map(|i| { let r = c.lugares()[i]; (c.hwnd, LPARAM((((r.y + 5.) * c.e) as isize) << 16 | ((r.x + 5.) * c.e) as isize)) })).flatten(); if let Some((h, l)) = q { SendMessageW(h, WM_LBUTTONDOWN, None, Some(l)); SendMessageW(h, WM_LBUTTONUP, None, Some(l)); } bombear(700) };
        println!("botoes {:?}", com(|c| c.quais.clone())); clica(Botao::Minimizar); println!("minimizou {}", IsIconic(w).as_bool()); win::ativar(w); bombear(500); com(|c| c.seguir(w)); clica(Botao::Fechar); bombear(500); println!("fechou {}", !IsWindow(Some(w)).as_bool()); ligar(false, &temas[0]); let _ = filho.kill();
    } }
}
