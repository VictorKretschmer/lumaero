//! Menu Iniciar proprio: programas, busca, pastas e desligar, no vidro do tema.
use crate::{campo::Campo, desenho::{Pincel, Ret}, estilo, grupos, icones::{self, Icone}, menu, modelo::cor_media, plantas::{planta, Alvo, Dados, Jeito, Lado, MenuIni, Peca, Planta}, registro, tema::{Cor, Estilo, Movimento, Tema}, vidro::Vidro, win};
use std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet}, sync::{mpsc::{channel, Receiver, Sender}, Arc, LazyLock, Mutex}, time::Instant};
use windows::{
    core::w,
    Win32::{
        Foundation::*, Graphics::{Direct2D::ID2D1Bitmap, Gdi::*},
        System::{Com::*, LibraryLoader::GetModuleHandleW},
        UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};

const FECHAR: u32 = WM_APP + 2;
const PASSO: u32 = WM_APP + 20;
pub const TECLA: u32 = WM_APP + 3;
/// Avisa a barra que o menu abriu ou fechou, para o botao acender e apagar.
pub const MUDOU: u32 = WM_APP + 12;
const LUGARES: [(&str, &str); crate::plantas::LUGARES + 1] = [("Documentos", "shell:Personal"), ("Imagens", "shell:My Pictures"), ("Músicas", "shell:My Music"), ("Downloads", "shell:Downloads"), ("Este Computador", "shell:MyComputerFolder"), ("Configurações", "ms-settings:"), ("Painel de Controle", "control.exe"), ("Gerenciador de Tarefas", "taskmgr.exe"), ("", "shell:Profile")];
/// De onde vem o icone verdadeiro de cada lugar.
fn icone_do_lugar(i: usize) -> String { match i { 5 => "shell:AppsFolder\\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel".into(), 6 | 7 => crate::modelo::sistema(LUGARES[i].1), _ => LUGARES[i].1.into() } }

/// (nome, identificador) de todos os programas instalados.
static APPS: Mutex<Vec<(String, String)>> = Mutex::new(vec![]);

/// Relê a lista em segundo plano.
pub fn atualizar_lista() {
    std::thread::spawn(|| unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let l = (|| -> windows::core::Result<Vec<(String, String)>> {
            let e: IEnumShellItems = SHGetKnownFolderItem::<IShellItem>(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?.BindToHandler(None::<&IBindCtx>, &BHID_EnumItems)?; let mut v = vec![];
            loop {
                let mut i = [None]; let mut n = 0; if e.Next(&mut i, Some(&mut n)).is_err() || n == 0 { break; } let Some(i) = i[0].take() else { break };
                let t = |s| i.GetDisplayName(s).map(|p| { let t = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as *const _)); t }).unwrap_or_default(); let (n, id) = (t(SIGDN_NORMALDISPLAY), t(SIGDN_PARENTRELATIVEPARSING)); if !n.is_empty() && !id.is_empty() { v.push((n, id)) }
            }
            v.sort_by_cached_key(|a| simples(&a.0)); Ok(v)
        })();
        if let (Ok(l), Ok(mut a)) = (l, APPS.lock()) { *a = l } esquentar(); CoUninitialize();
    });
}

// ---------- icones guardados: o menu ja abre com todos no lugar ----------
type Pixels = Option<Arc<Vec<u8>>>;
static FIGURAS: LazyLock<Mutex<HashMap<(String, i32), Pixels>>> = LazyLock::new(Default::default);
/// Tamanhos em uso e o que mostrar alem dos programas.
static QUERO: Mutex<(Vec<i32>, Vec<String>)> = Mutex::new((vec![], vec![]));
static ESQUENTA: Mutex<()> = Mutex::new(());
fn guardada(s: &str, px: i32) -> Option<Pixels> { FIGURAS.lock().ok()?.get(&(s.to_string(), px)).cloned() }
pub fn figura_de(s: &str, px: i32) -> Pixels { if let Some(f) = guardada(s, px) { return f; } let f = win::icone(s, px).map(Arc::new); if let Ok(mut l) = FIGURAS.lock() { l.insert((s.to_string(), px), f.clone()); } f }
fn tamanho(icone: i32, e: f32) -> i32 { ((icone as f32 * e) as i32).clamp(32, 96) }
/// Le o que falta e esquece os tamanhos que ninguem usa mais.
fn esquentar() {
    let Ok(_vez) = ESQUENTA.lock() else { return }; let (tams, mais) = QUERO.lock().map(|q| q.clone()).unwrap_or_default(); if tams.is_empty() { return; } if let Ok(mut l) = FIGURAS.lock() { l.retain(|k, _| tams.contains(&k.1)) }
    let l: Vec<String> = mais.into_iter().chain((0..LUGARES.len()).map(icone_do_lugar)).chain(APPS.lock().map(|a| a.iter().map(|a| format!("shell:AppsFolder\\{}", a.1)).collect::<Vec<_>>()).unwrap_or_default()).collect(); for px in tams { for s in &l { figura_de(s, px); } }
}
/// Prepara em segundo plano os icones do menu `quais` nas escalas `es`.
pub fn aquecer(quais: MenuIni, es: Vec<f32>, fixos: Vec<String>) {
    let ic = planta(quais, &Dados { letras: &[], grupos: 0, pasta: None, apps: 1, fixos: 1, busca: false, todos: false, w: 1366., a: 700. }).icone; let mut t: Vec<i32> = es.into_iter().map(|e| tamanho(ic, e)).collect(); t.sort(); t.dedup(); if let Ok(mut q) = QUERO.lock() { if q.0 == t && q.1 == fixos { return; } *q = (t, fixos) }
    std::thread::spawn(|| unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); esquentar(); CoUninitialize() });
}

/// Minusculas e sem acento, para a busca perdoar.
fn simples(s: &str) -> String { s.to_lowercase().chars().map(|c| match c { 'á' | 'à' | 'ã' | 'â' | 'ä' => 'a', 'é' | 'ê' | 'è' => 'e', 'í' | 'ì' => 'i', 'ó' | 'õ' | 'ô' | 'ö' => 'o', 'ú' | 'ü' => 'u', 'ç' => 'c', c => c }).collect() }
/// Primeiro quem comeca com o texto, depois quem tem uma palavra que comeca, depois o resto.
fn filtrar(apps: &[(String, String)], f: &str) -> Vec<usize> {
    let f = simples(f.trim()); if f.is_empty() { return (0..apps.len()).collect(); }
    let mut v: Vec<(u8, usize)> = apps.iter().enumerate().filter_map(|(i, a)| { let n = simples(&a.0); if n.starts_with(&f) { Some((0, i)) } else if n.split_whitespace().any(|p| p.starts_with(&f)) { Some((1, i)) } else if n.contains(&f) { Some((2, i)) } else { None } }).collect(); v.sort(); v.into_iter().map(|x| x.1).collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Pedido { chave: Alvo, px: i32 }
type Figura = Option<(ID2D1Bitmap, Cor)>;
struct Menu {
    hwnd: HWND, vidro: Vidro, icone: Icone, seu: Option<(ID2D1Bitmap, f32, f32)>, pincel: Pincel, tema: Tema, e: f32,
    quais: MenuIni, planta: Planta, espaco: (f32, f32), mon: RECT, topo: i32, canto: i32, onde: RECT,
    apps: Vec<(String, String)>, fixos: Vec<(String, String)>, vis: Vec<usize>, campo: Campo, todos: bool,
    sel: Option<usize>, rol: f32, rol_fim: f32, sobre: Option<usize>, luz: f32,
    icones: HashMap<Alvo, Figura>, pedidos: HashSet<Alvo>, envia: Sender<(Pedido, String)>, recebe: Receiver<(Pedido, Pixels)>, nome: String, ini: Instant, ocupado: bool, fumaca: Option<win::Superficie>,
    letras: Vec<(usize, String)>, /// Programas separados por tipo, os grupos que existem e o que esta aberto.
    agrupa: bool, grupos: Vec<(usize, usize, usize)>, pasta: Option<usize>, virada: Option<Instant>,
    /// Durante a animacao o fundo e as pecas ja estao prontos em duas folhas: cada quadro so copia.
    folhas: RefCell<Option<(ID2D1Bitmap, ID2D1Bitmap)>>, compasso: Option<win::Compasso>, antes: Instant, quieto: Instant,
    entra: Movimento, sai: Movimento,
    /// Ainda entrando ou ja saindo, e a pose deste quadro. `suja`: o desenho mudou; sem isso basta copiar de novo.
    viva: bool, saindo: Option<Instant>, pose: Pose, suja: Cell<bool>,
    /// Cada item acende e apaga no proprio tempo. `foto`: o que o quadro do 7 mostra, o que mostrava antes e a passagem.
    calor: Vec<(usize, f32)>, aperta: Option<usize>, foto: (Alvo, Alvo, f32),
    /// Icones que chegaram com o menu ja aberto surgem aos poucos.
    chegando: Vec<(Alvo, f32)>,
    /// Caixa de busca: arrastando para marcar, ultimo clique, o tracinho que pisca e quanto o texto andou para o lado.
    marcando: bool, clicou: Option<Instant>, pisca: Instant, traco: bool, anda: Cell<f32>,
    teto: i32, solta_da_borda: bool,
    /// Na tela inteira, o fundo continua por baixo da barra.
    extra: f32,
}
/// Um instante da animacao: transparencia, deslocamento, quanto esta desenrolado e o andamento (0 a 1).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Pose { alfa: f32, dy: f32, abre: f32, p: f32 }
const PARADO: Pose = Pose { alfa: 1., dy: 0., abre: 1., p: 1. };
fn dura(m: Movimento, sai: bool) -> f32 { match (m, sai) { (Movimento::Nada, _) => 0., (Movimento::Mola, false) => 0.42, (Movimento::Cascata, false) => 0.44, (Movimento::Estouro, false) => 0.5, (Movimento::Zoom, false) => 0.27, (Movimento::Surgir, false) => 0.17, (_, false) => 0.21, (Movimento::Cascata | Movimento::Estouro, _) => 0.2, _ => 0.15 } }
const VIRADA: f32 = 0.2;
fn sai_forte(p: f32) -> f32 { 1. - (1. - p).powi(3) }
fn pose(m: Movimento, p: f32, sai: bool) -> Pose {
    let e = sai_forte(p); let some = 1. - p; let q = |alfa: f32, dy: f32, abre: f32| Pose { alfa: alfa.clamp(0., 1.), dy, abre: abre.clamp(0., 1.), p };
    if p >= 1. && !sai { return PARADO; }
    match (m, sai) {
        (Movimento::Subir, false) => q(p * 1.7, 28. * (1. - e), 1.), (Movimento::Subir, _) => q(some, 24. * p * p, 1.),
        (Movimento::Desenrolar, false) => q(1., 0., e), (Movimento::Desenrolar, _) => q(1., 0., 1. - p * p),
        (Movimento::Mola, false) => q(p * 4., 64. * (-6.5 * p).exp() * (8.5 * p).cos() * (1. - p * p), 1.), (Movimento::Mola, _) => q(some, 46. * p * p - 16. * p * (1. - p), 1.),
        (Movimento::Cascata | Movimento::Estouro, false) => q(p * 4., 14. * (1. - e), 1.), (Movimento::Cascata | Movimento::Estouro, _) => q((1. - p) * 1.5, 0., 1.),
        (Movimento::Nada, false) => PARADO, (Movimento::Nada, _) => q(0., 0., 1.),
        (_, false) => q(e, 0., 1.), _ => q(some, 0., 1.),
    }
}
/// Para as amostras da janela de personalizacao: (transparencia, deslocamento, quanto esta aberto).
pub fn amostra(m: Movimento, p: f32, sai: bool) -> (f32, f32, f32) { let q = pose(m, p.clamp(0., 1.), sai); (q.alfa, q.dy, q.abre) }
/// Onde comeca cada letra; numeros e sinais ficam juntos em '#'.
fn letras_de(apps: &[(String, String)]) -> Vec<(usize, String)> { let mut v: Vec<(usize, char)> = vec![]; for (i, a) in apps.iter().enumerate() { let c = simples(&a.0).chars().next().filter(|c| c.is_alphabetic()).map_or('#', |c| c.to_uppercase().next().unwrap_or(c)); if v.last().is_none_or(|u| u.1 != c) { v.push((i, c)) } } v.into_iter().map(|(i, c)| (i, c.to_string())).collect() }
thread_local! { static M: RefCell<Option<Menu>> = const { RefCell::new(None) }; static FECHOU: Cell<Option<Instant>> = const { Cell::new(None) }; }

#[derive(Clone, Copy, PartialEq)]
enum Edita { Copiar, Recortar, Colar, Tudo, Desfazer, Refazer }
enum Feito { Nada, Vazio, Fechar, Texto, Admin(String), Abrir(String), Energia, Opcoes(String, String, bool) }

pub fn aberto() -> bool { M.with(|m| m.try_borrow().map_or(true, |m| m.as_ref().is_some_and(|m| m.saindo.is_none()))) }
pub fn aberto_em(mon: &RECT) -> bool { M.with(|m| m.try_borrow().is_ok_and(|m| m.as_ref().is_some_and(|m| m.saindo.is_none() && m.mon == *mon))) }
/// O menu aberto ocupa o monitor inteiro?
pub fn cobre(mon: &RECT) -> bool { M.with(|m| m.try_borrow().is_ok_and(|m| m.as_ref().is_some_and(|m| m.planta.lado == Lado::Tela && m.mon == *mon))) }
#[cfg(test)] pub fn mao() -> HWND { M.with(|m| m.borrow().as_ref().map_or(HWND::default(), |m| m.hwnd)) }
fn avisar() { let j = AVISAR.get(); if j != 0 { unsafe { let _ = PostMessageW(Some(win::h(j)), MUDOU, WPARAM(0), LPARAM(0)); } } }
/// Comeca a animacao de saida; a janela some sozinha no fim dela.
pub fn fechar() { let ja = com(|m| if m.saindo.is_none() { m.saindo = Some(Instant::now()); m.folhas.take(); m.virada = None; m.acelerar(); FECHOU.set(Some(Instant::now())); dura(m.sai, true) == 0. } else { false }); avisar(); if ja == Some(true) { acabar() } }
fn acabar() { let m = M.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.take())); if let Some(m) = m { let h = m.hwnd; drop(m); unsafe { let _ = DestroyWindow(h); } } }

/// Carrega icones fora da linha principal, para o menu abrir na hora. Termina sozinho quando o menu fecha.
fn carregador() -> (Sender<(Pedido, String)>, Receiver<(Pedido, Pixels)>) {
    let (envia, pega) = channel::<(Pedido, String)>(); let (devolve, recebe) = channel();
    std::thread::spawn(move || unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); for (p, s) in pega { if devolve.send((p, figura_de(&s, p.px))).is_err() { break; } } CoUninitialize(); }); (envia, recebe)
}

