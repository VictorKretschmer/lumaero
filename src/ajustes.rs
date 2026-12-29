//! Janela so de personalizacao. Tudo o que muda aqui aparece na barra na hora.
use crate::{desenho::{Pincel, Ret}, estilo, icones::{self, Icone}, originais, tema::{AoAbrir, AoClicar, AoMinimizar, Chegada, Config, Formato, Cor, Encaixe, Estilo, Movimento, Tema}, plantas::MenuIni, titulos::{self, Botao}, vidro::Vidro, win};
use crate::modelo::{sistema, App, Modelo};
use std::{cell::RefCell, collections::HashMap, time::Instant};
use windows::{
    core::w,
    Win32::{Foundation::*, Graphics::{Direct2D::ID2D1Bitmap, Gdi::*}, System::LibraryLoader::GetModuleHandleW, UI::{Controls::WM_MOUSELEAVE, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}},
};

const W: f32 = 900.;
const A: f32 = 620.;
const TOPO: f32 = 38.;
const LADO: f32 = 200.;
const X: f32 = LADO + 16.;
const PAGINAS: [(&str, &str); 10] = [("Temas", "\u{E790}"), ("Vidro", "\u{EB42}"), ("Clicar e abrir", "\u{E7C9}"), ("Minimizar e voltar", "\u{E921}"), ("Ícone do Iniciar", "\u{E8B9}"), ("Barra", "\u{E90E}"), ("Menu Iniciar", "\u{E8FC}"), ("Alt+Tab", "\u{E7C4}"), ("Janelas (experimental)", "\u{E8A7}"), ("Sobre", "\u{E946}")];
pub const BORRAO: usize = 1;
pub const TRANSPARENCIA: usize = 2;

/// O que a janela precisa saber para se desenhar.
#[derive(Clone)]
pub struct Dados { pub cfg: Config, pub tema: Tema, pub temas: Vec<Tema>, pub icone: Icone }

#[derive(PartialEq, Debug)]
enum Tipo { Titulo, Texto, Opcao(bool), Tema(usize, bool), Icone(Icone, bool), Menu(MenuIni, bool), Chave(bool), Barra(u8), /// Cartoes com uma amostra que se mexe quando o mouse chega.
    Move(Movimento, bool, bool), Mini(AoMinimizar, bool), Troca(Formato, bool) }
#[derive(Debug)]
struct Peca { r: Ret, id: usize, texto: String, tipo: Tipo }

