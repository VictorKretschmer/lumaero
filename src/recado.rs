//! Recados sobre a troca de versao: um cartao no canto da tela, no vidro do tema, que nao tira o foco de ninguem.
//! So existe enquanto aparece: sem recado nao ha janela, relogio nem memoria ocupada.
use crate::{ajustes, desenho::{Pincel, Ret}, estilo, idioma, janela, tema::{Cor, Tema}, vidro::Vidro, win};
use std::{cell::RefCell, time::Instant};
use windows::{core::w, Win32::{Foundation::*, UI::{Controls::WM_MOUSELEAVE, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}}};

/// A pessoa clicou num botao do recado: WPARAM = o que fazer.
pub const AVISO: u32 = WM_APP + 77;
pub const NOVIDADES: usize = 1617;
const W: f32 = 372.; const SOBE: f32 = 0.28; const ANDA: usize = 1; const FIM: usize = 2;
#[derive(Clone, PartialEq, Debug)]
pub enum Recado { Pronta(String), Trocando, Entrou(String) }
impl Recado {
    fn textos(&self) -> (String, &'static str) { match self {
        Recado::Pronta(v) => (idioma::f("O Lumaero {} está pronto", &[v]), "Troca em um instante, ou sozinho quando o PC parar."), Recado::Trocando => (idioma::t("Atualizando o Lumaero...").into(), "A barra some e volta em um instante."), Recado::Entrou(v) => (idioma::f("Lumaero atualizado para a versão {}", &[v]), "Seus ajustes continuam os mesmos."),
    } }
    fn botoes(&self) -> Vec<(usize, &'static str)> { match self { Recado::Pronta(_) => vec![(ajustes::ENTRAR, "Trocar agora"), (0, "Depois")], Recado::Trocando => vec![], Recado::Entrou(_) => vec![(NOVIDADES, "Ver novidades"), (0, "Fechar")] } }
    fn segundos(&self) -> u32 { match self { Recado::Pronta(_) => 14, Recado::Trocando => 30, Recado::Entrou(_) => 9 } }
    fn alt(&self) -> f32 { if self.botoes().is_empty() { 74. } else { 114. } }
}
struct Cartao { hwnd: HWND, vidro: Vidro, p: Pincel, t: Tema, e: f32, r: Recado, x: i32, y: i32, ini: Instant, sobre: Option<usize>, segura: Option<usize>, dentro: bool, dono: HWND }
impl Drop for Cartao { fn drop(&mut self) { unsafe { win::parar(self.hwnd, ANDA); let _ = DestroyWindow(self.hwnd); } } }
thread_local! { static C: RefCell<Option<Cartao>> = const { RefCell::new(None) }; }
fn com<R>(f: impl FnOnce(&mut Cartao) -> R) -> Option<R> { C.with(|c| c.try_borrow_mut().ok().and_then(|mut c| c.as_mut().map(f))) }
pub fn fechar() { let c = C.with(|c| c.try_borrow_mut().ok().and_then(|mut c| c.take())); drop(c) }
#[cfg(test)] pub fn aberto() -> bool { com(|_| ()).is_some() }