/// De onde o menu nasce: `x` e a esquerda do botao, `topo` o topo da barra.
pub struct Origem { pub x: i32, pub topo: i32, /// Onde acaba a barra de menus de cima, se houver.
    pub teto: i32, /// A barra nao encosta nas bordas da tela.
    pub solta: bool, /// O menu fica logo atras desta janela, que e a mais baixa da barra.
    pub acima: isize, pub mon: RECT, pub e: f32, /// None = o jeito de cada menu; na saida, None = igual a entrada escolhida.
    pub entra: Option<Movimento>, pub sai: Option<Movimento>, /// Programas separados por tipo.
    pub agrupa: bool }
/// O menu fica sempre inteiro dentro do monitor. `fixos` = (nome, o que abre) dos apps fixados na barra.
pub fn alternar(o: Origem, quais: MenuIni, fixos: Vec<(String, String)>, tema: &Tema, icone: Icone, seu: &Option<(Vec<u8>, u32, u32)>) {
    if aberto() { return fechar(); } if FECHOU.get().is_some_and(|t| t.elapsed().as_millis() < 250) { return; } acabar();
    let Origem { x, topo, teto, solta, acima, mon, e, entra, sai, agrupa } = o; let quais = quais.no(tema.estilo); let inteira = quais.inteiro(); let espaco = ((mon.right - mon.left) as f32 / e, (topo - if inteira { mon.top } else { teto }) as f32 / e); let extra = if inteira { (mon.bottom - topo).max(0) as f32 / e } else { 0. }; ACIMA.set(acima);
    unsafe {
        let redondo = quais.redondo().unwrap_or(tema.raio_painel() > 0.); let Ok(vidro) = Vidro::novo(None, true, redondo, tema.receita_painel()) else { return }; let Ok(m) = GetModuleHandleW(None) else { return }; let Ok(hw) = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, w!("LumaeroInicio"), w!("Menu Iniciar"), WS_POPUP, mon.left, mon.top, 1, 1, Some(vidro.hwnd), None, Some(m.into()), None) else { return }; let atras = |h: HWND, q: HWND| { let _ = SetWindowPos(h, Some(q), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER); }; let arrumar = |v: HWND| if acima != 0 { atras(hw, win::h(acima)); atras(v, hw) }; arrumar(vidro.hwnd);
        let apps = APPS.lock().map(|a| a.clone()).unwrap_or_default(); let Some(mut m) = Menu::novo(hw, vidro, quais, espaco, extra, apps, fixos, tema, e) else { let _ = DestroyWindow(hw); return };
        (m.mon, m.topo, m.canto, m.icone, m.teto, m.solta_da_borda) = (mon, topo, x, icone, teto, solta); let v = m.vidro.hwnd; m.seu = seu.as_ref().filter(|_| icone == Icone::Imagem).and_then(|(p, w, a)| m.pincel.bitmap(p, *w, *a).map(|b| (b, *w as f32, *a as f32)));
        win::cantos(hw, redondo); win::transparente(hw); if agrupa { m.agrupa = true; m.reordenar(); m.planta = planta(quais, &m.dados()); m.planta.a += m.extra } let (a, b) = quais.movimento(); m.entra = entra.unwrap_or(a); m.sai = sai.or(entra).unwrap_or(b); m.posicionar(); m.quadro(); if m.entra != Movimento::Nada { m.ini = Instant::now(); m.viva = true; m.assumir(pose(m.entra, 0., false)) } m.pintar(Ret::novo(0., 0., m.planta.w, m.planta.a)); m.suja.set(false); m.ini = Instant::now(); M.set(Some(m));
        let _ = ShowWindow(hw, SW_SHOW); if !SetForegroundWindow(hw).as_bool() || GetForegroundWindow() != hw { SwitchToThisWindow(hw, true) } let _ = SetFocus(Some(hw)); arrumar(v); SetTimer(Some(hw), 1, 60, None); com(|m| m.acelerar());
    }
    avisar();
}

const SIMBOLOS: [&str; LUGARES.len()] = ["\u{E8A5}", "\u{E8B9}", "\u{EC4F}", "\u{E896}", "\u{E977}", "\u{E713}", "\u{E9F5}", "\u{E9D9}", "\u{E77B}"];
const CORES: [u32; LUGARES.len()] = [0x2D89EF, 0x7E3878, 0xDA532C, 0x00A300, 0x1E7145, 0x5B4FC2, 0x2B5797, 0xB91D47, 0x603CBA];
fn cor(h: u32) -> Cor { let c = |d: u32| ((h >> d) & 255) as f32 / 255.; Cor { r: c(16), g: c(8), b: c(0), a: 1. } }
fn mistura(a: Cor, b: Cor, k: f32) -> Cor { let f = |a: f32, b: f32| a + (b - a) * k; Cor { r: f(a.r, b.r), g: f(a.g, b.g), b: f(a.b, b.b), a: 1. } }

