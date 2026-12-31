//! Perguntas e avisos do Lumaero, no vidro do tema, no lugar da caixa cinza do Windows. Esperam a resposta como ela.
use crate::{desenho::{Pincel, Ret}, estilo, idioma, janela, tema::{Cor, Estilo, Tema}, vidro::Vidro, win};
use std::{cell::RefCell, time::Instant};
use windows::{core::w, Win32::{Foundation::*, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}}};

const W: f32 = 430.; const X: f32 = 72.; const SOBE: f32 = 0.18;
/// O que se quer: so avisar, confirmar algo, ou confirmar algo que apaga (ai o Enter cancela, para ninguem apagar sem querer).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tom { Aviso, Normal, Apaga }
struct Caixa { hwnd: HWND, vidro: Vidro, p: Pincel, t: Tema, e: f32, titulo: Vec<String>, corpo: Vec<String>, sim: String, tom: Tom, x: i32, y: i32, ini: Instant, sobre: Option<usize>, segura: Option<usize>, foco: usize, fim: Option<bool> }
impl Drop for Caixa { fn drop(&mut self) { unsafe { win::parar(self.hwnd, 1); let _ = DestroyWindow(self.hwnd); } } }
thread_local! { static C: RefCell<Option<Caixa>> = const { RefCell::new(None) }; }
fn com<R>(f: impl FnOnce(&mut Caixa) -> R) -> Option<R> { C.with(|c| c.try_borrow_mut().ok().and_then(|mut c| c.as_mut().map(f))) }

