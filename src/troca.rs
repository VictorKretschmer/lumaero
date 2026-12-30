//! O Alt+Tab do Lumaero: janelas vivas em roleta, cartoes 3D, capas, leque, grade, miniaturas ou icones.
//! As janelas sao copias ao vivo montadas pela placa de video; aqui so se calcula onde cada uma fica.
use crate::{teclado::Numero, composto::{Mat, Palco}, desenho::{Pincel, Ret}, estilo, tema::{Chegada, Cor, Formato, Tema}, vidro::{Receita, Vidro}, win};
use std::{cell::RefCell, time::Instant};
use windows::{
    core::w,
    Win32::{Foundation::*, Graphics::{Direct2D::ID2D1Bitmap, Gdi::*}, System::LibraryLoader::GetModuleHandleW, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}},
};

pub const AVISO: u32 = WM_APP + 21;
const PASSO: u32 = WM_APP + 20;
/// Pedidos do teclado.
pub const PROXIMA: usize = 1; pub const ANTERIOR: usize = 2; pub const CONFIRMA: usize = 3; pub const DESISTE: usize = 4; const CIMA: usize = 5; const BAIXO: usize = 6; const FECHA: usize = 7;
/// Um toque rapido troca direto; so segurando a janela aparece.
pub const ESPERA: u32 = 90;

pub struct Item { pub j: isize, pub nome: String, pub icone: Vec<u8>, pub lado: u32 }

// ---------- onde cada janela fica ----------
/// Centro e largura na tela, profundidade, giros (radianos) e transparencia.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose { pub x: f32, pub y: f32, pub z: f32, pub w: f32, pub yaw: f32, pub roll: f32, pub a: f32 }
impl Pose {
    fn ate(self, o: Pose, k: f32) -> Pose { let f = |a: f32, b: f32| a + (b - a) * k; Pose { x: f(self.x, o.x), y: f(self.y, o.y), z: f(self.z, o.z), w: f(self.w, o.w), yaw: f(self.yaw, o.yaw), roll: f(self.roll, o.roll), a: f(self.a, o.a) } }
}
fn vezes(a: Mat, b: Mat) -> Mat { std::array::from_fn(|i| (0..4).map(|k| a[i / 4 * 4 + k] * b[k * 4 + i % 4]).sum()) }
fn leva(x: f32, y: f32, z: f32) -> Mat { [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., x, y, z, 1.] }
/// Matriz que poe uma imagem de `w0` por `h0` na pose, vista do meio da tela.
fn matriz(p: &Pose, w0: f32, h0: f32, tela: (f32, f32)) -> Mat {
    let s = p.w / w0.max(1.); let (sy, cy) = p.yaw.sin_cos(); let (sr, cr) = p.roll.sin_cos(); let d = tela.0.max(tela.1) * 1.1;
    let m = vezes(leva(-w0 / 2., -h0 / 2., 0.), [s, 0., 0., 0., 0., s, 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]); let m = vezes(m, [cy, 0., -sy, 0., 0., 1., 0., 0., sy, 0., cy, 0., 0., 0., 0., 1.]); let m = vezes(m, [cr, sr, 0., 0., -sr, cr, 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]);
    let m = vezes(m, leva(p.x - tela.0 / 2., p.y - tela.1 / 2., p.z)); vezes(vezes(m, [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 0., 1. / d, 0., 0., 0., 1.]), leva(tela.0 / 2., tela.1 / 2., 0.))
}
/// Os quatro cantos na tela, em volta.
pub fn cantos(p: &Pose, w0: f32, h0: f32, tela: (f32, f32)) -> [(f32, f32); 4] { let m = matriz(p, w0, h0, tela); [(0., 0.), (w0, 0.), (w0, h0), (0., h0)].map(|(x, y)| { let d = (x * m[3] + y * m[7] + m[15]).max(0.05); ((x * m[0] + y * m[4] + m[12]) / d, (x * m[1] + y * m[5] + m[13]) / d) }) }
fn dentro(q: &[(f32, f32); 4], x: f32, y: f32) -> bool { let l = |i: usize| { let (a, b) = (q[i], q[(i + 1) % 4]); (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0) }; let s = [l(0), l(1), l(2), l(3)]; s.iter().all(|v| *v >= 0.) || s.iter().all(|v| *v <= 0.) }

pub fn plano(f: Formato) -> bool { matches!(f, Formato::Grade | Formato::Aero | Formato::Mac) }
/// Painel dos formatos planos (ou so o letreiro, nos 3D): tamanho, lugares e quantas colunas.
pub struct Mesa { pub r: Ret, pub cel: Vec<Ret>, pub col: usize, /// Meio e raio de dentro da roda.
    pub meio: (f32, f32), pub vao: f32 }