impl Menu {
    fn novo(hwnd: HWND, vidro: Vidro, quais: MenuIni, espaco: (f32, f32), extra: f32, apps: Vec<(String, String)>, fixos: Vec<(String, String)>, tema: &Tema, e: f32) -> Option<Menu> {
        // a folha ja nasce do maior tamanho que o menu pode ter: trocar no meio custa caro
        let (vis, letras) = (filtrar(&apps, ""), letras_de(&apps)); let d = |busca, todos| Dados { letras: &letras, grupos: 0, pasta: None, apps: apps.len(), fixos: fixos.len(), busca, todos, w: espaco.0, a: espaco.1 }; let (w, a) = [(false, false), (true, false), (false, true)].iter().map(|(b, t)| planta(quais, &d(*b, *t))).fold((0f32, 0f32), |m, p| (m.0.max(p.w), m.1.max(p.a + extra)));
        let pincel = Pincel::novo((w * e).ceil() as i32, (a * e).ceil() as i32, e).ok()?; let mut planta = planta(quais, &d(false, false)); planta.a += extra; let (envia, recebe) = carregador(); let nome = std::env::var("USERNAME").unwrap_or_default();
        Some(Menu { hwnd, vidro, icone: Icone::Folha, seu: None, pincel, tema: tema.clone(), e, quais, planta, espaco, mon: RECT::default(), topo: 0, canto: 0, onde: RECT::default(), apps, fixos, vis, campo: Campo::default(), todos: false, sel: None, rol: 0., rol_fim: 0., sobre: None, luz: 0., icones: HashMap::new(), pedidos: HashSet::new(), envia, recebe, nome, ini: Instant::now(), ocupado: false, fumaca: None, letras, entra: Movimento::Nada, sai: Movimento::Nada, viva: false, saindo: None, pose: PARADO, suja: Cell::new(true), agrupa: false, grupos: vec![], pasta: None, virada: None, folhas: RefCell::new(None), compasso: None, antes: Instant::now(), quieto: Instant::now(), calor: vec![], aperta: None, foto: (Alvo::Nada, Alvo::Nada, 1.), chegando: vec![], marcando: false, clicou: None, pisca: Instant::now(), traco: true, anda: Cell::new(0.), teto: 0, solta_da_borda: false, extra })
    }
    fn dados(&self) -> Dados<'_> { Dados { letras: if self.campo.texto.is_empty() { &self.letras } else { &[] }, grupos: self.grupos.len(), pasta: self.pasta.map(|p| grupos::TIPOS[p]), apps: self.vis.len(), fixos: self.fixos.len(), busca: !self.campo.texto.is_empty(), todos: self.todos, w: self.espaco.0, a: self.espaco.1 } }
    /// Que programas aparecem e em que ordem: os da busca, os de um grupo, todos por grupo ou todos por letra.
    fn reordenar(&mut self) {
        (self.grupos, self.letras) = (vec![], vec![]); if !self.campo.texto.is_empty() { self.pasta = None; self.vis = filtrar(&self.apps, &self.campo.texto); return; } if !self.agrupa { self.pasta = None; self.vis = (0..self.apps.len()).collect(); self.letras = letras_de(&self.apps); return; }
        let t = grupos::trocas(); let mut v: Vec<(usize, usize)> = self.apps.iter().enumerate().map(|(i, a)| (grupos::tipo(&simples(&a.0), &a.1, &t), i)).collect(); if let Some(p) = self.pasta { v.retain(|x| x.0 == p); self.vis = v.into_iter().map(|x| x.1).collect(); return; }
        v.sort(); for (k, (g, _)) in v.iter().enumerate() { if self.grupos.last().is_none_or(|u| u.0 != *g) { self.grupos.push((*g, k, 0)); self.letras.push((k, grupos::TIPOS[*g].into())) } self.grupos.last_mut().unwrap().2 += 1 } self.vis = v.into_iter().map(|x| x.1).collect()
    }
    /// Entra em um grupo ou volta de la.
    fn abrir_pasta(&mut self, p: Option<usize>) { self.pasta = p; self.reordenar(); self.replanejar(); self.virada = Some(Instant::now()); self.acelerar() }
    /// Um quadro por atualizacao do monitor enquanto algo se move; parado, quase nada.
    fn acelerar(&mut self) { self.quieto = Instant::now(); if self.compasso.is_none() && !self.hwnd.is_invalid() { self.antes = Instant::now(); self.compasso = Some(win::Compasso::novo(self.hwnd, PASSO)) } }
    fn mexendo(&self) -> bool { self.viva || self.saindo.is_some() || self.virada.is_some() || self.rol != self.rol_fim || !self.chegando.is_empty() || self.foto.2 < 1. || self.icones.len() < self.pedidos.len() || self.calor.iter().any(|c| c.1 < 1.) }
    /// Refaz a planta quando a busca ou a lista muda.
    fn replanejar(&mut self) { self.folhas.take(); self.planta = planta(self.quais, &self.dados()); self.planta.a += self.extra; (self.rol, self.rol_fim, self.sobre, self.aperta) = (0., 0., None, None); self.calor.clear(); self.sel = if self.campo.texto.is_empty() { None } else { self.planta.fila().first().copied() }; self.posicionar(); self.redesenhar() }
    fn posicionar(&mut self) {
        let (e, m) = (self.e, self.mon); let (w, a) = ((self.planta.w * e).round() as i32, (self.planta.a * e).round() as i32); let folga = if self.quais.redondo() == Some(false) && !self.solta_da_borda { 0 } else { (6. * e) as i32 }; let baixo = (self.topo - a - folga).max(self.teto); let canto = self.canto.min(m.right - w - folga).max(m.left + folga);
        let (x, y) = match self.planta.lado { Lado::Canto => (canto, baixo),
            // com o botao no canto da tela o menu acompanha, como no 11 alinhado a esquerda
            Lado::Centro => (if self.canto < m.left + (40. * e) as i32 { canto } else { (m.left + m.right - w) / 2 }, baixo), Lado::Tela => (m.left, m.top), Lado::Alto => ((m.left + m.right - w) / 2, self.teto + (self.topo - self.teto) / 5) };
        self.onde = RECT { left: x, top: y, right: x + w, bottom: y + a }; self.mover()
    }
    fn mover(&self) {
        let (q, e) = (self.pose, self.e); let o = self.onde; let alto = self.planta.lado == Lado::Alto; let dy = if self.planta.lado == Lado::Tela { 0 } else { (q.dy * e) as i32 * if alto { -1 } else { 1 } }; let h = (((o.bottom - o.top) as f32 * q.abre) as i32).max(2);
        let r = if alto { RECT { top: o.top + dy, bottom: o.top + h + dy, ..o } } else { RECT { top: o.bottom - h + dy, bottom: o.bottom + dy, ..o } }; self.vidro.mover(r); unsafe { let _ = SetWindowPos(self.hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE); }
    }
    /// Passa para outra pose da animacao, refazendo so o necessario.
    fn assumir(&mut self, q: Pose) {
        let antes = std::mem::replace(&mut self.pose, q); if (antes.dy, antes.abre) != (q.dy, q.abre) { self.mover() } if antes.alfa != q.alfa { let mut r = self.tema.receita_painel(); r.cor.a *= q.alfa; r.borrao = if self.quais == MenuIni::Launchpad { r.borrao.max(0.75) } else { r.borrao } * q.alfa; self.vidro.ajustar(r, self.quais.redondo().unwrap_or(self.tema.raio_painel() > 0.)) }
        if self.solta() { self.redesenhar() } else if antes.alfa != q.alfa && !self.hwnd.is_invalid() { unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); } }
    }
    fn modo(&self) -> Movimento { if self.saindo.is_some() { self.sai } else { self.entra } }
    /// As pecas estao se movendo cada uma por si?
    fn solta(&self) -> bool { self.virada.is_some() || (self.viva || self.saindo.is_some()) && matches!(self.modo(), Movimento::Cascata | Movimento::Zoom | Movimento::Estouro) }
    fn redesenhar(&self) { if self.hwnd.is_invalid() { return; } self.suja.set(true); unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); } }
    fn sujar(&self, r: Ret) { if self.hwnd.is_invalid() { return; } self.suja.set(true); let (e, m) = (self.e, 6.); let r = RECT { left: ((r.x - m) * e) as i32, top: ((r.y - m) * e) as i32, right: ((r.dir() + m) * e) as i32, bottom: ((r.base() + m) * e) as i32 }; unsafe { let _ = InvalidateRect(Some(self.hwnd), Some(&r), false); } }
    fn sujar_peca(&self, i: Option<usize>) { if let Some(p) = i.and_then(|i| self.planta.pecas.get(i)) { self.sujar(self.planta.onde(p, self.rol)) } }
    fn sujar_lista(&self) { let l = self.planta.lista; self.sujar(Ret { x: l.x - 8., w: l.w + 16., a: l.a + 40., ..l }) }
    fn item(&self, a: Alvo) -> Option<&(String, String)> { match a { Alvo::App(i) => self.vis.get(i).map(|i| &self.apps[*i]), Alvo::Fixo(i) => self.fixos.get(i), _ => None } }
    fn alvo_de(&self, a: Alvo) -> Option<String> { if let Alvo::Lugar(i) = a { return Some(icone_do_lugar(i)); } let s = &self.item(a)?.1; Some(if matches!(a, Alvo::App(_)) { format!("shell:AppsFolder\\{s}") } else { s.clone() }) }
    /// A busca muda a posicao dos apps, entao o icone e guardado pelo programa.
    fn chave(&self, a: Alvo) -> Option<Alvo> { match a { Alvo::App(i) => self.vis.get(i).map(|i| Alvo::App(*i)), Alvo::Fixo(_) => Some(a), Alvo::Lugar(_) if self.com_figura() => Some(a), _ => None } }
    /// Os icones que uma peca mostra; um grupo mostra os primeiros programas dele.
    fn quais_figuras(&self, a: Alvo) -> Vec<Alvo> { match a { Alvo::Grupo(g) => self.grupos.get(g).map_or(vec![], |(_, i, n)| (*i..i + n.min(&self.por_pasta())).map(Alvo::App).collect()), a => vec![a] } }
    fn por_pasta(&self) -> usize { if self.quais == MenuIni::Launchpad { 9 } else { 4 } }
    /// Estes mostram o icone verdadeiro das pastas, e nao um sinal.
    fn com_figura(&self) -> bool { matches!(self.quais, MenuIni::Win7 | MenuIni::Vista | MenuIni::Xp | MenuIni::Win95) }
    fn usar(&mut self, i: usize) -> Feito {
        let a = self.planta.pecas[i].a; match a { Alvo::Lugar(i) => Feito::Abrir(LUGARES[i].1.into()), Alvo::Energia | Alvo::Sair => Feito::Energia, Alvo::Todos => { if self.pasta.is_some() { self.abrir_pasta(None); return Feito::Nada; } if !self.campo.texto.is_empty() { self.campo.limpar(); self.todos = false } else { self.todos ^= true } self.reordenar(); self.replanejar(); if self.agrupa { self.virada = Some(Instant::now()) } self.acelerar(); Feito::Nada } Alvo::Grupo(g) => { let p = self.grupos.get(g).map(|x| x.0); self.abrir_pasta(p); Feito::Nada } _ => self.alvo_de(a).map_or(Feito::Nada, Feito::Abrir) }
    }
    fn buscar(&mut self) { self.reordenar(); self.replanejar() }
    fn selecionar(&mut self, d: i32) {
        let f = self.planta.fila(); if f.is_empty() { return; } let n = match self.sel.and_then(|s| f.iter().position(|i| *i == s)) { None => 0, Some(n) => { let q = n as i32 + d; if q < 0 || q >= f.len() as i32 && d.abs() > 1 && n / d.unsigned_abs() as usize == (f.len() - 1) / d.unsigned_abs() as usize { n } else { (q as usize).min(f.len() - 1) } } };
        self.sel = Some(f[n]); self.rol_fim = self.planta.mostrar(f[n], self.rol_fim); self.redesenhar()
    }
    fn ir(&mut self, n: usize) { let f = self.planta.fila(); if let Some(i) = f.get(n.min(f.len().saturating_sub(1))) { self.sel = Some(*i); self.rol_fim = self.planta.mostrar(*i, self.rol_fim); self.redesenhar() } }
    fn rolar(&mut self, d: f32) { let m = self.planta.max_rol(); if self.planta.pagina { let l = self.planta.lista.w; if (self.rol_fim - self.rol).abs() < l * 0.4 { self.rol_fim = ((self.rol_fim / l).round() * l - d.signum() * l).clamp(0., m) } } else { self.rol_fim = (self.rol_fim - d * if self.planta.deitado { 1.6 } else { 1. }).clamp(0., m) } }
    /// Um quadro. true = a saida terminou e a janela pode sumir.
    fn quadro(&mut self) -> bool {
        if let Some(c) = &self.compasso { c.pronto() } let dt = (self.antes.elapsed().as_secs_f32() * 64.).clamp(0.05, 3.); self.antes = Instant::now(); let passo = |k: f32| 1. - (1. - k).powf(dt); if let Some(v) = self.virada { if v.elapsed().as_secs_f32() >= VIRADA { self.virada = None; self.folhas.take(); } self.redesenhar() }
        if let Some(t) = self.saindo { let p = t.elapsed().as_secs_f32() / dura(self.sai, true).max(0.01); if p >= 1. { return true; } self.assumir(pose(self.sai, p, true)); return false; }
        if self.viva { let p = (self.ini.elapsed().as_secs_f32() / dura(self.entra, false).max(0.01)).min(1.); self.assumir(pose(self.entra, p, false)); if p >= 1. { self.viva = false; self.fumaca = None; self.folhas.take(); self.redesenhar(); atualizar_lista() } }
        // cada item acende rapido e apaga devagar
        let seco = self.quais.opaco(); if let Some(i) = self.sobre { if !self.calor.iter().any(|c| c.0 == i) { self.calor.push((i, 0.)) } } let mut l = std::mem::take(&mut self.calor); for (i, c) in &mut l { let alvo = if self.sobre == Some(*i) { 1. } else { 0. }; if *c != alvo { *c += (alvo - *c) * if seco { 1. } else if alvo > *c { passo(0.38) } else { passo(0.16) }; if (alvo - *c).abs() < 0.02 { *c = alvo } self.sujar_peca(Some(*i)) } } l.retain(|c| c.1 > 0. || self.sobre == Some(c.0)); self.calor = l;
        if matches!(self.quais, MenuIni::Win7 | MenuIni::Vista) { let q = match self.sobre.map(|i| self.planta.pecas[i].a) { Some(a @ Alvo::Lugar(i)) if i != crate::plantas::PESSOA => a, _ => Alvo::Nada }; if q != self.foto.0 { self.foto = (q, self.foto.0, 0.) } if self.foto.2 < 1. { self.foto.2 = (self.foto.2 + 0.09 * dt).min(1.); if let Some(r) = self.planta.pessoa { self.sujar(r) } } }
        if (self.rol_fim - self.rol).abs() > 0.4 { self.rol += (self.rol_fim - self.rol) * passo(0.3); self.sujar_lista() } else if self.rol != self.rol_fim { self.rol = self.rol_fim; self.sujar_lista() }
        // os guardados entram neste quadro; os que faltam sao lidos fora daqui e surgem aos poucos
        let px = tamanho(self.planta.icone, self.e); let falta: Vec<(Alvo, String)> = self.planta.pecas.iter().filter(|p| self.planta.aparece(p, self.rol)).flat_map(|p| self.quais_figuras(p.a)).filter_map(|a| Some((self.chave(a).filter(|c| !self.pedidos.contains(c))?, self.alvo_de(a)?))).collect();
        for (c, s) in falta { if !self.pedidos.insert(c) { continue; } match guardada(&s, px) { Some(f) => self.receber(c, px, f, false), None => { let _ = self.envia.send((Pedido { chave: c, px }, s)); } } }
        for _ in 0..24 { let Ok((q, f)) = self.recebe.try_recv() else { break }; self.receber(q.chave, q.px, f, true) }
        let mut l = std::mem::take(&mut self.chegando); for (c, k) in &mut l { *k = (*k + 0.13 * dt).min(1.); self.sujar_icone(*c) } l.retain(|c| c.1 < 1.); self.chegando = l;
        let traco = self.pisca.elapsed().as_millis() % 1060 < 530; if traco != self.traco { self.traco = traco; self.sujar_busca() }
        if self.mexendo() { self.quieto = Instant::now() } else if self.quieto.elapsed().as_millis() > 400 { self.compasso = None } false
    }

    fn receber(&mut self, c: Alvo, px: i32, f: Pixels, surge: bool) { let f = f.and_then(|b| Some((self.pincel.bitmap(&b, px as u32, px as u32)?, cor_media(&b)))); self.icones.insert(c, f); self.folhas.take(); if surge { self.chegando.push((c, 0.)) } self.sujar_icone(c) }
    fn sujar_icone(&self, c: Alvo) { for p in &self.planta.pecas { if self.quais_figuras(p.a).into_iter().any(|a| self.chave(a) == Some(c)) && self.planta.aparece(p, self.rol) { self.sujar(self.planta.onde(p, self.rol)) } } }
    fn sujar_busca(&self) { if let Some(r) = self.planta.busca { self.sujar(r) } }

    // ---------- texto da busca ----------
    /// Onde o texto fica dentro da caixa e o tamanho da letra.
    fn linha_da_busca(&self) -> Option<(Ret, f32)> { let r = self.planta.busca?; let (tam, raio) = self.jeito_da_caixa(r); let esq = if raio > 6. || tam > 20. { 40. } else { 11. }; Some((Ret::novo(r.x + esq, r.y, r.w - esq - if esq > 20. { 14. } else { 32. }, r.a), tam)) }
    fn jeito_da_caixa(&self, r: Ret) -> (f32, f32) { match self.quais { MenuIni::Launchpad => (13., 8.), MenuIni::Spotlight => (21., 0.), MenuIni::Win7 | MenuIni::Vista => (12., 3.), MenuIni::Metro | MenuIni::Win10 => (13., 0.), MenuIni::Win11 | MenuIni::Bolhas => (13., r.a / 2.), _ => (12., 6.) } }
    fn letra_em(&self, x: f32) -> usize { let Some((r, tam)) = self.linha_da_busca() else { return 0 }; let x = x - r.x + self.anda.get(); let mut antes = 0.; for i in 1..=self.campo.tam() { let w = self.pincel.largura_de(&self.campo.trecho(0, i), tam); if x < (antes + w) / 2. { return i - 1; } antes = w } self.campo.tam() }
    fn na_busca(&self, x: i32, y: i32) -> bool { self.planta.busca.is_some_and(|r| r.tem(x as f32 / self.e, y as f32 / self.e)) }
    fn piscar(&mut self) { self.pisca = Instant::now(); self.traco = true; self.sujar_busca() }
    fn cursor(&mut self, para: usize, marcando: bool) { self.campo.mover(para, marcando); self.piscar() }
    fn mudou(&mut self, sim: bool) { self.piscar(); if sim { self.buscar() } }
    fn editar(&mut self, hw: HWND, q: Edita) {
        let s = match q { Edita::Tudo => { self.campo.tudo(); false } Edita::Copiar | Edita::Recortar => { let t = self.campo.marcado(); !t.is_empty() && copiar(hw, &t) && q == Edita::Recortar && self.campo.inserir("") } Edita::Colar => { let t = colado(hw); self.campo.inserir(t.trim_matches(['\r', '\n'])) } Edita::Desfazer => self.campo.desfazer(), Edita::Refazer => self.campo.refazer() }; self.mudou(s)
    }
    fn teclar(&mut self, hw: HWND, k: VIRTUAL_KEY, ctrl: bool, shift: bool) -> Feito {
        let texto = !self.campo.texto.is_empty(); let (lado, baixo) = self.planta.passo;
        match k {
            VK_A if ctrl => self.editar(hw, Edita::Tudo), VK_C if ctrl => self.editar(hw, Edita::Copiar), VK_X if ctrl => self.editar(hw, Edita::Recortar), VK_V if ctrl => self.editar(hw, Edita::Colar), VK_Z if ctrl && shift => self.editar(hw, Edita::Refazer), VK_Z if ctrl => self.editar(hw, Edita::Desfazer), VK_Y if ctrl => self.editar(hw, Edita::Refazer),
            VK_INSERT if ctrl => self.editar(hw, Edita::Copiar), VK_INSERT if shift => self.editar(hw, Edita::Colar), VK_DELETE if shift => self.editar(hw, Edita::Recortar),
            VK_BACK if !texto && self.pasta.is_some() => self.abrir_pasta(None),
            VK_BACK => { let s = self.campo.apagar(false, ctrl); self.mudou(s) } VK_DELETE => { let s = self.campo.apagar(true, ctrl); self.mudou(s) }
            VK_ESCAPE => if texto { let s = self.campo.limpar(); self.mudou(s) } else if self.pasta.is_some() { self.abrir_pasta(None) } else { return Feito::Fechar },
            // nas listas as setas dos lados andam no texto; nas grades, so com Ctrl ou Shift
            VK_LEFT | VK_RIGHT if texto && (ctrl || shift || lado == 0) => { let f = k == VK_RIGHT; let (a, b) = self.campo.sel(); let c = self.campo.cur; let p = if ctrl { self.campo.palavra(f) } else if !shift && a != b { if f { b } else { a } } else if f { c + 1 } else { c.saturating_sub(1) }; self.cursor(p, shift) }
            VK_HOME if texto => self.cursor(0, shift), VK_END if texto => self.cursor(usize::MAX, shift),
            VK_HOME => self.ir(0), VK_END => self.ir(usize::MAX), VK_TAB => self.selecionar(if shift { -1 } else { 1 }),
            VK_DOWN => self.selecionar(baixo), VK_UP => self.selecionar(-baixo), VK_LEFT if lado != 0 => self.selecionar(-lado), VK_RIGHT if lado != 0 => self.selecionar(lado),
            VK_NEXT => self.rolar(-self.planta.lista.a), VK_PRIOR => self.rolar(self.planta.lista.a),
            VK_RETURN if texto && self.vis.is_empty() => return Feito::Abrir(format!("search-ms:query={}", self.campo.texto)),
            // Ctrl+Enter e Ctrl+Shift+Enter abrem como administrador
            VK_RETURN if ctrl => return self.sel.and_then(|i| self.alvo_de(self.planta.pecas[i].a)).map_or(Feito::Nada, Feito::Admin), VK_RETURN => return self.sel.map_or(Feito::Nada, |i| self.usar(i)),
            VK_APPS => return self.sel.map_or(Feito::Nada, |i| self.opcoes(i)), _ => {}
        }
        Feito::Nada
    }
    fn opcoes(&self, i: usize) -> Feito { let a = self.planta.pecas[i].a; self.item(a).map_or(Feito::Nada, |i| Feito::Opcoes(i.0.clone(), i.1.clone(), matches!(a, Alvo::Fixo(_)))) }

    // ---------- desenho ----------
    fn painel_escuro(&self) -> bool { self.tema.estilo == Estilo::Win7 && self.tema.vidro.g < 0.3 }
    fn fundo(&self) {
        let (p, t, w, a) = (&self.pincel, &self.tema, self.planta.w, self.planta.a); let (b, n) = (|a: f32| Cor::BRANCO.com(a), |a: f32| Cor::PRETO.com(a)); let tudo = Ret::novo(0., 0., w, a); let k = t.corpo.max(0.35);
        match self.quais {
            MenuIni::Win7 | MenuIni::Vista => {
                let (alto, baixo) = if self.quais == MenuIni::Vista { (0.55, 0.78) } else { (0.22, 0.42) }; p.cheio(tudo, 0., n(alto * k), n(baixo * k)); p.cheio(Ret::novo(0., 0., w, 70.), 0., b(0.38), b(0.04)); p.halo(w - 60., a, 160., 90., t.luz, 0.35); p.borda(Ret::novo(0.5, 0.5, w - 1., a - 1.), 8., n(0.7), n(0.7), 1.); p.borda(Ret::novo(1.5, 1.5, w - 3., a - 3.), 7., b(0.7), b(0.3), 1.);
                let q = Ret::novo(8., 8., 260., a - 16.); let (c1, c2, c3) = if self.painel_escuro() { (cor(0x26303C), cor(0x1C242E), cor(0x151B23)) } else { (cor(0xFFFFFF), cor(0xFFFFFF), cor(0xEAF2FB)) }; p.cheio(q, 4., c1, c2); p.dentro(q, 4., || p.cheio(Ret::novo(q.x, a - 50., q.w, 50.), 0., c3, c3)); p.borda(Ret::novo(q.x - 0.5, q.y - 0.5, q.w + 1., q.a + 1.), 4., n(0.55), n(0.55), 1.); p.linha(q.x + 8., a - 86., q.dir() - 8., a - 86., self.tinta(Alvo::Todos, 0.).com(0.18), 1.);
                for y in [82. + 5. * self.altura_lugar(), 82. + 8. * self.altura_lugar()] { p.linha(284., y - 1.5, w - 18., y - 1.5, n(0.4), 1.); p.linha(284., y - 0.5, w - 18., y - 0.5, b(0.2), 1.) }
            }
            MenuIni::Xp => {
                let (azul, fundo) = (cor(0x2A74E0), cor(0x0F47AF)); p.cheio(tudo, 0., azul, fundo); p.cheio(Ret::novo(0., 0., w, 62.), 0., cor(0x3B8BF0), cor(0x1554C4)); p.cheio(Ret::novo(0., 1., w, 10.), 0., b(0.45), b(0.02)); p.cheio(Ret::novo(2., 62., w - 4., 3.), 0., cor(0xF7A33C), cor(0xE07A10));
                p.cheio(Ret::novo(2., 65., 209., a - 65. - 44.), 0., Cor::BRANCO, Cor::BRANCO); let d = cor(0xD3E5FA); p.cheio(Ret::novo(211., 65., w - 213., a - 109.), 0., d, d); p.linha(211.5, 65., 211.5, a - 44., cor(0x95BDEE), 1.); p.linha(16., a - 80., 198., a - 80., cor(0xC8C8C8), 1.); p.cheio(Ret::novo(0., a - 44., w, 44.), 0., cor(0x3A86EC), cor(0x0F47AF)); p.borda(Ret::novo(0.5, 0.5, w - 1., a - 1.), 0., cor(0x0A3A9C), cor(0x0A3A9C), 1.)
            }
            MenuIni::Win95 => {
                let c = cor(0xC0C0C0); p.cheio(tudo, 0., c, c); let relevo = |r: Ret, claro: Cor, escuro: Cor| { p.linha(r.x, r.y + 0.5, r.dir(), r.y + 0.5, claro, 1.); p.linha(r.x + 0.5, r.y, r.x + 0.5, r.base(), claro, 1.); p.linha(r.x, r.base() - 0.5, r.dir(), r.base() - 0.5, escuro, 1.); p.linha(r.dir() - 0.5, r.y, r.dir() - 0.5, r.base(), escuro, 1.) };
                relevo(tudo, cor(0xDFDFDF), Cor::PRETO); relevo(Ret::novo(1., 1., w - 2., a - 2.), Cor::BRANCO, cor(0x808080)); p.cheio(Ret::novo(4., 4., 24., a - 8.), 0., cor(0x1084D0), cor(0x000080)); p.girado(-std::f32::consts::FRAC_PI_2, 16., a - 110., || p.texto("Lumaero 95", Ret::novo(-84., a - 122., 200., 24.), 15., true, false, Cor::BRANCO));
                for y in [a - 199., a - 38.] { p.linha(32., y, w - 7., y, cor(0x808080), 1.); p.linha(32., y + 1., w - 7., y + 1., Cor::BRANCO, 1.) }
            }
            MenuIni::Metro => { let c = mistura(t.orbe_escuro, Cor::PRETO, 0.45); p.cheio(tudo, 0., c.com(0.86 * k.max(0.7)), mistura(c, Cor::PRETO, 0.25).com(0.92 * k.max(0.7))); for (x, y, r) in [(0.85, 1.05, 0.5), (0.1, -0.1, 0.35), (0.55, 0.9, 0.25)] { p.halo(w * x, a * y, w * r, w * r, t.orbe_claro, 0.16) } }
            MenuIni::Launchpad => p.cheio(tudo, 0., n(0.32), n(0.42)),
            MenuIni::Win10 => { let c = mistura(cor(0x1B1D21), t.orbe_escuro, 0.18); p.cheio(tudo, 0., c.com(0.86 * k.max(0.7)), c.com(0.9 * k.max(0.7))); p.cheio(Ret::novo(0., 0., 48., a), 0., n(0.18), n(0.18)); p.borda(Ret::novo(0.5, 0.5, w - 1., a - 1.), 0., b(0.14), b(0.14), 1.) }
            MenuIni::Bolhas => {
                p.cheio(tudo, 0., t.orbe_claro.com(0.32 * k), t.orbe_escuro.com(0.72 * k)); p.halo(w * 0.5, a, w * 0.6, 160., t.luz, 0.5); p.cheio(Ret::novo(3., 3., w - 6., 60.), 8., b(0.6), b(0.05)); for i in 0..16 { let f = i as f32; let (x, y, r) = ((f * 97.3) % w, 70. + (f * 151.7) % (a - 80.), 4. + (f * 7.) % 13.); p.halo(x, y, r, r, Cor::BRANCO, 0.13); p.elipse(x, y, r, r, b(0.22), 0.8); p.halo(x - r * 0.35, y - r * 0.4, r * 0.35, r * 0.35, Cor::BRANCO, 0.5) }
                p.borda(Ret::novo(0.7, 0.7, w - 1.4, a - 1.4), 8., b(0.95), b(0.45), 1.4)
            }
            _ => { estilo::fundo(p, w, a, t); if self.quais == MenuIni::Win11 { let c = t.letra(); p.cheio(Ret::novo(1., a - 58., w - 2., 57.), 0., c.com(0.07), c.com(0.07)); p.linha(1., a - 58.5, w - 1., a - 58.5, c.com(0.14), 1.) } }
        }
    }
    fn altura_lugar(&self) -> f32 { let mut y = self.planta.pecas.iter().filter(|p| p.j == Jeito::Lugar).map(|p| p.r.y); match (y.next(), y.next()) { (Some(a), Some(b)) => b - a, _ => 32. } }
    /// Cor da letra. `q` = quanto o item esta aceso.
    fn tinta(&self, a: Alvo, q: f32) -> Cor {
        match self.quais {
            MenuIni::Bolhas if matches!(a, Alvo::Lugar(_) | Alvo::Todos) => mistura(self.tema.orbe_escuro, Cor::PRETO, 0.72),
            MenuIni::Win7 | MenuIni::Vista if !matches!(a, Alvo::Lugar(_) | Alvo::Energia | Alvo::Nada) => if self.painel_escuro() { Cor::BRANCO } else { cor(0x12263F) }, MenuIni::Win7 | MenuIni::Vista | MenuIni::Metro | MenuIni::Launchpad | MenuIni::Win10 | MenuIni::Bolhas => Cor::BRANCO,
            MenuIni::Xp => if matches!(a, Alvo::Energia | Alvo::Sair) || q > 0.5 { Cor::BRANCO } else if matches!(a, Alvo::Lugar(_)) { cor(0x0A246A) } else { cor(0x1A1A1A) }, MenuIni::Win95 => if q > 0.5 { Cor::BRANCO } else { Cor::PRETO }, _ => self.tema.letra_em(q),
        }
    }
    fn realce(&self, r: Ret, q: f32, x: &Peca) {
        if q < 0.01 { return; } let p = &self.pincel; let b = |a: f32| Cor::BRANCO.com(a * q); let chapado = |h: u32| p.cheio(r, 0., cor(h).com(q), cor(h).com(q));
        match self.quais {
            MenuIni::Win7 | MenuIni::Vista if !matches!(x.a, Alvo::Lugar(_) | Alvo::Energia) && !self.painel_escuro() => { p.cheio(r, 3., cor(0xEAF4FE).com(q), cor(0xC9E1FC).com(q)); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 3., cor(0x7DA2CE).com(q), cor(0x7DA2CE).com(q), 1.); p.borda(Ret::novo(r.x + 1.5, r.y + 1.5, r.w - 3., r.a - 3.), 2., b(0.8), b(0.5), 1.) }
            MenuIni::Win7 | MenuIni::Vista => { p.cheio(Ret { a: r.a / 2., ..r }, 3., b(0.36), b(0.16)); p.cheio(Ret { y: r.y + r.a / 2., a: r.a / 2., ..r }, 3., b(0.04), b(0.18)); p.dentro(r, 3., || p.halo(self.luz, r.base(), 70., 20., self.tema.luz, 0.6 * q)); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 3., b(0.55), b(0.35), 1.) }
            MenuIni::Xp => chapado(0x316AC6), MenuIni::Win95 => chapado(0x000080), MenuIni::Metro => p.cheio(r, 0., b(0.2), b(0.2)),
            MenuIni::Win10 => { p.cheio(r, 0., b(0.12), b(0.12)); p.dentro(r, 0., || p.halo(self.luz, r.y + r.a / 2., 90., 50., Cor::BRANCO, 0.14 * q)); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 0., b(0.28), b(0.28), 1.) }
            MenuIni::Launchpad => p.cheio(r, 14., b(0.18 * 1.), b(0.12)), _ if x.j == Jeito::Grade => { let c = self.tema.letra().com(0.13 * q); p.cheio(r, 7., c, c); p.borda(r, 7., c, c, 1.) }
            MenuIni::Bolhas => { p.cheio(r, r.a / 2., b(0.4), b(0.12)); p.borda(r, r.a / 2., b(0.9), b(0.4), 1.) } _ => estilo::realce(p, r, q, self.luz, &self.tema),
        }
    }
    fn figura(&self, a: Alvo, r: Ret) { if let Some(Some((b, _))) = self.chave(a).and_then(|c| self.icones.get(&c)) { self.pincel.imagem(b, Ret::novo(r.x.round(), r.y.round(), r.w, r.a), self.surgiu(a)) } }
    /// Quanto o icone ja apareceu (0 a 1).
    fn surgiu(&self, a: Alvo) -> f32 { if self.chegando.is_empty() { return 1.; } let c = self.chave(a); self.chegando.iter().find(|x| Some(x.0) == c).map_or(1., |x| x.1) }
    fn rotulo(&self, s: &str, r: Ret, tam: f32, forte: bool, centro: bool, c: Cor) { if c.r > 0.5 && self.quais != MenuIni::Win95 { self.pincel.texto(s, Ret { y: r.y + 1., ..r }, tam, forte, centro, Cor::PRETO.com(0.5)) } self.pincel.texto(s, r, tam, forte, centro, c) }
    fn gel(&self, r: Ret, raio: f32, a: Cor, b: Cor, q: f32, brilho: f32) { let p = &self.pincel; let w = |a: f32| Cor::BRANCO.com(a); let k = 0.72 + 0.28 * q; p.cheio(r, raio, a.com(a.a * k), b.com(k)); p.cheio(Ret::novo(r.x + 2., r.y + 1.5, r.w - 4., r.a * 0.45), (raio - 1.).max(0.), w(brilho), w(0.1)); p.borda(r, raio, w(0.85), w(0.4), 1.) }
    fn peca(&self, i: usize, x: &Peca) { let r = self.planta.onde(x, self.rol); if self.aperta == Some(i) && !self.quais.opaco() && self.sobre == Some(i) { return self.pincel.posto(0., 0., 0.955, r.x + r.w / 2., r.y + r.a / 2., || self.peca_parada(i, x)); } self.peca_parada(i, x) }
    /// Onde a peca esta neste instante da animacao e quanto dela aparece. None = ainda nao chegou.
    fn voo(&self, i: usize, r: Ret) -> Option<(Ret, f32)> {
        let (cx, cy) = (r.x + r.w / 2., r.y + r.a / 2.); let (w, a) = (self.planta.w, self.planta.a); let em = |k: f32, ox: f32, oy: f32| Ret::novo(ox + (r.x - ox) * k, oy + (r.y - oy) * k, r.w * k, r.a * k); let anda = |dx: f32, dy: f32| Ret { x: r.x + dx, y: r.y + dy, ..r };
        if let Some(v) = self.virada { let e = sai_forte((v.elapsed().as_secs_f32() / VIRADA).min(1.)); let l = self.planta.lista; return Some((em(0.82 + 0.18 * e, l.x + l.w / 2., l.y + l.a / 2.), e)); }
        let (q, sai) = (self.pose.p, self.saindo.is_some());
        Some(match self.modo() {
            Movimento::Cascata => {
                let onda = (if self.planta.deitado { cx / w } else { cy / a }).clamp(0., 1.); if sai { let d = q * q; return Some((if self.planta.deitado { anda(-90. * d, 0.) } else { anda(0., 30. * d) }, 1.)); }
                let k = ((q - onda * 0.42) / 0.58).clamp(0., 1.); if k <= 0. { return None; } let e = sai_forte(k); (if self.planta.deitado { anda(150. * (1. - e), 0.) } else { anda(0., 46. * (1. - e)) }, e)
            }
            // o conjunto todo se aproxima, como no Launchpad
            Movimento::Zoom => (em(if sai { 1. + 0.16 * q * q } else { 1.18 - 0.18 * sai_forte(q) }, w / 2., a / 2.), 1.),
            _ => { let sorte = (i * 37 % 23) as f32 / 23.; let k = if sai { 1. - ((q - sorte * 0.4) / 0.6).clamp(0., 1.).powi(2) } else { let k = ((q - sorte * 0.5) / 0.5).clamp(0., 1.); 1. - (1. - k).powi(3) + (k * std::f32::consts::PI).sin() * 0.2 * (1. - k * 0.4) }; if k <= 0.03 { return None; } (em(k, cx, cy), 1.) }
        })
    }
    /// Um quadro com as pecas em movimento: copia o fundo e carimba cada peca no lugar dela.
    fn pintar_solta(&self) {
        let (p, t) = (&self.pincel, &self.planta); let tudo = Ret::novo(0., 0., t.w, t.a); p.comecar_area(tudo);
        let mut f = self.folhas.borrow_mut(); if f.is_none() { *f = p.folha(|| self.parado(tudo)).zip(p.folha(|| { p.dentro(t.lista, 0., || for (i, x) in t.pecas.iter().enumerate() { if x.rola && t.aparece(x, self.rol) { self.peca_parada(i, x) } }); for (i, x) in t.pecas.iter().enumerate() { if !x.rola { self.peca_parada(i, x) } } })) }
        if let Some((fundo, pecas)) = &*f {
            let k = self.pose.alfa; p.recorte(fundo, tudo, k); let m = 5.; let leva = |i: usize, x: &Peca| { let r = t.onde(x, self.rol); let r = Ret::novo(r.x - m, r.y - m, r.w + 2. * m, r.a + 2. * m); if let Some((z, al)) = if self.virada.is_some() && !x.rola { Some((r, 1.)) } else { self.voo(i, r) } { p.carimbo(pecas, r, z, al * k) } };
            p.dentro(t.lista, 0., || for (i, x) in t.pecas.iter().enumerate() { if x.rola && t.aparece(x, self.rol) { leva(i, x) } }); for (i, x) in t.pecas.iter().enumerate() { if !x.rola { leva(i, x) } }
        }
        p.terminar_area()
    }
    fn peca_parada(&self, i: usize, x: &Peca) {
        let (p, t) = (&self.pincel, &self.tema); let r = self.planta.onde(x, self.rol); let calor = self.calor.iter().find(|c| c.0 == i).map_or(if cfg!(test) && self.sobre == Some(i) { 1. } else { 0. }, |c| c.1); let q = if self.sel == Some(i) && self.sobre != Some(i) { calor.max(0.8) } else { calor }; let c = self.tinta(x.a, if q > 0.5 { 1. } else { 0. }); let b = |a: f32| Cor::BRANCO.com(a);
        let nome = match x.a { Alvo::Grupo(g) => self.grupos.get(g).map_or("", |g| grupos::TIPOS[g.0]), Alvo::Todos if self.pasta.is_some() && self.quais == MenuIni::Launchpad => grupos::TIPOS[self.pasta.unwrap_or(0)], Alvo::Lugar(crate::plantas::PESSOA) => self.nome.as_str(), Alvo::Sair => "Fazer logoff", Alvo::Lugar(i) => LUGARES[i].0, Alvo::Energia => match self.quais { MenuIni::Xp => "Desligar o computador", MenuIni::Win95 => "Desligar...", MenuIni::Win7 | MenuIni::Vista => "Desligar", _ => "Desligar" }, Alvo::Todos => if self.todos || self.pasta.is_some() || !self.campo.texto.is_empty() { "Voltar" } else if self.quais == MenuIni::Win95 { "Programas" } else { "Todos os programas" }, a => self.item(a).map_or("", |i| i.0.as_str()) }; let sinal = match x.a { Alvo::Lugar(i) => SIMBOLOS[i], Alvo::Energia => "\u{E7E8}", Alvo::Sair => "\u{E8D7}", _ => "" };
        match x.j {
            Jeito::Linha => { self.realce(r, q, x); let s = (r.a - 6.).min(32.).max(16.); let s = if s < 32. { s.min(24.) } else { s }; self.figura(x.a, Ret::novo(r.x + 6., r.y + (r.a - s) / 2., s, s)); self.rotulo(nome, Ret::novo(r.x + s + 15., r.y, r.w - s - 20., r.a), 12., false, false, c) }
            Jeito::Grade => { self.realce(r, q, x); let s = if self.quais == MenuIni::Launchpad { 72. } else { 40. }; self.figura(x.a, Ret::novo(r.x + (r.w - s) / 2., r.y + (r.a - s - 24.) / 2., s, s)); self.rotulo(nome, Ret::novo(r.x + 3., r.base() - 25., r.w - 6., 20.), if s > 50. { 12.5 } else { 11.5 }, false, true, c) }
            Jeito::Azulejo => {
                let base = match x.a { Alvo::Lugar(i) => cor(CORES[i]), a => match self.chave(a).and_then(|c| self.icones.get(&c)) { Some(Some((_, k))) => mistura(mistura(t.orbe_escuro, Cor::PRETO, 0.2), mistura(*k, Cor::PRETO, 0.42), self.surgiu(x.a)), _ => mistura(t.orbe_escuro, Cor::PRETO, 0.2) } }; let base = if self.quais == MenuIni::Win10 { base.com(0.82) } else { base }; p.cheio(r, 0., mistura(base, Cor::BRANCO, 0.1).com(base.a), base);
                if q > 0. { let z = Ret::novo(r.x - 1.5, r.y - 1.5, r.w + 3., r.a + 3.); p.cheio(r, 0., b(0.12), b(0.08)); p.borda(z, 0., b(0.85 * q), b(0.85 * q), 2.5) }
                let s = 48.; let z = Ret::novo(r.x + (r.w - s) / 2., r.y + (r.a - s) / 2. - 8., s, s); if sinal.is_empty() { self.figura(x.a, z) } else { p.simbolo_de(sinal, z, 36., Cor::BRANCO) } self.rotulo(nome, Ret::novo(r.x + 8., r.base() - 24., r.w - 12., 20.), 11.5, false, false, Cor::BRANCO)
            }
            // um grupo: quadro de vidro com os primeiros programas dentro
            Jeito::Pasta => {
                let s = (r.a - 28.).min(r.w - 8.); let z = Ret::novo(r.x + (r.w - s) / 2., r.y + 2., s, s); let bolha = self.quais == MenuIni::Bolhas; let raio = s * if bolha { 0.36 } else { 0.22 }; let l = if self.quais == MenuIni::Win11 { t.letra() } else { Cor::BRANCO }; if q > 0. { p.halo(z.x + s / 2., z.y + s / 2., s * 0.8, s * 0.8, t.luz, 0.5 * q) }
                if bolha { p.cheio(z, raio, t.orbe_claro.com(0.6), t.orbe_escuro.com(0.55)); p.cheio(Ret::novo(z.x + s * 0.1, z.y + 2., s * 0.8, s * 0.4), raio * 0.8, b(0.6), b(0.05)) } else { p.cheio(z, raio, l.com(0.16 + 0.1 * q), l.com(0.1 + 0.1 * q)) } p.borda(z, raio, l.com(0.5 + 0.3 * q), l.com(0.25), 1.);
                let n = if self.por_pasta() == 9 { 3 } else { 2 }; let borda = s * if bolha { 0.17 } else { 0.13 }; let vao = s * 0.06; let d = (s - 2. * borda - (n as f32 - 1.) * vao) / n as f32; for (k, a) in self.quais_figuras(x.a).into_iter().enumerate() { let y = Ret::novo(z.x + borda + (k % n) as f32 * (d + vao), z.y + borda + (k / n) as f32 * (d + vao), d, d); self.figura(a, y) }
                self.rotulo(nome, Ret::novo(r.x - 2., r.base() - 25., r.w + 4., 20.), 12., false, true, c)
            }
            Jeito::Bolha => {
                let (cx, d) = (r.x + r.w / 2., 66. + 6. * q); let cy = r.y + 38.; if q > 0. { p.halo(cx, cy, 58., 50., t.luz, 0.85 * q) } p.bola(cx, cy, d / 2., d / 2., d * 0.28, t.orbe_claro.com(0.75), t.orbe_escuro.com(0.7)); let s = 36. + 3. * q; self.figura(x.a, Ret::novo(cx - s / 2., cy - s / 2., s, s));
                p.disco_em(cx, cy - d * 0.25, d * 0.38, d * 0.21, b(0.72), b(0.05)); p.halo(cx, cy + d * 0.36, d * 0.3, d * 0.12, Cor::BRANCO, 0.5); p.elipse(cx, cy, d / 2., d / 2., b(0.8), 1.2); self.rotulo(nome, Ret::novo(r.x, r.base() - 24., r.w, 20.), 11.5, false, true, c)
            }
            Jeito::Lugar => match self.quais {
                MenuIni::Bolhas => { self.gel(r, r.a / 2., mistura(t.orbe_claro, Cor::BRANCO, 0.25), mistura(t.orbe_claro, t.orbe_escuro, 0.45), q, 0.65); p.simbolo_de(sinal, Ret::novo(r.x + 8., r.y, 22., r.a), 14., c); self.rotulo(nome, Ret::novo(r.x + 34., r.y, r.w - 40., r.a), 12., false, false, c) }
                MenuIni::Win7 | MenuIni::Vista | MenuIni::Lumaero => { self.realce(r, q, x); self.rotulo(nome, Ret::novo(r.x + 12., r.y, r.w - 16., r.a), 12., false, false, c) }
                _ => { self.realce(r, q, x); let z = Ret::novo(r.x + 6., r.y + (r.a - 24.) / 2., 24., 24.); if self.chave(x.a).and_then(|c| self.icones.get(&c)).is_some_and(|f| f.is_some()) { self.figura(x.a, z) } else { p.simbolo_de(sinal, Ret::novo(r.x + 7., r.y, 22., r.a), 15., if self.quais == MenuIni::Xp && q < 0.5 { cor(0x2A74E0) } else { c }) } self.rotulo(nome, Ret::novo(r.x + 38., r.y, r.w - 42., r.a), 12., self.quais == MenuIni::Xp, false, c) }
            },
            Jeito::Simbolo => { let mut c = c; if self.quais == MenuIni::Win10 { self.realce(r, q, x) } else { if matches!(self.quais, MenuIni::Win11 | MenuIni::Spotlight | MenuIni::Lista) { c = t.letra() } p.cheio(r, r.a / 2., c.com(0.06 + 0.16 * q), c.com(0.06 + 0.16 * q)); } p.simbolo_de(sinal, r, 16., c) }
            Jeito::Botao if x.a == Alvo::Todos => {
                self.realce(r, q, x); let seta = if self.todos || self.pasta.is_some() || !self.campo.texto.is_empty() { "\u{E76B}" } else { "\u{E76C}" }; let procura = if self.planta.busca.is_none() && !self.campo.texto.is_empty() { format!("Procurando: {}|", self.campo.texto) } else { nome.to_string() };
                match self.quais {
                    // no XP o nome fica no meio, com a seta verde; no 95, a setinha preta no fim
                    MenuIni::Xp => { self.rotulo(&procura, Ret::novo(r.x + 6., r.y, r.w - 40., r.a), 12., true, true, c); let z = Ret::novo(r.dir() - 34., r.y + (r.a - 18.) / 2., 18., 18.); p.cheio(z, 3., cor(0x7CD06A), cor(0x2E8A24)); p.borda(z, 3., b(0.9), b(0.5), 1.); let (cx, cy) = (z.x + 9., z.y + 9.); let v = if seta == "\u{E76B}" { -1. } else { 1. }; p.poligono(&[(cx - 4. * v, cy - 5.), (cx + 5. * v, cy), (cx - 4. * v, cy + 5.)], Cor::BRANCO, Cor::BRANCO) }
                    MenuIni::Win95 => { p.simbolo_de("\u{E8FD}", Ret::novo(r.x + 7., r.y, 22., r.a), 15., c); self.rotulo(&procura, Ret::novo(r.x + 38., r.y, r.w - 60., r.a), 12., false, false, c); let (cx, cy) = (r.dir() - 14., r.y + r.a / 2.); p.poligono(&[(cx - 2., cy - 4.5), (cx + 3., cy), (cx - 2., cy + 4.5)], c, c) }
                    MenuIni::Win11 => { if q == 0. { let k = t.letra().com(0.09); p.cheio(r, 5., k, k) } self.rotulo(&procura, Ret::novo(r.x + 14., r.y, r.w - 34., r.a), 11.5, false, false, c); p.simbolo_de(seta, Ret::novo(r.dir() - 24., r.y, 20., r.a), 10., c) } MenuIni::Bolhas => { self.gel(r, r.a / 2., mistura(t.orbe_claro, Cor::BRANCO, 0.25), mistura(t.orbe_claro, t.orbe_escuro, 0.45), q, 0.65); self.rotulo(&procura, r, 12., false, true, c) } _ => { p.simbolo_de(seta, Ret::novo(r.x + 6., r.y, 18., r.a), 11., if self.quais == MenuIni::Xp && q < 0.5 { cor(0x2E9A2E) } else { c }); self.rotulo(&procura, Ret::novo(r.x + 30., r.y, r.w - 34., r.a), 12., self.quais == MenuIni::Xp, false, c) } }
            }
            Jeito::Botao => match self.quais {
                MenuIni::Win7 | MenuIni::Vista => { p.cheio(r, 3., b(0.26 + 0.2 * q), b(0.08 + 0.12 * q)); p.dentro(r, 3., || p.halo(r.x + r.w / 2., r.base(), r.w * 0.6, 18., t.luz, 0.8 * q)); p.borda(r, 3., Cor::PRETO.com(0.6), Cor::PRETO.com(0.6), 1.); p.borda(Ret::novo(r.x + 1., r.y + 1., r.w - 2., r.a - 2.), 2., b(0.5), b(0.25), 1.); let s = r.dir() - 26.; p.linha(s, r.y + 2., s, r.base() - 2., Cor::PRETO.com(0.55), 1.); p.linha(s + 1., r.y + 2., s + 1., r.base() - 2., b(0.4), 1.); let (cx, cy) = (s + 13., r.y + r.a / 2.); p.poligono(&[(cx - 2.5, cy - 4.5), (cx + 3., cy), (cx - 2.5, cy + 4.5)], Cor::BRANCO, Cor::BRANCO); self.rotulo(nome, Ret { w: r.w - 26., ..r }, 12., false, true, c) }
                MenuIni::Xp => { p.cheio(r, 3., b(0.2 * q), b(0.1 * q)); let z = Ret::novo(r.x + 5., r.y + 4., 22., 22.); let (c1, c2) = if x.a == Alvo::Sair { (cor(0xF8D27A), cor(0xD98E0C)) } else { (cor(0xF08A6A), cor(0xC8300E)) }; p.cheio(z, 4., c1, c2); p.borda(z, 4., b(0.9), b(0.7), 1.); p.simbolo_de(sinal, z, 12., Cor::BRANCO); self.rotulo(nome, Ret::novo(r.x + 35., r.y, r.w - 36., r.a), 12., false, false, c) }
                MenuIni::Win95 => { self.realce(r, q, x); p.simbolo_de(sinal, Ret::novo(r.x + 7., r.y, 22., r.a), 15., c); self.rotulo(nome, Ret::novo(r.x + 38., r.y, r.w - 42., r.a), 12., false, false, c) }
                _ => { let raio = if self.quais == MenuIni::Bolhas { 16. } else { 6. }; self.gel(r, raio, Cor { r: 1., g: 0.5, b: 0.42, a: 0.8 }, Cor { r: 0.75, g: 0.1, b: 0.08, a: 1. }, q, 0.34); self.rotulo(nome, r, 12., false, true, Cor::BRANCO) }
            },
        }
    }
    fn caixa(&self, r: Ret) {
        let (p, t) = (&self.pincel, &self.tema); let b = |a: f32| Cor::BRANCO.com(a); let (tam, raio) = self.jeito_da_caixa(r); let claro = self.quais == MenuIni::Launchpad;
        let tinta = if self.quais == MenuIni::Spotlight { t.letra() } else if claro { Cor::BRANCO } else { cor(0x1F3349) };
        match self.quais { MenuIni::Spotlight => {} MenuIni::Launchpad => { p.cheio(r, raio, b(0.16), b(0.12)); p.borda(r, raio, b(0.4), b(0.3), 1.) } MenuIni::Win7 | MenuIni::Vista => { p.cheio(r, raio, Cor::BRANCO, Cor::BRANCO); p.borda(r, raio, cor(0x8FA9C6), cor(0xB9CBE0), 1.) } _ => { p.cheio(r, raio, b(0.95), b(0.86)); if raio > 0. { p.borda(r, raio, t.luz, t.luz.com(0.6), 1.2) } } }
        let vazio = self.campo.texto.is_empty(); let s = if vazio { if self.quais == MenuIni::Win7 || self.quais == MenuIni::Vista { "Pesquisar programas e arquivos".into() } else { "Pesquisar programas".to_string() } } else { self.campo.texto.clone() }; let esq = if raio > 6. || tam > 20. { 40. } else { 11. }; p.simbolo_de("\u{E721}", if esq > 20. { Ret::novo(r.x + 8., r.y, 26., r.a) } else { Ret::novo(r.dir() - 30., r.y, 24., r.a) }, if tam > 20. { 20. } else { 13. }, tinta.com(0.65)); 
        let Some((z, _)) = self.linha_da_busca() else { return }; if vazio { p.texto(&s, z, tam, false, false, tinta.com(0.55)) }
        let larg = |n: usize| if n == 0 { 0. } else { p.largura_de(&self.campo.trecho(0, n), tam) }; let (c, tudo) = (larg(self.campo.cur), larg(usize::MAX)); let mut anda = self.anda.get().min((tudo - z.w + 2.).max(0.)); if c - anda > z.w - 2. { anda = c - z.w + 2. } if c < anda { anda = c } self.anda.set(anda);
        p.dentro(Ret::novo(z.x - 1., z.y, z.w + 2., z.a), 0., || {
            let (a, b) = self.campo.sel(); let h = tam * 1.5; let y = z.y + (z.a - h) / 2.; if a != b { let (x0, x1) = (larg(a), larg(b)); let k = cor(0x2F7FE0).com(if tinta.r > 0.5 { 0.75 } else { 0.38 }); p.cheio(Ret::novo(z.x + x0 - anda, y, x1 - x0, h), 0., k, k) }
            if !vazio { p.texto(&s, Ret::novo(z.x - anda, z.y, tudo + 40., z.a), tam, false, false, tinta) } if self.traco { let x = (z.x + c - anda).round() + 0.5; p.linha(x, y, x, y + h, tinta, 1.) }
        })
    }
    fn pintar(&self, area: Ret) {
        if self.solta() { return self.pintar_solta(); } let (p, t, l) = (&self.pincel, &self.planta, self.planta.lista); let perto = |r: Ret| r.x < area.dir() + 8. && area.x < r.dir() + 8. && r.y < area.base() + 8. && area.y < r.base() + 8.; p.comecar_area(area); self.parado(area);
        if l.a > 0. && perto(l) { p.dentro(l, 0., || for (i, x) in t.pecas.iter().enumerate() { if x.rola && t.aparece(x, self.rol) && perto(t.onde(x, self.rol)) { self.peca(i, x) } }) }
        for (i, x) in t.pecas.iter().enumerate() { if !x.rola && perto(x.r) { self.peca(i, x) } } p.terminar_area()
    }
    /// Tudo o que nao e peca: fundo, busca, foto, titulos e rolagem.
    fn parado(&self, area: Ret) {
        let (p, t, l) = (&self.pincel, &self.planta, self.planta.lista); let perto = |r: Ret| r.x < area.dir() + 8. && area.x < r.dir() + 8. && r.y < area.base() + 8. && area.y < r.base() + 8.; self.fundo();
        if let Some(r) = t.busca.filter(|r| perto(*r)) { self.caixa(r) }
        if let Some(r) = t.pessoa.filter(|r| perto(*r)) {
            if self.quais.opaco() || matches!(self.quais, MenuIni::Win7 | MenuIni::Vista) { p.cheio(r, 5., Cor::BRANCO.com(0.5), Cor::BRANCO.com(0.15)); p.borda(r, 5., Cor::BRANCO.com(0.9), Cor::BRANCO.com(0.6), 1.4) } let (cx, cy, d) = (r.x + r.w / 2., r.y + r.a / 2., if self.quais == MenuIni::Lumaero { r.w } else { r.w - 10. });
            // no 7 e no Vista, a foto vira o icone da pasta apontada
            let (agora, antes, m) = self.foto; let sete = agora != Alvo::Nada || (antes != Alvo::Nada && m < 1.); if sete { for (a, v) in [(antes, 1. - m), (agora, m)] { if v > 0.01 { p.camada(r, v, || match a { Alvo::Lugar(i) => if self.icones.get(&a).is_some_and(|f| f.is_some()) { self.figura(a, Ret::novo(cx - 20., cy - 20., 40., 40.)) } else { p.simbolo_de(SIMBOLOS[i], r, 32., Cor::BRANCO) }, _ => if let Some((b, w, a)) = &self.seu { let k = d / w.max(*a); p.imagem(b, Ret::novo(cx - w * k / 2., cy - a * k / 2., w * k, a * k), 1.) } else { icones::desenhar(p, self.icone, cx, cy, d, 0., &self.tema) } }) } } } else
            if let Some((b, w, a)) = &self.seu { let k = d / w.max(*a); p.imagem(b, Ret::novo(cx - w * k / 2., cy - a * k / 2., w * k, a * k), 1.) } else { icones::desenhar(p, self.icone, cx, cy, d, 0., &self.tema) }
            match self.quais { MenuIni::Xp => self.rotulo(&self.nome, Ret::novo(r.dir() + 10., r.y, 300., r.a), 17., true, false, Cor::BRANCO), MenuIni::Win11 => self.rotulo(&self.nome, Ret::novo(r.dir() + 10., r.y, 300., r.a), 12.5, false, false, self.tema.letra()), MenuIni::Metro => { let l = p.largura(&self.nome) * 1.5 + 12.; self.rotulo(&self.nome, Ret::novo(r.x - l - 6., r.y, l, r.a), 17., false, false, Cor::BRANCO) } MenuIni::Lumaero => p.linha(352., 88., t.w - 16., 88., self.tema.letra().com(0.25), 1.), _ => {} }
        }
        let titulo = |r: Ret, s: &str, tam: f32| self.rotulo(s, r, tam, tam < 30., false, match self.quais { MenuIni::Win11 | MenuIni::Lista | MenuIni::Lumaero => self.tema.letra(), MenuIni::Win7 | MenuIni::Vista | MenuIni::Xp | MenuIni::Win95 => mistura(self.tinta(Alvo::App(0), 0.), cor(0x2A74C0), 0.45), _ => Cor::BRANCO }); for (r, s, tam, rola) in &t.titulos { if !rola && perto(*r) { titulo(*r, s, *tam) } }
        if l.a > 0. && perto(l) {
            p.dentro(l, 0., || {
                if matches!(self.quais, MenuIni::Lumaero | MenuIni::Lista) { let c = self.tema.letra(); p.cheio(l, 6., c.com(0.05), c.com(0.08)) } for (r, s, tam, rola) in &t.titulos { if *rola { let r = if t.deitado { Ret { x: r.x - self.rol, ..*r } } else { Ret { y: r.y - self.rol, ..*r } }; if perto(r) { titulo(r, s, *tam) } } }
                if !self.campo.texto.is_empty() && self.vis.is_empty() { self.rotulo("Nenhum programa. Enter procura nos arquivos.", Ret::novo(l.x + 12., l.y + 6., l.w - 24., 30.), 12., false, false, if t.lado == Lado::Tela { Cor::BRANCO } else { self.tinta(Alvo::Todos, 0.) }) }
                let m = t.max_rol(); if m > 0. && !t.deitado { let h = (l.a * l.a / t.conteudo).max(24.); let y = l.y + (l.a - h) * (self.rol / m); let c = self.tinta(Alvo::App(0), 0.); p.cheio(Ret::novo(l.dir() - 7., y + 2., 4., h - 4.), 2., c.com(0.45), c.com(0.35)) }
            });
        }
        if t.pagina { let n = (t.conteudo / l.w).round() as usize; if n > 1 { let atual = (self.rol / l.w).round() as usize; for i in 0..n { let c = Cor::BRANCO.com(if i == atual { 0.95 } else { 0.35 }); p.disco(l.x + l.w / 2. + (i as f32 - (n as f32 - 1.) / 2.) * 18., l.base() + 16., 4., 4., c, c) } } }
    }
    fn mostrar(&mut self, dc: HDC, r: RECT) {
        let e = self.e; if self.suja.replace(false) { self.pintar(Ret::novo(r.left as f32 / e, r.top as f32 / e, (r.right - r.left) as f32 / e, (r.bottom - r.top) as f32 / e)) } let s = &self.pincel.sup; let (w, a) = (r.right - r.left, r.bottom - r.top); let k = self.pose.alfa;
        unsafe {
            if k < 0.995 && !self.solta() {
                if self.fumaca.is_none() { self.fumaca = win::Superficie::nova(s.w, s.a).ok() } if let Some(f) = &self.fumaca { let _ = PatBlt(f.dc, r.left, r.top, w, a, BLACKNESS); let _ = GdiAlphaBlend(f.dc, r.left, r.top, w, a, s.dc, r.left, r.top, w, a, BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (k * 255.) as u8, AlphaFormat: AC_SRC_ALPHA as u8 }); let _ = BitBlt(dc, r.left, r.top, w, a, Some(f.dc), r.left, r.top, SRCCOPY); return; }
            }
            let _ = BitBlt(dc, r.left, r.top, w, a, Some(s.dc), r.left, r.top, SRCCOPY);
        }
    }
}