/// Monta uma pagina de cima para baixo. `larg` mede o texto.
fn pagina(n: usize, d: &Dados, larg: &dyn Fn(&str) -> f32) -> Vec<Peca> {
    let mut v: Vec<Peca> = vec![]; let mut y = TOPO + 14.; let util = W - X - 22.; let c = &d.cfg; let est = d.tema.estilo;
    fn texto(v: &mut Vec<Peca>, y: &mut f32, s: &str, tipo: Tipo) { let a = if tipo == Tipo::Titulo { 24. } else { 20. }; v.push(Peca { r: Ret::novo(X, *y, W - X - 22., a), id: 0, texto: s.into(), tipo }); *y += a + 4. }
    let opcoes = |v: &mut Vec<Peca>, y: &mut f32, l: Vec<(usize, String, bool)>| { let mut x = X; for (id, s, m) in l { let w = (larg(&s) + 26.).min(util); if x + w > X + util { x = X; *y += 34. } v.push(Peca { r: Ret::novo(x, *y, w, 28.), id, texto: s, tipo: Tipo::Opcao(m) }); x += w + 6. } *y += 44. };
    let grade = |v: &mut Vec<Peca>, y: &mut f32, col: usize, a: f32, l: Vec<(usize, String, Tipo)>| { let w = (util - (col as f32 - 1.) * 8.) / col as f32; let n = l.len(); for (i, (id, s, t)) in l.into_iter().enumerate() { v.push(Peca { r: Ret::novo(X + (i % col) as f32 * (w + 8.), *y + (i / col) as f32 * (a + 8.), w, a), id, texto: s, tipo: t }) } *y += n.div_ceil(col) as f32 * (a + 8.) + 8. };
    let chave = |v: &mut Vec<Peca>, y: &mut f32, id: usize, s: &str, m: bool| { v.push(Peca { r: Ret::novo(X, *y, util, 32.), id, texto: s.into(), tipo: Tipo::Chave(m) }); *y += 38. };
    let regua = |v: &mut Vec<Peca>, y: &mut f32, id: usize, q: u8| { v.push(Peca { r: Ret::novo(X, *y, util, 34.), id, texto: format!("{q}%"), tipo: Tipo::Barra(q) }); *y += 46. };
    let minim = |base: usize, atual: Option<AoMinimizar>| AoMinimizar::TODOS.iter().enumerate().map(|(i, (a, s))| (base + i, s.to_string(), Tipo::Mini(a.no(est), atual == Some(*a)))).collect::<Vec<_>>();
    match n {
        0 => {
            // um grupo por estetica
            for (e, s) in Estilo::TODOS { let l: Vec<_> = d.temas.iter().enumerate().filter(|(_, t)| t.estilo == e).map(|(i, t)| (300 + i, t.nome.clone(), Tipo::Tema(i, t.nome == c.tema))).collect(); if !l.is_empty() { texto(&mut v, &mut y, s, Tipo::Titulo); if e == Estilo::Win7 { texto(&mut v, &mut y, "O Raiz e os do Mac trocam também medidas, efeitos, botão e menu. Ao sair deles, seus ajustes voltam.", Tipo::Texto) } grade(&mut v, &mut y, 2, 146., l) } }
            opcoes(&mut v, &mut y, vec![(16, "Mais temas na internet...".into(), false)])
        }
        1 => {
            texto(&mut v, &mut y, "Transparência", Tipo::Titulo); regua(&mut v, &mut y, TRANSPARENCIA, c.transparencia.unwrap_or(((1. - d.tema.vidro.a) * 100.).round() as u8)); texto(&mut v, &mut y, "Borrão", Tipo::Titulo); regua(&mut v, &mut y, BORRAO, c.borrao.unwrap_or((d.tema.borrao * 100.).round() as u8));
            texto(&mut v, &mut y, "0% de borrão deixa o fundo nítido. 100% deixa o fundo todo fosco.", Tipo::Texto); texto(&mut v, &mut y, "Vale para a barra, os menus, o Iniciar e esta janela, nas duas telas.", Tipo::Texto); y += 8.; opcoes(&mut v, &mut y, vec![(71, "Usar o vidro do tema".into(), c.borrao.is_none() && c.transparencia.is_none())])
        }
        2 => { texto(&mut v, &mut y, "Ao clicar em um ícone", Tipo::Titulo); opcoes(&mut v, &mut y, AoClicar::TODOS.iter().enumerate().map(|(i, (a, s))| (20 + i, s.to_string(), c.ao_clicar == *a)).collect()); texto(&mut v, &mut y, "O ícone, ao abrir um app", Tipo::Titulo); opcoes(&mut v, &mut y, AoAbrir::TODOS.iter().enumerate().map(|(i, (a, s))| (30 + i, s.to_string(), c.ao_abrir == *a)).collect()) }
        3 => {
            texto(&mut v, &mut y, "Ao minimizar a janela", Tipo::Titulo); grade(&mut v, &mut y, 4, 92., minim(50, Some(c.ao_minimizar))); texto(&mut v, &mut y, "Ao trazer a janela de volta", Tipo::Titulo);
            opcoes(&mut v, &mut y, vec![(200, "Igual à de minimizar".to_string(), c.ao_mostrar.is_none())]); y -= 6.; grade(&mut v, &mut y, 4, 92., minim(201, c.ao_mostrar))
        }
        4 => {
            opcoes(&mut v, &mut y, vec![(3, "Escolher uma imagem minha...".into(), d.icone == Icone::Imagem), (4, "Combinar com o tema".into(), c.icone_inicio.is_none())]);
            for (orig, s) in [(true, "Originais"), (false, "Desenhados para o Lumaero")] {
                texto(&mut v, &mut y, s, Tipo::Titulo); if orig { texto(&mut v, &mut y, "Pertencem aos donos de cada marca e não vêm no programa: são baixados quando você escolhe.", Tipo::Texto) }
                let l = Icone::TODOS.iter().enumerate().filter(|(_, (k, _))| k.original() == orig).map(|(i, (k, s))| (icones::ID + i, s.to_string(), Tipo::Icone(*k, d.icone == *k))).collect(); grade(&mut v, &mut y, 5, 96., l); if orig { opcoes(&mut v, &mut y, vec![(icones::ID_TODOS, "Baixar todos de uma vez...".into(), false)]) }
            }
        }
        5 => {
            texto(&mut v, &mut y, "Altura", Tipo::Titulo); opcoes(&mut v, &mut y, ["Fina", "Média", "Grande"].iter().enumerate().map(|(i, s)| (40 + i, s.to_string(), c.altura == 32 + i as u32 * 8)).collect());
            texto(&mut v, &mut y, if est.redondo() { "Janelas maximizadas" } else { "Janelas maximizadas (nas barras arredondadas)" }, Tipo::Titulo); opcoes(&mut v, &mut y, Encaixe::TODOS.iter().enumerate().map(|(i, (e, s))| (64 + i, s.to_string(), c.encaixe == *e)).collect());
            for (id, s, m) in [(5, "Ícones crescem com o mouse", c.ampliar.unwrap_or(est.ampliar())), (6, "Ícones no centro", c.centralizado.unwrap_or(est.centro())), (17, "Parar o mouse no canto mostra a área de trabalho", c.espiar), (182, "Mostrar o nome ao lado dos apps abertos", c.etiquetas), (187, "Miniaturas das janelas também no dock do Mac", c.previa_dock), (9, "Substituir a barra do Windows", c.substituir)] { chave(&mut v, &mut y, id, s, m) }
        }
        6 => { let l = MenuIni::TODOS.iter().enumerate().map(|(i, (k, s))| (100 + i, s.to_string(), Tipo::Menu(*k, c.menu_inicio == *k))).collect(); chave(&mut v, &mut y, 14, "Usar o menu Iniciar do Lumaero", c.inicio); chave(&mut v, &mut y, 188, "Separar os programas em grupos (Jogos, Internet, Criação...)", c.grupos); y += 6.; texto(&mut v, &mut y, "Estilo", Tipo::Titulo); grade(&mut v, &mut y, 4, 112., l);
            let ids = [114, 115, 116, 117, 118, 119, 184, 185]; let mov = |sai: bool, atual: Option<Movimento>| Movimento::TODOS.iter().enumerate().map(|(i, (m, s))| (if sai { 191 + i } else { ids[i] }, s.to_string(), Tipo::Move(*m, sai, atual == Some(*m)))).collect::<Vec<_>>();
            texto(&mut v, &mut y, "Animação de entrada", Tipo::Titulo); opcoes(&mut v, &mut y, vec![(113, "A de cada menu".into(), c.menu_entra.is_none())]); y -= 6.; grade(&mut v, &mut y, 4, 92., mov(false, c.menu_entra));
            texto(&mut v, &mut y, "Animação de saída", Tipo::Titulo); opcoes(&mut v, &mut y, vec![(190, if c.menu_entra.is_some() { "Combinar com a entrada" } else { "A de cada menu" }.into(), c.menu_sai.is_none())]); y -= 6.; grade(&mut v, &mut y, 4, 92., mov(true, c.menu_sai)) }
        7 => {
            chave(&mut v, &mut y, 189, "Usar o Alt+Tab do Lumaero", c.troca); y += 6.; texto(&mut v, &mut y, "Formato", Tipo::Titulo); grade(&mut v, &mut y, 3, 124., Formato::TODOS.iter().enumerate().map(|(i, (f, s))| (214 + i, s.to_string(), Tipo::Troca(f.no(est), c.troca_formato == *f))).collect());
            texto(&mut v, &mut y, "Como aparece", Tipo::Titulo); opcoes(&mut v, &mut y, Chegada::TODOS.iter().enumerate().map(|(i, (a, s))| (222 + i, s.to_string(), c.troca_entra == *a)).collect());
            for s in ["Segure Alt e aperte Tab. Shift volta, as setas andam, Delete fecha a janela e Esc desiste.", "Também dá para usar a roda do mouse e clicar. As cores seguem o tema da barra."] { texto(&mut v, &mut y, s, Tipo::Texto) }
        }
        9 => {
            texto(&mut v, &mut y, concat!("Lumaero ", env!("CARGO_PKG_VERSION")), Tipo::Titulo); for s in ["Barra, menu Iniciar e efeitos no estilo Frutiger Aero, feitos em Rust.", "Ctrl+Alt+B desliga e liga o Lumaero a qualquer momento."] { texto(&mut v, &mut y, s, Tipo::Texto) } y += 6.;
            opcoes(&mut v, &mut y, vec![(186, "Página no GitHub...".into(), false), (16, "Repositório de temas...".into(), false)]);
            texto(&mut v, &mut y, "Marcas", Tipo::Titulo); for s in ["Os ícones originais e os nomes dos sistemas pertencem aos seus donos.", "Os menus e as barras são recriações, sem código da Microsoft ou da Apple."] { texto(&mut v, &mut y, s, Tipo::Texto) } y += 6.;
            texto(&mut v, &mut y, "Desligar", Tipo::Titulo); opcoes(&mut v, &mut y, vec![(7, "Desligar por enquanto".into(), false), (8, "Fechar o Lumaero".into(), false), (183, "Voltar tudo ao padrão...".into(), false)])
        }
        _ => { chave(&mut v, &mut y, 72, "Botões e cor do tema nas janelas dos programas", c.titulos); for s in ["Muda fechar, maximizar e minimizar na janela que você está usando.", "Só funciona em programas com a barra de título comum do Windows.", "Navegadores, Discord, Spotify e outros que desenham a própria", "barra ficam como estão."] { texto(&mut v, &mut y, s, Tipo::Texto) } }
    }
    v
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Alvo { Nada, Fechar, Pagina(usize), Peca(usize) }
struct Janela { hwnd: HWND, vidro: Vidro, pincel: Pincel, d: Dados, e: f32, n: usize, pecas: Vec<Peca>, icones: Vec<ID2D1Bitmap>, sobre: Alvo, calor: f32, desde: Instant, luz: f32, puxa: Option<usize>, segura: Alvo, tic: bool, mexeu: bool,
    /// Rolagem (agora e destino), quando a pagina virou, altura da marca da pagina e quantos originais ja existem.
    rol: f32, rol_fim: f32, virou: Option<Instant>, selo: f32, prontos: usize,
    /// Retratos dos temas, feitos pela propria barra quando aparecem; valem enquanto os ajustes nao mudam.
    fotos: RefCell<(String, Option<Modelo>, HashMap<usize, ID2D1Bitmap>)> }
thread_local! { static J: RefCell<Option<Janela>> = const { RefCell::new(None) }; }
fn com<R>(f: impl FnOnce(&mut Janela) -> R) -> Option<R> { J.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.as_mut().map(f))) }
pub fn fechar() { let j = J.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.take())); if let Some(j) = j { let h = j.hwnd; unsafe { let _ = DestroyWindow(h); } } }