/// O ponto do cursor, como area.
pub fn no_cursor() -> RECT { let mut p = POINT::default(); let _ = unsafe { GetCursorPos(&mut p) }; RECT { left: p.x, top: p.y, right: p.x + 1, bottom: p.y + 1 } }
/// Roda em volta de `c`, empurrada para dentro da tela: icones no anel, a janela escolhida no meio.
fn roda(n: usize, w: f32, a: f32, c: (f32, f32)) -> Mesa {
    use std::f32::consts::{PI, TAU}; let n = n.max(1); let teto = w.min(a) / 2. - 50.; let anel = (n as f32 * 92. / TAU).max(200.).min(teto); let corda = if n == 1 { 999. } else { 2. * anel * (PI / n as f32).sin() }; let s = (corda / 1.43).min(66.); let fora = anel + 42.;
    let meio = (c.0.clamp(fora + 6., w - fora - 6.), c.1.clamp(fora + 6., a - fora - 6.)); let cel = (0..n).map(|i| { let g = i as f32 / n as f32 * TAU - PI / 2.; Ret::novo(fora + anel * g.cos() - s / 2., fora + anel * g.sin() - s / 2., s, s) }).collect();
    Mesa { r: Ret::novo(meio.0 - fora, meio.1 - fora, fora * 2., fora * 2.), cel, col: 1, meio, vao: anel - s / 2. - 10. }
}
/// Fatia da roda para onde o ponto aponta; no meio, nenhuma.
fn apontada(m: &Mesa, x: f32, y: f32) -> Option<usize> { use std::f32::consts::{PI, TAU}; let (dx, dy) = (x - m.meio.0, y - m.meio.1); if dx.hypot(dy) < m.vao * 0.4 { return None; } let n = m.cel.len(); Some(((dy.atan2(dx) + PI / 2.).rem_euclid(TAU) / TAU * n as f32).round() as usize % n) }
pub fn mesa(f: Formato, n: usize, w: f32, a: f32) -> Mesa {
    if f == Formato::Roda { return roda(n, w, a, (w / 2., a / 2.)); } let meio = (w / 2., a / 2.);
    if !plano(f) { let l = (w * 0.5).min(560.); return Mesa { r: Ret::novo((w - l) / 2., a * 0.865, l, 56.), cel: vec![], col: 1, meio, vao: 0. }; }
    let (cw, ch, topo, pe) = match f { Formato::Grade => (270., 190., 14., 14.), Formato::Aero => (156., 116., 40., 12.), _ => (108., 108., 14., 34.) }; let mut k = 1f32;
    loop {
        let col = (((w * 0.88 - 28.) / (cw * k)) as usize).clamp(1, n.max(1)); let lin = n.max(1).div_ceil(col); let alt = topo + pe + lin as f32 * ch * k;
        if alt <= a * 0.84 || k < 0.15 {
            let larg = (28. + col as f32 * cw * k).max(if f == Formato::Grade { 0. } else { 300. }).min(w); let (x, y) = ((w - larg) / 2., (a - alt) / 2.); let r = Ret::novo(x, y, larg, alt);
            let cel = (0..n).map(|i| { let nesta = if i / col + 1 == lin { n - i / col * col } else { col }; Ret::novo(larg / 2. - nesta as f32 * cw * k / 2. + (i % col) as f32 * cw * k, topo + (i / col) as f32 * ch * k, cw * k, ch * k) }).collect(); return Mesa { r, cel, col, meio, vao: 0. };
        } k *= 0.93
    }
}
/// Pedaco da celula onde a janela aparece.
fn miolo(f: Formato, c: Ret) -> Ret { if f == Formato::Grade { Ret::novo(c.x + 10., c.y + 32. * (c.a / 190.).min(1.) + 4., c.w - 20., c.a - 32. * (c.a / 190.).min(1.) - 14.) } else { Ret::novo(c.x + 10., c.y + 10., c.w - 20., c.a - 20.) } }

/// Pose da janela `i` de `n`, com a roda parada em `pos`. `asp` = largura dividida pela altura.
pub fn pose(f: Formato, i: usize, n: usize, pos: f32, asp: f32, (w, a): (f32, f32), m: &Mesa) -> Pose {
    let nf = n as f32; let caixa = |lw: f32, la: f32| lw.min(la * asp); let base = Pose { x: w / 2., y: a * 0.46, z: 0., w: caixa(w * 0.42, a * 0.5), yaw: 0., roll: 0., a: 1. }; let d = i as f32 - pos;
    match f {
        // roda deitada, vista um pouco de cima; a escolhida fica na frente
        Formato::Roleta => { let t = d / nf * std::f32::consts::TAU; let raio = (w * 0.36).max(w * 0.42 * 0.62 * nf / std::f32::consts::TAU); let fundo = 1. - t.cos(); Pose { x: w / 2. + raio.min(w * 0.62) * t.sin(), y: a * 0.5 - fundo * a * 0.07, z: raio * fundo * 1.1, yaw: -0.55 * t.sin(), ..base } }
        // fila em diagonal; a da frente voa para fora quando passa
        Formato::Cartoes => { let mut d = d.rem_euclid(nf); if d > nf - 1. && nf > 1. { d -= nf } Pose { x: w * 0.6 - d * w * 0.055, y: a * 0.54 - d * a * 0.052, z: d * w * 0.13, w: caixa(w * 0.44, a * 0.52), yaw: 0.62, a: if d < 0. { 1. + d } else { (9. - d).clamp(0., 1.) }, ..base } }
        Formato::Capas => { let l = d.clamp(-1., 1.); let resto = d - l; Pose { x: w / 2. + l * w * 0.26 + resto * w * 0.085, z: l.abs() * w * 0.2 + resto.abs() * 12., yaw: -l * 1.05, a: (6. - d.abs()).clamp(0., 1.), ..base } }
        // cartas na mao, com o cabo la embaixo
        Formato::Leque => { let abre = (0.9 / nf.max(1.)).min(0.2); let g = d * abre; let cabo = a * 1.25; let sobe = (1. - d.abs()).max(0.) * a * 0.07; Pose { x: w / 2. + g.sin() * cabo, y: a * 0.53 + (1. - g.cos()) * cabo - sobe, z: d.abs() * 6. - (1. - d.abs()).max(0.) * w * 0.06, w: caixa(w * 0.32, a * 0.42), roll: g, a: (9. - d.abs()).clamp(0., 1.), ..base } }
        // so a escolhida aparece, no meio da roda
        Formato::Roda => { let a = (1. - d.abs()).clamp(0., 1.); Pose { x: m.meio.0, y: m.meio.1 - m.vao * 0.1, z: d.abs() * 10., w: caixa(m.vao * 1.48, m.vao * 0.94) * (0.9 + 0.1 * a), a, ..base } }
        _ => { let c = miolo(f, m.cel.get(i).copied().unwrap_or(Ret::novo(0., 0., 40., 40.))); Pose { x: m.r.x + c.x + c.w / 2., y: m.r.y + c.y + c.a / 2., w: caixa(c.w, c.a), ..base } }
    }
}

// ---------- estado ----------
struct Vivo { hw: HWND, letreiro: HWND, /// Onde o mouse estava ao abrir: so vale quando ele anda.
    palco: Option<Palco>, cartoes: Vec<HWND>, vidro: Vidro, pincel: Pincel, figuras: Vec<Option<ID2D1Bitmap>>, mesa: Mesa, tela: (f32, f32), pos: f32, marca: Ret, forca: f32, compasso: Option<win::Compasso>, antes: Instant, quieto: Instant, ini: Instant, saindo: Option<(Instant, bool)>, ordem: Vec<usize>, sujo: bool }
impl Drop for Vivo { fn drop(&mut self) { self.palco = None; unsafe { let _ = DestroyWindow(self.hw); let _ = DestroyWindow(self.letreiro); for c in &self.cartoes { if !c.is_invalid() { let _ = DestroyWindow(*c); } } } } }
struct Troca { itens: Vec<Item>, /// Escolhida; cresce sem parar para a roda girar sempre para o mesmo lado.
    alvo: i32, fmt: Formato, chega: Chegada, tema: Tema, mon: RECT, e: f32, real: bool, vivo: Option<Vivo> }