fn botoes(p: &Pincel, r: &Recado) -> Vec<(Ret, usize, &'static str)> { let mut x = 64.; r.botoes().into_iter().map(|(i, s)| { let w = p.largura(s) + 30.; let q = Ret::novo(x, 72., w, 28.); x += w + 8.; (q, i, s) }).collect() }
fn pintar(p: &Pincel, r: &Recado, t: &Tema, sobre: Option<usize>) {
    let a = r.alt(); let letra = t.letra(); p.comecar(); estilo::fundo(p, W, a, t); let z = Ret::novo(14., 17., 36., 36.); p.disco(z.x + 18., z.y + 18., 18., 18., t.orbe_claro, t.orbe_escuro); p.elipse(z.x + 18., z.y + 18., 18., 18., Cor::BRANCO.com(0.7), 1.); p.simbolo_de(match r { Recado::Entrou(_) => "\u{E73E}", _ => "\u{E895}" }, z, 16., Cor::BRANCO);
    let (s, d) = r.textos(); p.texto(&s, Ret::novo(64., 14., W - 74., 24.), 14.5, true, false, letra); p.texto(d, Ret::novo(64., 38., W - 74., 20.), 12., false, false, letra.com(0.8));
    for (i, (q, _, s)) in botoes(p, r).into_iter().enumerate() { let k = if i == 0 || sobre == Some(i) { 1. } else { 0. }; p.cheio(q, 5., letra.com(0.05), letra.com(0.1)); estilo::realce(p, q, k, q.x + q.w / 2., t); if sobre == Some(i) || k == 0. { p.borda(q, 5., letra.com(0.4), letra.com(0.3), 1.) } let w = p.largura(s); p.rotulo(s, Ret::novo(q.x + (q.w - w) / 2., q.y, w + 4., q.a), t.letra_em(k)) } p.terminar();
}
impl Cartao {
    fn mostrar(&self) { let k = (self.ini.elapsed().as_secs_f32() / SOBE).min(1.); let y = self.y + ((1. - k).powi(3) * 26. * self.e) as i32; self.vidro.mover(RECT { left: self.x, top: y, right: self.x + self.p.sup.w, bottom: y + self.p.sup.a }); self.p.sup.mostrar_com(self.hwnd, self.x, y, (k * 255.) as u8) }
    fn pintar(&self) { pintar(&self.p, &self.r, &self.t, self.sobre); self.mostrar() }
    fn qual(&self, l: LPARAM) -> Option<usize> { let (x, y) = ((l.0 as i16) as f32 / self.e, ((l.0 >> 16) as i16) as f32 / self.e); botoes(&self.p, &self.r).iter().position(|b| b.0.tem(x, y)) }
}
/// Mostra no canto de baixo, logo acima da barra (`base`).
pub fn mostrar(r: Recado, t: &Tema, mon: RECT, base: i32, e: f32, dono: HWND) {
    fechar(); let (w, a) = ((W * e) as i32, (r.alt() * e) as i32); let redondo = t.raio_painel() > 0.; let Ok(vidro) = Vidro::novo(None, true, redondo, t.receita_painel()) else { return }; let Ok(hwnd) = janela(w!("LumaeroRecado"), WS_EX_LAYERED, Some(vidro.hwnd)) else { return }; let Ok(p) = Pincel::novo(w, a, e) else { unsafe { let _ = DestroyWindow(hwnd); } return };
    let folga = (12. * e) as i32; let c = Cartao { hwnd, vidro, p, t: t.clone(), e, x: mon.right - w - folga, y: base - a - folga, ini: Instant::now(), sobre: None, segura: None, dentro: false, dono, r }; win::cantos(hwnd, redondo); c.pintar(); unsafe { let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE); SetTimer(Some(hwnd), FIM, c.r.segundos() * 1000, None); } win::relogio(hwnd, ANDA, 16); C.set(Some(c))
}
pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_TIMER if wp.0 == ANDA => { com(|c| { c.mostrar(); if c.ini.elapsed().as_secs_f32() >= SOBE { win::parar(hw, ANDA) } }); }
        // com o mouse em cima, espera a pessoa terminar de ler
        WM_TIMER => { if com(|c| c.dentro) == Some(false) { fechar() } }
        WM_MOUSEMOVE => { com(|c| { if !c.dentro { c.dentro = true; let mut q = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 }; let _ = TrackMouseEvent(&mut q); } let s = c.qual(l); if s != c.sobre { c.sobre = s; c.pintar() } }); }
        WM_MOUSELEAVE => { com(|c| { c.dentro = false; c.sobre = None; c.pintar(); SetTimer(Some(hw), FIM, 4000, None); }); }
        WM_LBUTTONDOWN => { com(|c| c.segura = c.qual(l)); }
        WM_LBUTTONUP => { if let Some((id, dono)) = com(|c| { let q = c.qual(l).filter(|q| c.segura.take() == Some(*q))?; Some((c.r.botoes()[q].0, c.dono)) }).flatten() { fechar(); if id != 0 { let _ = PostMessageW(Some(dono), AVISO, WPARAM(id), LPARAM(0)); } } }
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        _ => return DefWindowProcW(hw, m, wp, l),
    } LRESULT(0)
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn textos_cabem() { let p = Pincel::novo(8, 8, 1.).unwrap(); let conta = || for r in [Recado::Pronta("10.10.10".into()), Recado::Trocando, Recado::Entrou("10.10.10".into())] { let (a, b) = r.textos(); assert!(p.largura_de(&a, 14.5) * 1.08 < W - 74., "{a}"); assert!(p.largura_de(b, 12.) < W - 74., "{b}"); assert!(botoes(&p, &r).last().is_none_or(|q| q.0.dir() < W - 10.)) }; conta(); idioma::testes::em_ingles(conta) }
    /// No segundo monitor: aparece sem tirar o foco, o clique avisa o dono, e some sozinho. SAIDA=pasta
    #[test] #[ignore] fn recado_ao_vivo() { unsafe {
        use crate::composto::prova::{bombear, cria, foto}; let _ = windows::Win32::System::Ole::OleInitialize(None); crate::classe(w!("LumaeroVidro"), Some(crate::proc_vidro)); crate::classe(w!("LumaeroRecado"), Some(procedimento));
        let fundo = cria(WINDOW_EX_STYLE(0), 2700, 600, 580, 340, 1); let foco = GetForegroundWindow(); let mon = RECT { left: 1920, top: 195, right: 3286, bottom: 963 }; let ts = Tema::todos();
        for (k, (n, r)) in [("Windows 7 Revitalizado", Recado::Pronta("0.9.1".into())), ("Mac Claro", Recado::Entrou("0.9.1".into())), ("Windows 10", Recado::Trocando)].into_iter().enumerate() {
            let t = ts.iter().find(|t| t.nome == n).unwrap(); mostrar(r, t, mon, 920, 1., fundo); bombear(500); foto(2880, 770, 406, 160, &format!("recado{k}")); assert!(aberto() && GetForegroundWindow() == foco); let hw = com(|c| c.hwnd).unwrap(); let _ = SendMessageW(hw, WM_TIMER, Some(WPARAM(FIM)), Some(LPARAM(0))); assert!(!aberto())
        } let t = &ts[0]; mostrar(Recado::Entrou("1.0.0".into()), t, mon, 920, 1., fundo); let hw = com(|c| c.hwnd).unwrap(); let l = LPARAM((80 << 16) | 80); for m in [WM_LBUTTONDOWN, WM_LBUTTONUP] { SendMessageW(hw, m, None, Some(l)); } assert!(!aberto()); let mut m = MSG::default(); assert!(PeekMessageW(&mut m, Some(fundo), AVISO, AVISO, PM_REMOVE).as_bool() && m.wParam.0 == NOVIDADES); let _ = DestroyWindow(fundo);
    } }
}