pub fn abrir(d: Dados, n: usize, area: RECT, e: f32) {
    if let Some(h) = com(|j| { j.virar(n); j.trocar(d.clone()); j.hwnd }) { unsafe { let _ = SetForegroundWindow(h); } return; }
    let e = e.min((area.bottom - area.top) as f32 / (A + 20.)).max(0.6); let (w, a) = ((W * e) as i32, (A * e) as i32); let (x, y) = ((area.left + area.right - w) / 2, (area.top + area.bottom - a) / 2);
    unsafe {
        let redondo = d.tema.raio_painel() > 0.; let Ok(vidro) = Vidro::novo(None, false, redondo, d.tema.receita_painel()) else { return }; let Ok(m) = GetModuleHandleW(None) else { return };
        let Ok(hw) = CreateWindowExW(WS_EX_APPWINDOW, w!("LumaeroAjustes"), w!("Personalizar o Lumaero"), WS_POPUP, x, y, w, a, Some(vidro.hwnd), None, Some(m.into()), None) else { return }; let Ok(pincel) = Pincel::novo(w, a, e) else { let _ = DestroyWindow(hw); return };
        win::cantos(hw, redondo); win::transparente(hw); vidro.mover(RECT { left: x, top: y, right: x + w, bottom: y + a });
        let mut j = Janela { hwnd: hw, vidro, pincel, d: d.clone(), e, n, pecas: vec![], icones: vec![], sobre: Alvo::Nada, calor: 0., desde: Instant::now(), luz: 0., puxa: None, segura: Alvo::Nada, tic: false, mexeu: false, rol: 0., rol_fim: 0., virou: None, selo: aba(n).y, prontos: 0, fotos: Default::default() }; j.trocar(d); J.set(Some(j)); let _ = ShowWindow(hw, SW_SHOW); let _ = SetForegroundWindow(hw);
    }
}
/// A configuracao mudou (aqui ou no menu).
pub fn atualizar(d: Dados) { com(|j| j.trocar(d)); }