static ABERTA: crate::teclado::Sinal = crate::teclado::Sinal::novo(); static AVISAR: crate::teclado::Numero = crate::teclado::Numero::novo();
thread_local! { static T: RefCell<Option<Troca>> = const { RefCell::new(None) }; static RECENTES: RefCell<Vec<isize>> = const { RefCell::new(vec![]) }; }
fn com<R>(f: impl FnOnce(&mut Troca) -> R) -> Option<R> { T.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.as_mut().map(f))) }
fn tirar() { ABERTA.set(false); drop(T.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.take()))) }
pub fn aberta() -> bool { com(|t| t.vivo.as_ref().is_none_or(|v| v.saindo.is_none())) == Some(true) }

/// Guarda a ordem de uso das janelas.
pub fn usada(w: HWND) { let j = w.0 as isize; RECENTES.with_borrow_mut(|r| { if r.first() != Some(&j) { r.retain(|x| *x != j); r.insert(0, j); r.truncate(80) } }) }
/// Janelas da usada agora para a mais antiga.
pub fn em_ordem() -> Vec<isize> { let mut l = win::janelas_da_frente(); if let Some(f) = l.iter().position(|j| win::h(*j) == unsafe { GetForegroundWindow() }) { usada(win::h(l[f])) } RECENTES.with_borrow(|r| l.sort_by_key(|j| r.iter().position(|x| x == j).unwrap_or(usize::MAX))); l }

/// Comeca com a janela seguinte (ou a ultima) escolhida. Nada aparece ainda.
pub fn comecar(itens: Vec<Item>, volta: bool, real: bool, fmt: Formato, chega: Chegada, tema: Tema, mon: RECT, e: f32) {
    tirar(); if itens.is_empty() { return; } ABERTA.set(real);
    // sem nenhuma janela na frente (area de trabalho), a primeira da lista ja e a certa
    let na_frente = itens[0].j == win::em_uso(); let alvo = if volta { -1 } else { na_frente as i32 }; T.set(Some(Troca { itens, alvo, fmt, chega, tema, mon, e, real, vivo: None }))
}
pub fn mostrar() { com(|t| if t.vivo.is_none() { t.montar() }); }
pub fn pedir(q: usize) {
    match q {
        CONFIRMA => { let Some((j, some)) = com(|t| { let j = t.itens[t.qual()].j; if let Some(v) = &mut t.vivo { if v.saindo.is_some() { return (0, false); } v.sair(true) } (j, t.vivo.is_none() || t.chega == Chegada::Nada) }) else { return }; ABERTA.set(false); if some { tirar() } if j != 0 { crate::subir(j) } }
        DESISTE => { ABERTA.set(false); if com(|t| { let some = t.vivo.is_none() || t.chega == Chegada::Nada; if let Some(v) = &mut t.vivo { if v.saindo.is_none() { v.sair(false) } } some }) == Some(true) { tirar() } }
        FECHA => { if let Some(j) = com(|t| t.itens[t.qual()].j) { win::fechar(win::h(j)) } }
        q => { com(|t| { let c = t.vivo.as_ref().map_or(1, |v| if plano(t.fmt) { v.mesa.col } else { 1 }) as i32; let n = t.itens.len() as i32; let k = t.qual() as i32; let k2 = match q { PROXIMA => t.alvo + 1, ANTERIOR => t.alvo - 1, CIMA if c < n && k - c >= 0 => t.alvo - c, BAIXO if c < n && k + c < n => t.alvo + c, _ => t.alvo }; t.ir(k2) }); }
    }
}
/// Fecha tudo sem trocar de janela.
pub fn desligar() { tirar(); ligar(false, HWND::default()) }

impl Vivo { fn sair(&mut self, vai: bool) { self.saindo = Some((Instant::now(), vai)); unsafe { let ex = GetWindowLongPtrW(self.hw, GWL_EXSTYLE); SetWindowLongPtrW(self.hw, GWL_EXSTYLE, ex | (WS_EX_TRANSPARENT | WS_EX_LAYERED).0 as isize); let _ = SetLayeredWindowAttributes(self.hw, COLORREF(0), 255, LWA_ALPHA); } self.acordar() }
    fn acordar(&mut self) { self.quieto = Instant::now(); if self.compasso.is_none() && !self.hw.is_invalid() { self.antes = Instant::now(); self.compasso = Some(win::Compasso::novo(self.hw, PASSO)) } } }