/// Quebra o texto em linhas que cabem em `cabe`. Uma linha vazia separa os paragrafos.
fn linhas(p: &Pincel, s: &str, tam: f32, cabe: f32) -> Vec<String> {
    let mut v = vec![]; for par in s.split('\n') { let mut l = String::new(); for w in par.split_whitespace() { let junto = if l.is_empty() { w.to_string() } else { format!("{l} {w}") }; if !l.is_empty() && p.largura_de(&junto, tam) > cabe { v.push(std::mem::replace(&mut l, w.into())) } else { l = junto } } v.push(l) } v
}
/// A primeira frase e o titulo; o resto explica.
fn partes(s: &str) -> (&str, &str) { let i = s.find('\n').into_iter().chain(["? ", ". "].iter().filter_map(|q| s.find(q).map(|i| i + 1))).min().unwrap_or(s.len()); (s[..i].trim(), s[i..].trim()) }
fn alto(l: &[String], a: f32) -> f32 { l.iter().map(|l| if l.is_empty() { a * 0.45 } else { a }).sum() }
fn altura(titulo: &[String], corpo: &[String]) -> f32 { (18. + alto(titulo, 22.) + if corpo.is_empty() { 0. } else { 6. + alto(corpo, 19.) } + 16.).max(64.) + 46. }
impl Caixa {
    /// Da direita para a esquerda: a acao e o cancelar.
    fn botoes(&self) -> Vec<(Ret, &str)> { let a = altura(&self.titulo, &self.corpo); let mut x = W - 16.; let mut v = vec![(self.sim.as_str())]; if self.tom != Tom::Aviso { v.push("Cancelar") } v.into_iter().map(|s| { let w = (self.p.largura(s) + 34.).max(88.); x -= w; let r = Ret::novo(x, a - 44., w, 30.); x -= 8.; (r, s) }).collect() }
    fn pintar(&self) {
        let (p, t) = (&self.p, &self.t); let a = altura(&self.titulo, &self.corpo); let letra = t.letra(); p.comecar(); estilo::fundo(p, W, a, t); let verm = Cor { r: 0.86, g: 0.2, b: 0.18, a: 1. }; let (c1, c2) = if self.tom == Tom::Apaga { (Cor { r: 1., g: 0.45, b: 0.4, a: 1. }, verm) } else { (t.orbe_claro, t.orbe_escuro) };
        p.disco(39., 39., 20., 20., c1, c2); p.elipse(39., 39., 20., 20., Cor::BRANCO.com(0.7), 1.); let z = Ret::novo(19., 19., 40., 40.); if self.tom == Tom::Apaga { p.simbolo_de("\u{E74D}", z, 17., Cor::BRANCO) } else { let s = if self.tom == Tom::Aviso { "!" } else { "?" }; p.texto(s, Ret { y: z.y + 1., ..z }, 22., true, true, Cor::PRETO.com(0.35)); p.texto(s, z, 22., true, true, Cor::BRANCO) }
        let mut y = 18.; for l in &self.titulo { p.texto(l, Ret::novo(X, y, W - X, 22.), 15., true, false, letra); y += 22. } y += 6.; for l in &self.corpo { if !l.is_empty() { p.texto(l, Ret::novo(X, y, W - X, 19.), 12.5, false, false, letra.com(0.85)) } y += if l.is_empty() { 19. * 0.45 } else { 19. } }
        for (i, (r, s)) in self.botoes().into_iter().enumerate() {
            let q = if self.sobre == Some(i) { 1. } else { 0. }; let c = if i == 0 { let (c1, c2) = if self.tom == Tom::Apaga { (Cor { r: 0.9, g: 0.27, b: 0.24, a: 1. }, Cor { r: 0.74, g: 0.13, b: 0.12, a: 1. }) } else if t.estilo == Estilo::Mac { let c = Cor { r: 0.04, g: 0.44, b: 0.94, a: 1. }; (c, c) } else { let c = Cor { r: 0.08, g: 0.42, b: 0.78, a: 1. }; (c, Cor { r: 0.04, g: 0.3, b: 0.62, a: 1. }) }; p.cheio(r, 6., c1, c2); p.cheio(r, 6., Cor::BRANCO.com(0.14 * q), Cor::BRANCO.com(0.14 * q)); Cor::BRANCO } else { p.cheio(r, 6., letra.com(0.08 + 0.1 * q), letra.com(0.13 + 0.1 * q)); p.borda(r, 6., letra.com(0.35), letra.com(0.35), 1.); letra };
            if self.segura == Some(i) { p.cheio(r, 6., Cor::PRETO.com(0.15), Cor::PRETO.com(0.15)) } if self.foco == i { p.borda(Ret::novo(r.x - 2.5, r.y - 2.5, r.w + 5., r.a + 5.), 8., letra.com(0.75), letra.com(0.75), 1.5) } p.texto(s, r, 13., false, true, c)
        } p.terminar(); self.mostrar()
    }
    fn mostrar(&self) { let k = (self.ini.elapsed().as_secs_f32() / SOBE).min(1.); let y = self.y + ((1. - k).powi(3) * 14. * self.e) as i32; self.vidro.mover(RECT { left: self.x, top: y, right: self.x + self.p.sup.w, bottom: y + self.p.sup.a }); self.p.sup.mostrar_com(self.hwnd, self.x, y, (k * 255.) as u8) }
    fn qual(&self, l: LPARAM) -> Option<usize> { let (x, y) = (l.0 as i16 as f32 / self.e, (l.0 >> 16) as i16 as f32 / self.e); self.botoes().iter().position(|b| b.0.tem(x, y)) }
}
/// O tema em uso agora.
fn tema() -> Tema { crate::tema_atual().unwrap_or_else(|| Tema::todos().remove(0)) }
/// Mostra e espera. true = a pessoa escolheu a acao `sim`. `dono` fica parado enquanto isso.
pub fn fazer(dono: HWND, s: &str, sim: &str, tom: Tom) -> bool { fazer_com(dono, s, sim, tom, &tema()) }
fn fazer_com(dono: HWND, s: &str, sim: &str, tom: Tom, t: &Tema) -> bool {
    if C.with(|c| c.try_borrow().map_or(true, |c| c.is_some())) { return false; } let s = idioma::t(s).to_string();
    let Some((c, h)) = nova(dono, &s, sim, tom, t) else { return unsafe { MessageBoxW(Some(dono), &windows::core::HSTRING::from(s), w!("Lumaero"), if tom == Tom::Aviso { MB_ICONWARNING } else { MB_YESNO | MB_ICONQUESTION }) } == IDYES };
    unsafe {
        let preso = !dono.is_invalid() && IsWindowEnabled(dono).as_bool(); if preso { let _ = EnableWindow(dono, false); } c.pintar(); C.set(Some(c)); let _ = ShowWindow(h, SW_SHOW); let _ = SetForegroundWindow(h); let _ = SetFocus(Some(h)); win::relogio(h, 1, 15);
        let mut m = MSG::default(); let fim = loop { if let Some(f) = com(|c| c.fim).unwrap_or(Some(false)) { break f; } if !GetMessageW(&mut m, None, 0, 0).as_bool() { PostQuitMessage(m.wParam.0 as i32); break false; } let _ = TranslateMessage(&m); DispatchMessageW(&m); };
        // o dono volta antes de a caixa sumir, para o foco nao ir parar em outro programa
        if preso { let _ = EnableWindow(dono, true); let _ = SetForegroundWindow(dono); } let c = C.with(|c| c.take()); drop(c); fim
    }
}
fn nova(dono: HWND, s: &str, sim: &str, tom: Tom, t: &Tema) -> Option<(Caixa, HWND)> {
    let mut q = RECT::default(); if dono.is_invalid() || unsafe { GetWindowRect(dono, &mut q) }.is_err() { let mut m = POINT::default(); unsafe { let _ = GetCursorPos(&mut m); } q = RECT { left: m.x, top: m.y, right: m.x + 1, bottom: m.y + 1 } }
    let (mon, area) = win::monitor_de(&q); let e = unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(if dono.is_invalid() { GetDesktopWindow() } else { dono }) }.max(96) as f32 / 96.; let regua = Pincel::novo(8, 8, 1.).ok()?; let (a, b) = partes(s); let (titulo, corpo) = (linhas(&regua, a, 15. * 1.06, W - X - 18.), if b.is_empty() { vec![] } else { linhas(&regua, b, 12.5, W - X - 18.) });
    let alt = altura(&titulo, &corpo); let (w, h) = ((W * e) as i32, (alt * e) as i32); let redondo = t.raio_painel() > 0.; let vidro = Vidro::novo(None, true, redondo, t.receita_painel()).ok()?; let hwnd = janela(w!("LumaeroPergunta"), WS_EX_LAYERED, Some(vidro.hwnd)).ok()?; let Ok(p) = Pincel::novo(w, h, e) else { unsafe { let _ = DestroyWindow(hwnd); } return None };
    // esta recebe o teclado, ao contrario dos cartoes
    unsafe { let x = GetWindowLongPtrW(hwnd, GWL_EXSTYLE); SetWindowLongPtrW(hwnd, GWL_EXSTYLE, x & !(WS_EX_NOACTIVATE.0 as isize)); } win::cantos(hwnd, redondo);
    // no meio da janela que perguntou; de uma barra ou do nada, no meio da tela
    let c = if q.bottom - q.top > h { q } else { let _ = mon; area }; let x = ((c.left + c.right - w) / 2).clamp(area.left, (area.right - w).max(area.left)); let y = ((c.top + c.bottom - h) / 2).clamp(area.top, (area.bottom - h).max(area.top));
    Some((Caixa { hwnd, vidro, p, t: t.clone(), e, titulo, corpo, sim: sim.into(), tom, x, y, ini: Instant::now(), sobre: None, segura: None, foco: if tom == Tom::Apaga { 1 } else { 0 }, fim: None }, hwnd))
}
pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_TIMER => { com(|c| { c.mostrar(); if c.ini.elapsed().as_secs_f32() >= SOBE { win::parar(hw, 1) } }); }
        WM_MOUSEMOVE => { com(|c| { let s = c.qual(l); if s != c.sobre { c.sobre = s; c.pintar() } }); }
        WM_LBUTTONDOWN => { com(|c| { c.segura = c.qual(l); if let Some(i) = c.segura { c.foco = i } c.pintar(); }); SetCapture(hw); }
        WM_LBUTTONUP => { let _ = ReleaseCapture(); com(|c| { let s = c.segura.take(); if s.is_some() && s == c.qual(l) { c.fim = Some(s == Some(0)) } else { c.pintar() } }); }
        WM_KEYDOWN => { com(|c| match VIRTUAL_KEY(wp.0 as u16) { VK_ESCAPE => c.fim = Some(false), VK_RETURN | VK_SPACE => c.fim = Some(c.foco == 0), VK_TAB | VK_LEFT | VK_RIGHT if c.tom != Tom::Aviso => { c.foco = 1 - c.foco; c.pintar() } _ => {} }); }
        WM_CLOSE => { com(|c| c.fim = Some(false)); }
        _ => return DefWindowProcW(hw, m, wp, l),
    } LRESULT(0)
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn textos_quebram_e_cabem() {
        let p = Pincel::novo(8, 8, 1.).unwrap(); assert_eq!(partes("Apagar o tema X? Não dá para desfazer."), ("Apagar o tema X?", "Não dá para desfazer.")); assert_eq!(partes("Resetar tudo?\n\nVolta ao padrão."), ("Resetar tudo?", "Volta ao padrão.")); assert_eq!(partes("Lumaero 0.9.2 pronto."), ("Lumaero 0.9.2 pronto.", ""));
        for l in linhas(&p, &"palavra comprida ".repeat(40), 12.5, 340.) { assert!(p.largura_de(&l, 12.5) <= 340.) } let v = linhas(&p, "um\n\ndois", 12.5, 340.); assert_eq!(v, ["um", "", "dois"]); assert!(altura(&v[..1], &v) > altura(&v[..1], &[]))
    }
    /// No segundo monitor: o Enter so confirma o que nao apaga, Esc cancela, o clique responde e o dono volta a funcionar. SAIDA=pasta
    #[test] #[ignore] fn pergunta_ao_vivo() { unsafe {
        use crate::composto::prova::{cria, foto}; let _ = windows::Win32::System::Ole::OleInitialize(None); crate::classe(w!("LumaeroVidro"), Some(crate::proc_vidro)); crate::classe(w!("LumaeroPergunta"), Some(procedimento)); let dono = cria(WINDOW_EX_STYLE(0), 2200, 300, 800, 500, 1); let ts = Tema::todos();
        let casos = [("Windows 7 Revitalizado", "Apagar a configuração Jogo? Não dá para desfazer. O que está em uso agora não muda.", "Apagar", Tom::Apaga, VK_RETURN, false), ("Mac Claro", "Baixar o ícone original: Windows 7?\n\nTamanho: cerca de 40 KB. Vem de: Wikimedia Commons.\n\nAs imagens pertencem a Microsoft e por isso não vêm com o Lumaero.", "Baixar", Tom::Normal, VK_RETURN, true), ("Windows 10", "Escreva o novo nome primeiro.", "Entendi", Tom::Aviso, VK_ESCAPE, false)];
        for (k, (n, s, sim, tom, tecla, quer)) in casos.into_iter().enumerate() {
            let t = ts.iter().find(|t| t.nome == n).unwrap(); let nome = format!("pergunta{k}"); let vez = std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(600)); foto(2300, 380, 600, 340, &nome); let h = FindWindowW(w!("LumaeroPergunta"), None).unwrap(); let _ = PostMessageW(Some(h), WM_KEYDOWN, WPARAM(tecla.0 as usize), LPARAM(0)); });
            assert_eq!(fazer_com(dono, s, sim, tom, t), quer, "{s}"); vez.join().unwrap(); assert!(IsWindowEnabled(dono).as_bool() && FindWindowW(w!("LumaeroPergunta"), None).is_err())
        } let _ = DestroyWindow(dono);
    } }
}