impl Janela {
    fn trocar(&mut self, d: Dados) {
        let prontos = Icone::TODOS.iter().filter(|(i, _)| i.original() && originais::tem(*i)).count(); let mudou = prontos != self.prontos; self.prontos = prontos;
        if mudou || self.icones.is_empty() || self.d.icone != d.icone || self.d.tema.nome != d.tema.nome { let t = (64. * self.e) as i32; self.icones = Icone::TODOS.iter().filter_map(|(i, _)| self.pincel.bitmap(&icones::pixels(*i, t, &d.tema), t as u32, t as u32)).collect() }
        let redondo = d.tema.raio_painel() > 0.; self.vidro.ajustar(d.tema.receita_painel(), redondo); win::cantos(self.hwnd, redondo); self.d = d; self.arrumar()
    }
    fn arrumar(&mut self) { self.pecas = pagina(self.n, &self.d, &|s| self.pincel.largura(s)); self.rol_fim = self.rol_fim.clamp(0., self.sobra()); self.rol = self.rol.clamp(0., self.sobra()); if !matches!(self.sobre, Alvo::Peca(i) if i < self.pecas.len()) { self.sobre = Alvo::Nada } self.redesenhar() }
    /// A barra de verdade do tema `n`, com os ajustes que ela teria ao ser escolhida.
    fn foto(&self, n: usize, r: Ret) {
        let mut g = self.fotos.borrow_mut(); let (chave, m, fotos) = &mut *g; let nova = format!("{} {}", self.prontos, serde_json::to_string(&Config { tema: String::new(), ..self.d.cfg.clone() }).unwrap_or_default()); if *chave != nova { fotos.clear(); *chave = nova }
        let m = m.get_or_insert_with(|| { let ex = format!("{}\\explorer.exe", std::env::var("WINDIR").unwrap_or_default()); let mut m = Modelo::com_apps([ex, sistema("notepad.exe"), sistema("mspaint.exe"), sistema("taskmgr.exe")].iter().enumerate().map(|(i, x)| { let mut a = App::de_programa(["Explorador", "Bloco de Notas", "Paint", "Tarefas"][i], x); a.id = i.to_string(); if i < 2 { a.janelas = vec![i as isize + 1] } a }).collect()); m.ativa = 1; m });
        if !fotos.contains_key(&n) { let (w, a) = ((r.w * self.e).round() as i32, (r.a * self.e).round() as i32); if let Some(b) = crate::barra::retrato(&self.d.temas[n], &self.d.cfg, m, w, a, w as f32 / 540., &crate::agora(), &crate::agora_mac()).and_then(|px| self.pincel.bitmap(&px, w as u32, a as u32)) { fotos.insert(n, b); } }
        if let Some(b) = fotos.get(&n) { self.pincel.dentro(r, 4., || self.pincel.imagem(b, r, 1.)) }
    }
    /// Quanto da pagina nao cabe na janela.
    fn sobra(&self) -> f32 { (self.pecas.iter().map(|p| p.r.base()).fold(0., f32::max) + 14. - A).max(0.) }
    fn virar(&mut self, n: usize) { if n != self.n { self.n = n; (self.rol, self.rol_fim) = (0., 0.); self.virou = Some(Instant::now()); self.sobre = Alvo::Nada; self.arrumar(); self.tique() } }
    fn onde(&self, p: &Peca) -> Ret { Ret { y: p.r.y - self.rol, ..p.r } }
    fn redesenhar(&self) { unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); } }
    /// So o pedaco de um item precisa mudar quando o mouse passa.
    fn sujar(&self, a: Alvo) { let r = match a { Alvo::Nada => return, Alvo::Fechar => fecha(), Alvo::Pagina(i) => aba(i), Alvo::Peca(i) => match self.pecas.get(i) { Some(p) => self.onde(p), None => return } }; let (e, m) = (self.e, 3.); let r = RECT { left: ((r.x - m) * e) as i32, top: ((r.y - m).max(0.) * e) as i32, right: ((r.dir() + m) * e) as i32, bottom: ((r.base() + m) * e) as i32 }; unsafe { let _ = InvalidateRect(Some(self.hwnd), Some(&r), false); } }
    fn tique(&mut self) { if !self.tic { self.tic = true; unsafe { SetTimer(Some(self.hwnd), 1, 15, None); } } }
    fn alvo(&self, x: f32, y: f32) -> Alvo {
        if fecha().tem(x, y) { return Alvo::Fechar; } if let Some(i) = (0..PAGINAS.len()).find(|i| aba(*i).tem(x, y)) { return Alvo::Pagina(i); } if y < TOPO { return Alvo::Nada; } self.pecas.iter().position(|p| p.id != 0 && self.onde(p).tem(x, y)).map_or(Alvo::Nada, Alvo::Peca)
    }
    fn quente(&self, a: Alvo) -> f32 { if self.sobre == a { self.calor } else { 0. } }
    fn valor(&self, i: usize, x: f32) -> u8 { let t = trilho(self.pecas[i].r); (((x - t.x) / t.w).clamp(0., 1.) * 100.).round() as u8 }
    fn pintar(&self, area: Option<RECT>) {
        let e = self.e; let v = area.map_or(Ret::novo(0., 0., W, A), |r| Ret::novo(r.left as f32 / e, r.top as f32 / e, (r.right - r.left) as f32 / e, (r.bottom - r.top) as f32 / e)); let fora = |r: Ret| r.x > v.dir() + 4. || r.dir() + 4. < v.x || r.y > v.base() + 4. || r.base() + 4. < v.y;
        let (p, t) = (&self.pincel, &self.d.tema); let letra = t.letra(); let b = |a: f32| Cor::BRANCO.com(a); p.comecar_area(v); estilo::fundo(p, W, A, t);
        p.rotulo("Personalizar o Lumaero", Ret::novo(16., 4., 300., TOPO - 6.), letra); titulos::botao(p, Botao::Fechar, fecha(), self.quente(Alvo::Fechar), self.segura == Alvo::Fechar, false, t); p.linha(LADO, TOPO + 8., LADO, A - 14., letra.com(0.18), 1.);
        let marca = Ret { y: self.selo, ..aba(0) }; if !fora(marca) { estilo::realce(p, marca, 1., marca.x + marca.w / 2., t) }
        for (i, (s, ic)) in PAGINAS.iter().enumerate() { let r = aba(i); if fora(r) { continue; } let q = if self.n == i { 0. } else { (if t.estilo == Estilo::Mac { 0.18 } else { 0.55 }) * self.quente(Alvo::Pagina(i)) }; estilo::realce(p, r, q, self.luz, t); let c = t.letra_em(if self.n == i { (1. - (self.selo - r.y).abs() / 38.).max(0.) } else { q }); p.simbolo(ic, Ret::novo(r.x + 6., r.y, 22., r.a), c); p.rotulo(s, Ret::novo(r.x + 34., r.y, r.w - 38., r.a), c) }
        let k = self.virou.map_or(1., |v| (v.elapsed().as_secs_f32() / VIRA).min(1.)); let entra = 1. - (1. - k).powi(3); let corpo = Ret::novo(LADO + 1., TOPO, W - LADO - 3., A - TOPO - 3.);
        p.dentro(corpo, 0., || p.camada(corpo, entra, || for (i, x) in self.pecas.iter().enumerate() {
            let r = self.onde(x); if fora(r) || r.base() < TOPO || r.y > A { continue; } let r = Ret { x: r.x + 26. * (1. - entra), ..r }; let q = self.quente(Alvo::Peca(i)); let fraco = if t.estilo == Estilo::Mac { 0.18 } else { 0.5 }; let moldura = |m: bool| { p.cheio(r, 5., letra.com(0.05), letra.com(0.1)); estilo::realce(p, r, if m { 1. } else { fraco * q }, if m { r.x + r.w / 2. } else { self.luz }, t); if !m { p.borda(r, 5., letra.com(0.22), letra.com(0.22), 1.) } t.letra_em(if m { 1. } else { 0. }) };
            match &x.tipo {
                Tipo::Titulo => { p.texto(&x.texto, r, 14.5, true, false, letra); let l = p.largura(&x.texto) * 1.3 + 14.; p.linha(r.x + l, r.y + r.a / 2. + 1., r.dir(), r.y + r.a / 2. + 1., letra.com(0.16), 1.) } Tipo::Texto => p.rotulo(&x.texto, r, letra.com(0.78)),
                Tipo::Opcao(m) => { let c = moldura(*m); p.rotulo(&x.texto, Ret::novo(r.x + 13., r.y, r.w - 14., r.a), c) }
                Tipo::Tema(n, m) => {
                    let c = moldura(*m); let v = Ret::novo(r.x + 8., r.y + 8., r.w - 16., r.a - 36.); self.foto(*n, v); p.borda(v, 4., letra.com(0.35), letra.com(0.35), 1.);
                    p.rotulo(&x.texto, Ret::novo(r.x + 9., r.base() - 24., r.w - 14., 20.), c)
                }
                Tipo::Icone(_, m) => { let c = moldura(*m); if let Some(b) = self.icones.get(x.id - icones::ID) { p.imagem(b, Ret::novo(r.x + r.w / 2. - 28., r.y + 7., 56., 56.), 1.) } let w = p.largura(&x.texto); p.rotulo(&x.texto, Ret::novo(r.x + (r.w - w) / 2., r.base() - 26., w + 4., 20.), c) }
                Tipo::Menu(k, m) => { let c = moldura(*m); crate::inicio::miniatura(p, Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.), *k, t); p.texto(&x.texto, Ret::novo(r.x + 4., r.base() - 24., r.w - 8., 20.), 11.5, false, true, c) }
                Tipo::Move(k, sai, m) => { let c = moldura(*m); self.tela(Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.), |z| { let (al, dy, ab) = crate::inicio::amostra(*k, self.vai(i, *sai), *sai); let h = z.a * 0.66 * ab; let f = Ret::novo(z.x + 5., z.base() - 8. - h + dy * 0.35, 40., h); if al > 0.02 && h > 1. { p.cheio(f, 2.5, t.vidro.com(0.9 * al), t.orbe_escuro.com(0.9 * al)); p.borda(f, 2.5, b(0.9 * al), b(0.5 * al), 1.) } }); p.texto(&x.texto, Ret::novo(r.x + 3., r.base() - 24., r.w - 6., 20.), 11., false, true, c) }
                Tipo::Troca(k, m) => { let c = moldura(*m); let gira = if self.sobre == Alvo::Peca(i) && self.hwnd_vivo() { let s = self.desde.elapsed().as_secs_f32() / 0.9; s.floor() + { let q = (s.fract() / 0.45).min(1.); q * q * (3. - 2. * q) } } else { 0. }; self.tela(Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.), |z| crate::troca::miniatura(p, z, *k, gira, t)); p.texto(&x.texto, Ret::novo(r.x + 3., r.base() - 24., r.w - 6., 20.), 11.5, false, true, c) }
                Tipo::Mini(k, m) => { let c = moldura(*m); self.tela(Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.), |z| for (f, al) in encolhe(*k, self.vai(i, true), z) { p.cheio(f, 2., b(0.95 * al), Cor { r: 0.82, g: 0.9, b: 0.97, a: 0.95 * al }); p.cheio(Ret { a: f.a.min(5.), ..f }, 2., t.orbe_claro.com(al), t.orbe_escuro.com(al)) }); p.texto(&x.texto, Ret::novo(r.x + 3., r.base() - 24., r.w - 6., 20.), 11., false, true, c) }
                Tipo::Chave(m) => { estilo::realce(p, r, if t.estilo == Estilo::Mac { 0.18 } else { 0.5 } * q, self.luz, t); p.rotulo(&x.texto, Ret::novo(r.x + 10., r.y, r.w - 70., r.a), letra); let k = Ret::novo(r.dir() - 50., r.y + 6., 40., 20.); if *m && t.estilo == Estilo::Mac { let v = Cor { r: 0.2, g: 0.78, b: 0.35, a: 1. }; p.cheio(k, 10., v, v) } else if *m { p.cheio(k, 10., t.orbe_claro.com(1.), t.orbe_escuro.com(1.)) } else { p.cheio(k, 10., letra.com(0.25), letra.com(0.15)) } p.cheio(Ret::novo(k.x + 3., k.y + 1.5, k.w - 6., 8.), 4., b(0.5), b(0.05)); p.borda(k, 10., letra.com(0.45), letra.com(0.45), 1.); let cx = if *m { k.dir() - 10. } else { k.x + 10. }; p.bola(cx, k.y + 10., 8., 8., 2., b(1.), Cor { r: 0.8, g: 0.85, b: 0.9, a: 1. }); p.elipse(cx, k.y + 10., 8., 8., Cor::PRETO.com(0.35), 1.) }
                Tipo::Barra(v) => { let k = trilho(r); let cx = k.x + k.w * *v as f32 / 100.; p.cheio(k, 4., letra.com(0.3), letra.com(0.15)); p.cheio(Ret { w: (cx - k.x).max(1.), ..k }, 4., t.orbe_claro.com(1.), t.orbe_escuro.com(1.)); p.borda(k, 4., letra.com(0.4), letra.com(0.4), 1.); p.halo(cx, k.y + 4., 20., 20., t.luz, 0.7 * q); p.bola(cx, k.y + 4., 10., 10., 3., b(1.), Cor { r: 0.75, g: 0.83, b: 0.92, a: 1. }); p.elipse(cx, k.y + 4., 10., 10., Cor::PRETO.com(0.4), 1.); p.rotulo(&x.texto, Ret::novo(k.dir() + 18., r.y, 50., r.a), letra) }
            }
        }));
        let s = self.sobra(); if s > 0. { let h = A - TOPO - 16.; let l = h * h / (h + s); p.cheio(Ret::novo(W - 11., TOPO + 6. + (h - l) * self.rol / s, 5., l), 2.5, letra.com(0.4), letra.com(0.3)) }
        p.terminar_area();
    }
    /// Andamento da amostra: repete enquanto o mouse esta em cima; parada, mostra a janela inteira.
    fn vai(&self, i: usize, sai: bool) -> f32 { if self.sobre != Alvo::Peca(i) || !self.hwnd_vivo() { return if sai { 0. } else { 1. }; } let q = (self.desde.elapsed().as_secs_f32() % 1.5 - 0.15).max(0.) / 0.6; q.min(1.) }
    fn hwnd_vivo(&self) -> bool { !self.hwnd.is_invalid() }
    fn anima(&self) -> bool { matches!(self.sobre, Alvo::Peca(i) if matches!(self.pecas.get(i).map(|p| &p.tipo), Some(Tipo::Move(..) | Tipo::Mini(..) | Tipo::Troca(..)))) }
    /// Uma tela pequena com ceu e barra.
    fn tela(&self, z: Ret, f: impl FnOnce(Ret)) { let (p, t) = (&self.pincel, &self.d.tema); p.dentro(z, 4., || { p.cheio(z, 4., Cor { r: 0.4, g: 0.7, b: 0.93, a: 1. }, Cor { r: 0.36, g: 0.62, b: 0.36, a: 1. }); f(z); let c = Ret::novo(z.x, z.base() - 7., z.w, 7.); p.cheio(c, 0., t.vidro.com(0.75), t.vidro.com(0.9)); p.disco(c.x + 6., c.y + 3.5, 2.5, 2.5, t.orbe_claro, t.orbe_escuro) }); p.borda(z, 4., Cor::PRETO.com(0.35), Cor::PRETO.com(0.35), 1.) }
}
const VIRA: f32 = 0.24;
/// Esboco de cada jeito de minimizar: os pedacos da janelinha e a transparencia deles.
fn encolhe(k: AoMinimizar, q: f32, z: Ret) -> Vec<(Ret, f32)> {
    let (w, h) = (z.w * 0.46, z.a * 0.58); let (cx, cy) = (z.x + z.w * 0.5, z.y + z.a * 0.42); let (fx, fy) = (z.x + z.w * 0.3, z.base() - 4.); let e = q * q * (3. - 2. * q); let v = |a: f32, b: f32, k: f32| a + (b - a) * k; let no = |x: f32, y: f32, l: f32, a: f32, al: f32| vec![(Ret::novo(x - l / 2., y - a / 2., l.max(0.5), a.max(0.5)), al.clamp(0., 1.))];
    if q <= 0. { return no(cx, cy, w, h, 1.); }
    match k {
        AoMinimizar::Nada => no(cx, v(cy, fy, e), w * (1. - 0.6 * e), h * (1. - 0.6 * e), 1. - e), AoMinimizar::Win7 => no(cx, cy + 14. * e, w * (1. - 0.3 * e), h * (1. - 0.3 * e), 1. - e),
        AoMinimizar::Elastico => { let s = (1. + 0.35 * (q * 7.).sin() * (1. - q)) * (1. - e); no(v(cx, fx, e), v(cy, fy, e), w * s, h * (2. * (1. - e) - s).max(0.), 1.) }
        AoMinimizar::Arco => no(v(cx, fx, e), v(cy, fy, e) - 14. * (e * std::f32::consts::PI).sin(), w * (1. - e), h * (1. - e), 1.),
        AoMinimizar::Tv => { let (a, b) = ((q * 2.).min(1.), (q * 2. - 1.).max(0.)); no(cx, cy, w * (1. - b), v(h, 1.5, a), 1.) }
        AoMinimizar::Queda => no(cx, cy + z.a * 1.2 * q * q, w, h, 1.), AoMinimizar::Dissolver => no(cx, cy, w, h, 1. - q),
        AoMinimizar::Persiana => (0..5).map(|i| (Ret::novo(cx - w / 2., cy - h / 2. + h * i as f32 / 5., w, (h / 5. * (1. - e)).max(0.3)), 1. - e * 0.3)).collect(),
        AoMinimizar::Tiras => (0..5).map(|i| { let k = ((q * 1.6 - i as f32 * 0.15) / 1.).clamp(0., 1.); (Ret::novo(cx - w / 2. + w * i as f32 / 5., cy - h / 2. + z.a * k * k, w / 5., h), 1.) }).collect(),
        // sugada: as fatias de baixo chegam antes
        AoMinimizar::Genio | AoMinimizar::Liquido => (0..10).map(|i| { let u = i as f32 / 9.; let k = (q * 1.7 - (1. - u) * 0.7).clamp(0., 1.); let k = k * k * (3. - 2. * k); let y = v(cy - h / 2. + h * u, fy, k); (Ret::novo(v(cx, fx, k) - w * (1. - k) / 2., y - h / 20., (w * (1. - k)).max(1.), h / 9.), 1.) }).collect(),
        _ => no(v(cx, fx, e), v(cy, fy, e), w * (1. - e), h * (1. - e), 1. - e * 0.4),
    }
}
fn fecha() -> Ret { Ret::novo(W - 54., 3., 47., 20.) }
fn aba(i: usize) -> Ret { Ret::novo(10., TOPO + 12. + i as f32 * 38., LADO - 20., 34.) }
fn trilho(r: Ret) -> Ret { Ret::novo(r.x + 12., r.y + r.a / 2. - 4., r.w - 84., 8.) }