impl Troca {
    fn qual(&self) -> usize { self.alvo.rem_euclid(self.itens.len() as i32) as usize }
    fn ir(&mut self, k: i32) { if k != self.alvo { self.alvo = k; if let Some(v) = &mut self.vivo { v.sujo = true; v.acordar() } } }
    /// Aonde a roda quer chegar: as que dao a volta seguem em frente; as outras vao ate o lugar na fila.
    fn fim(&self) -> f32 { if matches!(self.fmt, Formato::Roleta | Formato::Cartoes) { self.alvo as f32 } else { self.qual() as f32 } }
    fn montar(&mut self) { if let Err(e) = self.montar_ja() { let _ = e; ABERTA.set(false) } }
    fn montar_ja(&mut self) -> windows::core::Result<()> { unsafe {
        let m = self.mon; let (w, a) = (m.right - m.left, m.bottom - m.top); let tela = (w as f32 / self.e, a as f32 / self.e); let cur = no_cursor(); let cur = ((cur.left - m.left) as f32 / self.e, (cur.top - m.top) as f32 / self.e); let mesa = if self.fmt == Formato::Roda { roda(self.itens.len(), tela.0, tela.1, cur) } else { mesa(self.fmt, self.itens.len(), tela.0, tela.1) }; let inst = Some(GetModuleHandleW(None)?.into()); let flutua = !plano(self.fmt);
        let ex = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST; let px = |r: Ret| { let f = |v: f32| (v * self.e).round() as i32; RECT { left: m.left + f(r.x), top: m.top + f(r.y), right: m.left + f(r.dir()), bottom: m.top + f(r.base()) } }; let q = px(mesa.r);
        let vidro = Vidro::novo(None, true, !flutua && self.tema.raio_painel() > 0., Receita { cor: self.tema.vidro.com(0.), borrao: 0., lente: None })?; vidro.mover(if flutua { m } else { q });
        let letreiro = CreateWindowExW(ex | WS_EX_TRANSPARENT, w!("LumaeroTroca"), None, WS_POPUP, q.left, q.top, q.right - q.left, q.bottom - q.top, None, None, inst, None)?; win::transparente(letreiro); win::cantos(letreiro, self.fmt != Formato::Roda && self.tema.raio_painel() > 0.); win::fora_da_espiada(letreiro);
        let hw = CreateWindowExW(ex | WS_EX_NOREDIRECTIONBITMAP, w!("LumaeroTroca"), w!("Alt+Tab"), WS_POPUP, m.left, m.top, w, a, None, None, inst, None)?; win::fora_da_espiada(hw);
        let pincel = Pincel::novo(q.right - q.left, q.bottom - q.top, self.e)?; let figuras: Vec<_> = self.itens.iter().map(|i| pincel.bitmap(&i.icone, i.lado, i.lado)).collect(); let mut cartoes = vec![];
        let palco = if self.fmt == Formato::Mac { None } else { let mut p = Palco::novo(hw); if let Some(p) = &mut p { for i in &self.itens { let j = win::h(i.j); let fonte = if p.serve(j) { HWND::default() } else { cartao(i, &self.tema).unwrap_or_default() }; cartoes.push(fonte); p.por(if fonte.is_invalid() { j } else { fonte }); } } p };
        let marca = mesa.cel.get(self.qual()).copied().unwrap_or(mesa.r); let agora = Instant::now(); let pos = self.fim();
        let mut v = Vivo { hw, letreiro, palco, cartoes, vidro, pincel, figuras, mesa, tela, pos, marca, forca: 0., compasso: None, antes: agora, quieto: agora, ini: agora, saindo: None, ordem: vec![], sujo: true }; v.quadro(self.resumo(), &self.itens, &self.tema, 0.);
        for x in [letreiro, hw] { let _ = SetWindowPos(x, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW); } v.sujo = true; v.ini = Instant::now(); SetTimer(Some(hw), 1, 60, None); v.acordar(); self.vivo = Some(v); Ok(())
    } }
    fn resumo(&self) -> Resumo { Resumo { fmt: self.fmt, chega: self.chega, sel: self.qual(), fim: self.fim(), e: self.e, mon: self.mon } }
    /// true = acabou de sair.
    fn passo(&mut self) -> bool {
        let r = self.resumo(); let Some(v) = &mut self.vivo else { return false }; if let Some(c) = &v.compasso { c.pronto() } let dt = (v.antes.elapsed().as_secs_f32() * 60.).clamp(0.05, 3.); v.antes = Instant::now();
        if v.saindo.is_some_and(|s| s.0.elapsed().as_secs_f32() > SAI) { return true; } v.quadro(r, &self.itens, &self.tema, dt); false
    }
    fn debaixo(&self, x: f32, y: f32) -> Option<usize> {
        let v = self.vivo.as_ref()?; let (x, y) = (x / self.e, y / self.e); if self.fmt == Formato::Roda { return Some(apontada(&v.mesa, x, y).unwrap_or(self.qual())); } if plano(self.fmt) { return v.mesa.cel.iter().position(|c| c.tem(x - v.mesa.r.x, y - v.mesa.r.y)); } let n = self.itens.len();
        v.ordem.iter().rev().copied().find(|i| { let (w, h) = v.palco.as_ref().map_or((16., 10.), |p| p.tam(*i)); let q = pose(self.fmt, *i, n, v.pos, w / h, v.tela, &v.mesa); q.a > 0.3 && dentro(&cantos(&q, w, h, v.tela), x, y) })
    }
    /// Vai ate a janela `i` pelo caminho mais curto.
    fn escolher(&mut self, i: usize) { let n = self.itens.len() as i32; let mut d = i as i32 - self.qual() as i32; if matches!(self.fmt, Formato::Roleta) && d.abs() * 2 > n { d -= n * d.signum() } self.ir(self.alvo + d) }
    /// Uma janela fechou enquanto a lista estava aberta.
    fn conferir(&mut self) -> bool {
        let vivas: Vec<bool> = self.itens.iter().map(|i| unsafe { IsWindow(Some(win::h(i.j))).as_bool() }).collect(); if vivas.iter().all(|v| *v) { return true; } let k = self.qual(); let k = vivas[..k].iter().filter(|v| **v).count(); let mut i = 0; self.itens.retain(|_| { i += 1; vivas[i - 1] }); if self.itens.is_empty() { return false; }
        self.alvo = k.min(self.itens.len() - 1) as i32; self.vivo = None; self.montar(); if let Some(v) = &mut self.vivo { v.ini = Instant::now() - std::time::Duration::from_secs(1) } true
    }
}
#[derive(Clone, Copy)]
struct Resumo { fmt: Formato, chega: Chegada, sel: usize, fim: f32, e: f32, mon: RECT }
const CHEGA: f32 = 0.26; const SAI: f32 = 0.2;
fn suave(k: f32) -> f32 { let k = k.clamp(0., 1.); 1. - (1. - k).powi(3) }
impl Vivo {
    fn quadro(&mut self, r: Resumo, itens: &[Item], t: &Tema, dt: f32) {
        let nada = r.chega == Chegada::Nada; let (n, sai) = (itens.len(), self.saindo.map(|(i, vai)| (suave(i.elapsed().as_secs_f32() / SAI), vai))); let e = if nada { 1. } else { suave(self.ini.elapsed().as_secs_f32() / CHEGA) };
        let puxa = 1. - 0.78f32.powf(dt); let antes = (self.pos, self.marca); self.pos += (r.fim - self.pos) * puxa; if (r.fim - self.pos).abs() < 0.002 || r.fmt == Formato::Roda && (r.fim - self.pos).abs() > 1. { self.pos = r.fim }
        if let Some(c) = self.mesa.cel.get(r.sel) { let f = |a: f32, b: f32| if (b - a).abs() < 0.3 { b } else { a + (b - a) * (puxa * 1.25).min(1.) }; self.marca = Ret::novo(f(self.marca.x, c.x), f(self.marca.y, c.y), f(self.marca.w, c.w), f(self.marca.a, c.a)) }
        // vidro: cheio atras do painel; escurecido na tela toda nos formatos 3D
        let forca = sai.map_or(e, |s| 1. - s.0); if forca != self.forca { let p = t.receita_painel(); let q = if plano(r.fmt) { p } else { Receita { cor: mistura_escura(t.vidro).com(0.42), borrao: 0.55, lente: None } }; self.vidro.ajustar(q.em(forca), plano(r.fmt) && t.raio_painel() > 0.) }
        let mudou = forca != self.forca || antes.1 != self.marca || std::mem::take(&mut self.sujo); self.forca = forca; if mudou { self.escrever(r, itens, t); unsafe { let dc = GetDC(Some(self.letreiro)); self.copiar(dc); ReleaseDC(Some(self.letreiro), dc); } }
        if forca < 1. || antes.0 != self.pos || mudou || self.ordem.is_empty() {
            if let Some(p) = &self.palco {
                let mut l: Vec<(usize, Pose)> = (0..n).map(|i| {
                    let (w, h) = p.tam(i); let gira = r.chega == Chegada::Girar && !plano(r.fmt); let fim = pose(r.fmt, i, n, if gira { self.pos - 1.6 * (1. - e) } else { self.pos }, w / h, self.tela, &self.mesa);
                    let real = || { let j = win::h(itens[i].j); crate::efeito::lugar(itens[i].j).filter(|_| self.cartoes.get(i).is_none_or(|c| c.is_invalid()) && (sai.is_some() || !unsafe { IsIconic(j) }.as_bool())).map(|q| { let f = |v: i32, o: i32| (v - o) as f32 / r.e; Pose { x: (f(q.left, r.mon.left) + f(q.right, r.mon.left)) / 2., y: (f(q.top, r.mon.top) + f(q.bottom, r.mon.top)) / 2., w: (q.right - q.left) as f32 / r.e, z: 0., yaw: 0., roll: 0., a: 1. } }) };
                    let c = self.mesa.meio; let menor = |k: f32, a: f32| Pose { x: c.0 + (fim.x - c.0) * k, y: c.1 + (fim.y - c.1) * k, w: fim.w * k, a: fim.a * a, ..fim };
                    let mut q = match r.chega { Chegada::Crescer => menor(0.8 + 0.2 * e, e), Chegada::Girar => Pose { yaw: fim.yaw + if gira { 0. } else { 1.3 * (1. - e) }, a: fim.a * e, ..fim }, Chegada::Voar => real().map_or(menor(0.8 + 0.2 * e, e), |o| o.ate(fim, e)), Chegada::Surgir => menor(1., e), Chegada::Nada => fim };
                    // a escolhida cresce ate o lugar de verdade; as outras somem
                    if let Some((s, vai)) = sai { q = if vai && i == r.sel { real().map_or(menor(1. + 0.1 * s, 1. - s), |o| Pose { a: 1. - ((s - 0.75) / 0.25).max(0.), ..fim.ate(o, s) }) } else { Pose { a: fim.a * (1. - s), ..fim } } } (i, q)
                }).collect();
                l.sort_by(|a, b| b.1.z.total_cmp(&a.1.z).then(b.0.cmp(&a.0))); if sai.is_some_and(|s| s.1) { if let Some(k) = l.iter().position(|x| x.0 == r.sel) { let x = l.remove(k); l.push(x) } }
                let ordem: Vec<usize> = l.iter().map(|x| x.0).collect(); if ordem != self.ordem { p.empilhar(&ordem); self.ordem = ordem }
                let esc: Mat = [r.e, 0., 0., 0., 0., r.e, 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]; for (i, q) in &l { let (w, h) = p.tam(*i); p.colocar(*i, &vezes(matriz(q, w, h, self.tela), esc), q.a) } p.pronto()
            } else { self.ordem = (0..n).collect() }
        }
        if forca < 1. || antes.0 != self.pos || mudou || sai.is_some() { self.quieto = Instant::now() } else if self.quieto.elapsed().as_millis() > 200 { self.compasso = None }
    }
    fn copiar(&self, dc: HDC) { let s = &self.pincel.sup; unsafe { let _ = BitBlt(dc, 0, 0, s.w, s.a, Some(s.dc), 0, 0, SRCCOPY); } }
    fn escrever_roda(&self, r: Resumo, itens: &[Item], t: &Tema, tudo: Ret) {
        let (p, m, q) = (&self.pincel, &self.mesa, tudo.w / 2.); let cor = t.receita_painel().cor; let z = Ret::novo(2., 2., tudo.w - 4., tudo.a - 4.); p.cheio(z, z.w / 2., cor.com(0.86), cor.com(0.93)); p.dentro(z, z.w / 2., || estilo::fundo(p, tudo.w, tudo.a, t)); p.borda(z, z.w / 2., t.luz.com(0.8), t.luz.com(0.35), 1.5);
        let v = m.vao; let d = Ret::novo(q - v, q - v, v * 2., v * 2.); p.cheio(d, v, Cor::PRETO.com(0.16), Cor::PRETO.com(0.07)); p.borda(d, v, Cor::PRETO.com(0.2), Cor::BRANCO.com(0.3), 1.);
        // a marca corre pelo anel, nao pelo meio
        let (dx, dy) = (self.marca.x + self.marca.w / 2. - q, self.marca.y + self.marca.a / 2. - q); let l = dx.hypot(dy).max(1.); let anel = q - 42.; let s = self.marca.w + 6.; let (x, y) = (q + dx / l * anel, q + dy / l * anel); estilo::realce(p, Ret::novo(x - s / 2., y - s / 2., s, s), 1., x, t);
        for (i, c) in m.cel.iter().enumerate() { let s = c.w * if i == r.sel { 0.8 } else { 0.66 }; if let Some(b) = &self.figuras[i] { p.imagem(b, Ret::novo(c.x + (c.w - s) / 2., c.y + (c.a - s) / 2., s, s), 1.) } }
        let s = win::titulo(win::h(itens[r.sel].j)); p.texto(if s.is_empty() { &itens[r.sel].nome } else { &s }, Ret::novo(q - v * 0.72, q + v * 0.44, v * 1.44, 24.), 14., true, true, t.letra())
    }
    /// O painel (ou o letreiro): fundo do tema, nomes, icones e a marca da escolhida.
    fn escrever(&self, r: Resumo, itens: &[Item], t: &Tema) {
        let p = &self.pincel; let m = &self.mesa; let tudo = Ret::novo(0., 0., m.r.w, m.r.a); let c = t.letra(); p.comecar();
        if r.fmt == Formato::Roda { p.camada(tudo, self.forca, || self.escrever_roda(r, itens, t, tudo)); return p.terminar(); }
        p.camada(tudo, self.forca, || {
            estilo::fundo(p, tudo.w, tudo.a, t); let titulo = |i: usize| { let s = win::titulo(win::h(itens[i].j)); if s.is_empty() { itens[i].nome.clone() } else { s } }; let fig = |i: usize, z: Ret| if let Some(b) = &self.figuras[i] { p.imagem(b, z, 1.) };
            if !plano(r.fmt) { let s = titulo(r.sel); let l = p.largura_de(&s, 15.).min(tudo.w - 80.); let x = (tudo.w - l - 42.) / 2.; fig(r.sel, Ret::novo(x, 12., 32., 32.)); p.texto(&s, Ret::novo(x + 42., 16., l + 4., 26.), 15., true, false, c); return; }
            estilo::realce(p, Ret::novo(self.marca.x + 3., self.marca.y + 3., self.marca.w - 6., self.marca.a - 6.), 1., self.marca.x + self.marca.w / 2., t);
            for (i, z) in m.cel.iter().enumerate() { let k = z.w / match r.fmt { Formato::Grade => 270., Formato::Aero => 156., _ => 108. }; let cor = if i == r.sel && matches!(t.estilo, crate::tema::Estilo::Frutiger | crate::tema::Estilo::Liquid) { Cor { r: 0.04, g: 0.14, b: 0.2, a: 1. } } else { t.letra_em(if i == r.sel { 1. } else { 0. }) }; match r.fmt {
                Formato::Grade => { fig(i, Ret::novo(z.x + 11., z.y + 10. * k, 18. * k.max(0.6), 18. * k.max(0.6))); if k > 0.55 { p.texto(&titulo(i), Ret::novo(z.x + 16. + 18. * k, z.y + 8. * k, z.w - 30. - 18. * k, 22.), 12.5 * k.max(0.8), false, false, cor) } }
                Formato::Mac => { let s = z.w * 0.76; fig(i, Ret::novo(z.x + (z.w - s) / 2., z.y + (z.a - s) / 2., s, s)) } _ => {} } }
            match r.fmt { Formato::Aero => p.texto(&titulo(r.sel), Ret::novo(14., 11., tudo.w - 28., 24.), 14., false, true, c), Formato::Mac => { let z = m.cel[r.sel]; let s = &itens[r.sel].nome; let l = (p.largura_de(s, 13.) + 10.).min(tudo.w - 12.); let x = (z.x + z.w / 2. - l / 2.).clamp(6., (tudo.w - l - 6.).max(6.)); p.texto(s, Ret::novo(x, tudo.a - 30., l, 22.), 13., true, true, c) } _ => {} }
        }); p.terminar()
    }
}
fn mistura_escura(c: Cor) -> Cor { Cor { r: c.r * 0.3, g: c.g * 0.3, b: c.b * 0.35, a: 1. } }
/// Janela minimizada que o Windows nao guardou a imagem: um cartao com o icone, fora da tela, faz o papel dela.
fn cartao(i: &Item, t: &Tema) -> windows::core::Result<HWND> { unsafe {
    let (w, a) = (640, 400); let p = Pincel::novo(w, a, 1.)?; let r = Ret::novo(0., 0., w as f32, a as f32); p.comecar(); p.cheio(r, 0., t.orbe_claro.com(1.), t.orbe_escuro.com(1.)); p.cheio(Ret { a: 170., ..r }, 0., Cor::BRANCO.com(0.35), Cor::BRANCO.com(0.05)); if let Some(b) = p.bitmap(&i.icone, i.lado, i.lado) { p.imagem(&b, Ret::novo(272., 130., 96., 96.), 1.) } p.texto(&i.nome, Ret::novo(20., 250., 600., 40.), 24., true, true, Cor::BRANCO); p.terminar();
    let h = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT, w!("LumaeroTroca"), None, WS_POPUP, -30000, -30000, w, a, None, None, Some(GetModuleHandleW(None)?.into()), None)?; p.sup.mostrar(h, -30000, -30000, None); let _ = ShowWindow(h, SW_SHOWNOACTIVATE); Ok(h)
} }

pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (x, y) = ((l.0 & 0xffff) as i16 as f32, (l.0 >> 16 & 0xffff) as i16 as f32); let palco = || com(|t| t.vivo.as_ref().is_some_and(|v| v.hw == hw)) == Some(true);
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize), WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => { let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(hw, &mut ps); com(|t| if let Some(v) = t.vivo.as_ref().filter(|v| v.letreiro == hw) { v.copiar(dc) }); let _ = EndPaint(hw, &ps); }
        PASSO if palco() => { if com(|t| t.passo()) == Some(true) { tirar() } }
        WM_TIMER if palco() => {
            // se o soltar do Alt se perdeu (tela de bloqueio, pedido de administrador), nao fica preso na tela
            if com(|t| t.real && t.vivo.as_ref().is_some_and(|v| v.saindo.is_none())) == Some(true) && GetAsyncKeyState(VK_MENU.0 as i32) >= 0 { pedir(CONFIRMA) } else if com(|t| t.vivo.as_ref().is_some_and(|v| v.saindo.is_some()) || t.conferir()) == Some(false) { tirar() }
        }
        // passar o mouse nao escolhe nada: so o clique, a roda do mouse ou as teclas
        WM_MOUSEWHEEL => pedir(if (wp.0 >> 16) as i16 > 0 { ANTERIOR } else { PROXIMA }),
        WM_LBUTTONUP if palco() => match com(|t| t.debaixo(x, y).map(|i| t.escolher(i))) { Some(Some(_)) => pedir(CONFIRMA), _ => pedir(DESISTE) },
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}