/// Desenho pequeno de um estilo, para a escolha na janela de personalizacao: a tela, o menu e as pecas nos lugares certos.
pub fn miniatura(p: &Pincel, r: Ret, quais: MenuIni, t: &Tema) {
    let q = quais.no(t.estilo); let (w, a) = (1040., 640.); let m = planta(q, &Dados { letras: &[], grupos: 0, pasta: None, apps: 40, fixos: 14, busca: q == MenuIni::Spotlight, todos: false, w, a }); let k = (r.w / w).min(r.a / a); let (ox, oy) = (r.x + (r.w - w * k) / 2., r.y + (r.a - a * k) / 2.); let b = |a: f32| Cor::BRANCO.com(a);
    let tela = Ret::novo(ox, oy, w * k, a * k); p.cheio(tela, 3., cor(0x6FB8EC), cor(0x4E9A58)); let (mx, my) = match m.lado { Lado::Canto => (8., a - m.a - 8.), Lado::Centro => ((w - m.w) / 2., a - m.a - 8.), Lado::Tela => (0., 0.), Lado::Alto => ((w - m.w) / 2., a * 0.16) };
    let z = |r: Ret| Ret::novo(ox + (mx + r.x) * k, oy + (my + r.y) * k, (r.w * k).max(1.), (r.a * k).max(1.)); let c = |h: u32| cor(h); let caixa = z(Ret::novo(0., 0., m.w, m.a));
    let (f1, f2) = match q { MenuIni::Xp => (c(0x3B8BF0), c(0x0F47AF)), MenuIni::Win95 => (c(0xC0C0C0), c(0xC0C0C0)), MenuIni::Metro => (mistura(t.orbe_escuro, Cor::PRETO, 0.45), mistura(t.orbe_escuro, Cor::PRETO, 0.6)), MenuIni::Win10 => (c(0x24272C), c(0x1B1D21)), MenuIni::Launchpad => (Cor::PRETO.com(0.45), Cor::PRETO.com(0.5)), MenuIni::Win7 => (c(0x5E7F9E).com(0.9), c(0x2C4660).com(0.9)), MenuIni::Vista => (c(0x3A4652), c(0x0C1014)), MenuIni::Bolhas => (t.orbe_claro.com(0.8), t.orbe_escuro.com(0.9)), _ => (t.vidro.com(0.8), t.vidro.com(0.92)) };
    p.dentro(tela, 3., || {
        p.cheio(caixa, 2., f1, f2); if matches!(q, MenuIni::Win7 | MenuIni::Vista) { p.cheio(z(Ret::novo(8., 8., 260., m.a - 16.)), 1., b(1.), b(0.95)) } if q == MenuIni::Xp { p.cheio(z(Ret::novo(2., 65., 209., m.a - 109.)), 0., b(1.), b(1.)); p.cheio(z(Ret::novo(211., 65., m.w - 213., m.a - 109.)), 0., c(0xD3E5FA), c(0xD3E5FA)) } if q == MenuIni::Win95 { p.cheio(z(Ret::novo(4., 4., 24., m.a - 8.)), 0., c(0x1084D0), c(0x000080)) }
        let escuro = matches!(q, MenuIni::Win7 | MenuIni::Vista | MenuIni::Xp | MenuIni::Win95); let vivas = [0x3C9DE8, 0xF2A33C, 0x57B84A, 0xD9534F, 0x8E63CE, 0x2BB5A8];
        for (i, x) in m.pecas.iter().enumerate().filter(|(_, x)| m.aparece(x, 0.)) {
            let v = z(x.r); let viva = c(vivas[i % 6]); let risca = |v: Ret, c: Cor| p.cheio(Ret::novo(v.x, v.y + v.a * 0.36, v.w, (v.a * 0.3).max(0.8)), 0., c, c);
            match x.j { Jeito::Azulejo => p.cheio(v, 0., viva, viva), Jeito::Grade | Jeito::Bolha => { let s = v.w.min(v.a) * 0.55; let o = Ret::novo(v.x + (v.w - s) / 2., v.y, s, s); p.cheio(o, if x.j == Jeito::Bolha { s / 2. } else { s * 0.2 }, viva, viva) } Jeito::Linha => { let s = v.a * 0.75; p.cheio(Ret::novo(v.x, v.y, s, s), 0.5, viva, viva); risca(Ret::novo(v.x + s * 1.5, v.y, (v.w - s * 1.5) * 0.6, v.a), if escuro { Cor::PRETO.com(0.4) } else { b(0.55) }) } Jeito::Simbolo => { let s = v.a * 0.5; p.cheio(Ret::novo(v.x + s / 2., v.y + s / 2., s, s), s / 2., b(0.7), b(0.7)) } _ => risca(Ret { w: v.w * 0.7, ..v }, if x.a == Alvo::Energia { c(0xE0654A) } else if matches!(q, MenuIni::Win95) || q == MenuIni::Xp { Cor::PRETO.com(0.4) } else if x.a == Alvo::Todos && escuro { Cor::PRETO.com(0.3) } else { b(0.6) }) }
        }
        if let Some(s) = m.busca { let v = z(s); p.cheio(v, 1.5, b(if q == MenuIni::Spotlight { 0.35 } else { 0.9 }), b(if q == MenuIni::Spotlight { 0.35 } else { 0.9 })) } if let Some(s) = m.pessoa { let v = z(s); p.cheio(v, 1.5, t.orbe_claro.com(1.), t.orbe_escuro.com(1.)) }
        p.borda(caixa, 2., b(0.6), b(0.35), 0.8)
    }); p.borda(tela, 3., Cor::PRETO.com(0.45), Cor::PRETO.com(0.45), 1.)
}