enum Feito { Nada, Fechar, Aplicar(usize), Vidro(usize, u8, bool) }
pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (px, py) = ((l.0 & 0xffff) as i16 as f32, (l.0 >> 16 & 0xffff) as i16 as f32); let xy = |j: &Janela| (px / j.e, py / j.e);
    let f = match m {
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => { if com(|j| { let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(hw, &mut ps); j.pintar(Some(ps.rcPaint)); let p = &j.pincel; let _ = BitBlt(dc, 0, 0, p.sup.w, p.sup.a, Some(p.sup.dc), 0, 0, SRCCOPY); let _ = EndPaint(hw, &ps); }).is_none() { return DefWindowProcW(hw, m, wp, l); } None }
        WM_MOVE => { com(|j| { let mut r = RECT::default(); let _ = GetWindowRect(hw, &mut r); j.vidro.mover(r) }); None }
        // o topo arrasta a janela
        WM_NCHITTEST => { let mut r = RECT::default(); let _ = GetWindowRect(hw, &mut r); let topo = com(|j| { let (x, y) = ((px - r.left as f32) / j.e, (py - r.top as f32) / j.e); y < TOPO && !fecha().tem(x, y) }); return LRESULT(if topo == Some(true) { HTCAPTION } else { HTCLIENT } as isize); }
        WM_SETCURSOR if l.0 as u32 & 0xffff == HTCLIENT => {
            let mut q = POINT::default(); let _ = GetCursorPos(&mut q); let _ = ScreenToClient(hw, &mut q);
            let c = com(|j| match j.puxa.map_or_else(|| j.alvo(q.x as f32 / j.e, q.y as f32 / j.e), Alvo::Peca) { Alvo::Nada => IDC_ARROW, Alvo::Peca(i) if matches!(j.pecas[i].tipo, Tipo::Barra(_)) => IDC_SIZEWE, _ => IDC_HAND }).unwrap_or(IDC_ARROW); win::ponteiro(c); return LRESULT(1);
        }
        WM_MOUSEWHEEL => { com(|j| { let d = (wp.0 >> 16) as i16 as f32 / 120. * 76.; j.rol_fim = (j.rol_fim - d).clamp(0., j.sobra()); j.tique() }); None }
        WM_TIMER => { com(|j| {
            let k = (j.desde.elapsed().as_secs_f32() / 0.14).min(1.); j.calor = k; j.sujar(j.sobre);
            let (a, b) = (aba(j.n).y, j.rol_fim); let anda = j.rol != b || j.selo != a || j.virou.is_some(); j.rol += (b - j.rol) * 0.28; if (b - j.rol).abs() < 0.4 { j.rol = b } j.selo += (a - j.selo) * 0.3; if (a - j.selo).abs() < 0.4 { j.selo = a } if j.virou.is_some_and(|v| v.elapsed().as_secs_f32() > VIRA) { j.virou = None } if anda { j.redesenhar() }
            if !anda && !j.anima() && k >= 1. && !std::mem::take(&mut j.mexeu) { let _ = KillTimer(Some(hw), 1); j.tic = false } }); None }
        WM_MOUSEMOVE => com(|j| {
            let (x, y) = xy(j); j.luz = x; if let Some(i) = j.puxa { return Feito::Vidro(j.pecas[i].id, j.valor(i, x), false); }
            let a = j.alvo(x, y); j.mexeu = true; if a != Alvo::Nada { j.tique() } if a != j.sobre { j.sujar(j.sobre); j.sobre = a; j.calor = 0.; j.desde = Instant::now(); let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 }); } Feito::Nada
        }),
        WM_MOUSELEAVE => { com(|j| { let a = std::mem::replace(&mut j.sobre, Alvo::Nada); j.sujar(a) }); None }
        WM_LBUTTONDOWN => com(|j| { let (x, y) = xy(j); let a = j.alvo(x, y); j.segura = a; if let Alvo::Peca(i) = a { if matches!(j.pecas[i].tipo, Tipo::Barra(_)) { j.puxa = Some(i); SetCapture(hw); return Feito::Vidro(j.pecas[i].id, j.valor(i, x), false); } } j.redesenhar(); Feito::Nada }),
        WM_LBUTTONUP => com(|j| {
            let (x, y) = xy(j); if let Some(i) = j.puxa.take() { let _ = ReleaseCapture(); return Feito::Vidro(j.pecas[i].id, j.valor(i, x), true); } let a = j.alvo(x, y); if a != std::mem::replace(&mut j.segura, Alvo::Nada) { return Feito::Nada; }
            match a { Alvo::Nada => Feito::Nada, Alvo::Fechar => Feito::Fechar, Alvo::Pagina(n) => { j.virar(n); Feito::Nada } Alvo::Peca(i) => Feito::Aplicar(j.pecas[i].id) }
        }),
        WM_CAPTURECHANGED => { com(|j| j.puxa = None); None }
        WM_KEYDOWN => match VIRTUAL_KEY(wp.0 as u16) { VK_ESCAPE => Some(Feito::Fechar), k @ (VK_DOWN | VK_UP) => com(|j| { let n = (j.n + if k == VK_DOWN { 1 } else { PAGINAS.len() - 1 }) % PAGINAS.len(); j.virar(n); Feito::Nada }), _ => None },
        WM_CLOSE => Some(Feito::Fechar),
        _ => return DefWindowProcW(hw, m, wp, l),
    };
    match f { Some(Feito::Fechar) => fechar(), Some(Feito::Aplicar(id)) => crate::aplicar(id, hw), Some(Feito::Vidro(id, v, fim)) => crate::ajustar_vidro(id, v, fim), _ => {} } LRESULT(0)
}