// ---------- teclado ----------
/// Quando o Tab foi apertado (0 = solto) e a ultima vez que ele andou.
static TAB: Numero = Numero::novo(); static VEZ: Numero = Numero::novo();
/// O teclado repete ate 30 vezes por segundo. Segurando, a escolha espera um pouco e depois anda em um ritmo que da para acompanhar.
fn repete(desde: isize, ultima: isize) -> bool { desde >= 420 && ultima >= 170 }
#[cfg(test)] #[test] fn segurar_tab_anda_devagar() { let (mut n, mut ult) = (1, 0); for t in (250..3000).step_by(33) { if repete(t, t - ult) { n += 1; ult = t } } assert!((13..=16).contains(&n), "{n}"); assert!(!repete(300, 300)); }
/// So olha as teclas do Alt+Tab; nenhuma outra e guardada.
unsafe extern "system" fn gancho(n: i32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let passa = || CallNextHookEx(None, n, wp, l); if n != 0 { return passa(); } let k = &*(l.0 as *const KBDLLHOOKSTRUCT); if k.flags.contains(LLKHF_INJECTED) { return passa(); }
    let v = VIRTUAL_KEY(k.vkCode as u16); let solta = k.flags.contains(LLKHF_UP); let baixo = |k: VIRTUAL_KEY| GetAsyncKeyState(k.0 as i32) < 0; let avisa = |q: usize| { let _ = PostMessageW(Some(win::h(AVISAR.get())), AVISO, WPARAM(q), LPARAM(1)); };
    if v == VK_TAB && !solta && k.flags.contains(LLKHF_ALTDOWN) && !baixo(VK_CONTROL) {
        // nada demorado aqui: se a resposta atrasa, o Windows abre o Alt+Tab dele
        let agora = k.time as isize; let segura = TAB.get(); if ABERTA.get() && segura != 0 && !repete(agora - segura, agora - VEZ.get()) { return LRESULT(1); }
        if segura == 0 || !ABERTA.get() { TAB.set(agora.max(1)) } VEZ.set(agora); ABERTA.set(true); avisa(if baixo(VK_SHIFT) { ANTERIOR } else { PROXIMA }); return LRESULT(1);
    }
    if v == VK_TAB && solta { TAB.set(0) }
    if !ABERTA.get() { return passa(); }
    if solta { if !matches!(v, VK_MENU | VK_LMENU | VK_RMENU) { return passa(); }
        // uma tecla sem funcao antes do Alt subir evita que o programa abra o menu dele
        ABERTA.set(false); let t = |v: u16, f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(v), dwFlags: f, ..Default::default() } } }; let sobe = if v == VK_RMENU { KEYEVENTF_KEYUP | KEYEVENTF_EXTENDEDKEY } else { KEYEVENTF_KEYUP };
        let ok = SendInput(&[t(0xE8, KEYBD_EVENT_FLAGS(0)), t(0xE8, KEYEVENTF_KEYUP), t(v.0, sobe)], size_of::<INPUT>() as i32) == 3; avisa(CONFIRMA); return if ok { LRESULT(1) } else { passa() };
    }
    let q = match v { VK_ESCAPE => DESISTE, VK_RIGHT => PROXIMA, VK_LEFT => ANTERIOR, VK_UP => CIMA, VK_DOWN => BAIXO, VK_DELETE => FECHA, _ => return passa() }; avisa(q); LRESULT(1)
}
pub fn ligar(liga: bool, aviso: HWND) {
    if liga { AVISAR.set(aviso.0 as isize) }
    if !liga { ABERTA.set(false) } crate::teclado::ligar(1, liga.then_some(gancho))
}