fn com<R>(f: impl FnOnce(&mut Menu) -> R) -> Option<R> { M.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.as_mut().map(f))) }

/// Menu no vidro do tema; devolve o numero escolhido (0 = nenhum). Enquanto ele esta aberto o Iniciar nao fecha.
fn escolher(hw: HWND, itens: &[(&str, &'static str)]) -> usize { escolher_de(hw, itens.iter().enumerate().map(|(i, (s, ic))| menu::Item::novo(i + 1, s).simb(ic)).collect()) }
fn escolher_de(hw: HWND, itens: Vec<menu::Item>) -> usize {
    let Some((t, e)) = com(|m| { m.ocupado = true; (m.tema.clone(), m.e) }) else { return 0 }; let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } let area = win::monitor_de(&RECT { left: p.x, top: p.y, right: p.x + 1, bottom: p.y + 1 }).1;
    let r = menu::mostrar(p.x, p.y, area, e, &t, itens);
    if r == 0 { unsafe { let _ = SetForegroundWindow(hw); } } com(|m| m.ocupado = false); r
}

/// 1 bloquear, 2 sair, 3 reiniciar, 4 desligar.
pub fn energizar(n: usize) { if n == 1 { unsafe { let _ = windows::Win32::System::Shutdown::LockWorkStation(); } } else if (2..=4).contains(&n) { let _ = std::process::Command::new(crate::modelo::sistema("shutdown.exe")).args([&["/l"][..], &["/r", "/t", "0"], &["/s", "/t", "0"]][n - 2]).spawn(); } }
fn fazer(hw: HWND, f: Feito) {
    match f {
        Feito::Nada => {}
        Feito::Fechar => fechar(),
        Feito::Admin(s) => { fechar(); win::abrir_como_admin(s) }
        Feito::Texto => { let n = escolher(hw, &[("Desfazer", "\u{E7A7}"), ("Recortar", "\u{E8C6}"), ("Copiar", "\u{E8C8}"), ("Colar", "\u{E77F}"), ("Selecionar tudo", "\u{E8B3}")]); if n > 0 { unsafe { let _ = SetForegroundWindow(hw); } com(|m| m.editar(hw, [Edita::Desfazer, Edita::Recortar, Edita::Copiar, Edita::Colar, Edita::Tudo][n - 1])); } }
        Feito::Abrir(s) => { fechar(); win::abrir(s, vec![]); }
        Feito::Vazio => { let sim = com(|m| m.agrupa) == Some(true); if escolher_de(hw, vec![menu::Item::novo(1, "Separar os programas em grupos").marca(sim)]) == 1 { crate::aplicar(188, hw); com(|m| { m.agrupa = !sim; m.pasta = None; m.reordenar(); m.replanejar() }); } }
        Feito::Energia => { let n = escolher(hw, &[("Bloquear", "\u{E72E}"), ("Sair da conta", "\u{F3B1}"), ("Reiniciar", "\u{E777}"), ("Desligar", "\u{E7E8}")]); if n == 0 { return; } fechar(); energizar(n) }
        Feito::Opcoes(nome, id, fixo) => { let alvo = if fixo { id.clone() } else { format!("shell:AppsFolder\\{id}") }; let mut l = vec![menu::Item::novo(1, "Abrir").simb("\u{E8A7}"), menu::Item::novo(2, "Executar como administrador").simb("\u{E7EF}")];
            if !fixo { l.push(menu::Item::novo(3, "Fixar na barra").simb("\u{E718}")); if com(|m| m.agrupa) == Some(true) { let g = grupos::tipo(&simples(&nome), &id, &grupos::trocas()); l.push(menu::Item::com("Mover para o grupo", "\u{E8DE}", grupos::TIPOS.iter().enumerate().map(|(i, s)| menu::Item::novo(10 + i, s).marca(i == g)).collect())) } }
            match escolher_de(hw, l) { n @ 10..=19 => { grupos::mover(&id, n - 10); com(|m| { m.reordenar(); m.replanejar() }); }
            1 => fazer(hw, Feito::Abrir(alvo)), 2 => { fechar(); win::abrir_como_admin(alvo) }
            3 => { fechar(); if !registro::fixar(&nome, "", &id, true, &crate::tema::pasta()) { unsafe { MessageBoxW(None, w!("O Windows não deixou fixar esse app."), w!("Lumaero"), MB_ICONWARNING); } } } _ => {}
        } },
    }
}

pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (x, y) = ((l.0 & 0xffff) as i16 as i32, (l.0 >> 16 & 0xffff) as i16 as i32);
    if matches!(m, WM_LBUTTONDOWN..=WM_RBUTTONUP | WM_MOUSEMOVE | WM_MOUSEWHEEL | WM_CHAR | WM_KEYDOWN) && com(|m| m.saindo.is_some()) == Some(true) { return LRESULT(0); }
    if matches!(m, WM_LBUTTONDOWN..=WM_RBUTTONUP | WM_MOUSEMOVE | WM_MOUSEWHEEL | WM_CHAR | WM_KEYDOWN) { com(|m| m.acelerar()); }
    let f = match m {
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => { if com(|m| { let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(hw, &mut ps); m.mostrar(dc, ps.rcPaint); let _ = EndPaint(hw, &ps); }).is_none() { return DefWindowProcW(hw, m, wp, l); } None }
        WM_TIMER | PASSO => { if com(|m| m.quadro()) == Some(true) { acabar() } else { let _ = UpdateWindow(hw); } None }
        // sobe so ate a barra, mesmo quando o Windows traz a janela ativa para a frente
        WM_WINDOWPOSCHANGING => { let p = &mut *(l.0 as *mut WINDOWPOS); let a = win::h(ACIMA.get()); if !p.flags.contains(SWP_NOZORDER) && ACIMA.get() != 0 && IsWindow(Some(a)).as_bool() { p.hwndInsertAfter = a } return LRESULT(0); }
        WM_CLOSE => Some(Feito::Fechar),
        WM_SETCURSOR if l.0 as u32 & 0xffff == HTCLIENT => { let mut q = POINT::default(); let _ = GetCursorPos(&mut q); let _ = ScreenToClient(hw, &mut q); let t = com(|m| m.marcando || m.planta.busca.is_some_and(|r| r.tem(q.x as f32 / m.e, q.y as f32 / m.e))); win::ponteiro(if t == Some(true) { IDC_IBEAM } else { IDC_ARROW }); return LRESULT(1); }
        WM_LBUTTONDOWN if com(|m| m.na_busca(x, y)) == Some(true) => com(|m| {
            let i = m.letra_em(x as f32 / m.e); let duplo = m.clicou.is_some_and(|c| c.elapsed().as_millis() < GetDoubleClickTime() as u128); m.clicou = if duplo { None } else { Some(Instant::now()) };
            if duplo { m.campo.palavra_em(i); m.piscar() } else { m.cursor(i, GetKeyState(VK_SHIFT.0 as i32) < 0); m.marcando = true; SetCapture(hw); } Feito::Nada
        }),
        WM_MOUSEMOVE if com(|m| m.marcando) == Some(true) => com(|m| { if wp.0 & 1 == 0 { m.marcando = false; let _ = ReleaseCapture(); } else { let i = m.letra_em(x as f32 / m.e); m.cursor(i, true) } Feito::Nada }),
        WM_LBUTTONUP if com(|m| std::mem::take(&mut m.marcando)) == Some(true) => { let _ = ReleaseCapture(); None }
        WM_RBUTTONUP if com(|m| m.na_busca(x, y)) == Some(true) => Some(Feito::Texto),
        WM_LBUTTONDOWN => com(|m| { m.aperta = m.planta.alvo(x as f32 / m.e, y as f32 / m.e, m.rol); m.sujar_peca(m.aperta); Feito::Nada }),
        WM_ACTIVATE if wp.0 & 0xffff == 0 => { if com(|m| m.ocupado) == Some(false) { let _ = PostMessageW(Some(hw), FECHAR, WPARAM(0), LPARAM(0)); } None }
        FECHAR => Some(Feito::Fechar),
        WM_MOUSEMOVE => com(|m| { let (x, y) = (x as f32 / m.e, y as f32 / m.e); m.luz = x; let a = m.planta.alvo(x, y, m.rol); if a != m.sobre { m.sujar_peca(m.sobre); m.sobre = a; m.sujar_peca(a); if a.is_some_and(|i| m.planta.pecas[i].rola) { let s = std::mem::replace(&mut m.sel, a); m.sujar_peca(s) } } else if a.is_some_and(|i| matches!(m.planta.pecas[i].j, Jeito::Linha | Jeito::Lugar)) && !m.quais.opaco() { m.sujar_peca(a) } Feito::Nada }),
        WM_MOUSEWHEEL => com(|m| { m.rolar((wp.0 >> 16 & 0xffff) as i16 as f32); Feito::Nada }),
        // na tela cheia, clicar no vazio fecha
        WM_LBUTTONUP => com(|m| { let a = m.aperta.take(); m.sujar_peca(a); match m.planta.alvo(x as f32 / m.e, y as f32 / m.e, m.rol) { Some(i) => m.usar(i), None if m.planta.lado == Lado::Tela && m.pasta.is_some() => { m.abrir_pasta(None); Feito::Nada } None if m.planta.lado == Lado::Tela && !m.planta.busca.is_some_and(|r| r.tem(x as f32 / m.e, y as f32 / m.e)) => Feito::Fechar, None => Feito::Nada } }),
        WM_RBUTTONUP => com(|m| { let a = m.planta.alvo(x as f32 / m.e, y as f32 / m.e, m.rol); a.map_or(Feito::Vazio, |i| m.opcoes(i)) }),
        WM_CHAR => com(|m| { if let Some(c) = char::from_u32(wp.0 as u32).filter(|c| !c.is_control()) { let s = m.campo.inserir(c.encode_utf8(&mut [0; 4])); m.mudou(s) } Feito::Nada }),
        WM_KEYDOWN => { let t = |k: VIRTUAL_KEY| GetKeyState(k.0 as i32) < 0; com(|m| m.teclar(hw, VIRTUAL_KEY(wp.0 as u16), t(VK_CONTROL) && !t(VK_MENU), t(VK_SHIFT))) }
        _ => return DefWindowProcW(hw, m, wp, l),
    };
    if let Some(f) = f { fazer(hw, f) } LRESULT(0)
}

/// Poe o texto na area de transferencia.
fn copiar(hw: HWND, s: &str) -> bool {
    use windows::Win32::System::{DataExchange::*, Memory::*}; let t: Vec<u16> = s.encode_utf16().chain([0]).collect();
    unsafe { if OpenClipboard(Some(hw)).is_err() { return false; } let ok = (|| { EmptyClipboard().ok()?; let g = GlobalAlloc(GMEM_MOVEABLE, t.len() * 2).ok()?; let p = GlobalLock(g) as *mut u16; if p.is_null() { return None; } std::ptr::copy_nonoverlapping(t.as_ptr(), p, t.len()); let _ = GlobalUnlock(g); SetClipboardData(13, Some(HANDLE(g.0))).ok() })().is_some(); let _ = CloseClipboard(); ok }
}
/// Texto copiado, para Ctrl+V na busca.
fn colado(hw: HWND) -> String {
    use windows::Win32::System::{DataExchange::*, Memory::*};
    unsafe { if OpenClipboard(Some(hw)).is_err() { return String::new(); } let t = GetClipboardData(13).ok().and_then(|h| { let g = HGLOBAL(h.0); let p = GlobalLock(g) as *const u16; if p.is_null() { return None; } let max = GlobalSize(g) / 2; let v: Vec<u16> = (0..max.min(200)).map(|i| *p.add(i)).take_while(|c| *c != 0).collect(); let _ = GlobalUnlock(g); Some(String::from_utf16_lossy(&v)) }); let _ = CloseClipboard(); t.unwrap_or_default() }
}

// ---------- tecla Windows ----------
thread_local! { static SOZINHA: Cell<bool> = const { Cell::new(false) }; static GANCHO: Cell<Option<HHOOK>> = const { Cell::new(None) }; static AVISAR: Cell<isize> = const { Cell::new(0) }; static ACIMA: Cell<isize> = const { Cell::new(0) }; }

/// So repara se a tecla Windows foi apertada sozinha. Nenhuma outra tecla e guardada.
unsafe extern "system" fn gancho(n: i32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let passa = || CallNextHookEx(None, n, wp, l); if n != 0 { return passa(); } let k = &*(l.0 as *const KBDLLHOOKSTRUCT); if k.flags.contains(LLKHF_INJECTED) { return passa(); }
    let win = k.vkCode == VK_LWIN.0 as u32 || k.vkCode == VK_RWIN.0 as u32; let solta = k.flags.contains(LLKHF_UP);
    // Ctrl+Esc tambem abre o Iniciar; com Shift e o Gerenciador de Tarefas, com Alt e do Windows
    let baixo = |k: VIRTUAL_KEY| GetAsyncKeyState(k.0 as i32) < 0; if k.vkCode == VK_ESCAPE.0 as u32 && !solta && baixo(VK_CONTROL) && !baixo(VK_SHIFT) && !baixo(VK_MENU) { let _ = PostMessageW(Some(win::h(AVISAR.get())), TECLA, WPARAM(0), LPARAM(0)); return LRESULT(1); }
    if !solta { SOZINHA.set(win && (SOZINHA.get() || GetAsyncKeyState(k.vkCode as i32) >= 0)); return passa(); }
    if !win || !SOZINHA.replace(false) { return passa(); }
    // uma tecla sem funcao no meio faz o Windows nao abrir o Iniciar dele
    let t = |v: u16, f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(v), dwFlags: f, ..Default::default() } } };
    let s = [t(0xE8, KEYBD_EVENT_FLAGS(0)), t(0xE8, KEYEVENTF_KEYUP), t(k.vkCode as u16, KEYEVENTF_KEYUP | KEYEVENTF_EXTENDEDKEY)]; if SendInput(&s, size_of::<INPUT>() as i32) != 3 { return passa(); }
    let _ = PostMessageW(Some(win::h(AVISAR.get())), TECLA, WPARAM(0), LPARAM(0)); LRESULT(1)
}
pub fn tecla(liga: bool, aviso: HWND) {
    AVISAR.set(aviso.0 as isize);
    unsafe { match (liga, GANCHO.get()) { (true, None) => GANCHO.set(GetModuleHandleW(None).ok().and_then(|m| SetWindowsHookExW(WH_KEYBOARD_LL, Some(gancho), Some(m.into()), 0).ok())), (false, Some(g)) => { let _ = UnhookWindowsHookEx(g); GANCHO.set(None) } _ => {} } }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn cobaia(q: MenuIni, t: &Tema, fixos: usize, espera: bool) -> Menu {
        let apps = APPS.lock().unwrap().clone(); let f = apps.iter().step_by(4).take(fixos).map(|a| (a.0.clone(), format!("shell:AppsFolder\\{}", a.1))).collect(); let mut m = Menu::novo(HWND::default(), Vidro::vazio(), q.no(t.estilo), (1366., 736.), if q.no(t.estilo).inteiro() { 32. } else { 0. }, apps, f, t, 1.).unwrap(); m.icone = Icone::Win7; m.mon = RECT { right: 1366, bottom: 768, ..Default::default() }; (m.topo, m.canto) = (736, 6); m.posicionar(); m.ini = Instant::now() - std::time::Duration::from_secs(1); if espera { m.carregar() } m
    }
    impl Menu { fn carregar(&mut self) { for _ in 0..400 { self.quadro(); if self.icones.len() == self.pedidos.len() && self.rol == self.rol_fim { break } std::thread::sleep(std::time::Duration::from_millis(10)) } } }
    fn lista_pronta() { atualizar_lista(); for _ in 0..100 { if !APPS.lock().unwrap().is_empty() { break } std::thread::sleep(std::time::Duration::from_millis(50)) } }
    /// Todos os menus sobre um fundo inventado, e quanto custa cada desenho. SAIDA=pasta cargo test menus_iniciar -- --ignored
    #[test] #[ignore] fn menus_iniciar() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } lista_pronta(); let pasta = std::env::var("SAIDA").unwrap(); let temas = Tema::todos(); let (w, a) = (1366usize, 768usize); let acha = |e: Estilo, n: usize| temas.iter().filter(|t| t.estilo == e).nth(n).unwrap();
        let casos = [(MenuIni::Win7, acha(Estilo::Win7, 0), ""), (MenuIni::Vista, acha(Estilo::Vista, 0), ""), (MenuIni::Xp, acha(Estilo::Win7, 0), ""), (MenuIni::Win95, acha(Estilo::Metal, 0), ""), (MenuIni::Metro, acha(Estilo::Win7, 0), ""), (MenuIni::Win10, acha(Estilo::Neon, 0), ""), (MenuIni::Win11, acha(Estilo::Liquid, 0), ""), (MenuIni::Launchpad, acha(Estilo::Mac, 1), ""), (MenuIni::Spotlight, acha(Estilo::Mac, 0), "con"), (MenuIni::Bolhas, acha(Estilo::Frutiger, 0), ""), (MenuIni::Lista, acha(Estilo::Mac, 1), ""), (MenuIni::Lumaero, acha(Estilo::Frutiger, 1), ""), (MenuIni::Win7, acha(Estilo::Win7, 1), "win"), (MenuIni::Metro, acha(Estilo::Frutiger, 0), "e")];
        for (k, (q, t, busca)) in casos.into_iter().enumerate() {
            let mut m = cobaia(q, t, 14, true); if !busca.is_empty() { m.campo.texto = busca.into(); m.buscar(); m.carregar() } m.sobre = m.planta.pecas.iter().position(|p| matches!(p.a, Alvo::App(2) | Alvo::Fixo(2))); m.luz = m.sobre.map_or(0., |i| m.planta.pecas[i].r.x + 30.);
            let tudo = Ret::novo(0., 0., m.planta.w, m.planta.a); let mede = |r: Ret| { let i = Instant::now(); for _ in 0..8 { m.pintar(r) } i.elapsed().as_secs_f32() * 125. }; let um = m.sobre.map_or(0., |i| mede(m.planta.onde(&m.planta.pecas[i], 0.))); println!("{q:?}: inteiro {:.1} ms, um item {um:.1} ms, {} icones", mede(tudo), m.icones.len());
            let r = t.receita_painel(); let px = m.pincel.sup.pixels(); let (lx, ly, lw, la) = (m.onde.left as usize, m.onde.top as usize, m.planta.w as usize, m.planta.a as usize); let mut out = vec![255u8; w * a * 4];
            for y in 0..a { for x in 0..w { let (fx, fy) = (x as f32 / w as f32, y as f32 / a as f32); let ceu = [235. - 150. * fy, 190. - 40. * fy, 80. + 70. * fx]; let o = (y * w + x) * 4; let dentro = x >= lx && x < lx + lw && y >= ly && y < ly + la; for (c, v) in [r.cor.b, r.cor.g, r.cor.r].iter().enumerate() { out[o + c] = if dentro { let s = &px[((y - ly) * m.pincel.sup.w as usize + x - lx) * 4..][..4]; let f = ceu[c] * (1. - r.cor.a) + v * 255. * r.cor.a; (s[c] as f32 + f * (1. - s[3] as f32 / 255.)).min(255.) as u8 } else { ceu[c] as u8 } } } }
            win::salvar_png(std::path::Path::new(&format!("{pasta}/menu_{k:02}.png")), &out, w as u32, a as u32).unwrap();
        }
    }
    /// Teclado e busca, em todos os estilos: digitar, andar ate o fim da lista, voltar e abrir o programa certo.
    #[test] fn teclado_anda_em_todos_os_menus() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let t = &Tema::todos()[0]; *APPS.lock().unwrap() = (0..90).map(|i| (format!("Programa {i:02}"), format!("id{i}"))).collect();
        for (q, _) in &MenuIni::TODOS[1..] {
            let mut m = cobaia(*q, t, 9, false); m.campo.texto = "programa".into(); m.buscar(); assert_eq!(m.sel.map(|i| m.planta.pecas[i].a), Some(Alvo::App(0)), "{q:?}"); for _ in 0..200 { m.selecionar(1) } let i = m.sel.unwrap(); assert_eq!(m.planta.pecas[i].a, Alvo::App(89), "{q:?}"); m.rol = m.rol_fim; assert!(m.planta.aparece(&m.planta.pecas[i], m.rol), "{q:?}");
            assert!(matches!(m.usar(i), Feito::Abrir(s) if s == "shell:AppsFolder\\id89")); let b = m.planta.passo.1; for _ in 0..200 { m.selecionar(-b) } let i = m.sel.unwrap(); assert!(m.planta.pecas[i].r.y - m.planta.lista.y < 60., "{q:?}"); m.campo.texto = "42".into(); m.buscar(); let i = m.sel.unwrap(); assert!(matches!(m.usar(i), Feito::Abrir(s) if s.ends_with("id42")), "{q:?}");
            for _ in 0..50 { m.rolar(-120.); m.rol = m.rol_fim } assert!(m.rol_fim <= m.planta.max_rol()); m.campo.texto.clear(); m.buscar(); if let Some(i) = m.planta.pecas.iter().position(|p| p.a == Alvo::Todos) { m.usar(i); assert_eq!(m.planta.fila().len(), 90, "{q:?}") }
        }
    }
    /// Em toda tela, barra e menu: dentro do monitor, sem cobrir a barra nem a de cima.
    #[test] fn enquadra_em_toda_tela() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); }
        let t = &Tema::todos()[0]; for (q, _) in &MenuIni::TODOS[1..] { for (mon, topo, teto) in [(RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, 1048, 0), (RECT { left: 1920, top: 195, right: 3286, bottom: 963 }, 931, 195), (RECT { left: 1920, top: 195, right: 3286, bottom: 963 }, 900, 223)] { for canto in [0, 300, 700, 1300] { for busca in ["", "zz"] {
            let e = 1.; let espaco = ((mon.right - mon.left) as f32, (topo - if q.inteiro() { mon.top } else { teto }) as f32); let extra = if q.inteiro() { (mon.bottom - topo) as f32 } else { 0. }; let apps: Vec<_> = (0..90).map(|i| (format!("App {i:02}"), format!("nada{i}"))).collect();
            let mut m = Menu::novo(HWND::default(), Vidro::vazio(), *q, espaco, extra, apps, vec![], t, e).unwrap(); (m.mon, m.topo, m.teto, m.canto, m.solta_da_borda) = (mon, topo, teto, mon.left + canto, teto > mon.top); m.campo.inserir(busca); m.buscar(); let r = m.onde; let nome = format!("{q:?} {topo} {canto} {busca} {r:?}");
            if q.inteiro() { assert_eq!(r, mon, "{nome}") } else { assert!(r.left >= mon.left && r.right <= mon.right && r.top >= teto && r.bottom <= topo, "{nome}") }
        } } } }
    }
    /// Teclado na busca: copiar e colar ficam de fora para nao mexer no que a pessoa copiou.
    #[test] fn atalhos_da_busca() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let mut m = cobaia(MenuIni::Win7, &Tema::todos()[0], 0, false); let h = HWND::default(); for c in ["b", "l", "o", "c", "o"] { let s = m.campo.inserir(c); m.mudou(s) } let n = |m: &mut Menu, k, c, s| { m.teclar(h, k, c, s); };
        n(&mut m, VK_A, true, false); assert_eq!(m.campo.marcado(), "bloco"); n(&mut m, VK_LEFT, false, false); assert_eq!(m.campo.cur, 0); n(&mut m, VK_RIGHT, false, true); assert_eq!(m.campo.marcado(), "b"); n(&mut m, VK_END, false, false); n(&mut m, VK_BACK, true, false); assert!(m.campo.texto.is_empty()); n(&mut m, VK_Z, true, false); assert_eq!(m.campo.texto, "bloco");
        let (r, _) = m.linha_da_busca().unwrap(); assert_eq!((m.letra_em(r.x - 5.), m.letra_em(r.x + 200.)), (0, 5)); assert!(matches!(m.teclar(h, VK_ESCAPE, false, false), Feito::Nada)); assert!(matches!(m.teclar(h, VK_ESCAPE, false, false), Feito::Fechar));
    }
    /// Em qualquer mistura de menu e animacao: comeca escondido, termina parado no lugar e, na saida, some.
    #[test] fn entrada_e_saida() {
        for (m, _) in Movimento::TODOS { if m != Movimento::Nada { let a = pose(m, 0., false); assert!(a.alfa < 0.05 || a.abre < 0.05, "{m:?} {a:?}"); let z = pose(m, 1., true); assert!(z.alfa < 0.05 || z.abre < 0.05, "{m:?} {z:?}") } assert_eq!(pose(m, 1., false), PARADO); for i in 0..=50 { for s in [true, false] { let q = pose(m, i as f32 / 50., s); assert!((-12. ..=66.).contains(&q.dy) && (0. ..=1.).contains(&q.alfa) && (0. ..=1.).contains(&q.abre), "{m:?} {q:?}") } } }
        assert_eq!(letras_de(&[("7-Zip".into(), String::new()), ("Água".into(), String::new()), ("Arke".into(), String::new()), ("Bloco".into(), String::new())]), [(0, "#".to_string()), (1, "A".into()), (3, "B".into())]);
    }
    /// Quanto custa um quadro no meio da animacao, e como ele fica. SAIDA=pasta cargo test menus_animados -- --ignored
    #[test] #[ignore] fn menus_animados() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } lista_pronta(); let t = &Tema::todos()[0]; let pasta = std::env::var("SAIDA").unwrap();
        for (q, _) in &MenuIni::TODOS[1..] { let mut m = cobaia(*q, t, 14, true); (m.entra, m.sai) = q.movimento(); m.viva = true; let mut l = vec![]; for p in [0.25, 0.5, 0.75] { m.pose = pose(m.entra, p, false); let i = Instant::now(); m.pintar(Ret::novo(0., 0., m.planta.w, m.planta.a)); l.push(i.elapsed().as_secs_f32() * 1000.); if p == 0.5 && m.solta() { let s = &m.pincel.sup; let mut px = s.pixels().to_vec(); for c in px.chunks_exact_mut(4) { let f = 255 - c[3] as u32; for (k, v) in c[..3].iter_mut().enumerate() { *v = (*v as u32 + [190, 140, 80][k] * f / 255).min(255) as u8 } c[3] = 255 } win::salvar_png(std::path::Path::new(&format!("{pasta}/anima_{q:?}.png")), &px, s.w as u32, s.a as u32).unwrap() } } println!("{q:?} {:?}: {:.1} {:.1} {:.1} ms", m.entra, l[0], l[1], l[2]) }
    }
    /// Os grupos em cada menu, fechados e com um aberto. SAIDA=pasta cargo test menus_com_grupos -- --ignored
    #[test] #[ignore] fn menus_com_grupos() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } lista_pronta(); let pasta = std::env::var("SAIDA").unwrap(); let ts = Tema::todos();
        for (q, k, aberto) in [(MenuIni::Win11, 0, false), (MenuIni::Win11, 0, true), (MenuIni::Bolhas, 6, false), (MenuIni::Launchpad, 11, false), (MenuIni::Launchpad, 11, true), (MenuIni::Win7, 0, false), (MenuIni::Lista, 0, false), (MenuIni::Metro, 0, false)] {
            let mut m = cobaia(q, &ts[k], 14, false); m.agrupa = true; m.todos = true; if aberto { m.pasta = Some(0) } m.reordenar(); assert!(aberto || (m.grupos.len() > 3 && m.vis.len() == m.apps.len())); m.replanejar(); m.carregar(); m.pintar(Ret::novo(0., 0., m.planta.w, m.planta.a));
            let s = &m.pincel.sup; let mut px = s.pixels().to_vec(); for c in px.chunks_exact_mut(4) { let f = 255 - c[3] as u32; for (k, v) in c[..3].iter_mut().enumerate() { *v = (*v as u32 + [190, 140, 80][k] * f / 255).min(255) as u8 } c[3] = 255 } win::salvar_png(std::path::Path::new(&format!("{pasta}/grupo_{q:?}_{aberto}.png")), &px, s.w as u32, s.a as u32).unwrap()
        }
    }
    #[test] fn busca_perdoa_acento_e_ordena() { let a: Vec<(String, String)> = ["Configurações", "Gerenciador de Configuração", "Paint", "Reconfigurar"].iter().map(|n| (n.to_string(), String::new())).collect(); assert_eq!(filtrar(&a, "CONFIGURAC"), [0, 1]); assert_eq!(filtrar(&a, "config"), [0, 1, 3]); assert_eq!(filtrar(&a, " ").len(), 4); assert!(filtrar(&a, "zzz").is_empty()); }
}