#[cfg(test)]
mod testes {
    use super::*;
    pub fn dados(t: usize) -> Dados { let temas = Tema::todos(); Dados { cfg: Config { tema: temas[t].nome.clone(), ..Default::default() }, tema: temas[t].clone(), temas, icone: Icone::Win7 } }
    /// Nada sai da janela nem fica em cima de outra coisa, em nenhuma pagina.
    #[test] fn paginas_cabem() {
        let p = Pincel::novo(8, 8, 1.).unwrap(); let d = dados(0);
        for n in 0..PAGINAS.len() { let v = pagina(n, &d, &|s| p.largura(s)); for (i, a) in v.iter().enumerate() { assert!(a.r.x >= X && a.r.dir() <= W - 8. && a.r.y >= TOPO , "{n} {a:?}"); for b in &v[i + 1..] { assert!(a.r.x >= b.r.dir() || b.r.x >= a.r.dir() || a.r.y >= b.r.base() || b.r.y >= a.r.base(), "{n} {a:?} {b:?}") } } }
    }
    /// Desenha paginas, menus e botoes sobre um fundo inventado: SAIDA=pasta cargo test retratos -- --ignored
    #[test] #[ignore] fn retratos() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let pasta = std::env::var("SAIDA").unwrap(); let (w, a) = (W as usize, A as usize); let col = 3;
        let casos: Vec<(usize, usize)> = [(0, 0), (8, 0), (0, 1), (2, 2), (3, 3), (6, 4), (8, 5), (10, 6), (11, 3), (1, 4), (0, 6), (4, 7), (9, 9)].into(); let mut out = vec![0u8; w * col * a * casos.len().div_ceil(col) * 4]; let total = w * col;
        for (k, (t, n)) in casos.iter().enumerate() {
            let d = dados(*t); let pincel = Pincel::novo(w as i32, a as i32, 1.).unwrap(); let icones = Icone::TODOS.iter().filter_map(|(i, _)| pincel.bitmap(&icones::pixels(*i, 64, &d.tema), 64, 64)).collect(); let r = d.tema.receita_painel();
            let j = Janela { hwnd: HWND::default(), vidro: Vidro::vazio(), pecas: pagina(*n, &d, &|s| pincel.largura(s)), pincel, d, e: 1., n: *n, icones, sobre: Alvo::Peca(2), calor: 1., desde: Instant::now(), luz: 400., puxa: None, segura: Alvo::Nada, tic: false, mexeu: false, rol: 0., rol_fim: 0., virou: None, selo: aba(*n).y, prontos: 0, fotos: Default::default() }; let mut j = j; if k == 1 { j.rol = j.sobra() } let mede = |a: Option<RECT>| { let i = Instant::now(); for _ in 0..20 { j.pintar(a) } i.elapsed().as_secs_f32() * 50. }; let cheio = mede(None); let antes = j.pincel.sup.pixels().to_vec(); let z = j.pecas[2].r; let parte = mede(Some(RECT { left: z.x as i32 - 2, top: z.y as i32 - 2, right: z.dir() as i32 + 2, bottom: z.base() as i32 + 2 })); let pior = antes.iter().zip(j.pincel.sup.pixels()).map(|(a, b)| a.abs_diff(*b)).max().unwrap(); let onde = antes.iter().zip(j.pincel.sup.pixels()).position(|(a, b)| a.abs_diff(*b) >= 12).map(|p| (p / 4 % w, p / 4 / w)); println!("{k}: inteira {cheio:.2} ms, um pedaco {parte:.2} ms, diferenca {pior} em {onde:?}, pedaco {z:?}, rolagem {}", j.rol); assert!(pior < 12); let px = j.pincel.sup.pixels();
            for y in 0..a { for x in 0..w { let s = &px[(y * w + x) * 4..][..4]; let o = (((k / col) * a + y) * total + (k % col) * w + x) * 4; let (fx, fy) = (x as f32 / w as f32, y as f32 / a as f32); let ceu = [235. - 120. * fy, 190. - 20. * fy, 90. + 60. * fx]; for (c, q) in [r.cor.b, r.cor.g, r.cor.r].iter().enumerate() { let f = ceu[c] * (1. - r.cor.a) + q * 255. * r.cor.a; out[o + c] = (s[c] as f32 + f * (1. - s[3] as f32 / 255.)).min(255.) as u8 } out[o + 3] = 255 } }
        }
        win::salvar_png(std::path::Path::new(&format!("{pasta}/ajustes.png")), &out, total as u32, (out.len() / 4 / total) as u32).unwrap();
    }
}