/// Amostra de um formato para a janela de personalizacao, com as mesmas contas do verdadeiro.
pub fn miniatura(p: &Pincel, r: Ret, f: Formato, pos: f32, t: &Tema) {
    let k = r.w / 1280.; let tela = (1280., r.a / k); let n = if f == Formato::Grade || f == Formato::Mac { 6 } else { 5 }; let m = mesa(f, n, tela.0, tela.1); let b = |a: f32| Cor::BRANCO.com(a); let em = |z: Ret| Ret::novo(r.x + z.x * k, r.y + z.y * k, z.w * k, z.a * k); let sel = (pos.round() as i32).rem_euclid(n as i32) as usize; let pos = if matches!(f, Formato::Roleta | Formato::Cartoes) { pos } else { pos.rem_euclid(n as f32).min(n as f32 - 1.) };
    let vivas = [0x3C9DE8u32, 0xF2A33C, 0x57B84A, 0xD9534F, 0x8E63CE, 0x2BB5A8]; let cor = |i: usize| { let c = vivas[i % 6]; let q = |s: u32| (c >> s & 255) as f32 / 255.; Cor { r: q(16), g: q(8), b: q(0), a: 1. } };
    if f == Formato::Roda { return p.dentro(r, 4., || {
        p.cheio(r, 0., Cor::PRETO.com(0.35), Cor::PRETO.com(0.45)); let z = em(m.r); p.cheio(z, z.w / 2., t.vidro.com(0.82), t.vidro.com(0.92)); p.borda(z, z.w / 2., b(0.7), b(0.3), 0.8); let q = |c: &Ret, s: f32| em(Ret::novo(m.r.x + c.x + c.w / 2. - s / 2., m.r.y + c.y + c.a / 2. - s / 2., s, s)); let g = q(&m.cel[sel], 78.); p.cheio(g, 3., t.luz.com(0.7), t.luz.com(0.5));
        for (i, c) in m.cel.iter().enumerate() { let z = q(c, 52.); p.cheio(z, z.w * 0.22, cor(i), cor(i)) } let w = pose(f, sel, n, sel as f32, 1.6, tela, &m); let z = em(Ret::novo(w.x - w.w / 2., w.y - w.w / 3.2, w.w, w.w / 1.6)); p.cheio(z, 1.5, b(1.), Cor { r: 0.85, g: 0.91, b: 0.97, a: 1. }); p.cheio(Ret { a: z.a * 0.18, ..z }, 1.5, cor(sel), cor(sel))
    }); }
    p.dentro(r, 4., || {
        if plano(f) { p.cheio(em(m.r), 3., t.vidro.com(0.8), t.vidro.com(0.92)); p.borda(em(m.r), 3., b(0.7), b(0.3), 0.8); let z = em(Ret { x: m.r.x + m.cel[sel].x, y: m.r.y + m.cel[sel].y, ..m.cel[sel] }); p.cheio(z, 2., t.luz.com(0.7), t.luz.com(0.5)) } else { p.cheio(r, 0., Cor::PRETO.com(0.35), Cor::PRETO.com(0.45)); p.cheio(em(m.r), 3., t.vidro.com(0.8), t.vidro.com(0.9)) }
        if f == Formato::Mac { for (i, c) in m.cel.iter().enumerate() { let s = c.w * 0.7; let z = em(Ret::novo(m.r.x + c.x + (c.w - s) / 2., m.r.y + c.y + (c.a - s) / 2., s, s)); p.cheio(z, z.w * 0.22, cor(i), cor(i)) } return; }
        let mut l: Vec<(usize, Pose)> = (0..n).map(|i| (i, pose(f, i, n, pos, 1.6, tela, &m))).collect(); l.sort_by(|a, b| b.1.z.total_cmp(&a.1.z));
        for (i, q) in l { if q.a < 0.03 { continue; } let c = cantos(&q, 160., 100., tela).map(|(x, y)| (r.x + x * k, r.y + y * k)); p.poligono(&c, b(q.a), Cor { r: 0.85, g: 0.91, b: 0.97, a: q.a }); let h = cantos(&q, 160., 100., tela).map(|(x, y)| (r.x + x * k, r.y + y * k)); let desce = |a: (f32, f32), b: (f32, f32)| (a.0 + (b.0 - a.0) * 0.18, a.1 + (b.1 - a.1) * 0.18); p.poligono(&[h[0], h[1], desce(h[1], h[2]), desce(h[0], h[3])], cor(i).com(q.a), cor(i).com(q.a)) }
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    /// Nos formatos planos tudo cabe na tela sem se sobrepor; em todos, a escolhida e a da frente e aparece inteira.
    #[test] fn tudo_cabe_e_a_escolhida_fica_na_frente() {
        for (f, _) in &Formato::TODOS[1..] { for tela in [(1920., 1080.), (1366., 768.), (1024., 600.), (1080., 1920.)] { for n in [1usize, 2, 3, 5, 9, 17, 40] {
            let m = mesa(*f, n, tela.0, tela.1); assert!(m.r.x >= 0. && m.r.y >= 0. && m.r.dir() <= tela.0 + 0.1 && m.r.base() <= tela.1, "{f:?} {tela:?} {n}");
            for (i, a) in m.cel.iter().enumerate() { assert!(a.x >= 0. && a.dir() <= m.r.w + 0.1 && a.base() <= m.r.a + 0.1, "{f:?} {n} {i}"); for b in &m.cel[i + 1..] { assert!(a.x >= b.dir() - 0.1 || b.x >= a.dir() - 0.1 || a.y >= b.base() - 0.1 || b.y >= a.base() - 0.1) } }
            for sel in [0, n / 2, n - 1] { for asp in [0.5, 1.6, 3.] {
                let l: Vec<Pose> = (0..n).map(|i| pose(*f, i, n, sel as f32, asp, tela, &m)).collect(); assert!(l.iter().all(|p| [p.x, p.y, p.z, p.w, p.yaw, p.roll, p.a].iter().all(|v| v.is_finite()) && p.w > 0. && (0. ..=1.).contains(&p.a)));
                let s = l[sel]; assert!(s.a == 1. && l.iter().all(|p| p.z >= s.z), "{f:?} {n} {sel}"); for (x, y) in cantos(&s, 100. * asp, 100., tela) { assert!(x >= -1. && x <= tela.0 + 1. && y >= -1. && y <= tela.1 + 1., "{f:?} {tela:?} {n} {asp} {x} {y}") }
            } }
        } } }
    }
    /// Em qualquer canto da tela a roda cabe inteira, e apontar para um icone escolhe ele.
    #[test] fn roda_cabe_e_aponta() {
        for (w, a) in [(1920., 1080.), (1366., 768.), (1024., 600.)] { for n in [1usize, 2, 3, 8, 17, 40] { for c in [(0., 0.), (w, a), (w / 2., a / 2.), (-500., 90.)] {
            let m = roda(n, w, a, c); assert!(m.r.x >= 0. && m.r.y >= 0. && m.r.dir() <= w && m.r.base() <= a); assert_eq!(apontada(&m, m.meio.0, m.meio.1), None); for (i, z) in m.cel.iter().enumerate() { assert_eq!(apontada(&m, m.r.x + z.x + z.w / 2., m.r.y + z.y + z.a / 2.), Some(i)) }
            let q = cantos(&pose(Formato::Roda, 0, n, 0., 1.6, (w, a), &m), 160., 100., (w, a)); for (x, y) in q { assert!((x - m.meio.0).hypot(y - m.meio.1) <= m.vao, "{n} {x} {y}") }
        } } }
    }
    #[test] fn matriz_no_lugar_real_nao_deforma() { let p = Pose { x: 500., y: 300., z: 0., w: 800., yaw: 0., roll: 0., a: 1. }; let q = cantos(&p, 400., 200., (1920., 1080.)); for (a, b) in q.iter().zip([(100., 100.), (900., 100.), (900., 500.), (100., 500.)]) { assert!((a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01, "{q:?}") } assert!(dentro(&q, 500., 300.) && !dentro(&q, 50., 300.)) }
    #[test] fn a_roda_da_a_volta() { let m = mesa(Formato::Roleta, 4, 1920., 1080.); let (a, b) = (pose(Formato::Roleta, 0, 4, 0., 1.6, (1920., 1080.), &m), pose(Formato::Roleta, 0, 4, 4., 1.6, (1920., 1080.), &m)); assert!((a.x - b.x).abs() < 0.5 && (a.z - b.z).abs() < 0.5) }
    /// Ao vivo so com janelas de teste, sem trocar de janela nenhuma: SAIDA=pasta cargo test troca_ao_vivo -- --ignored --nocapture
    #[test] #[ignore] fn troca_ao_vivo() { unsafe {
        use crate::composto::prova::{bombear, cria, foto}; let _ = windows::Win32::System::Ole::OleInitialize(None);
        for (n, f) in [(w!("LumaeroTroca"), procedimento as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT), (w!("LumaeroVidro"), crate::vidro_de_teste)] { RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(f), lpszClassName: n, hInstance: GetModuleHandleW(None).unwrap().into(), ..Default::default() }); }
        let mon = RECT { left: 2100, top: 220, right: 3060, bottom: 760 }; let fundo = cria(WINDOW_EX_STYLE(0), 2100, 220, 960, 540, 1); let js: Vec<HWND> = (0..5).map(|i| cria(WINDOW_EX_STYLE(0), 2150 + i * 60, 250 + i * 40, 420 + i * 60, 300, 2 + i as isize)).collect(); bombear(300); let _ = ShowWindow(js[4], SW_SHOWMINNOACTIVE); bombear(400);
        println!("minimizada: serve={}", Palco::novo(fundo).is_none_or(|p| p.serve(js[4]))); let ts = Tema::todos(); let ic = win::icone(&crate::modelo::sistema("notepad.exe"), 96).unwrap();
        for (k, (f, _)) in Formato::TODOS[1..].iter().enumerate() {
            let itens = js.iter().enumerate().map(|(i, j)| Item { j: j.0 as isize, nome: format!("Teste {i}"), icone: ic.clone(), lado: 96 }).collect(); comecar(itens, false, false, *f, Chegada::TODOS[k % 4].0, ts[k * 2 % ts.len()].clone(), mon, 0.6); com(|t| t.alvo = 1);
            let i = Instant::now(); mostrar(); let abriu = i.elapsed().as_millis(); bombear(90); if k < 4 { foto(2100, 220, 960, 540, &format!("troca_{f:?}_chega")) } bombear(450); foto(2100, 220, 960, 540, &format!("troca_{f:?}")); let mut pior = 0u128; let i = Instant::now(); let mut q = 0; pedir(PROXIMA); while i.elapsed().as_millis() < 300 { let j = Instant::now(); if com(|t| t.passo()).is_some() { q += 1 } pior = pior.max(j.elapsed().as_micros()); let _ = windows::Win32::Graphics::Dwm::DwmFlush(); }
            println!("{f:?}: abriu em {abriu} ms, {q} quadros em 300 ms, pior {:.1} ms de trabalho", pior as f32 / 1000.); pedir(DESISTE); bombear(350); assert!(com(|_| ()).is_none(), "{f:?} nao saiu");
        }
        for j in js { let _ = DestroyWindow(j); } let _ = DestroyWindow(fundo);
    } }
}
