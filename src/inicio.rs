//! Menu Iniciar proprio: programas, busca, pastas e desligar, no vidro do tema.
use crate::{launchpad::{self, Mesa, Solta}, campo::Campo, desenho::{Pincel, Ret}, estilo, grupos, icones::{self, Icone}, menu, modelo::cor_media, painel, plantas::{planta, Alvo, Dados, Jeito, Lado, MenuIni, Peca, Planta}, registro, teclado::{Numero, Sinal}, tema::{Cor, Estilo, Movimento, Tema}, vidro::Vidro, win};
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
    let l: Vec<String> = mais.into_iter().chain((0..LUGARES.len()).map(icone_do_lugar)).chain(APPS.lock().map(|a| a.iter().map(|a| format!("shell:AppsFolder\\{}", a.1)).collect::<Vec<_>>()).unwrap_or_default()).collect(); let falta: Vec<(i32, String)> = tams.iter().flat_map(|px| l.iter().map(|s| (*px, s.clone()))).filter(|(px, s)| guardada(s, *px).is_none() && !s.contains(['\n', '\r'])).collect();
    if !falta.is_empty() && pedir_fora(&falta).is_none() { for (px, s) in &falta { figura_de(s, *px); } }
}
/// Ler centenas de icones faz o Windows deixar uns 40 MB dentro do programa. Outro processo le, entrega so os pixels e fecha.
fn pedir_fora(falta: &[(i32, String)]) -> Option<()> {
    use std::{io::{Read, Write}, os::windows::process::CommandExt, process::{Command, Stdio}};
    #[cfg(not(test))] let exe = std::env::current_exe().ok()?; #[cfg(test)] let exe = std::env::var("LUMAERO_EXE").ok()?;
    // 0x4000: prioridade abaixo do normal
    let mut f = Command::new(exe).arg("--icones").creation_flags(0x4000).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let lista: String = falta.iter().map(|(px, s)| format!("{px}\t{s}\n")).collect(); let foi = f.stdin.take()?.write_all(lista.as_bytes()).is_ok(); let mut sai = std::io::BufReader::new(f.stdout.take()?); let mut n = 0;
    if foi { for (px, s) in falta {
        let mut t = [0u8; 4]; if sai.read_exact(&mut t).is_err() { break; } let t = u32::from_le_bytes(t) as usize; if t != 0 && t != (px * px * 4) as usize { break; } let mut v = vec![0u8; t]; if sai.read_exact(&mut v).is_err() { break; }
        if let Ok(mut l) = FIGURAS.lock() { l.insert((s.clone(), *px), (t > 0).then(|| Arc::new(v))); } n += 1;
    } }
    if n < falta.len() { let _ = f.kill(); } let _ = f.wait(); (n > 0).then_some(())
}
/// O outro lado: recebe `tamanho<tab>programa` por linha e devolve os pixels de cada um, na mesma ordem.
pub fn entregar_icones() -> std::io::Result<()> {
    use std::io::{Read, Write}; let mut l = String::new(); std::io::stdin().read_to_string(&mut l)?; let mut sai = std::io::BufWriter::new(std::io::stdout().lock());
    for (px, s) in l.lines().filter_map(|l| l.split_once('\t')) { let px: i32 = px.parse().unwrap_or(32); let v = win::icone(s, px).filter(|v| v.len() == (px * px * 4) as usize).unwrap_or_default(); sai.write_all(&(v.len() as u32).to_le_bytes())?; sai.write_all(&v)?; } sai.flush()
}
/// Prepara em segundo plano os icones do menu `quais` nas escalas `es`.
pub fn aquecer(quais: MenuIni, es: Vec<f32>, fixos: Vec<String>) {
    let ic = planta(quais, &Dados { letras: &[], grupos: 0, pasta: None, apps: 1, fixos: 1, recentes: 0, busca: false, todos: false, fiel: false, na_barra: false, casas: &[], w: 1366., a: 700. }).icone; let mut t: Vec<i32> = es.into_iter().map(|e| tamanho(ic, e)).collect(); t.sort(); t.dedup(); if let Ok(mut q) = QUERO.lock() { if q.0 == t && q.1 == fixos { return; } *q = (t, fixos) }
    std::thread::spawn(|| unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); esquentar(); CoUninitialize() });
}

/// Minusculas e sem acento, para a busca perdoar.
fn simples(s: &str) -> String { s.to_lowercase().chars().map(|c| match c { 'á' | 'à' | 'ã' | 'â' | 'ä' => 'a', 'é' | 'ê' | 'è' => 'e', 'í' | 'ì' => 'i', 'ó' | 'õ' | 'ô' | 'ö' => 'o', 'ú' | 'ü' => 'u', 'ç' => 'c', c => c }).collect() }
/// Primeiro quem comeca com o texto, depois quem tem uma palavra que comeca, depois o resto.
fn filtrar(apps: &[(String, String)], f: &str) -> Vec<usize> {
    let f = simples(f.trim()); if f.is_empty() { return (0..apps.len()).collect(); }
    let mut v: Vec<(u8, usize)> = apps.iter().enumerate().filter_map(|(i, a)| { let n = simples(&a.0); if n.starts_with(&f) { Some((0, i)) } else if n.split_whitespace().any(|p| p.starts_with(&f)) { Some((1, i)) } else if n.contains(&f) { Some((2, i)) } else { None } }).collect(); v.sort(); v.into_iter().map(|x| x.1).collect()
}

/// Programas e paginas de configuracao juntos, os que combinam melhor primeiro. As paginas vem numeradas depois dos programas.
fn filtrar_tudo(apps: &[(String, String)], f: &str) -> Vec<usize> {
    let mut v: Vec<(u8, bool, usize)> = filtrar(apps, f).into_iter().map(|i| { let (n, b) = (simples(&apps[i].0), simples(f.trim())); (if n.starts_with(&b) { 0 } else if n.split_whitespace().any(|p| p.starts_with(&b)) { 1 } else { 2 }, false, i) }).collect();
    v.extend(painel::procurar(f, simples).into_iter().map(|(n, i)| (n, true, apps.len() + i))); v.sort_by_key(|x| (x.0, x.1)); v.into_iter().map(|x| x.2).collect()
}
/// Lugar do resultado de uma conta em `vis`, e a marca de que usar e copiar.
const CONTA: usize = usize::MAX; const COPIA: &str = "copiar:";
thread_local! { static COM_AJUSTES: Cell<bool> = const { Cell::new(false) }; }
/// A busca tambem mostra as configuracoes do Windows?
pub fn com_ajustes(sim: bool) { COM_AJUSTES.set(sim) }
/// O que abre uma pagina de configuracao.
fn pagina(i: usize) -> String { let s = painel::LISTA[i].1; if s.contains(':') { s.into() } else { crate::modelo::sistema(s) } }

#[derive(Clone, Copy, PartialEq, Debug)]
struct Pedido { chave: Alvo, px: i32 }
type Figura = Option<(ID2D1Bitmap, Cor)>;
/// O que o mouse esta arrastando: o programa (ou a pasta inteira), de onde saiu, onde esta e onde vai cair.
/// Um item da mesa so ocupa lugar se algo dele estiver instalado.
fn ocupa(x: &launchpad::Item, tem: &dyn Fn(&str) -> bool) -> bool { match x { launchpad::Item::App(a) => tem(a), launchpad::Item::Pasta { apps, .. } => apps.iter().any(|a| tem(a)), launchpad::Item::Quebra => false } }
struct Leva { id: Option<String>, peca: usize, de: (f32, f32), desde: Instant, xy: (f32, f32), anda: bool, solta: Option<Solta>, borda: Option<Instant>, /// O lugar vago que acompanha o arraste.
    vao: usize, /// Ja entrou ou saiu de uma pasta neste arraste (falta gravar); o mouse ja passou por dentro da pasta aberta; a pasta sob o mouse e desde quando.
    fora: bool, dentro: bool, sob: Option<(usize, Instant)>, /// Onde o mouse descansa e desde quando: ate la nenhum icone sai do lugar.
    parou: ((f32, f32), Instant), /// Em que ponto do icone a pessoa pegou.
    pega: (f32, f32) }
/// `chave`: o que muda o desenho das pecas. `fundo`: so o vidro, sem a busca.
#[derive(Default)] struct Laminas { chave: u64, fundo: Option<ID2D1Bitmap>, paginas: HashMap<usize, ID2D1Bitmap> }
/// Arrastar no vazio puxa a pagina, como no celular: de onde saiu, a rolagem de antes, o ultimo ponto e a velocidade.
struct Dedo { de: f32, rol: f32, anda: bool, ultimo: (f32, Instant), vel: f32 }
/// Quanto o mouse fica parado, em milesimos, ate o nome inteiro aparecer.
const ESPERA: u128 = 550;
// Medidas tiradas quadro a quadro de gravacoes do Launchpad (macOS Big Sur).
/// Quanto segurar um icone, em milesimos, ate todos tremerem.
const SEGURA: u128 = 1000;
/// Quanto o mouse descansa com um icone na mao, em milesimos, ate os outros abrirem espaco.
const ASSENTA: u128 = 110;
/// Quanto dura, em segundos, um icone indo para a vaga nova; e um app entrando na pasta.
const DESLIZE: f32 = 0.33;
const ENGOLE: f32 = 0.25;
/// Quanto a pasta recem-criada espera, em milesimos, ate abrir sozinha.
const ABRE_NOVA: u128 = 700;
/// Quanto o icone escurece enquanto esta apertado ou na mao.
const ESCURO: f32 = 0.56;
/// Um vaivem do tremor, em segundos: o mesmo para todos, cada um em um ponto dele.
const TREMOR: f32 = 0.25;
/// A curva de sempre do Mac: sai rapido e freia devagar, cubic-bezier(.25, .1, .25, 1).
fn curva(p: f32) -> f32 { let b = |t: f32, c: f32, d: f32| 3. * c * t * (1. - t).powi(2) + 3. * d * t * t * (1. - t) + t * t * t; let (mut a, mut z) = (0f32, 1f32); for _ in 0..14 { let m = (a + z) / 2.; if b(m, 0.25, 0.25) < p { a = m } else { z = m } } if p >= 1. { 1. } else { b((a + z) / 2., 0.1, 1.) } }
struct Menu {
    dedo: Option<Dedo>,
    hwnd: HWND, vidro: Vidro, icone: Icone, seu: Option<(ID2D1Bitmap, f32, f32)>, pincel: Pincel, tema: Tema, e: f32,
    quais: MenuIni, planta: Planta, espaco: (f32, f32), mon: RECT, topo: i32, canto: i32, onde: RECT,
    apps: Vec<(String, String)>, fixos: Vec<(String, String)>, recentes: Vec<(String, String)>, vis: Vec<usize>, conta: Option<(String, String)>, campo: Campo, todos: bool, /// A busca inclui as configuracoes do Windows.
    ajustes: bool, paginas: Vec<(String, String)>,
    sel: Option<usize>, rol: f32, rol_fim: f32, sobre: Option<usize>, luz: f32,
    icones: HashMap<Alvo, Figura>, pedidos: HashSet<Alvo>, envia: Sender<(Pedido, String)>, recebe: Receiver<(Pedido, Pixels)>, nome: String, ini: Instant, ocupado: bool, fumaca: Option<win::Superficie>,
    /// Launchpad: a arrumacao da pessoa (ou a automatica, se ela ainda nao mexeu) e o que vai em cada lugar.
    /// Launchpad: quanto cada peca ainda esta longe do lugar dela, e a que acabou de sair da mao (passa por cima).
    desliza: HashMap<usize, (f32, f32)>, pousa: Option<usize>,
    mesa: Option<Mesa>, mexida: bool, casas: Vec<Alvo>, leva: Option<Leva>, renomeia: Option<usize>, roda: (f32, Option<Instant>, Option<Instant>),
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
    /// Foto da conta do Windows. `aba`: tudo, so aplicativos ou so configuracoes. `na_barra`: o texto aparece na caixa da barra.
    retrato: Option<ID2D1Bitmap>, aba: usize, na_barra: bool,
    /// Nome inteiro de quem esta com ele cortado: a peca sob o mouse, desde quando, e quanto o balao ja apareceu.
    balao: (Option<usize>, Instant, f32),
    /// Launchpad: segurar um icone faz todos tremerem, com um X para ocultar, ate clicar no vazio ou apertar Esc. `engole`: o soltar que ligou isso nao abre o app.
    treme: Option<Instant>, engole: bool,
    /// Pasta do Launchpad: de que ponto ela cresce, a pagina para onde volta, e se a selecao veio do teclado (o mouse nao acende nada, como no Mac).
    nasce: Option<(f32, f32)>, volta: f32, teclou: bool, /// Ultimo desenho do tremor: em monitor rapido, 60 por segundo bastam.
    tremeu: u128, /// O app embaixo do que esta na mao, com a moldura de pasta crescendo.
    mira: (Option<usize>, f32),
    /// O caminho de cada icone que desliza: de onde, para onde e ha quantos segundos.
    rota: HashMap<usize, ((f32, f32), (f32, f32), f32)>,
    /// O app que esta encolhendo para dentro de uma pasta (de onde e desde quando), e a pasta nova que vai abrir sozinha.
    /// As paginas do Launchpad ja desenhadas, para arrumar e virar sem refazer icones e nomes a cada quadro. `pede`: o mouse andou, e o proximo quadro desenha.
    laminas: RefCell<Laminas>, pede: bool,
    engolido: Option<(String, (f32, f32), Instant)>, nova: Option<(String, Instant)>, escuro: Cell<f32>,
}
/// Um instante da animacao: transparencia, deslocamento, quanto esta desenrolado e o andamento (0 a 1).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Pose { alfa: f32, dy: f32, abre: f32, p: f32 }
const PARADO: Pose = Pose { alfa: 1., dy: 0., abre: 1., p: 1. };
fn dura(m: Movimento, sai: bool) -> f32 { match (m, sai) { (Movimento::Nada, _) => 0., (Movimento::Mola, false) => 0.42, (Movimento::Cascata, false) => 0.44, (Movimento::Estouro, false) => 0.5, (Movimento::Zoom, false) => 0.27, (Movimento::Surgir, false) => 0.17, (_, false) => 0.21, (Movimento::Cascata | Movimento::Estouro, _) => 0.2, _ => 0.15 } }
const VIRADA: f32 = 0.2;
/// O quadro de uma pasta do Launchpad, do tamanho dos icones, e cada lugar dentro dele.
fn quadro_mac(r: Ret, k: f32) -> Ret { let s = 72. * k; Ret::novo(r.x + (r.w - s) / 2., r.y + 44. - s / 2., s, s) }
fn casinha(z: Ret, n: usize, borda: f32, k: usize) -> Ret { let (b, vao) = (z.w * borda, z.w * 0.06); let d = (z.w - 2. * b - (n as f32 - 1.) * vao) / n as f32; Ret::novo(z.x + b + (k % n) as f32 * (d + vao), z.y + b + (k / n) as f32 * (d + vao), d, d) }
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
enum Feito { Nada, /// Botao direito em uma pasta do Launchpad.
    Pasta(usize), Vazio, Fechar, Texto, Admin(String), Abrir(String), Energia, Arquivo(String), Opcoes(String, String, bool) }

/// Ha quantos milissegundos o menu fechou.
pub fn fechou_ha() -> Option<u128> { FECHOU.get().map(|t| t.elapsed().as_millis()) }
pub fn aberto() -> bool { M.with(|m| m.try_borrow().map_or(true, |m| m.as_ref().is_some_and(|m| m.saindo.is_none()))) }
pub fn aberto_em(mon: &RECT) -> bool { M.with(|m| m.try_borrow().is_ok_and(|m| m.as_ref().is_some_and(|m| m.saindo.is_none() && m.mon == *mon))) }
/// O menu aberto ocupa o monitor inteiro?
pub fn cobre(mon: &RECT) -> bool { M.with(|m| m.try_borrow().is_ok_and(|m| m.as_ref().is_some_and(|m| m.planta.lado == Lado::Tela && m.mon == *mon))) }
#[cfg(test)] pub fn mao() -> HWND { M.with(|m| m.borrow().as_ref().map_or(HWND::default(), |m| m.hwnd)) }
fn avisar() { let j = AVISAR.get(); if j != 0 { unsafe { let _ = PostMessageW(Some(win::h(j)), MUDOU, WPARAM(0), LPARAM(0)); } } }
/// Comeca a animacao de saida; a janela some sozinha no fim dela.
pub fn fechar() { let ja = com(|m| if m.saindo.is_none() { m.saindo = Some(Instant::now()); m.treme = None; m.folhas.take(); m.virada = None; m.acelerar(); FECHOU.set(Some(Instant::now())); dura(m.sai, true) == 0. } else { false }); avisar(); if ja == Some(true) { acabar() } }
fn acabar() { let m = M.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.take())); if let Some(m) = m { let h = m.hwnd; drop(m); unsafe { let _ = DestroyWindow(h); } } }

/// Carrega icones fora da linha principal, para o menu abrir na hora. Termina sozinho quando o menu fecha.
fn carregador() -> (Sender<(Pedido, String)>, Receiver<(Pedido, Pixels)>) {
    let (envia, pega) = channel::<(Pedido, String)>(); let (devolve, recebe) = channel();
    std::thread::spawn(move || unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); for (p, s) in pega { if devolve.send((p, figura_de(&s, p.px))).is_err() { break; } } CoUninitialize(); }); (envia, recebe)
}

/// De onde o menu nasce: `x` e a esquerda do botao, `topo` o topo da barra.
pub struct Origem { /// A pesquisa escreve na caixa da barra.
    pub na_barra: bool, pub x: i32, pub topo: i32, /// Onde acaba a barra de menus de cima, se houver.
    pub teto: i32, /// A barra nao encosta nas bordas da tela.
    pub solta: bool, /// O menu fica logo atras desta janela, que e a mais baixa da barra.
    pub acima: isize, pub mon: RECT, pub e: f32, /// None = o jeito de cada menu; na saida, None = igual a entrada escolhida.
    pub entra: Option<Movimento>, pub sai: Option<Movimento>, /// Programas separados por tipo.
    pub agrupa: bool }
/// O menu fica sempre inteiro dentro do monitor. `fixos` = (nome, o que abre) dos apps fixados na barra.
pub fn alternar(o: Origem, quais: MenuIni, fixos: Vec<(String, String)>, tema: &Tema, icone: Icone, seu: &Option<(Vec<u8>, u32, u32)>) {
    if !aberto() { crate::sons::tocar(crate::sons::Som::Menu) }
    if aberto() { return fechar(); } if FECHOU.get().is_some_and(|t| t.elapsed().as_millis() < 250) { return; } acabar();
    let Origem { na_barra, x, topo, teto, solta, acima, mon, e, entra, sai, agrupa } = o; let quais = quais.no(tema.estilo); let inteira = quais.inteiro(); let espaco = ((mon.right - mon.left) as f32 / e, (topo - if inteira { mon.top } else { teto }) as f32 / e); let extra = if inteira { (mon.bottom - topo).max(0) as f32 / e } else { 0. }; ACIMA.set(acima);
    unsafe {
        let redondo = quais.redondo().unwrap_or(tema.raio_painel() > 0.); let Ok(vidro) = Vidro::novo(None, true, redondo, tema.receita_painel()) else { return }; let Ok(m) = GetModuleHandleW(None) else { return }; let Ok(hw) = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, w!("LumaeroInicio"), w!("Menu Iniciar"), WS_POPUP, mon.left, mon.top, 1, 1, Some(vidro.hwnd), None, Some(m.into()), None) else { return }; let atras = |h: HWND, q: HWND| { let _ = SetWindowPos(h, Some(q), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER); }; let arrumar = |v: HWND| if acima != 0 { atras(hw, win::h(acima)); atras(v, hw) }; arrumar(vidro.hwnd);
        let apps = APPS.lock().map(|a| a.clone()).unwrap_or_default(); let Some(mut m) = Menu::novo(hw, vidro, quais, espaco, extra, apps, fixos, tema, e) else { let _ = DestroyWindow(hw); return };
        (m.mon, m.topo, m.canto, m.icone, m.teto, m.solta_da_borda) = (mon, topo, x, icone, teto, solta); let v = m.vidro.hwnd; m.seu = seu.as_ref().filter(|_| icone == Icone::Imagem).and_then(|(p, w, a)| m.pincel.bitmap(p, *w, *a).map(|b| (b, *w as f32, *a as f32)));
        if na_barra { m.na_barra = true; m.planta = planta(quais, &m.dados()) } if quais == MenuIni::Launchpad { m.agrupa = agrupa; m.por_mesa(); m.reordenar(); m.planta = planta(quais, &m.dados()); m.planta.a += m.extra } if COM_AJUSTES.get() { m.ligar_ajustes() } win::cantos(hw, redondo); win::transparente(hw); if agrupa && m.mesa.is_none() { m.agrupa = true; m.reordenar(); m.planta = planta(quais, &m.dados()); m.planta.a += m.extra } let (a, b) = quais.movimento(); m.entra = entra.unwrap_or(a); m.sai = sai.or(entra).unwrap_or(b); m.posicionar(); m.quadro(); if m.entra != Movimento::Nada { m.ini = Instant::now(); m.viva = true; m.assumir(pose(m.entra, 0., false)) } m.pintar(Ret::novo(0., 0., m.planta.w, m.planta.a)); m.suja.set(false); m.ini = Instant::now(); M.set(Some(m));
        let _ = ShowWindow(hw, SW_SHOW); if !SetForegroundWindow(hw).as_bool() || GetForegroundWindow() != hw { SwitchToThisWindow(hw, true) } let _ = SetFocus(Some(hw)); arrumar(v); SetTimer(Some(hw), 1, 60, None); com(|m| m.acelerar());
    }
    avisar();
}

const SIMBOLOS: [&str; LUGARES.len()] = ["\u{E8A5}", "\u{E8B9}", "\u{EC4F}", "\u{E896}", "\u{E977}", "\u{E713}", "\u{E9F5}", "\u{E9D9}", "\u{E77B}"];
const CORES: [u32; LUGARES.len()] = [0x2D89EF, 0x7E3878, 0xDA532C, 0x00A300, 0x1E7145, 0x5B4FC2, 0x2B5797, 0xB91D47, 0x603CBA];
fn cor(h: u32) -> Cor { let c = |d: u32| ((h >> d) & 255) as f32 / 255.; Cor { r: c(16), g: c(8), b: c(0), a: 1. } }
fn mistura(a: Cor, b: Cor, k: f32) -> Cor { let f = |a: f32, b: f32| a + (b - a) * k; Cor { r: f(a.r, b.r), g: f(a.g, b.g), b: f(a.b, b.b), a: 1. } }

#[cfg(test)] pub fn peso_das_figuras() -> (usize, usize) { let f = FIGURAS.lock().unwrap(); (f.len(), f.values().map(|v| v.as_ref().map_or(0, |v| v.len())).sum::<usize>() >> 10) }
/// A foto que a pessoa escolheu para a conta dela no Windows, reduzida para `lado` pixels.
fn foto_da_conta(lado: f32) -> Option<(Vec<u8>, u32, u32)> {
    use windows::{core::{HSTRING, PWSTR}, Win32::{Security::{Authorization::ConvertSidToStringSidW, *}, System::{Registry::*, Threading::*}}};
    unsafe {
        let mut h = HANDLE::default(); OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut h).ok()?; let mut b = [0u64; 32]; let mut n = 0; let ok = GetTokenInformation(h, TokenUser, Some(b.as_mut_ptr() as *mut _), 256, &mut n); let _ = CloseHandle(h); ok.ok()?;
        let mut s = PWSTR::null(); ConvertSidToStringSidW((*(b.as_ptr() as *const TOKEN_USER)).User.Sid, &mut s).ok()?; let sid = s.to_string().ok(); let _ = LocalFree(Some(HLOCAL(s.0 as *mut _)));
        let chave = HSTRING::from(format!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\AccountPicture\\Users\\{}", sid?));
        for nome in [w!("Image192"), w!("Image240"), w!("Image96")] { let mut t = [0u16; 520]; let mut n = 1040u32; if RegGetValueW(HKEY_LOCAL_MACHINE, &chave, nome, RRF_RT_REG_SZ, None, Some(t.as_mut_ptr() as *mut _), Some(&mut n)).is_ok() { let c = String::from_utf16_lossy(&t[..(n as usize / 2).saturating_sub(1)]); if let Ok(i) = win::imagem_ate(std::path::Path::new(&c), lado.ceil(), true) { return Some(i); } } }
        None
    }
}
/// O que esta escrito na pesquisa, quando ela usa a caixa da barra deste monitor.
pub fn texto_na_barra(mon: &RECT) -> Option<String> { M.with(|m| m.try_borrow().ok().and_then(|m| m.as_ref().filter(|m| m.na_barra && m.saindo.is_none() && m.mon == *mon).map(|m| m.campo.texto.clone()))) }

impl Menu {
    fn novo(hwnd: HWND, vidro: Vidro, quais: MenuIni, espaco: (f32, f32), extra: f32, apps: Vec<(String, String)>, fixos: Vec<(String, String)>, tema: &Tema, e: f32) -> Option<Menu> {
        // a folha ja nasce do maior tamanho que o menu pode ter: trocar no meio custa caro
        let recentes = if quais == MenuIni::Win11 || quais.painel() { if cfg!(test) { apps.iter().take(5).map(|a| (format!("{} de exemplo.txt", a.0), crate::modelo::sistema("notepad.exe"))).collect() } else { crate::recentes::lista() } } else { vec![] };
        let (vis, letras) = (filtrar(&apps, ""), letras_de(&apps)); let d = |busca, todos| Dados { letras: &letras, grupos: 0, pasta: None, apps: apps.len() + if busca { painel::LISTA.len() } else { 0 }, fixos: fixos.len(), recentes: recentes.len(), busca, todos, fiel: tema.medido(), na_barra: false, casas: &[], w: espaco.0, a: espaco.1 }; let (w, a) = [(false, false), (true, false), (false, true)].iter().map(|(b, t)| planta(quais, &d(*b, *t))).fold((0f32, 0f32), |m, p| (m.0.max(p.w), m.1.max(p.a + extra)));
        let pincel = Pincel::novo((w * e).ceil() as i32, (a * e).ceil() as i32, e).ok()?; let mut planta = planta(quais, &d(false, false)); planta.a += extra; let (envia, recebe) = carregador(); let nome = std::env::var("USERNAME").unwrap_or_default();
        Some(Menu { balao: (None, Instant::now(), 0.), treme: None, engole: false, nasce: None, volta: 0., teclou: false, tremeu: 0, mira: (None, 0.), laminas: Default::default(), pede: false, rota: HashMap::new(), engolido: None, nova: None, escuro: Cell::new(0.), dedo: None, desliza: HashMap::new(), pousa: None, hwnd, vidro, icone: Icone::Folha, seu: None, pincel, tema: tema.clone(), e, quais, planta, espaco, mon: RECT::default(), topo: 0, canto: 0, onde: RECT::default(), apps, fixos, recentes, vis, conta: None, campo: Campo::default(), todos: false, ajustes: false, paginas: vec![], sel: None, rol: 0., rol_fim: 0., sobre: None, luz: 0., icones: HashMap::new(), pedidos: HashSet::new(), envia, recebe, nome, ini: Instant::now(), ocupado: false, fumaca: None, letras, entra: Movimento::Nada, sai: Movimento::Nada, viva: false, saindo: None, pose: PARADO, suja: Cell::new(true), agrupa: false, grupos: vec![], pasta: None, virada: None, folhas: RefCell::new(None), compasso: None, antes: Instant::now(), quieto: Instant::now(), calor: vec![], aperta: None, foto: (Alvo::Nada, Alvo::Nada, 1.), chegando: vec![], marcando: false, clicou: None, pisca: Instant::now(), traco: true, anda: Cell::new(0.), teto: 0, solta_da_borda: false, extra, retrato: None, aba: 0, na_barra: false, mesa: None, mexida: false, casas: vec![], leva: None, renomeia: None, roda: (0., None, None) }).map(|mut m| { let l = m.planta.pessoa.map_or(30., |r| r.w); m.retrato = foto_da_conta(l * e).and_then(|(b, w, a)| m.pincel.bitmap(&b, w, a)); m })
    }
    fn dados(&self) -> Dados<'_> { Dados { letras: if self.campo.texto.is_empty() { &self.letras } else { &[] }, grupos: self.grupos.len(), pasta: self.pasta.map(|p| self.nome_do_grupo(p)), apps: self.vis.len(), fixos: self.fixos.len(), recentes: self.recentes.len(), busca: !self.campo.texto.is_empty(), todos: self.todos, fiel: self.tema.medido(), na_barra: self.na_barra, casas: &self.casas, w: self.espaco.0, a: self.espaco.1 } }
    /// Que programas aparecem e em que ordem: os da busca, os de um grupo, todos por grupo ou todos por letra.
    fn reordenar(&mut self) {
        (self.grupos, self.letras) = (vec![], vec![]); self.casas.clear(); if !self.campo.texto.is_empty() { self.pasta = None; self.vis = if self.ajustes { filtrar_tudo(&self.apps, &self.campo.texto) } else { filtrar(&self.apps, &self.campo.texto) }; self.conta = crate::conta::fazer(&self.campo.texto).map(|v| { let v = crate::conta::escrever(v); (crate::idioma::f("= {}  (copiar)", &[&v]), format!("{COPIA}{v}")) }); let n = self.apps.len(); match self.aba { 1 => self.vis.retain(|i| *i < n), 2 => self.vis.retain(|i| *i >= n), _ => if self.conta.is_some() { self.vis.insert(0, CONTA) } } return; } if self.mesa.is_some() { return self.arrumar_mesa(); } if !self.agrupa { self.pasta = None; self.vis = (0..self.apps.len()).collect(); self.letras = letras_de(&self.apps); return; }
        let t = grupos::trocas(); let mut v: Vec<(usize, usize)> = self.apps.iter().enumerate().map(|(i, a)| (grupos::tipo(&simples(&a.0), &a.1, &t), i)).collect(); if let Some(p) = self.pasta { v.retain(|x| x.0 == p); self.vis = v.into_iter().map(|x| x.1).collect(); return; }
        v.sort(); for (k, (g, _)) in v.iter().enumerate() { if self.grupos.last().is_none_or(|u| u.0 != *g) { self.grupos.push((*g, k, 0)); self.letras.push((k, grupos::TIPOS[*g].into())) } self.grupos.last_mut().unwrap().2 += 1 } self.vis = v.into_iter().map(|x| x.1).collect()
    }
    fn nome_do_grupo(&self, g: usize) -> &str { match &self.mesa { Some(m) => m.nome(g), None => grupos::TIPOS[g] } }
    /// A arrumacao guardada; sem ela, os grupos automaticos viram pastas.
    fn por_mesa(&mut self) {
        let ids: Vec<String> = self.apps.iter().map(|a| a.1.clone()).collect(); let guardada = launchpad::ler(); self.mexida = guardada.is_some();
        let mut m = guardada.unwrap_or_else(|| { let mut m = Mesa::default(); if self.agrupa { let t = grupos::trocas(); for (g, nome) in grupos::TIPOS.iter().enumerate() { let apps: Vec<String> = self.apps.iter().filter(|a| grupos::tipo(&simples(&a.0), &a.1, &t) == g).map(|a| a.1.clone()).collect(); if apps.len() > 1 { m.itens.push(launchpad::Item::Pasta { nome: nome.to_string(), apps }) } } } m }); m.completar(&ids); self.mesa = Some(m)
    }
    /// So o que esta instalado aparece; `grupos` guarda (lugar na mesa, onde comeca em `vis`, quantos).
    fn arrumar_mesa(&mut self) {
        let por = crate::plantas::por_pagina(self.espaco.1); let Some(m) = &mut self.mesa else { return }; let onde: HashMap<&str, usize> = self.apps.iter().enumerate().map(|(i, a)| (a.1.as_str(), i)).collect(); let (mut vis, mut casas, mut gs) = (vec![], vec![], vec![]);
        m.repartir(por, |x| ocupa(x, &|a| onde.contains_key(a))); // vaga no fim de uma pagina continua vaga
        for (n, x) in m.itens.iter().enumerate() { match x {
            launchpad::Item::Quebra => if self.pasta.is_none() { while casas.len() % por != 0 { casas.push(Alvo::Nada) } },
            launchpad::Item::App(a) => if let Some(i) = onde.get(a.as_str()) { if self.pasta.is_none() { casas.push(Alvo::App(vis.len())); vis.push(*i) } },
            launchpad::Item::Pasta { apps, .. } => { let l: Vec<usize> = apps.iter().filter_map(|a| onde.get(a.as_str()).copied()).collect(); if self.pasta == Some(n) { vis = l.clone(); casas.clear(); gs.clear() } else if self.pasta.is_none() && !l.is_empty() { casas.push(Alvo::Grupo(gs.len())); gs.push((n, vis.len(), l.len())); vis.extend(l) } }
        } }
        if self.pasta.is_some() && vis.is_empty() { self.pasta = None; return self.arrumar_mesa(); } (self.vis, self.casas, self.grupos) = (vis, casas, gs)
    }
    /// Muda a mesa, guarda e redesenha na mesma pagina.
    fn mexer_mesa(&mut self, f: impl FnOnce(&mut Mesa)) { let (antes, pasta) = (self.lugares(), self.pasta); let por = crate::plantas::por_pagina(self.espaco.1); let tem: HashSet<&str> = self.apps.iter().map(|a| a.1.as_str()).collect(); if let Some(m) = &mut self.mesa { f(m); m.acertar(por, |x| ocupa(x, &|a| tem.contains(a))); m.salvar(); self.mexida = true } let r = self.rol_fim; self.reordenar(); self.replanejar(); self.rol_fim = r.min(self.planta.max_rol()); self.rol = self.rol_fim; if self.pasta == pasta { self.partir_de(&antes) } self.acelerar() }
    /// O lugar na mesa do que a peca mostra.
    fn item_da_mesa(&self, a: Alvo) -> Option<usize> { match a { Alvo::Grupo(g) => self.grupos.get(g).map(|g| g.0), Alvo::App(_) => { let id = &self.item(a)?.1; self.mesa.as_ref()?.itens.iter().position(|x| matches!(x, launchpad::Item::App(q) if q == id)) } _ => None } }
    fn pegar(&mut self, i: usize, x: f32, y: f32) { let a = self.planta.pecas[i].a; self.leva = None; self.nova = None; if self.mesa.is_none() || !self.campo.texto.is_empty() || !matches!(a, Alvo::App(_) | Alvo::Grupo(_)) { return; } let id = if let Alvo::App(_) = a { self.item(a).map(|q| q.1.clone()) } else { None }; self.leva = Some(Leva { id, peca: i, de: (x, y), desde: Instant::now(), xy: (x, y), anda: false, solta: None, borda: None, vao: self.vagas().iter().position(|k| *k == i).and_then(|k| self.planta.casa.get(k).copied()).unwrap_or(0), fora: false, dentro: self.pasta.is_some(), sob: None, parou: ((x, y), Instant::now()), pega: { let r = self.lugar(i); (x - r.x, y - r.y) } }) }
    fn vagas(&self) -> Vec<usize> { (0..self.planta.pecas.len()).filter(|i| self.planta.pecas[*i].rola).collect() }
    /// Onde a peca aparece agora, contando o quanto ela ainda desliza.
    fn lugar(&self, i: usize) -> Ret { let r = self.planta.onde(&self.planta.pecas[i], self.rol); match self.desliza.get(&i) { Some(d) => Ret { x: r.x + d.0, y: r.y + d.1, ..r }, None => r } }
    fn a_vista(&self, i: usize) -> bool { let (r, l) = (self.lugar(i), self.planta.lista); !self.planta.pecas[i].rola || r.dir() > l.x && r.x < l.dir() && r.base() > l.y && r.y < l.base() }
    fn na_mao(&self, i: usize) -> bool { self.leva.as_ref().is_some_and(|l| l.anda && l.peca == i) }
    /// Com um arraste em curso, a vaga de cada peca para abrir espaco: (peca, vaga).
    fn destinos(&self, v: &[usize]) -> Vec<(usize, usize)> {
        let Some(l) = self.leva.as_ref().filter(|l| l.anda) else { return vec![] }; let Some(d) = v.iter().position(|i| *i == l.peca) else { return vec![] };
        if self.pasta.is_some() { return v.iter().enumerate().map(|(k, i)| (*i, if k == d { l.vao } else { let q = k - (k > d) as usize; q + (q >= l.vao) as usize })).collect(); }
        // cada pagina se arruma sozinha: a de onde saiu fecha o buraco, a de chegada abre um. So a que ja estava cheia manda o ultimo dela para a proxima com vaga
        let (casa, por) = (&self.planta.casa, self.planta.por); let (de, para) = (casa[d], l.vao / por); let mut conta = self.nas_paginas(d); conta.resize(conta.len().max(para + 1), 0);
        let fora = (para + 1..conta.len()).find(|p| conta[*p] < por).map_or(conta.len() * por, |p| p * por + conta[p]);
        v.iter().enumerate().map(|(k, i)| (*i, if k == d { l.vao } else { let c = casa[k]; let q = c - (c / por == de / por && c > de) as usize; if q / por != para || q < l.vao { q } else if q + 1 == (para + 1) * por { fora } else { q + 1 } })).collect()
    }
    /// Quantos ha em cada pagina, sem contar o da mao.
    fn nas_paginas(&self, d: usize) -> Vec<usize> { let mut v = vec![]; for (k, c) in self.planta.casa.iter().enumerate() { let p = c / self.planta.por; if v.len() <= p { v.resize(p + 1, 0) } if k != d { v[p] += 1 } } v }
    /// Durante o arraste ha uma pagina vazia no fim, para comecar outra; aqui ela some.
    fn fechar_sobra(&mut self) { if self.planta.por == 0 { return; } self.planta.conteudo = self.planta.casa.last().map_or(1, |c| c / self.planta.por + 1) as f32 * self.planta.lista.w; self.rol_fim = self.rol_fim.min(self.planta.max_rol()) }
    /// Os numeros na mesa, pagina por pagina, do jeito que o arraste mostra.
    fn nova_ordem(&self) -> Vec<Vec<usize>> { let mut l = self.destinos(&self.vagas()); l.sort_by_key(|x| x.1); let mut v: Vec<Vec<usize>> = vec![]; for (i, n) in l { let (p, Some(q)) = (n / self.planta.por, self.numero(i)) else { continue }; if v.len() <= p { v.resize(p + 1, vec![]) } v[p].push(q) } v }
    /// Leva cada peca para a vaga dela, `dt` segundos adiante. Quem muda de linha atravessa a tela; quem muda de pagina, nao.
    fn deslizar(&mut self, dt: f32) {
        let v = self.vagas(); let metas: HashMap<usize, (f32, f32)> = self.destinos(&v).into_iter().filter_map(|(i, n)| { if self.planta.por == 0 { return None; } let (a, b) = (self.planta.pecas[i].r, self.planta.vaga(n)); let d = (b.x - a.x, b.y - a.y); (d != (0., 0.)).then_some((i, d)) }).collect();
        if metas.is_empty() && self.desliza.is_empty() { self.rota.clear(); return; } let l = self.planta.lista; let ja = self.entra == Movimento::Nada;
        for i in v { let m = metas.get(&i).copied().unwrap_or_default(); let d = self.desliza.get(&i).copied().unwrap_or_default(); if d == m { self.rota.remove(&i); if m == (0., 0.) { self.desliza.remove(&i); } continue; } self.sujar(self.lugar(i));
            let x = self.planta.pecas[i].r.x; let pg = |d: f32| ((x + d - l.x) / l.w).floor(); let r = self.rota.entry(i).or_insert((d, m, 0.)); if r.1 != m { *r = (d, m, 0.) } r.2 += dt; let p = curva(r.2 / DESLIZE); let (de, chega) = (r.0, p >= 1. || ja || self.pousa != Some(i) && pg(d.0) != pg(m.0));
            let n = if chega { m } else { (de.0 + (m.0 - de.0) * p, de.1 + (m.1 - de.1) * p) }; if chega { self.rota.remove(&i); } if n == (0., 0.) { self.desliza.remove(&i); if self.pousa == Some(i) { self.pousa = None } } else { self.desliza.insert(i, n); } self.sujar(self.lugar(i)) }
    }
    fn nome_da_peca(&self, a: Alvo) -> Option<String> { match a { Alvo::Grupo(g) => { let (_, i, _) = self.grupos.get(g)?; Some(format!("pasta {}", self.item(Alvo::App(*i))?.1)) } Alvo::App(_) => Some(self.item(a)?.1.clone()), _ => None } }
    /// Onde cada programa esta na tela, pelo nome: depois de rearrumar, cada um parte de onde estava.
    fn lugares(&self) -> HashMap<String, (f32, f32)> { self.vagas().into_iter().filter(|i| self.a_vista(*i)).filter_map(|i| { let r = self.lugar(i); Some((self.nome_da_peca(self.planta.pecas[i].a)?, (r.x, r.y))) }).collect() }
    fn partir_de(&mut self, antes: &HashMap<String, (f32, f32)>) {
        self.desliza.clear(); self.rota.clear(); if self.entra == Movimento::Nada { return; } let l = self.planta.lista;
        for i in self.vagas() { let r = self.planta.onde(&self.planta.pecas[i], self.rol); let Some((x, y)) = self.nome_da_peca(self.planta.pecas[i].a).and_then(|n| antes.get(&n)) else { continue }; let d = (x - r.x, y - r.y); if r.x >= l.x && r.x < l.dir() && d.0.hypot(d.1) > 0.4 { self.desliza.insert(i, d); } }
    }
    /// O que a mesa (ou a pasta aberta) chama de lugar desta peca.
    fn numero(&self, i: usize) -> Option<usize> { let a = self.planta.pecas[i].a; if self.pasta.is_some() { if let Alvo::App(k) = a { Some(k) } else { None } } else { self.item_da_mesa(a) } }
    /// Onde o arraste cairia: o meio de um programa junta, os lados abrem espaco. As pecas contam no lugar para onde estao indo, e nao no caminho.
    fn onde_cai(&self, x: f32, y: f32) -> Option<(Option<Solta>, usize)> {
        let l = self.leva.as_ref()?;
        if self.pasta.is_none() { return self.cai_na_pagina(x, y); } let v = self.vagas(); let d = v.iter().position(|i| *i == l.peca)?; let dest = self.destinos(&v); let mut perto: Option<(f32, usize, usize, f32)> = None;
        for (i, n) in dest { let Some(p) = v.get(n).map(|k| &self.planta.pecas[*k]) else { continue }; if !self.planta.aparece(p, self.rol) { continue; } let r = self.planta.onde(p, self.rol); let dx = x - r.x - r.w / 2.; let q = dx.hypot((y - r.y - r.a / 2.) * 1.6); if perto.is_none_or(|o| q < o.0) { perto = Some((q, i, n, dx)) } }
        let (_, i, n, dx) = perto?; let mut vao = l.vao;
        if i != l.peca { let k = n - (n > vao) as usize; vao = k + (dx > 0.) as usize }
        if vao == d { return Some((None, vao)); } let outras: Vec<usize> = v.into_iter().filter(|i| *i != l.peca).collect();
        let s = match outras.get(vao) { Some(i) => self.numero(*i)?, None => self.numero(*outras.last()?)? + 1 }; Some((Some(Solta::Antes(s)), vao))
    }
    /// Na mesa so conta a pagina a vista: a casa sob o mouse, e depois do ultimo programa vale o fim dela.
    fn cai_na_pagina(&self, x: f32, y: f32) -> Option<(Option<Solta>, usize)> {
        let l = self.leva.as_ref()?; let (p, por) = (&self.planta, self.planta.por); let v = self.vagas(); let d = v.iter().position(|i| *i == l.peca)?; let pg = (self.rol_fim / p.lista.w).round().max(0.) as usize; let cheia = self.nas_paginas(d).get(pg).copied().unwrap_or(0); let (m, cw, ch) = p.grade;
        let k = ((y - p.lista.y) / ch).clamp(0., (por / p.col - 1) as f32) as usize * p.col + ((x - p.lista.x - m) / cw).clamp(0., (p.col - 1) as f32) as usize; let n = pg * por + k; let fim = pg * por + cheia.min(por - 1); let aqui = l.vao / por == pg;
        let vao = match self.destinos(&v).into_iter().find(|q| q.1 == n) {
            None => fim, Some((i, _)) if i == l.peca => l.vao,
            Some((i, _)) => { let r = p.vaga(k); let dx = x - r.x - r.w / 2.; if l.id.is_some() && dx.hypot((y - r.y - r.a / 2.) * 1.6) < 34. { return Some((Some(Solta::Em(self.numero(i)?)), l.vao)); } if l.id.is_none() || !aqui || dx.abs() >= 34. { (n - (aqui && n > l.vao) as usize + (dx > 0.) as usize).min(fim) } else { l.vao } }
        };
        Some(((vao != p.casa[d]).then_some(Solta::Antes(vao)), vao))
    }
    /// Tudo fica congelado enquanto o mouse anda; os outros so abrem espaco quando ele descansa, ou na hora de soltar (`ja`).
    fn mirar(&mut self, ja: bool) {
        let Some((x, y)) = self.leva.as_ref().filter(|l| l.anda).map(|l| l.xy) else { return }; let s = self.onde_cai(x, y); let girando = (self.rol - self.rol_fim).abs() > 1.; let Some(l) = &mut self.leva else { return };
        if girando || (x - l.parou.0.0).hypot(y - l.parou.0.1) > 9. { l.parou = ((x, y), Instant::now()) } let assenta = ja || l.borda.is_none() && l.parou.1.elapsed().as_millis() >= ASSENTA;
        match s { Some((Some(Solta::Em(k)), _)) => l.solta = Some(Solta::Em(k)), Some((s, v)) if assenta || v == l.vao => { l.solta = s; l.vao = v } _ => l.solta = None }
    }
    /// true = ha um arraste em curso.
    fn arrastar(&mut self, x: f32, y: f32) -> bool {
        let Some(l) = &mut self.leva else { return false }; if !l.anda && (x - l.de.0).hypot(y - l.de.1) < 8. { return false; }
        // fora do modo de arrumar nada sai do lugar: o puxao vira a pagina, e soltar nao abre o app
        if !l.anda && self.treme.is_none() { let de = l.de.0; self.leva = None; let a = self.aperta.take(); self.sujar_peca(a); self.engole = true; self.tocar(de); return false; } let comecou = !l.anda; l.anda = true; l.xy = (x, y); if comecou { self.folhas.take(); self.aperta = None; self.sobre = None; self.calor.clear(); if self.pasta.is_none() { self.planta.conteudo += self.planta.lista.w } }
        let q = self.planta.lista; if self.pasta.is_some() { let dentro = x > q.x - 14. && x < q.dir() + 14. && y > q.y - 14. && y < q.base() + 14.; if dentro { if let Some(l) = &mut self.leva { l.dentro = true } } else if self.leva.as_ref().is_some_and(|l| l.dentro) { self.atravessar(None) } }
        self.mirar(false); let w = self.planta.w; let na_borda = x < 46. || x > w - 46.; if let Some(l) = &mut self.leva { l.borda = if na_borda { l.borda.or(Some(Instant::now())) } else { None } } self.pede = true; self.acelerar(); true
    }
    /// Liga e desliga o modo de arrumar.
    fn tremer(&mut self, sim: bool) { if sim == self.treme.is_some() || sim && self.mesa.is_none() { return; } self.treme = sim.then(Instant::now); self.folhas.take(); self.redesenhar(); self.acelerar() }
    fn segurando(&mut self) { if self.treme.is_none() && !self.viva && self.leva.as_ref().is_some_and(|l| !l.anda && l.desde.elapsed().as_millis() >= SEGURA) { self.engole = true; self.tremer(true) } if let Some(t) = self.treme { let n = t.elapsed().as_millis() / 16; if n != self.tremeu { self.tremeu = n; self.sujar_lista() } } self.abrir_segurando() }
    /// O X no canto do icone, so enquanto tremem.
    fn xis(&self, i: usize) -> Option<Ret> { let x = self.planta.pecas.get(i)?; if self.treme.is_none() || !self.e_programa(x.a) || !self.campo.texto.is_empty() { return None; } let r = self.planta.onde(x, self.rol); Some(Ret::novo(r.x + (r.w - 72.) / 2. - 8., r.y + (r.a - 96.) / 2. - 8., 22., 22.)) }
    /// Clique com os icones tremendo: o X oculta, o vazio termina. true = ja cuidou do clique.
    fn clicar_tremendo(&mut self, x: f32, y: f32) -> bool {
        if self.treme.is_none() { return false; } let i = self.planta.alvo(x, y, self.rol); if let Some(i) = i { if self.xis(i).is_some_and(|r| r.tem(x, y)) { if let Some(id) = self.item(self.planta.pecas[i].a).map(|a| a.1.clone()) { self.aperta = None; self.mexer_mesa(|m| m.esconder(&id)) } return true; } return false; }
        if self.ponto_da_pagina(x, y).is_some() { return false; } self.aperta = None; self.tremer(false); true
    }
    /// As bolinhas do rodape levam direto a pagina.
    fn ponto_da_pagina(&self, x: f32, y: f32) -> Option<usize> { let l = self.planta.lista; if !self.planta.pagina { return None; } let n = (self.planta.conteudo / l.w).round() as usize; if n < 2 || (y - l.base() - 16.).abs() > 12. { return None; } let k = ((x - l.x - l.w / 2.) / 18. + (n as f32 - 1.) / 2.).round(); (k >= 0. && k < n as f32).then_some(k as usize) }
    /// Parado na borda com um programa na mao, a pagina vira.
    fn virar_na_borda(&mut self) { let Some(l) = &mut self.leva else { return }; if !l.anda || l.borda.is_none_or(|b| b.elapsed().as_millis() < 700) { return; } l.borda = Some(Instant::now()); let d = if l.xy.0 < 200. { 1. } else { -1. }; self.passar(d) }
    /// Solta o que estava na mao. true = era arraste, e nao clique.
    fn largar_na_mesa(&mut self) -> bool {
        let engole = std::mem::take(&mut self.engole); if !self.leva.as_ref().is_some_and(|l| l.anda) { self.leva = None; if engole { let a = self.aperta.take(); self.sujar_peca(a) } return engole; } self.mirar(true); let mut antes = self.lugares(); let ordem = if self.pasta.is_none() { self.nova_ordem() } else { vec![] }; let Some(l) = self.leva.take() else { return false }; let pasta = self.pasta; let nome = self.planta.pecas.get(l.peca).and_then(|p| self.nome_da_peca(p.a)); if let Some(n) = &nome { antes.insert(n.clone(), (l.xy.0 - l.pega.0, l.xy.1 - l.pega.1)); }
        self.redesenhar(); let Some(s) = l.solta.or(l.fora.then_some(Solta::Antes(l.vao))) else { self.fechar_sobra(); self.partir_de(&antes); self.pousa = Some(l.peca); self.acelerar(); return true };
        // pasta recem-criada ganha o nome do tipo do app que ja estava la, como no Mac
        let tipo = if let (Solta::Em(n), None) = (s, pasta) { self.vagas().into_iter().find(|i| self.numero(*i) == Some(n)).and_then(|i| self.item(self.planta.pecas[i].a)).map(|a| crate::idioma::t(grupos::TIPOS[grupos::tipo(&simples(&a.0), &a.1, &grupos::trocas())]).to_string()) } else { None };
        // a pasta nova nasce onde estava o app de baixo, e desliza de la junto com os outros
        if let (Solta::Em(n), true) = (s, tipo.is_some()) { if let Some(q) = self.vagas().into_iter().find(|i| self.numero(*i) == Some(n)).and_then(|i| self.nome_da_peca(self.planta.pecas[i].a)) { if let Some(o) = antes.get(&q).copied() { antes.insert(format!("pasta {q}"), o); } } }
        let mut entrou = None; self.mexer_mesa(|m| match (l.id, pasta) { (Some(id), Some(p)) => { let (Solta::Antes(n) | Solta::Em(n)) = s; m.na_pasta(p, &id, n) } (Some(id), None) if matches!(s, Solta::Em(_)) => { let nova = tipo.is_some(); m.levar(&id, s); if let Some(t) = tipo { m.batizar(&id, t) } entrou = Some((id, nova)) } _ => m.por_paginas(&ordem) }); if self.pasta == pasta { self.partir_de(&antes); self.pousa = self.vagas().into_iter().find(|i| self.nome_da_peca(self.planta.pecas[*i].a) == nome) }
        if let Some((id, nova)) = entrou { if nova { self.nova = Some((id.clone(), Instant::now())) } self.engolido = Some((id, (l.xy.0 - l.pega.0 + 58., l.xy.1 - l.pega.1 + 44.), Instant::now())); self.acelerar() } true
    }
    fn renomear(&mut self, n: usize) { let s = self.mesa.as_ref().map_or(String::new(), |m| m.nome(n).to_string()); self.campo = Campo::default(); self.campo.inserir(&s); self.campo.tudo(); self.renomeia = Some(n); self.piscar(); self.redesenhar() }
    /// Fim da troca de nome, guardando ou nao.
    fn renomeado(&mut self, sim: bool) { if let Some(n) = self.renomeia.take() { let s = self.campo.texto.clone(); self.campo = Campo::default(); self.mexer_mesa(|m| if sim { m.renomear(n, &s) }) } }
    fn apertada(&self, i: usize, x: &Peca) { self.escuro.set(ESCURO); self.peca_parada(i, x); self.escuro.set(0.) }
    /// A pasta que guarda este app: a peca dela e o lugar dele la dentro.
    fn pasta_de(&self, id: &str) -> Option<(usize, usize)> { self.vagas().into_iter().find_map(|i| { let Alvo::Grupo(g) = self.planta.pecas[i].a else { return None }; let (_, a, n) = *self.grupos.get(g)?; (a..a + n).position(|k| self.item(Alvo::App(k)).is_some_and(|q| q.1 == id)).map(|k| (i, k)) }) }
    /// O app solto em uma pasta encolhe ate o lugar dele la dentro.
    fn pintar_engolido(&self) {
        let Some((id, de, t)) = &self.engolido else { return }; let Some((i, k)) = self.pasta_de(id) else { return }; let Alvo::Grupo(g) = self.planta.pecas[i].a else { return }; let e = curva(t.elapsed().as_secs_f32() / ENGOLE); let z = quadro_mac(self.lugar(i), 1.); let f = casinha(z, 3, 0.13, k.min(8)); let s = 72. + (f.w - 72.) * e; let (x, y) = (de.0 + (f.x + f.w / 2. - de.0) * e, de.1 + (f.y + f.a / 2. - de.1) * e); let a = Alvo::App(self.grupos[g].1 + k); self.pincel.camada(Ret::novo(x - s, y - s, s * 2., s * 2.), if k > 8 { 1. - e } else { 1. }, || self.figura(a, Ret::novo(x - s / 2., y - s / 2., s, s)))
    }
    /// O que vai na mao e onde vai cair, por cima das pecas.
    fn pintar_arraste(&self) {
        self.pintar_engolido();
        let Some(l) = self.leva.as_ref().filter(|l| l.anda) else { return }; let (p, t) = (&self.pincel, &self.tema);
        // como no Mac: do mesmo tamanho, escurecido, com o nome junto e preso ao ponto em que foi pego
        let Some(x) = self.planta.pecas.get(l.peca) else { return }; let r = self.planta.onde(x, self.rol); let _ = t; p.posto(l.xy.0 - l.pega.0 - r.x, l.xy.1 - l.pega.1 - r.y, 1., r.x, r.y, || self.apertada(l.peca, x))
    }
    /// Entra em um grupo ou volta de la.
    fn abrir_pasta(&mut self, p: Option<usize>) {
        self.crescer_de(p); let volta = self.pasta.is_some() && p.is_none(); if self.pasta.is_none() { self.volta = self.rol_fim } self.pasta = p; self.reordenar(); self.replanejar(); if volta && self.planta.pagina { self.rol_fim = self.volta.min(self.planta.max_rol()); self.rol = self.rol_fim } self.virada = Some(Instant::now()); self.acelerar()
    }
    fn crescer_de(&mut self, p: Option<usize>) { self.nasce = p.and_then(|n| { let i = self.vagas().into_iter().find(|i| self.numero(*i) == Some(n) && matches!(self.planta.pecas[*i].a, Alvo::Grupo(_)))?; let r = self.lugar(i); Some((r.x + r.w / 2., r.y + r.a / 2. - 12.)) }) }
    /// Com o app na mao: entra na pasta `para`, ou sai da que esta aberta e segue o arraste na pagina. So grava ao soltar.
    fn atravessar(&mut self, para: Option<usize>) {
        let Some(id) = self.leva.as_ref().filter(|l| l.anda).and_then(|l| l.id.clone()) else { return }; self.crescer_de(para); if self.pasta.is_none() { self.volta = self.rol_fim }
        let Some(m) = &mut self.mesa else { return }; m.levar(&id, para.map_or(Solta::Antes(usize::MAX), Solta::Em)); self.pasta = para.and_then(|_| m.itens.iter().position(|x| matches!(x, launchpad::Item::Pasta { apps, .. } if apps.contains(&id)))); self.reordenar(); self.replanejar();
        if self.pasta.is_none() { self.planta.conteudo += self.planta.lista.w; self.rol_fim = self.volta.min(self.planta.max_rol()); self.rol = self.rol_fim }
        let v = self.vagas(); let k = v.iter().position(|i| self.item(self.planta.pecas[*i].a).is_some_and(|q| q.1 == id)); let casa = k.and_then(|k| self.planta.casa.get(k).copied()); let l = self.planta.lista;
        if let (Some(q), Some(k), Some(c)) = (&mut self.leva, k, casa) { (q.peca, q.vao, q.fora, q.solta, q.borda, q.sob) = (v[k], c, true, None, None, None); q.dentro = l.tem(q.xy.0, q.xy.1) } else { self.leva = None }
        self.virada = Some(Instant::now()); self.mirar(false); self.acelerar()
    }
    fn levantar(&mut self, k: f32) {
        if self.engolido.is_some() { if self.engolido.as_ref().is_some_and(|x| x.2.elapsed().as_secs_f32() >= ENGOLE) { self.engolido = None } self.redesenhar() }
        // a pasta recem-criada abre sozinha, a nao ser que a pessoa ja esteja fazendo outra coisa
        if self.nova.as_ref().is_some_and(|x| x.1.elapsed().as_millis() >= ABRE_NOVA) { if let Some((id, _)) = self.nova.take() { if self.leva.is_none() && self.pasta.is_none() { if let Some(n) = self.pasta_de(&id).and_then(|x| self.numero(x.0)) { self.abrir_pasta(Some(n)) } } } }
        let em = match self.leva.as_ref().and_then(|l| l.solta) { Some(Solta::Em(n)) if self.pasta.is_none() => self.vagas().into_iter().find(|i| !self.na_mao(*i) && self.numero(*i) == Some(n)), _ => None };
        if em.is_some() && em != self.mira.0 { self.mira = (em, 0.) } let alvo = if em.is_some() { 1. } else { 0. }; if self.mira.1 != alvo { self.mira.1 += (alvo - self.mira.1) * k; if (alvo - self.mira.1).abs() < 0.02 { self.mira.1 = alvo } self.redesenhar() } if self.mira.1 == 0. { self.mira.0 = None }
    }
    /// Parado em cima de uma pasta com um app na mao, ela abre.
    fn abrir_segurando(&mut self) {
        let Some(l) = &self.leva else { return }; let alvo = match l.solta { Some(Solta::Em(k)) if l.anda && l.id.is_some() && self.pasta.is_none() && self.mesa.as_ref().is_some_and(|m| matches!(m.itens.get(k), Some(launchpad::Item::Pasta { .. }))) => Some(k), _ => None };
        let sob = match (alvo, l.sob) { (Some(k), Some((q, t))) if q == k => Some((k, t)), (Some(k), _) => Some((k, Instant::now())), _ => None }; if let Some(l) = &mut self.leva { l.sob = sob } if let Some((k, t)) = sob { if t.elapsed().as_millis() >= 750 { self.atravessar(Some(k)) } }
    }
    fn quadro_da_pasta(&self, k: f32, al: f32) { let l = self.planta.lista; let (cx, cy) = self.nasce.unwrap_or((l.x + l.w / 2., l.y + l.a / 2.)); let r = Ret::novo(cx + (l.x - cx) * k, cy + (l.y - cy) * k, l.w * k, l.a * k); let b = Cor::BRANCO; self.pincel.cheio(r, 26. * k, b.com(0.2 * al), b.com(0.14 * al)); self.pincel.borda(r, 26. * k, b.com(0.34 * al), b.com(0.16 * al), 1.) }
    fn vira(&self) -> f32 { if self.quais == MenuIni::Launchpad { 0.25 } else { VIRADA } }
    fn pasta_do_mac(&self) -> bool { self.pasta.is_some() && self.quais == MenuIni::Launchpad }
    /// Um quadro por atualizacao do monitor enquanto algo se move; parado, quase nada.
    fn acelerar(&mut self) { self.quieto = Instant::now(); if self.compasso.is_none() && !self.hwnd.is_invalid() { self.antes = Instant::now(); self.compasso = Some(win::Compasso::novo(self.hwnd, PASSO)) } }
    fn mexendo(&self) -> bool { self.pede || self.dedo.as_ref().is_some_and(|d| d.anda) || self.engolido.is_some() || self.nova.is_some() || self.mira.1 > 0. || self.treme.is_some() || self.leva.as_ref().is_some_and(|l| l.anda) || self.viva || self.saindo.is_some() || self.virada.is_some() || !self.desliza.is_empty() || self.rol != self.rol_fim || !self.chegando.is_empty() || self.foto.2 < 1. || self.balao.2 > 0. && self.balao.2 < 1. || self.icones.len() < self.pedidos.len() || self.calor.iter().any(|c| c.1 < 1.) }
    /// Refaz a planta quando a busca ou a lista muda.
    fn replanejar(&mut self) { self.dedo = None; self.folhas.take(); self.desliza.clear(); self.rota.clear(); self.laminas.borrow_mut().paginas.clear(); self.pousa = None; self.mira = (None, 0.); self.planta = planta(self.quais, &self.dados()); self.planta.a += self.extra; (self.rol, self.rol_fim, self.sobre, self.aperta) = (0., 0., None, None); self.calor.clear(); self.sel = if self.campo.texto.is_empty() { None } else { self.planta.fila().first().copied() }; self.posicionar(); self.redesenhar() }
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
        let antes = std::mem::replace(&mut self.pose, q); if (antes.dy, antes.abre) != (q.dy, q.abre) { self.mover() } if antes.alfa != q.alfa { let mut r = self.tema.receita_painel(); if self.quais == MenuIni::Launchpad { r.borrao = r.borrao.max(0.75) } self.vidro.ajustar(r.em(q.alfa), self.quais.redondo().unwrap_or(self.tema.raio_painel() > 0.)) }
        if self.solta() { self.redesenhar() } else if antes.alfa != q.alfa && !self.hwnd.is_invalid() { unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); } }
    }
    fn modo(&self) -> Movimento { if self.saindo.is_some() { self.sai } else { self.entra } }
    /// As pecas estao se movendo cada uma por si?
    fn solta(&self) -> bool { self.virada.is_some() || (self.viva || self.saindo.is_some()) && matches!(self.modo(), Movimento::Cascata | Movimento::Zoom | Movimento::Estouro) }
    fn redesenhar(&self) { if self.hwnd.is_invalid() { return; } self.suja.set(true); unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); } }
    fn sujar(&self, r: Ret) { if self.hwnd.is_invalid() { return; } self.suja.set(true); let (e, m) = (self.e, 6.); let r = RECT { left: ((r.x - m) * e) as i32, top: ((r.y - m) * e) as i32, right: ((r.dir() + m) * e) as i32, bottom: ((r.base() + m) * e) as i32 }; unsafe { let _ = InvalidateRect(Some(self.hwnd), Some(&r), false); } }
    fn sujar_peca(&self, i: Option<usize>) { if let Some(i) = i.filter(|i| *i < self.planta.pecas.len()) { self.sujar(self.lugar(i)) } }
    fn sujar_lista(&self) { let l = self.planta.lista; self.sujar(Ret { x: l.x - 8., w: l.w + 16., a: l.a + 40., ..l }) }
    fn item(&self, a: Alvo) -> Option<&(String, String)> { match a { Alvo::Recente(i) => self.recentes.get(i), Alvo::App(i) if self.vis.get(i) == Some(&CONTA) => self.conta.as_ref(), Alvo::App(i) => self.vis.get(i).and_then(|i| self.apps.get(*i).or_else(|| self.paginas.get(*i - self.apps.len()))), Alvo::Fixo(i) => self.fixos.get(i), _ => None } }
    /// Esta peca e uma configuracao do Windows, e nao um programa?
    fn e_pagina(&self, a: Alvo) -> bool { matches!(a, Alvo::App(i) if self.vis.get(i).is_some_and(|i| *i >= self.apps.len())) }
    /// De onde sai o icone: as configuracoes mostram a engrenagem do Windows.
    fn figura_vem(&self, a: Alvo) -> Option<String> { if matches!(a, Alvo::App(i) if self.vis.get(i) == Some(&CONTA)) { return Some(crate::modelo::sistema("calc.exe")); } if self.e_pagina(a) { Some(icone_do_lugar(5)) } else { self.alvo_de(a) } }
    fn alvo_de(&self, a: Alvo) -> Option<String> { if let Alvo::Lugar(i) = a { return Some(icone_do_lugar(i)); } let s = &self.item(a)?.1; Some(if matches!(a, Alvo::App(_)) && !self.e_pagina(a) { format!("shell:AppsFolder\\{s}") } else { s.clone() }) }
    /// A busca muda a posicao dos apps, entao o icone e guardado pelo programa.
    fn chave(&self, a: Alvo) -> Option<Alvo> { match a { Alvo::App(i) => self.vis.get(i).map(|i| Alvo::App(*i)), Alvo::Fixo(_) | Alvo::Recente(_) => Some(a), Alvo::Lugar(_) if self.com_figura() => Some(a), _ => None } }
    /// Os icones que uma peca mostra; um grupo mostra os primeiros programas dele.
    fn quais_figuras(&self, a: Alvo) -> Vec<Alvo> { match a { Alvo::Grupo(g) => self.grupos.get(g).map_or(vec![], |(_, i, n)| (*i..i + n.min(&self.por_pasta())).map(Alvo::App).collect()), a => vec![a] } }
    fn por_pasta(&self) -> usize { if self.quais == MenuIni::Launchpad { 9 } else { 4 } }
    /// Estes mostram o icone verdadeiro das pastas, e nao um sinal.
    fn com_figura(&self) -> bool { matches!(self.quais, MenuIni::Win7 | MenuIni::Vista | MenuIni::Xp | MenuIni::Win95) }
    fn usar(&mut self, i: usize) -> Feito {
        let a = self.planta.pecas[i].a; match a { Alvo::Aba(k) => { self.aba = k; self.buscar(); Feito::Nada } Alvo::Acao(k) => match self.sel { Some(s) if k == 0 => self.usar(s), Some(s) if self.e_programa(self.planta.pecas[s].a) => self.alvo_de(self.planta.pecas[s].a).map_or(Feito::Nada, Feito::Admin), _ => Feito::Nada }, Alvo::Lugar(i) => Feito::Abrir(LUGARES[i].1.into()), Alvo::Energia | Alvo::Sair => Feito::Energia, Alvo::Todos => { if let (Some(p), true) = (self.pasta, self.pasta_do_mac()) { self.renomear(p); return Feito::Nada; } if self.pasta.is_some() { self.abrir_pasta(None); return Feito::Nada; } if !self.campo.texto.is_empty() { self.campo.limpar(); self.todos = false } else { self.todos ^= true } self.reordenar(); self.replanejar(); if self.agrupa { self.virada = Some(Instant::now()) } self.acelerar(); Feito::Nada } Alvo::Grupo(g) => { let p = self.grupos.get(g).map(|x| x.0); self.abrir_pasta(p); Feito::Nada } _ => self.alvo_de(a).map_or(Feito::Nada, Feito::Abrir) }
    }
    fn e_programa(&self, a: Alvo) -> bool { matches!(a, Alvo::App(_)) && !self.e_pagina(a) }
    fn tipo_de(&self, a: Alvo) -> &'static str { match a { Alvo::App(i) if self.vis.get(i) == Some(&CONTA) => "Conta", a if self.e_pagina(a) => "Configurações do sistema", _ => "Aplicativo" } }
    fn ligar_ajustes(&mut self) { self.ajustes = true; self.paginas = painel::LISTA.iter().enumerate().map(|(i, l)| (crate::idioma::t(l.0).to_string(), pagina(i))).collect() }
    fn buscar(&mut self) { self.reordenar(); self.replanejar() }
    fn selecionar(&mut self, d: i32) {
        let f = self.planta.fila(); if f.is_empty() { return; } let n = match self.sel.and_then(|s| f.iter().position(|i| *i == s)) { None => 0, Some(n) => { let q = n as i32 + d; if q < 0 || q >= f.len() as i32 && d.abs() > 1 && n / d.unsigned_abs() as usize == (f.len() - 1) / d.unsigned_abs() as usize { n } else { (q as usize).min(f.len() - 1) } } };
        self.teclou = true; self.sel = Some(f[n]); self.rol_fim = self.planta.mostrar(f[n], self.rol_fim); self.redesenhar()
    }
    fn ir(&mut self, n: usize) { let f = self.planta.fila(); if let Some(i) = f.get(n.min(f.len().saturating_sub(1))) { self.sel = Some(*i); self.rol_fim = self.planta.mostrar(*i, self.rol_fim); self.redesenhar() } }
    fn passar(&mut self, d: f32) { let l = self.planta.lista.w; self.rol_fim = ((self.rol_fim / l).round() * l - d.signum() * l).clamp(0., self.planta.max_rol()) }
    fn tocar(&mut self, x: f32) { self.dedo = (self.planta.pagina && self.planta.max_rol() > 0.).then(|| Dedo { de: x, rol: self.rol_fim, anda: false, ultimo: (x, Instant::now()), vel: 0. }) }
    /// true = a pagina esta sendo puxada. Depois da primeira e da ultima ela resiste.
    fn puxar(&mut self, x: f32) -> bool {
        let m = self.planta.max_rol(); let Some(d) = &mut self.dedo else { return false }; if !d.anda && (x - d.de).abs() < 8. { return false; } if !d.anda { d.anda = true; self.aperta = None; self.sobre = None; self.folhas.take(); }
        let t = d.ultimo.1.elapsed().as_secs_f32(); if t > 0.004 { let v = (x - d.ultimo.0) / t; d.vel = if t > 0.1 { v } else { d.vel * 0.4 + v * 0.6 }; d.ultimo = (x, Instant::now()) }
        let r = d.rol - (x - d.de); self.rol = if r < 0. { r * 0.35 } else if r > m { m + (r - m) * 0.35 } else { r }; self.rol_fim = self.rol; self.pede = true; self.acelerar(); true
    }
    /// Solta: um puxao longo ou rapido vira a pagina, um curto volta para ela. true = era arraste, e nao clique.
    fn soltar_pagina(&mut self) -> bool {
        let Some(d) = self.dedo.take().filter(|d| d.anda) else { return false }; let (l, andou) = (self.planta.lista.w, d.ultimo.0 - d.de); let vel = if d.ultimo.1.elapsed().as_millis() > 120 { 0. } else { d.vel };
        let vira = andou.abs() > l * 0.2 || vel.abs() > 450. && vel * andou > 0.; self.rol_fim = ((d.rol / l).round() * l - if vira { andou.signum() * l } else { 0. }).clamp(0., self.planta.max_rol()); self.acelerar(); true
    }
    /// Junta o giro da roda ate valer uma pagina, e depois de virar espera um pouco: rodas soltas e o touchpad mandam muitos giros seguidos.
    fn gira(&mut self, d: f32) -> bool { let agora = Instant::now(); let ha = |t: Option<Instant>| t.map_or(u128::MAX, |t| agora.duration_since(t).as_millis()); let (soma, ultimo, virou) = self.roda; if ha(virou) < 420 || ha(virou) < 900 && ha(ultimo) < 70 { self.roda.1 = Some(agora); self.roda.0 = 0.; return false; } let soma = if ha(ultimo) > 350 || soma * d < 0. { d } else { soma + d }; if soma.abs() < 120. { self.roda = (soma, Some(agora), virou); return false; } self.roda = (0., Some(agora), Some(agora)); true }
    fn rolar(&mut self, d: f32) { let m = self.planta.max_rol(); if self.planta.pagina { if self.gira(d) { self.passar(d) } } else { self.rol_fim = (self.rol_fim - d * if self.planta.deitado { 1.6 } else { 1. }).clamp(0., m) } }
    /// Um quadro. true = a saida terminou e a janela pode sumir.
    fn quadro(&mut self) -> bool {
        if let Some(c) = &self.compasso { c.pronto() } let dt = (self.antes.elapsed().as_secs_f32() * 64.).clamp(0.05, 3.); self.antes = Instant::now(); let passo = |k: f32| 1. - (1. - k).powf(dt); if let Some(v) = self.virada { if v.elapsed().as_secs_f32() >= self.vira() { self.virada = None; self.folhas.take(); } self.redesenhar() }
        if std::mem::take(&mut self.pede) { self.redesenhar() }
        if let Some(t) = self.saindo { let p = t.elapsed().as_secs_f32() / dura(self.sai, true).max(0.01); if p >= 1. { return true; } self.assumir(pose(self.sai, p, true)); return false; }
        if self.viva { let p = (self.ini.elapsed().as_secs_f32() / dura(self.entra, false).max(0.01)).min(1.); self.assumir(pose(self.entra, p, false)); if p >= 1. { self.viva = false; self.fumaca = None; self.folhas.take(); self.redesenhar(); atualizar_lista() } }
        // cada item acende rapido e apaga devagar
        let seco = self.quais.opaco(); if let Some(i) = self.sobre { if !self.calor.iter().any(|c| c.0 == i) { self.calor.push((i, 0.)) } } let mut l = std::mem::take(&mut self.calor); for (i, c) in &mut l { let alvo = if self.sobre == Some(*i) { 1. } else { 0. }; if *c != alvo { *c += (alvo - *c) * if seco { 1. } else if alvo > *c { passo(0.38) } else { passo(0.16) }; if (alvo - *c).abs() < 0.02 { *c = alvo } self.sujar_peca(Some(*i)) } } l.retain(|c| c.1 > 0. || self.sobre == Some(c.0)); self.calor = l;
        if matches!(self.quais, MenuIni::Win7 | MenuIni::Vista) { let q = match self.sobre.map(|i| self.planta.pecas[i].a) { Some(a @ Alvo::Lugar(i)) if i != crate::plantas::PESSOA => a, _ => Alvo::Nada }; if q != self.foto.0 { self.foto = (q, self.foto.0, 0.) } if self.foto.2 < 1. { self.foto.2 = (self.foto.2 + 0.09 * dt).min(1.); if let Some(r) = self.planta.pessoa { self.sujar(r) } } }
        if (self.rol_fim - self.rol).abs() > 0.4 { self.rol += (self.rol_fim - self.rol) * passo(0.3); self.sujar_lista() } else if self.rol != self.rol_fim { self.rol = self.rol_fim; self.sujar_lista() }
        if self.leva.as_ref().is_some_and(|l| l.anda) { self.mirar(false) } self.virar_na_borda(); self.deslizar(dt / 64.); self.levantar(passo(0.24)); self.balancar(0.16 * dt); self.segurando();
        // os guardados entram neste quadro; os que faltam sao lidos fora daqui e surgem aos poucos
        let px = tamanho(self.planta.icone, self.e); let falta: Vec<(Alvo, String)> = self.planta.pecas.iter().filter(|p| self.planta.aparece(p, self.rol)).flat_map(|p| self.quais_figuras(p.a)).filter_map(|a| Some((self.chave(a).filter(|c| !self.pedidos.contains(c))?, self.figura_vem(a)?))).collect();
        for (c, s) in falta { if !self.pedidos.insert(c) { continue; } match guardada(&s, px) { Some(f) => self.receber(c, px, f, false), None => { let _ = self.envia.send((Pedido { chave: c, px }, s)); } } }
        for _ in 0..24 { let Ok((q, f)) = self.recebe.try_recv() else { break }; self.receber(q.chave, q.px, f, true) }
        let mut l = std::mem::take(&mut self.chegando); for (c, k) in &mut l { *k = (*k + 0.13 * dt).min(1.); self.sujar_icone(*c) } l.retain(|c| c.1 < 1.); self.chegando = l;
        let traco = self.pisca.elapsed().as_millis() % 1060 < 530; if traco != self.traco { self.traco = traco; self.sujar_busca() }
        if self.mexendo() { self.quieto = Instant::now() } else if self.quieto.elapsed().as_millis() > 400 { self.compasso = None; self.laminas.take(); } false
    }

    fn receber(&mut self, c: Alvo, px: i32, f: Pixels, surge: bool) { let f = f.and_then(|b| Some((self.pincel.bitmap(&b, px as u32, px as u32)?, cor_media(&b)))); self.icones.insert(c, f); self.folhas.take(); self.laminas.borrow_mut().paginas.clear(); if surge { self.chegando.push((c, 0.)) } self.sujar_icone(c) }
    fn sujar_icone(&self, c: Alvo) { for p in &self.planta.pecas { if self.quais_figuras(p.a).into_iter().any(|a| self.chave(a) == Some(c)) && self.planta.aparece(p, self.rol) { self.sujar(self.planta.onde(p, self.rol)) } } }
    fn sujar_busca(&self) { if let Some(r) = self.planta.busca { self.sujar(r) } }

    // ---------- texto da busca ----------
    /// Onde o texto fica dentro da caixa e o tamanho da letra.
    fn linha_da_busca(&self) -> Option<(Ret, f32)> { let r = self.planta.busca?; let (tam, raio) = self.jeito_da_caixa(r); let esq = if raio > 6. || tam > 20. { 40. } else { 11. }; Some((Ret::novo(r.x + esq, r.y, r.w - esq - if esq > 20. { 14. } else { 32. }, r.a), tam)) }
    fn jeito_da_caixa(&self, r: Ret) -> (f32, f32) { match self.quais { MenuIni::Launchpad => (13., 8.), MenuIni::Spotlight => (21., 0.), MenuIni::Win7 | MenuIni::Vista => (12., 3.), MenuIni::Metro | MenuIni::Win10 => (13., 0.), MenuIni::Win11 | MenuIni::Busca11 | MenuIni::Bolhas => (13., r.a / 2.), MenuIni::Busca10 => (14., 0.), _ => (12., 6.) } }
    fn letra_em(&self, x: f32) -> usize { let Some((r, tam)) = self.linha_da_busca() else { return 0 }; let x = x - r.x + self.anda.get(); let mut antes = 0.; for i in 1..=self.campo.tam() { let w = self.pincel.largura_de(&self.campo.trecho(0, i), tam); if x < (antes + w) / 2. { return i - 1; } antes = w } self.campo.tam() }
    fn na_busca(&self, x: i32, y: i32) -> bool { self.planta.busca.is_some_and(|r| r.tem(x as f32 / self.e, y as f32 / self.e)) }
    fn piscar(&mut self) { self.pisca = Instant::now(); self.traco = true; self.sujar_busca() }
    fn cursor(&mut self, para: usize, marcando: bool) { self.campo.mover(para, marcando); self.piscar() }
    fn mudou(&mut self, sim: bool) { self.piscar(); if self.renomeia.is_some() { self.redesenhar() } if sim && self.renomeia.is_none() { self.buscar(); if self.na_barra { avisar() } } }
    fn editar(&mut self, hw: HWND, q: Edita) {
        let s = match q { Edita::Tudo => { self.campo.tudo(); false } Edita::Copiar | Edita::Recortar => { let t = self.campo.marcado(); !t.is_empty() && copiar(hw, &t) && q == Edita::Recortar && self.campo.inserir("") } Edita::Colar => { let t = colado(hw); self.campo.inserir(t.trim_matches(['\r', '\n'])) } Edita::Desfazer => self.campo.desfazer(), Edita::Refazer => self.campo.refazer() }; self.mudou(s)
    }
    fn teclar(&mut self, hw: HWND, k: VIRTUAL_KEY, ctrl: bool, shift: bool) -> Feito {
        let texto = !self.campo.texto.is_empty(); let (lado, baixo) = self.planta.passo;
        if self.renomeia.is_some() { match k { VK_RETURN => { self.renomeado(true); return Feito::Nada; } VK_ESCAPE => { self.renomeado(false); return Feito::Nada; } VK_UP | VK_DOWN | VK_TAB | VK_NEXT | VK_PRIOR | VK_APPS => return Feito::Nada, _ => {} } }
        match k {
            VK_A if ctrl => self.editar(hw, Edita::Tudo), VK_C if ctrl => self.editar(hw, Edita::Copiar), VK_X if ctrl => self.editar(hw, Edita::Recortar), VK_V if ctrl => self.editar(hw, Edita::Colar), VK_Z if ctrl && shift => self.editar(hw, Edita::Refazer), VK_Z if ctrl => self.editar(hw, Edita::Desfazer), VK_Y if ctrl => self.editar(hw, Edita::Refazer),
            VK_INSERT if ctrl => self.editar(hw, Edita::Copiar), VK_INSERT if shift => self.editar(hw, Edita::Colar), VK_DELETE if shift => self.editar(hw, Edita::Recortar),
            VK_BACK if !texto && self.pasta.is_some() => self.abrir_pasta(None),
            VK_BACK => { let s = self.campo.apagar(false, ctrl); self.mudou(s) } VK_DELETE => { let s = self.campo.apagar(true, ctrl); self.mudou(s) }
            VK_ESCAPE => if self.treme.is_some() { self.tremer(false) } else if texto { let s = self.campo.limpar(); self.mudou(s) } else if self.pasta.is_some() { self.abrir_pasta(None) } else { return Feito::Fechar },
            // nas listas as setas dos lados andam no texto; nas grades, so com Ctrl ou Shift
            VK_LEFT | VK_RIGHT if texto && (ctrl || shift || lado == 0) => { let f = k == VK_RIGHT; let (a, b) = self.campo.sel(); let c = self.campo.cur; let p = if ctrl { self.campo.palavra(f) } else if !shift && a != b { if f { b } else { a } } else if f { c + 1 } else { c.saturating_sub(1) }; self.cursor(p, shift) }
            VK_HOME if texto => self.cursor(0, shift), VK_END if texto => self.cursor(usize::MAX, shift),
            VK_HOME => self.ir(0), VK_END => self.ir(usize::MAX), VK_TAB => self.selecionar(if shift { -1 } else { 1 }),
            VK_DOWN => self.selecionar(baixo), VK_UP => self.selecionar(-baixo), VK_LEFT if lado != 0 => self.selecionar(-lado), VK_RIGHT if lado != 0 => self.selecionar(lado),
            VK_NEXT => self.rolar(-self.planta.lista.a), VK_PRIOR => self.rolar(self.planta.lista.a),
            VK_RETURN if texto && self.vis.is_empty() => return Feito::Abrir(format!("search-ms:query={}", self.campo.texto)),
            // Ctrl+Enter e Ctrl+Shift+Enter abrem como administrador
            VK_RETURN if ctrl && !self.sel.is_some_and(|i| self.e_pagina(self.planta.pecas[i].a)) => return self.sel.and_then(|i| self.alvo_de(self.planta.pecas[i].a)).map_or(Feito::Nada, Feito::Admin), VK_RETURN => return self.sel.map_or(Feito::Nada, |i| self.usar(i)),
            VK_APPS => return self.sel.map_or(Feito::Nada, |i| self.opcoes(i)), _ => {}
        }
        Feito::Nada
    }
    fn opcoes(&self, i: usize) -> Feito { let a = self.planta.pecas[i].a; if let (Alvo::Grupo(_), Some(n), true) = (a, self.item_da_mesa(a), self.mesa.is_some()) { return Feito::Pasta(n); } if self.e_pagina(a) { return Feito::Nada; } if let Alvo::Recente(i) = a { return self.recentes.get(i).map_or(Feito::Nada, |r| Feito::Arquivo(r.1.clone())); } self.item(a).map_or(Feito::Nada, |i| Feito::Opcoes(i.0.clone(), i.1.clone(), matches!(a, Alvo::Fixo(_)))) }

    // ---------- desenho ----------
    fn painel_escuro(&self) -> bool { self.tema.estilo == Estilo::Win7 && !self.tema.claro7() }
    fn fiel10(&self) -> bool { self.quais == MenuIni::Win10 && self.tema.medido() }
    /// Caixa e letras lisas, como no 11.
    fn fiel11(&self) -> bool { self.quais.painel() || self.quais == MenuIni::Win11 && self.tema.estilo.liso() }
    /// A foto da pessoa, redonda ou quadrada.
    fn retratar(&self, r: Ret, raio: f32) -> bool { let Some(b) = &self.retrato else { return false }; self.pincel.dentro(r, raio, || self.pincel.imagem(b, r, 1.)); true }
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
            MenuIni::Win10 if t.estilo == Estilo::Novo10 => { estilo::fundo(p, w, a, t); p.cheio(Ret::novo(0., 0., 48., a), 0., n(0.16), n(0.16)) }
            MenuIni::Win10 | MenuIni::Busca10 if t.fiel => { let claro = t.texto.r < 0.5; let c = cor(if claro { 0xE6E7E9 } else { 0x1F1F1F }); let v = if claro { 0.55 } else { 0.5 }; p.cheio(tudo, 0., c.com(v), c.com(v)); let l = t.texto.com(0.12); p.borda(Ret::novo(0.5, 0.5, w - 1., a - 1.), 0., l, l, 1.) }
            MenuIni::Win10 => { let c = mistura(cor(0x1B1D21), t.orbe_escuro, 0.18); p.cheio(tudo, 0., c.com(0.86 * k.max(0.7)), c.com(0.9 * k.max(0.7))); p.cheio(Ret::novo(0., 0., 48., a), 0., n(0.18), n(0.18)); p.borda(Ret::novo(0.5, 0.5, w - 1., a - 1.), 0., b(0.14), b(0.14), 1.) }
            MenuIni::Bolhas => {
                // ceu em cima, luz do tema nascendo no chao e bolhas de sabao de varios tamanhos subindo pelos lados
                let ceu = mistura(t.orbe_claro, cor(0x7CCBF5), 0.55); let fundo = mistura(t.orbe_escuro, cor(0x0C5F96), 0.45); p.cheio(tudo, 0., ceu.com(0.34 * k), fundo.com(0.62 * k)); p.halo(w * 0.5, a + 20., w * 0.75, 230., t.luz, 0.5); p.halo(w * 0.15, 0., 260., 150., Cor::BRANCO, 0.35);
                for (x, l, v) in [(0.2, 60., 0.07), (0.29, 18., 0.09), (0.72, 110., 0.05)] { p.linha(w * x + 90., 0., w * x - 90., a, b(v), l) }
                for (x, y, r) in [(0.965, 0.62, 34.), (0.9, 0.735, 13.), (0.985, 0.77, 9.), (0.01, 0.7, 20.), (0.005, 0.4, 9.), (0.995, 0.36, 11.), (0.5, 0.79, 10.), (0.56, 0.76, 5.), (0.33, 0.8, 7.)] { self.sabao(w * x, a * y, r, 0.6, 0.) }
                p.cheio(Ret::novo(0., a - 104., w, 104.), 0., b(0.2), b(0.07)); p.linha(0., a - 104.5, w, a - 104.5, b(0.4), 1.); p.borda(Ret::novo(0.7, 0.7, w - 1.4, a - 1.4), 8., b(0.95), b(0.45), 1.4)
            }
            _ => { estilo::fundo(p, w, a, t); if self.quais == MenuIni::Win11 { let c = t.letra(); let h = 58.; p.cheio(Ret::novo(1., a - h, w - 2., h - 1.), 0., c.com(0.05), c.com(0.05)); p.linha(1., a - h - 0.5, w - 1., a - h - 0.5, c.com(0.12), 1.) } }
        }
    }
    fn altura_lugar(&self) -> f32 { let mut y = self.planta.pecas.iter().filter(|p| p.j == Jeito::Lugar).map(|p| p.r.y); match (y.next(), y.next()) { (Some(a), Some(b)) => b - a, _ => 32. } }
    /// Cor da letra. `q` = quanto o item esta aceso.
    fn tinta(&self, a: Alvo, q: f32) -> Cor {
        match self.quais {
            MenuIni::Win10 if self.tema.medido() => self.tema.texto,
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
            MenuIni::Win10 if self.tema.medido() => { let l = |a: f32| self.tema.texto.com(a * q); p.cheio(r, 0., l(0.1), l(0.1)); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 0., l(0.16), l(0.16), 1.) }
            MenuIni::Win10 => { p.cheio(r, 0., b(0.12), b(0.12)); p.dentro(r, 0., || p.halo(self.luz, r.y + r.a / 2., 90., 50., Cor::BRANCO, 0.14 * q)); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 0., b(0.28), b(0.28), 1.) }
            MenuIni::Busca10 => { let c = self.tema.letra().com(0.12 * q); p.cheio(r, 0., c, c) }
            MenuIni::Launchpad => p.cheio(r, 14., b(0.18 * 1.), b(0.12)), _ if x.j == Jeito::Grade => { let c = self.tema.letra().com(0.13 * q); p.cheio(r, 7., c, c); p.borda(r, 7., c, c, 1.) }
            MenuIni::Bolhas => { p.cheio(r, r.a / 2., b(0.4), b(0.12)); p.borda(r, r.a / 2., b(0.9), b(0.4), 1.) } _ => estilo::realce(p, r, q, self.luz, &self.tema),
        }
    }
    fn figura(&self, a: Alvo, r: Ret) { if let Some(Some((b, _))) = self.chave(a).and_then(|c| self.icones.get(&c)) { let r = Ret::novo(r.x.round(), r.y.round(), r.w, r.a); self.pincel.imagem(b, r, self.surgiu(a)); let k = self.escuro.get(); if k > 0. { self.pincel.escurecer(b, r, k * self.surgiu(a)) } } }
    /// Quanto o icone ja apareceu (0 a 1).
    fn surgiu(&self, a: Alvo) -> f32 { if self.chegando.is_empty() { return 1.; } let c = self.chave(a); self.chegando.iter().find(|x| Some(x.0) == c).map_or(1., |x| x.1) }
    fn rotulo(&self, s: &str, r: Ret, tam: f32, forte: bool, centro: bool, c: Cor) { if c.r > 0.5 && self.quais != MenuIni::Win95 && !self.fiel10() && !self.fiel11() { self.pincel.texto(s, Ret { y: r.y + 1., ..r }, tam, forte, centro, Cor::PRETO.com(0.5)) } self.pincel.texto(s, r, tam, forte, centro, c) }
    /// Capsula de vidro claro, com o brilho na metade de cima.
    fn vidrinho(&self, r: Ret, q: f32) { let (p, t) = (&self.pincel, &self.tema); let b = |a: f32| Cor::BRANCO.com(a); if q > 0.01 { p.halo(r.x + r.w / 2., r.y + r.a / 2., r.w * 0.6, r.a, t.luz, 0.5 * q) } p.cheio(r, r.a / 2., b(0.22 + 0.2 * q), b(0.1 + 0.16 * q)); p.cheio(Ret::novo(r.x + 5., r.y + 1.5, r.w - 10., r.a * 0.44), r.a * 0.22, b(0.5 + 0.2 * q), b(0.08)); p.borda(r, r.a / 2., b(0.9), b(0.45), 1.) }
    /// Bolha de sabao: quase vazia no meio, borda clara com as cores do arco-iris, brilho em cima e o reflexo do outro lado.
    fn sabao(&self, cx: f32, cy: f32, r: f32, f: f32, q: f32) {
        let p = &self.pincel; let t = &self.tema; let b = |a: f32| Cor::BRANCO.com(a * f); let c = |r: f32, g: f32, b: f32, a: f32| Cor { r, g, b, a: a * f }; p.disco(cx, cy, r, r, b(0.05 + 0.12 * q), mistura(t.orbe_claro, Cor::BRANCO, 0.35).com((0.42 + 0.2 * q) * f));
        let g = (r * 0.07).max(0.8); p.elipse(cx - g * 0.4, cy, r - g * 1.4, r - g * 1.4, c(1., 0.55, 0.85, 0.32 + 0.3 * q), g); p.elipse(cx + g * 0.4, cy + g * 0.3, r - g * 1.6, r - g * 1.6, c(0.45, 1., 0.95, 0.36 + 0.3 * q), g); p.elipse(cx, cy, r - 0.6, r - 0.6, b(0.85), 1.1);
        p.halo(cx + r * 0.34, cy + r * 0.56, r * 0.42, r * 0.26, Cor::BRANCO, (0.42 + 0.2 * q) * f); p.girado(-0.55, cx, cy, || p.disco_em(cx, cy - r * 0.62, r * 0.46, r * 0.2, b(0.92), b(0.12)))
    }
    fn gel(&self, r: Ret, raio: f32, a: Cor, b: Cor, q: f32, brilho: f32) { let p = &self.pincel; let w = |a: f32| Cor::BRANCO.com(a); let k = 0.72 + 0.28 * q; p.cheio(r, raio, a.com(a.a * k), b.com(k)); p.cheio(Ret::novo(r.x + 2., r.y + 1.5, r.w - 4., r.a * 0.45), (raio - 1.).max(0.), w(brilho), w(0.1)); p.borda(r, raio, w(0.85), w(0.4), 1.) }
    fn pintar_xis(&self, i: usize) { if let Some(z) = self.xis(i) { let (p, x, y) = (&self.pincel, z.x + z.w / 2., z.y + z.a / 2.); let c = cor(0x5A5A5E); p.disco(x, y, 8.5, 8.5, cor(0xFAFAFA), cor(0xEDEDED)); p.elipse(x, y, 8.5, 8.5, c.com(0.45), 0.8); for s in [-1f32, 1.] { p.linha(x - 3., y - 3. * s, x + 3., y + 3. * s, c, 1.6) } } }
    /// Algo anda na mesa do Launchpad, e os icones ja chegaram todos?
    fn laminado(&self) -> bool { self.quais == MenuIni::Launchpad && self.planta.pagina && self.chegando.is_empty() && self.campo.texto.is_empty() && (self.treme.is_some() || self.rol != self.rol_fim || self.dedo.as_ref().is_some_and(|d| d.anda) || !self.desliza.is_empty()) }
    /// Prepara as folhas que este quadro usa: as paginas a vista e, com a tela parada, uma vizinha por vez, para virar sem engasgo.
    fn laminar(&self) {
        let l = self.planta.lista; let sel = self.sel.filter(|_| self.teclou); let c = crate::desenho::chave((self.treme.is_some(), self.icones.len(), sel, self.planta.pecas.len(), self.pasta, self.engolido.as_ref().map(|e| &e.0))); let mut g = self.laminas.borrow_mut(); if g.chave != c { g.chave = c; g.paginas.clear() }
        if g.fundo.is_none() { g.fundo = self.pincel.folha(|| self.fundo()) } let ult = (self.planta.max_rol() / l.w).round() as usize; let (a, b) = ((self.rol / l.w).floor().max(0.) as usize, (self.rol / l.w).ceil().max(0.) as usize); let mut faz: Vec<usize> = [a, b].into_iter().filter(|p| *p <= ult && !g.paginas.contains_key(p)).collect(); faz.dedup();
        if faz.is_empty() && self.rol == self.rol_fim { faz.extend([a + 1, a.wrapping_sub(1)].into_iter().find(|p| *p <= ult && !g.paginas.contains_key(p))); let perto = |p: &usize| p.abs_diff(a) <= 1; g.paginas.retain(|p, _| perto(p)) }
        for pg in faz { let dx = self.rol - pg as f32 * l.w; let f = self.pincel.folha(|| self.pincel.posto(dx, 0., 1., 0., 0., || for (i, x) in self.planta.pecas.iter().enumerate() { if x.rola && ((x.r.x - l.x) / l.w).floor() as usize == pg { self.peca_parada(i, x); self.pintar_xis(i) } })); if let Some(f) = f { g.paginas.insert(pg, f); } }
    }
    /// Carimba a peca pronta, deslocada e girada. false = nao ha folha para ela.
    fn carimbar(&self, x: &Peca, d: (f32, f32), g: f32) -> bool {
        if !self.laminado() { return false; } let l = self.planta.lista; let pg = ((x.r.x - l.x) / l.w).floor().max(0.) as usize; let f = self.laminas.borrow(); let Some(f) = f.paginas.get(&pg) else { return false }; let k = pg as f32 * l.w; let (x0, y0) = ((x.r.x - k).floor() - 2., x.r.y.floor() - 2.); let de = Ret::novo(x0, y0, x.r.w.ceil() + 5., x.r.a.ceil() + 5.); let para = Ret { x: de.x + k - self.rol, ..de };
        let r = self.planta.onde(x, self.rol); if g == 0. { let (dx, dy) = (d.0 + para.x, d.1 + para.y); self.pincel.carimbo(f, de, Ret { x: dx, y: dy, ..para }, 1.) } else { self.pincel.torto(g, d.0, d.1, r.x + r.w / 2., r.y + r.a / 2. - 12., || self.pincel.carimbo(f, de, para, 1.)) } true
    }
    fn vidro_da_pasta(&self, z: Ret, k: f32) { let b = |a: f32| Cor::BRANCO.com((a * k).min(1.)); self.pincel.cheio(z, z.w * 0.22, b(0.4), b(0.34)); self.pincel.borda(z, z.w * 0.22, b(0.42), b(0.2), 1.) }
    fn peca(&self, i: usize, x: &Peca) {
        if self.na_mao(i) { return; }
        // vai virar pasta: uma moldura fina em volta, o app vai para o primeiro lugar dela e o nome some. Pasta pronta incha.
        if self.mira.0 == Some(i) && self.mira.1 > 0. {
            let (k, r, p) = (self.mira.1, self.lugar(i), &self.pincel); if !matches!(x.a, Alvo::Grupo(_)) { let z = quadro_mac(r, 1. + 0.12 * k); self.vidro_da_pasta(z, k); let f = casinha(z, 3, 0.13, 0); let q = Ret::novo(r.x + (r.w - 72.) / 2., r.y + 8., 72., 72.); let m = |a: f32, b: f32| a + (b - a) * k; self.figura(x.a, Ret::novo(m(q.x, f.x), m(q.y, f.y), m(72., f.w), m(72., f.w))) } else { let (cx, cy) = (r.x + r.w / 2., r.y + 44.); let o = self.planta.onde(x, self.rol); let c = |f: Ret| p.dentro(f, 0., || self.peca_parada(i, x)); p.posto(r.x - o.x, r.y - o.y, 1. + 0.35 * k, cx - (r.x - o.x), cy - (r.y - o.y), || c(Ret { a: 84., ..o })) }
            let nome = match x.a { Alvo::Grupo(g) => self.grupos.get(g).map_or("", |g| self.nome_do_grupo(g.0)), a => self.item(a).map_or("", |a| a.0.as_str()) }; if k < 0.98 { self.rotulo(nome, Ret::novo(r.x + 3., r.base() - 25., r.w - 6., 20.), 12.5, false, true, Cor::BRANCO.com(1. - k)) } return;
        }
        if let Some(t) = self.treme.filter(|_| x.rola) {
            // cada um no seu compasso, como no Launchpad
            let r = self.planta.onde(x, self.rol); let d = self.desliza.get(&i).copied().unwrap_or_default(); let (cx, cy) = (r.x + r.w / 2., r.y + r.a / 2. - 12.); if self.aperta == Some(i) && self.engole { return self.apertada(i, x); } let g = (0.019 + 0.0035 * (i * 7 % 5) as f32) * (t.elapsed().as_secs_f32() / TREMOR * std::f32::consts::TAU + i as f32 * 2.1).sin();
            if self.carimbar(x, d, g) { return; } return self.pincel.torto(g, d.0, d.1, cx, cy, || { self.peca_parada(i, x); self.pintar_xis(i) });
        }
        if x.rola && self.aperta != Some(i) && self.carimbar(x, self.desliza.get(&i).copied().unwrap_or_default(), 0.) { return; }
        if let Some(d) = self.desliza.get(&i) { let r = self.planta.onde(x, self.rol); return self.pincel.posto(d.0, d.1, 1., r.x + r.w / 2., r.y + (r.a - 24.) / 2., || self.peca_parada(i, x)); } let r = self.planta.onde(x, self.rol); if self.aperta == Some(i) && x.rola && self.quais == MenuIni::Launchpad { return self.apertada(i, x); } if self.aperta == Some(i) && !self.quais.opaco() && self.sobre == Some(i) { return self.pincel.posto(0., 0., 0.955, r.x + r.w / 2., r.y + r.a / 2., || self.peca_parada(i, x)); } self.peca_parada(i, x) }
    /// Onde a peca esta neste instante da animacao e quanto dela aparece. None = ainda nao chegou.
    fn voo(&self, i: usize, r: Ret) -> Option<(Ret, f32)> {
        let (cx, cy) = (r.x + r.w / 2., r.y + r.a / 2.); let (w, a) = (self.planta.w, self.planta.a); let em = |k: f32, ox: f32, oy: f32| Ret::novo(ox + (r.x - ox) * k, oy + (r.y - oy) * k, r.w * k, r.a * k); let anda = |dx: f32, dy: f32| Ret { x: r.x + dx, y: r.y + dy, ..r };
        if let Some(v) = self.virada { let e = sai_forte((v.elapsed().as_secs_f32() / self.vira()).min(1.)); let l = self.planta.lista; if let Some((cx, cy)) = self.nasce { return Some((em(0.2 + 0.8 * e, cx, cy), e)); } return Some((em(0.82 + 0.18 * e, l.x + l.w / 2., l.y + l.a / 2.), e)); }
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
        let mut f = self.folhas.borrow_mut(); if f.is_none() { *f = p.folha(|| self.parado(tudo)).zip(p.folha(|| { p.dentro(t.lista, 0., || for (i, x) in t.pecas.iter().enumerate() { if x.rola && t.aparece(x, self.rol) && !self.na_mao(i) { self.peca_parada(i, x) } }); for (i, x) in t.pecas.iter().enumerate() { if !x.rola { self.peca_parada(i, x) } } })) }
        if let Some((fundo, pecas)) = &*f {
            let k = self.pose.alfa; p.recorte(fundo, tudo, k); let m = 5.; let leva = |i: usize, x: &Peca| { let r = t.onde(x, self.rol); let r = Ret::novo(r.x - m, r.y - m, r.w + 2. * m, r.a + 2. * m); if let Some((z, al)) = if self.virada.is_some() && !x.rola { Some((r, 1.)) } else { self.voo(i, r) } { p.carimbo(pecas, r, z, al * k) } };
            let abre = self.virada.filter(|_| self.pasta_do_mac()).map(|v| sai_forte((v.elapsed().as_secs_f32() / self.vira()).min(1.))); if let Some(e) = abre { self.quadro_da_pasta(0.2 + 0.8 * e, e * k) } p.dentro(if abre.is_some() { tudo } else { t.lista }, 0., || for (i, x) in t.pecas.iter().enumerate() { if x.rola && t.aparece(x, self.rol) { leva(i, x) } }); for (i, x) in t.pecas.iter().enumerate() { if !x.rola { leva(i, x) } }
        }
        self.pintar_arraste(); p.terminar_area()
    }
    fn peca_parada(&self, i: usize, x: &Peca) {
        let (p, t) = (&self.pincel, &self.tema); let r = self.planta.onde(x, self.rol); let calor = self.calor.iter().find(|c| c.0 == i).map_or(if cfg!(test) && self.sobre == Some(i) { 1. } else { 0. }, |c| c.1); let q = if self.sel == Some(i) && self.sobre != Some(i) { calor.max(0.8) } else { calor }; let q = if self.quais == MenuIni::Launchpad && x.rola { if self.sel == Some(i) && (self.teclou || !self.campo.texto.is_empty()) { 0.8 } else { 0. } } else { q }; let c = self.tinta(x.a, if q > 0.5 { 1. } else { 0. }); let b = |a: f32| Cor::BRANCO.com(a);
        let nome = match x.a { Alvo::Grupo(g) => self.grupos.get(g).map_or("", |g| self.nome_do_grupo(g.0)), Alvo::Todos if self.pasta.is_some() && self.quais == MenuIni::Launchpad => self.nome_do_grupo(self.pasta.unwrap_or(0)), Alvo::Lugar(crate::plantas::PESSOA) => self.nome.as_str(), Alvo::Sair => "Fazer logoff", Alvo::Lugar(i) => LUGARES[i].0, Alvo::Energia => match self.quais { MenuIni::Xp => "Desligar o computador", MenuIni::Win95 => "Desligar...", MenuIni::Win7 | MenuIni::Vista => "Desligar", _ => "Desligar" }, Alvo::Todos => if self.todos || self.pasta.is_some() || !self.campo.texto.is_empty() { "Voltar" } else if self.quais == MenuIni::Win95 { "Programas" } else { "Todos os programas" }, a => self.item(a).map_or("", |i| i.0.as_str()) }; let sinal = match x.a { Alvo::Lugar(i) => SIMBOLOS[i], Alvo::Energia => "\u{E7E8}", Alvo::Sair => "\u{E8D7}", _ => "" };
        match x.j {
            Jeito::Melhor => { self.realce(r, q, x); self.figura(x.a, Ret::novo(r.x + 12., r.y + 12., 40., 40.)); self.rotulo(nome, Ret::novo(r.x + 64., r.y + 11., r.w - 96., 22.), 14., true, false, c); self.rotulo(self.tipo_de(x.a), Ret::novo(r.x + 64., r.y + 33., r.w - 96., 20.), 12., false, false, c.com(0.68)) }
            Jeito::Aba => { let k = if let Alvo::Aba(k) = x.a { k } else { 0 }; let sim = k == self.aba; self.rotulo(["Tudo", "Aplicativos", "Configurações"][k], r, 13., sim, true, c.com(if sim { 1. } else { 0.68 + 0.3 * q })); if sim { let l = if self.quais == MenuIni::Busca11 { 18. } else { r.w - 24. }; p.cheio(Ret::novo(r.x + (r.w - l) / 2., r.base() - 3., l, 3.), if l < 20. { 1.5 } else { 0. }, t.luz, t.luz) } }
            Jeito::Acao => { let Some(a) = self.sel.map(|i| self.planta.pecas[i].a) else { return }; let k = x.a == Alvo::Acao(1); if k && !self.e_programa(a) { return; } self.realce(r, q, x); p.simbolo_de(if k { "\u{E7EF}" } else { "\u{E8A7}" }, Ret::novo(r.x + 8., r.y, 24., r.a), 15., c); self.rotulo(if k { "Executar como administrador" } else if self.tipo_de(a) == "Conta" { "Copiar o resultado" } else { "Abrir" }, Ret::novo(r.x + 42., r.y, r.w - 46., r.a), 13., false, false, c) }
            Jeito::Linha if self.quais.painel() && matches!(x.a, Alvo::App(_)) => { self.realce(r, q, x); self.figura(x.a, Ret::novo(r.x + 8., r.y + (r.a - 24.) / 2., 24., 24.)); self.rotulo(nome, Ret::novo(r.x + 42., r.y, r.w - 78., r.a), 13., false, false, c); p.simbolo_de("\u{E76C}", Ret::novo(r.dir() - 30., r.y, 24., r.a), 10., c.com(0.65)) }
            Jeito::Linha => { self.realce(r, q, x); let s = (r.a - 6.).min(32.).max(16.); let s = if s < 32. { s.min(24.) } else { s }; self.figura(x.a, Ret::novo(r.x + 6., r.y + (r.a - s) / 2., s, s)); self.rotulo(nome, Ret::novo(r.x + s + 15., r.y, r.w - s - 20., r.a), 12., false, false, c) }
            Jeito::Grade => { self.realce(r, q, x); let s = if self.quais == MenuIni::Launchpad { 72. } else { 40. }; self.figura(x.a, Ret::novo(r.x + (r.w - s) / 2., r.y + (r.a - s - 24.) / 2., s, s)); self.rotulo(nome, Ret::novo(r.x + 3., r.base() - 25., r.w - 6., 20.), if s > 50. { 12.5 } else { 11.5 }, false, true, c) }
            // no original recente todos os blocos tem a mesma cor discreta
            Jeito::Azulejo if self.fiel10() => { if t.estilo == Estilo::Novo10 { let c = mistura(t.orbe_escuro, Cor::PRETO, 0.12); p.cheio(r, 0., mistura(c, Cor::BRANCO, 0.16).com(0.86), c.com(0.78)); p.dentro(r, 0., || p.halo(self.luz, r.base(), 80., 60., t.luz, 0.5 * q)) } else { let k = if t.texto.r < 0.5 { b(0.42) } else { b(0.1) }; p.cheio(r, 0., k, k) } if q > 0. { let l = t.texto.com(0.45 * q); p.borda(Ret::novo(r.x + 1., r.y + 1., r.w - 2., r.a - 2.), 0., l, l, 2.) } self.figura(x.a, Ret::novo(r.x + 32., r.y + 28., 36., 36.)); self.rotulo(nome, Ret::novo(r.x + 8., r.base() - 25., r.w - 12., 20.), 11.5, false, false, c) }
            Jeito::Azulejo => {
                let base = match x.a { Alvo::Lugar(i) => cor(CORES[i]), a => match self.chave(a).and_then(|c| self.icones.get(&c)) { Some(Some((_, k))) => mistura(mistura(t.orbe_escuro, Cor::PRETO, 0.2), mistura(*k, Cor::PRETO, 0.42), self.surgiu(x.a)), _ => mistura(t.orbe_escuro, Cor::PRETO, 0.2) } }; let base = if self.quais == MenuIni::Win10 { base.com(0.82) } else { base }; p.cheio(r, 0., mistura(base, Cor::BRANCO, 0.1).com(base.a), base);
                if q > 0. { let z = Ret::novo(r.x - 1.5, r.y - 1.5, r.w + 3., r.a + 3.); p.cheio(r, 0., b(0.12), b(0.08)); p.borda(z, 0., b(0.85 * q), b(0.85 * q), 2.5) }
                let s = 48.; let z = Ret::novo(r.x + (r.w - s) / 2., r.y + (r.a - s) / 2. - 8., s, s); if sinal.is_empty() { self.figura(x.a, z) } else { p.simbolo_de(sinal, z, 36., Cor::BRANCO) } self.rotulo(nome, Ret::novo(r.x + 8., r.base() - 24., r.w - 12., 20.), 11.5, false, false, Cor::BRANCO)
            }
            // um grupo: quadro de vidro com os primeiros programas dentro
            Jeito::Pasta if self.quais == MenuIni::Launchpad => {
                let z = quadro_mac(r, 1.); self.vidro_da_pasta(z, 1. + 0.3 * q); for (k, a) in self.quais_figuras(x.a).into_iter().enumerate() { if self.engolido.is_some() && self.item(a).map(|a| &a.1) == self.engolido.as_ref().map(|e| &e.0) { continue; } self.figura(a, casinha(z, 3, 0.13, k)) }
                let e = self.escuro.get(); if e > 0. { p.cheio(z, z.w * 0.22, Cor::PRETO.com(e * 0.6), Cor::PRETO.com(e * 0.6)) } self.rotulo(nome, Ret::novo(r.x + 3., r.base() - 25., r.w - 6., 20.), 12.5, false, true, c)
            }
            Jeito::Pasta => {
                let s = (r.a - 28.).min(r.w - 8.); let z = Ret::novo(r.x + (r.w - s) / 2., r.y + 2., s, s); let bolha = self.quais == MenuIni::Bolhas; let raio = s * if bolha { 0.36 } else { 0.22 }; let l = if self.quais == MenuIni::Win11 { t.letra() } else { Cor::BRANCO }; if q > 0. { p.halo(z.x + s / 2., z.y + s / 2., s * 0.8, s * 0.8, t.luz, 0.5 * q) }
                if bolha { p.cheio(z, raio, t.orbe_claro.com(0.6), t.orbe_escuro.com(0.55)); p.cheio(Ret::novo(z.x + s * 0.1, z.y + 2., s * 0.8, s * 0.4), raio * 0.8, b(0.6), b(0.05)) } else { p.cheio(z, raio, l.com(0.16 + 0.1 * q), l.com(0.1 + 0.1 * q)) } p.borda(z, raio, l.com(0.5 + 0.3 * q), l.com(0.25), 1.);
                let n = if self.por_pasta() == 9 { 3 } else { 2 }; let borda = s * if bolha { 0.17 } else { 0.13 }; let vao = s * 0.06; let d = (s - 2. * borda - (n as f32 - 1.) * vao) / n as f32; for (k, a) in self.quais_figuras(x.a).into_iter().enumerate() { let y = Ret::novo(z.x + borda + (k % n) as f32 * (d + vao), z.y + borda + (k / n) as f32 * (d + vao), d, d); self.figura(a, y) }
                self.rotulo(nome, Ret::novo(r.x - 2., r.base() - 25., r.w + 4., 20.), 12., false, true, c)
            }
            Jeito::Bolha => {
                let (cx, cy, d) = (r.x + r.w / 2., r.y + 42., 76. + 7. * q); if q > 0. { p.halo(cx, cy, 66., 60., t.luz, 0.8 * q) } let s = 44. + 4. * q; p.halo(cx, cy + s * 0.48, s * 0.5, s * 0.14, Cor::PRETO, 0.3); self.figura(x.a, Ret::novo(cx - s / 2., cy - s / 2., s, s)); self.sabao(cx, cy, d / 2., 1., q);
                self.rotulo(nome, Ret::novo(r.x + 1., r.base() - 24., r.w - 2., 20.), 11.5, q > 0.5, true, c)
            }
            Jeito::Lugar => match self.quais {
                MenuIni::Bolhas => { self.vidrinho(r, q); p.simbolo_de(sinal, Ret::novo(r.x + 8., r.y, 22., r.a), 14., c); self.rotulo(nome, Ret::novo(r.x + 34., r.y, r.w - 40., r.a), 12., false, false, c) }
                MenuIni::Win7 | MenuIni::Vista | MenuIni::Lumaero => { self.realce(r, q, x); self.rotulo(nome, Ret::novo(r.x + 12., r.y, r.w - 16., r.a), 12., false, false, c) }
                _ => { self.realce(r, q, x); let z = Ret::novo(r.x + 6., r.y + (r.a - 24.) / 2., 24., 24.); if self.chave(x.a).and_then(|c| self.icones.get(&c)).is_some_and(|f| f.is_some()) { self.figura(x.a, z) } else { p.simbolo_de(sinal, Ret::novo(r.x + 7., r.y, 22., r.a), 15., if self.quais == MenuIni::Xp && q < 0.5 { cor(0x2A74E0) } else { c }) } self.rotulo(nome, Ret::novo(r.x + 38., r.y, r.w - 42., r.a), 12., self.quais == MenuIni::Xp, false, c) }
            },
            Jeito::Simbolo => { let mut c = c; if self.quais == MenuIni::Win10 { self.realce(r, q, x) } else { if matches!(self.quais, MenuIni::Win11 | MenuIni::Spotlight | MenuIni::Lista) { c = t.letra() } let v = 0.06 + 0.16 * q; p.cheio(r, r.a / 2., c.com(v), c.com(v)); } if x.a == Alvo::Lugar(crate::plantas::PESSOA) && self.retratar(Ret::novo(r.x + (r.w - 28.) / 2., r.y + (r.a - 28.) / 2., 28., 28.), 14.) { return; } p.simbolo_de(sinal, r, 16., c) }
            Jeito::Botao if self.pasta_do_mac() && x.a == Alvo::Todos => { if q > 0. { p.cheio(r, 10., b(0.1 * q), b(0.1 * q)) } self.rotulo(if self.renomeia.is_some() { &self.campo.texto } else { nome }, r, 25., false, true, Cor::BRANCO) }
            Jeito::Botao if x.a == Alvo::Todos => {
                self.realce(r, q, x); let seta = if self.todos || self.pasta.is_some() || !self.campo.texto.is_empty() { "\u{E76B}" } else { "\u{E76C}" }; let procura = if self.planta.busca.is_none() && !self.campo.texto.is_empty() { crate::idioma::f("Procurando: {}|", &[&self.campo.texto]) } else { nome.to_string() };
                match self.quais {
                    // no XP o nome fica no meio, com a seta verde; no 95, a setinha preta no fim
                    MenuIni::Xp => { self.rotulo(&procura, Ret::novo(r.x + 6., r.y, r.w - 40., r.a), 12., true, true, c); let z = Ret::novo(r.dir() - 34., r.y + (r.a - 18.) / 2., 18., 18.); p.cheio(z, 3., cor(0x7CD06A), cor(0x2E8A24)); p.borda(z, 3., b(0.9), b(0.5), 1.); let (cx, cy) = (z.x + 9., z.y + 9.); let v = if seta == "\u{E76B}" { -1. } else { 1. }; p.poligono(&[(cx - 4. * v, cy - 5.), (cx + 5. * v, cy), (cx - 4. * v, cy + 5.)], Cor::BRANCO, Cor::BRANCO) }
                    MenuIni::Win95 => { p.simbolo_de("\u{E8FD}", Ret::novo(r.x + 7., r.y, 22., r.a), 15., c); self.rotulo(&procura, Ret::novo(r.x + 38., r.y, r.w - 60., r.a), 12., false, false, c); let (cx, cy) = (r.dir() - 14., r.y + r.a / 2.); p.poligono(&[(cx - 2., cy - 4.5), (cx + 3., cy), (cx - 2., cy + 4.5)], c, c) }
                    MenuIni::Win11 => { if q == 0. { let k = t.letra().com(0.09); p.cheio(r, 5., k, k) } self.rotulo(&procura, Ret::novo(r.x + 14., r.y, r.w - 34., r.a), 11.5, false, false, c); p.simbolo_de(seta, Ret::novo(r.dir() - 24., r.y, 20., r.a), 10., c) } MenuIni::Bolhas => { self.vidrinho(r, q); self.rotulo(&procura, r, 12., false, true, c) } _ => { p.simbolo_de(seta, Ret::novo(r.x + 6., r.y, 18., r.a), 11., if self.quais == MenuIni::Xp && q < 0.5 { cor(0x2E9A2E) } else { c }); self.rotulo(&procura, Ret::novo(r.x + 30., r.y, r.w - 34., r.a), 12., self.quais == MenuIni::Xp, false, c) } }
            }
            Jeito::Botao => match self.quais {
                MenuIni::Win7 | MenuIni::Vista => { p.cheio(r, 3., b(0.26 + 0.2 * q), b(0.08 + 0.12 * q)); p.dentro(r, 3., || p.halo(r.x + r.w / 2., r.base(), r.w * 0.6, 18., t.luz, 0.8 * q)); p.borda(r, 3., Cor::PRETO.com(0.6), Cor::PRETO.com(0.6), 1.); p.borda(Ret::novo(r.x + 1., r.y + 1., r.w - 2., r.a - 2.), 2., b(0.5), b(0.25), 1.); let s = r.dir() - 26.; p.linha(s, r.y + 2., s, r.base() - 2., Cor::PRETO.com(0.55), 1.); p.linha(s + 1., r.y + 2., s + 1., r.base() - 2., b(0.4), 1.); let (cx, cy) = (s + 13., r.y + r.a / 2.); p.poligono(&[(cx - 2.5, cy - 4.5), (cx + 3., cy), (cx - 2.5, cy + 4.5)], Cor::BRANCO, Cor::BRANCO); self.rotulo(nome, Ret { w: r.w - 26., ..r }, 12., false, true, c) }
                MenuIni::Xp => { p.cheio(r, 3., b(0.2 * q), b(0.1 * q)); let z = Ret::novo(r.x + 5., r.y + 4., 22., 22.); let (c1, c2) = if x.a == Alvo::Sair { (cor(0xF8D27A), cor(0xD98E0C)) } else { (cor(0xF08A6A), cor(0xC8300E)) }; p.cheio(z, 4., c1, c2); p.borda(z, 4., b(0.9), b(0.7), 1.); p.simbolo_de(sinal, z, 12., Cor::BRANCO); self.rotulo(nome, Ret::novo(r.x + 35., r.y, r.w - 36., r.a), 12., false, false, c) }
                MenuIni::Win95 => { self.realce(r, q, x); p.simbolo_de(sinal, Ret::novo(r.x + 7., r.y, 22., r.a), 15., c); self.rotulo(nome, Ret::novo(r.x + 38., r.y, r.w - 42., r.a), 12., false, false, c) }
                MenuIni::Bolhas => { let (cx, cy, d) = (r.x + r.w / 2., r.y + r.a / 2., r.a / 2. - 3. + 2. * q); p.halo(cx, cy, d * 1.4, d * 1.4, cor(0xFF6A4D), 0.25 + 0.5 * q); p.bola(cx, cy, d, d, d * 0.5, cor(0xFF9A7A), cor(0xB5200F)); p.girado(-0.4, cx, cy, || p.disco_em(cx, cy - d * 0.5, d * 0.62, d * 0.36, b(0.8), b(0.06))); p.elipse(cx, cy, d, d, b(0.9), 1.2); p.simbolo_de("\u{E7E8}", r, 20., Cor::BRANCO) }
                _ => { let raio = 6.; self.gel(r, raio, Cor { r: 1., g: 0.5, b: 0.42, a: 0.8 }, Cor { r: 0.75, g: 0.1, b: 0.08, a: 1. }, q, 0.34); self.rotulo(nome, r, 12., false, true, Cor::BRANCO) }
            },
        }
    }
    fn caixa(&self, r: Ret) {
        let (p, t) = (&self.pincel, &self.tema); let b = |a: f32| Cor::BRANCO.com(a); let (tam, raio) = self.jeito_da_caixa(r); let claro = self.quais == MenuIni::Launchpad;
        let tinta = if self.quais == MenuIni::Spotlight || self.fiel11() { t.letra() } else if claro { Cor::BRANCO } else { cor(0x1F3349) };
        match self.quais { MenuIni::Spotlight => {} MenuIni::Win11 | MenuIni::Busca10 | MenuIni::Busca11 if self.fiel11() => { let k = if t.letra().r < 0.5 { b(0.85) } else { Cor::PRETO.com(0.28) }; let l = t.letra().com(0.13); p.cheio(r, raio, k, k); p.borda(r, raio, l, l, 1.) } MenuIni::Launchpad => { p.cheio(r, raio, b(0.16), b(0.12)); p.borda(r, raio, b(0.4), b(0.3), 1.) } MenuIni::Win7 | MenuIni::Vista => { p.cheio(r, raio, Cor::BRANCO, Cor::BRANCO); p.borda(r, raio, cor(0x8FA9C6), cor(0xB9CBE0), 1.) } _ => { p.cheio(r, raio, b(0.95), b(0.86)); if raio > 0. { p.borda(r, raio, t.luz, t.luz.com(0.6), 1.2) } } }
        let vazio = self.campo.texto.is_empty(); let s = if vazio { if self.renomeia.is_some() { "Nome da pasta".into() } else if self.quais == MenuIni::Win7 || self.quais == MenuIni::Vista { "Pesquisar programas e arquivos".into() } else if self.quais == MenuIni::Busca10 { "Digite aqui para pesquisar".into() } else if self.fiel11() { "Pesquisar aplicativos e configurações".into() } else { "Pesquisar programas".to_string() } } else { self.campo.texto.clone() }; let esq = if raio > 6. || tam > 20. { 40. } else { 11. }; p.simbolo_de(if self.renomeia.is_some() { "\u{E70F}" } else { "\u{E721}" }, if esq > 20. { Ret::novo(r.x + 8., r.y, 26., r.a) } else { Ret::novo(r.dir() - 30., r.y, 24., r.a) }, if tam > 20. { 20. } else { 13. }, tinta.com(0.65)); 
        let Some((z, _)) = self.linha_da_busca() else { return }; if vazio { p.texto(&s, z, tam, false, false, tinta.com(0.55)) }
        let larg = |n: usize| if n == 0 { 0. } else { p.largura_de(&self.campo.trecho(0, n), tam) }; let (c, tudo) = (larg(self.campo.cur), larg(usize::MAX)); let mut anda = self.anda.get().min((tudo - z.w + 2.).max(0.)); if c - anda > z.w - 2. { anda = c - z.w + 2. } if c < anda { anda = c } self.anda.set(anda);
        p.dentro(Ret::novo(z.x - 1., z.y, z.w + 2., z.a), 0., || {
            let (a, b) = self.campo.sel(); let h = tam * 1.5; let y = z.y + (z.a - h) / 2.; if a != b { let (x0, x1) = (larg(a), larg(b)); let k = cor(0x2F7FE0).com(if tinta.r > 0.5 { 0.75 } else { 0.38 }); p.cheio(Ret::novo(z.x + x0 - anda, y, x1 - x0, h), 0., k, k) }
            if !vazio { p.texto(&s, Ret::novo(z.x - anda, z.y, tudo + 40., z.a), tam, false, false, tinta) } if self.traco { let x = (z.x + c - anda).round() + 0.5; p.linha(x, y, x, y + h, tinta, 1.) }
        })
    }
    /// O nome que nao coube na peca `i`, e o lugar do balao com ele inteiro.
    fn cortado(&self, i: usize) -> Option<(&str, Ret)> {
        let x = self.planta.pecas.get(i)?; let nome = match x.a { Alvo::Grupo(g) => self.nome_do_grupo(self.grupos.get(g)?.0), a => self.item(a)?.0.as_str() }; let r = self.lugar(i); let lp = self.quais == MenuIni::Launchpad;
        let (cabe, tam) = match x.j { Jeito::Grade => (r.w - 6., if lp { 12.5 } else { 11.5 }), Jeito::Azulejo => (r.w - 12., 11.5), Jeito::Bolha => (r.w - 2., 11.5), Jeito::Pasta => (r.w + 4., 12.), Jeito::Linha if self.quais.painel() => (r.w - 78., 13.), Jeito::Linha => { let s = (r.a - 6.).min(32.).max(16.); (r.w - if s < 32. { s.min(24.) } else { s } - 20., 12.) } _ => return None };
        let larg = self.pincel.largura_de(nome, tam); if larg <= cabe { return None; } let (w, a) = ((self.pincel.largura_de(nome, 12.5) + 24.).min(self.planta.w - 16.), 26.);
        let y = if x.j == Jeito::Linha { if r.base() + a + 6. > self.planta.a { r.y - a - 2. } else { r.base() + 3. } } else { r.base() - 28. }; Some((nome, Ret::novo((r.x + (r.w - w) / 2.).clamp(8., (self.planta.w - w - 8.).max(8.)), y.min(self.planta.a - a - 2.), w, a)))
    }
    /// O balao espera o mouse parar um pouco na mesma peca, e some assim que ela muda, anda ou e arrastada.
    fn balancar(&mut self, k: f32) {
        let ocupado = self.viva || self.treme.is_some() || self.rol != self.rol_fim || self.leva.as_ref().is_some_and(|l| l.anda) || self.dedo.as_ref().is_some_and(|d| d.anda);
        if ocupado || self.sobre != self.balao.0 { let antes = self.balao; self.balao = (self.sobre, Instant::now(), 0.); if antes.2 > 0. { if let Some((_, r)) = antes.0.and_then(|i| self.cortado(i)) { self.sujar(r) } else { self.redesenhar() } } return; }
        if self.balao.2 < 1. && self.balao.1.elapsed().as_millis() >= ESPERA { let Some(r) = self.sobre.and_then(|i| self.cortado(i)).map(|c| c.1) else { return }; self.balao.2 = (self.balao.2 + k).min(1.); self.sujar(r) }
    }
    fn pintar_balao(&self) {
        let (Some(i), _, k) = self.balao else { return }; if k <= 0. { return; } let Some((nome, r)) = self.cortado(i) else { return }; let p = &self.pincel; let claro = self.quais != MenuIni::Launchpad && self.tema.letra().r < 0.5;
        let (f, l) = if claro { (cor(0xFAFBFC), cor(0x1B1F24)) } else { (cor(0x1E232B), Cor::BRANCO) }; for q in 1..4 { let q = q as f32; p.borda(Ret::novo(r.x - q, r.y - q + 1., r.w + 2. * q, r.a + 2. * q), 7. + q, Cor::PRETO.com(0.12 * k / q), Cor::PRETO.com(0.2 * k / q), 1.) }
        p.cheio(r, 7., f.com(0.97 * k), f.com(0.97 * k)); p.borda(r, 7., l.com(0.28 * k), l.com(0.18 * k), 1.); p.texto(nome, Ret::novo(r.x + 8., r.y, r.w - 16., r.a), 12.5, false, true, l.com(k))
    }
    fn pintar(&self, area: Ret) {
        if self.solta() { return self.pintar_solta(); } let (p, t, l) = (&self.pincel, &self.planta, self.planta.lista); let perto = |r: Ret| r.x < area.dir() + 8. && area.x < r.dir() + 8. && r.y < area.base() + 8. && area.y < r.base() + 8.; if self.laminado() { self.laminar() } p.comecar_area(area); self.parado(area);
        if l.a > 0. && perto(l) { p.dentro(l, 0., || { for (i, x) in t.pecas.iter().enumerate() { if x.rola && self.pousa != Some(i) && self.a_vista(i) && perto(self.lugar(i)) { self.peca(i, x) } } if let Some((i, x)) = self.pousa.and_then(|i| Some((i, t.pecas.get(i)?))) { if self.a_vista(i) { self.peca(i, x) } } }) }
        for (i, x) in t.pecas.iter().enumerate() { if !x.rola && perto(x.r) { self.peca(i, x) } } self.pintar_arraste(); self.pintar_balao(); p.terminar_area()
    }
    /// Tudo o que nao e peca: fundo, busca, foto, titulos e rolagem.
    fn parado(&self, area: Ret) {
        let (p, t, l) = (&self.pincel, &self.planta, self.planta.lista); let perto = |r: Ret| r.x < area.dir() + 8. && area.x < r.dir() + 8. && r.y < area.base() + 8. && area.y < r.base() + 8.; if let Some(f) = self.laminas.borrow().fundo.as_ref().filter(|_| self.laminado()) { p.recorte(f, area, 1.) } else { self.fundo() }
        if self.pasta_do_mac() && self.virada.is_none() && perto(l) { self.quadro_da_pasta(1., 1.) }
        if let Some(r) = t.busca.filter(|r| perto(*r)) { self.caixa(r) }
        // painel de pesquisa: o resultado escolhido, grande, com o que da para fazer com ele
        if let (Some(d), Some(a)) = (t.detalhe.filter(|r| perto(*r)), self.sel.and_then(|i| t.pecas.get(i)).map(|x| x.a)) {
            let c = self.tema.letra(); p.cheio(d, if self.quais == MenuIni::Busca11 { 8. } else { 0. }, c.com(0.05), c.com(0.05)); self.figura(a, Ret::novo(d.x + (d.w - 48.) / 2., d.y + 22., 48., 48.));
            self.rotulo(self.item(a).map_or("", |i| i.0.as_str()), Ret::novo(d.x + 12., d.y + 80., d.w - 24., 28.), 17., false, true, c); self.rotulo(self.tipo_de(a), Ret::novo(d.x + 12., d.y + 108., d.w - 24., 20.), 12., false, true, c.com(0.68)); p.linha(d.x + 12., d.y + 144.5, d.dir() - 12., d.y + 144.5, c.com(0.16), 1.)
        }
        if let Some(r) = t.pessoa.filter(|r| perto(*r)) {
            if self.quais.opaco() || matches!(self.quais, MenuIni::Win7 | MenuIni::Vista) { p.cheio(r, 5., Cor::BRANCO.com(0.5), Cor::BRANCO.com(0.15)); p.borda(r, 5., Cor::BRANCO.com(0.9), Cor::BRANCO.com(0.6), 1.4) } let (cx, cy, d) = (r.x + r.w / 2., r.y + r.a / 2., if self.quais == MenuIni::Lumaero { r.w } else { r.w - 10. });
            // no 7 e no Vista, a foto vira o icone da pasta apontada
            let (agora, antes, m) = self.foto; let sete = agora != Alvo::Nada || (antes != Alvo::Nada && m < 1.); if sete { for (a, v) in [(antes, 1. - m), (agora, m)] { if v > 0.01 { p.camada(r, v, || match a { Alvo::Lugar(i) => if self.icones.get(&a).is_some_and(|f| f.is_some()) { self.figura(a, Ret::novo(cx - 20., cy - 20., 40., 40.)) } else { p.simbolo_de(SIMBOLOS[i], r, 32., Cor::BRANCO) }, _ => if self.retratar(Ret::novo(cx - d / 2., cy - d / 2., d, d), 2.) {} else if let Some((b, w, a)) = &self.seu { let k = d / w.max(*a); p.imagem(b, Ret::novo(cx - w * k / 2., cy - a * k / 2., w * k, a * k), 1.) } else { icones::desenhar(p, self.icone, cx, cy, d, 0., &self.tema) } }) } } } else
            if self.retratar(if self.quais == MenuIni::Lumaero || self.quais.opaco() { Ret::novo(cx - d / 2., cy - d / 2., d, d) } else { r }, if self.quais.opaco() || self.quais == MenuIni::Metro { 2. } else { r.w / 2. }) {} else if let Some((b, w, a)) = &self.seu { let k = d / w.max(*a); p.imagem(b, Ret::novo(cx - w * k / 2., cy - a * k / 2., w * k, a * k), 1.) } else { icones::desenhar(p, self.icone, cx, cy, d, 0., &self.tema) }
            match self.quais { MenuIni::Xp => self.rotulo(&self.nome, Ret::novo(r.dir() + 10., r.y, 300., r.a), 17., true, false, Cor::BRANCO), MenuIni::Win11 => self.rotulo(&self.nome, Ret::novo(r.dir() + 10., r.y, 300., r.a), 12.5, false, false, self.tema.letra()), MenuIni::Metro => { let l = p.largura(&self.nome) * 1.5 + 12.; self.rotulo(&self.nome, Ret::novo(r.x - l - 6., r.y, l, r.a), 17., false, false, Cor::BRANCO) } MenuIni::Lumaero => p.linha(352., 88., t.w - 16., 88., self.tema.letra().com(0.25), 1.), _ => {} }
        }
        let titulo = |r: Ret, s: &str, tam: f32| self.rotulo(s, r, tam, tam < 30., false, match self.quais { MenuIni::Win11 | MenuIni::Lista | MenuIni::Lumaero => self.tema.letra(), MenuIni::Win7 | MenuIni::Vista | MenuIni::Xp | MenuIni::Win95 => mistura(self.tinta(Alvo::App(0), 0.), cor(0x2A74C0), 0.45), MenuIni::Win10 if self.tema.medido() => self.tema.texto, MenuIni::Busca10 | MenuIni::Busca11 => self.tema.letra(), _ => Cor::BRANCO }); for (r, s, tam, rola) in &t.titulos { if !rola && perto(*r) { titulo(*r, s, *tam) } }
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
    let q = quais.no(t.estilo); let (w, a) = (1040., 640.); let m = planta(q, &Dados { letras: &[], grupos: 0, pasta: None, apps: 40, fixos: 14, recentes: 0, busca: q == MenuIni::Spotlight, todos: false, fiel: t.medido(), na_barra: false, casas: &[], w, a }); let k = (r.w / w).min(r.a / a); let (ox, oy) = (r.x + (r.w - w * k) / 2., r.y + (r.a - a * k) / 2.); let b = |a: f32| Cor::BRANCO.com(a);
    let tela = Ret::novo(ox, oy, w * k, a * k); p.cheio(tela, 3., cor(0x6FB8EC), cor(0x4E9A58)); let (mx, my) = match m.lado { Lado::Canto => (8., a - m.a - 8.), Lado::Centro => ((w - m.w) / 2., a - m.a - 8.), Lado::Tela => (0., 0.), Lado::Alto => ((w - m.w) / 2., a * 0.16) };
    let z = |r: Ret| Ret::novo(ox + (mx + r.x) * k, oy + (my + r.y) * k, (r.w * k).max(1.), (r.a * k).max(1.)); let c = |h: u32| cor(h); let caixa = z(Ret::novo(0., 0., m.w, m.a));
    let (f1, f2) = match q { MenuIni::Xp => (c(0x3B8BF0), c(0x0F47AF)), MenuIni::Win95 => (c(0xC0C0C0), c(0xC0C0C0)), MenuIni::Metro => (mistura(t.orbe_escuro, Cor::PRETO, 0.45), mistura(t.orbe_escuro, Cor::PRETO, 0.6)), MenuIni::Win10 if t.fiel && t.texto.r < 0.5 => (c(0xE6E7E9), c(0xE6E7E9)), MenuIni::Win10 => (c(0x24272C), c(0x1B1D21)), MenuIni::Launchpad => (Cor::PRETO.com(0.45), Cor::PRETO.com(0.5)), MenuIni::Win7 => (c(0x5E7F9E).com(0.9), c(0x2C4660).com(0.9)), MenuIni::Vista => (c(0x3A4652), c(0x0C1014)), MenuIni::Bolhas => (t.orbe_claro.com(0.8), t.orbe_escuro.com(0.9)), _ => (t.vidro.com(0.8), t.vidro.com(0.92)) };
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

/// O que o botao de energia oferece; `energizar` recebe o numero, a partir de 1.
pub const ENERGIA: [(&str, &str); 5] = [("Bloquear", "\u{E72E}"), ("Sair da conta", "\u{F3B1}"), ("Suspender", "\u{E708}"), ("Reiniciar", "\u{E777}"), ("Desligar", "\u{E7E8}")];
pub fn energizar(n: usize) {
    match n {
        1 => unsafe { let _ = windows::Win32::System::Shutdown::LockWorkStation(); },
        3 => { std::thread::spawn(|| unsafe { let _ = windows::Win32::System::Power::SetSuspendState(false, false, false); }); }
        2 | 4 | 5 => { let _ = std::process::Command::new(crate::modelo::sistema("shutdown.exe")).args(match n { 2 => &["/l"][..], 4 => &["/r", "/t", "0"], _ => &["/s", "/t", "0"] }).spawn(); } _ => {}
    }
}
fn fazer(hw: HWND, f: Feito) {
    match f {
        Feito::Nada => {}
        Feito::Fechar => fechar(),
        Feito::Admin(s) => { fechar(); win::abrir_como_admin(s) }
        Feito::Texto => { let n = escolher(hw, &[("Desfazer", "\u{E7A7}"), ("Recortar", "\u{E8C6}"), ("Copiar", "\u{E8C8}"), ("Colar", "\u{E77F}"), ("Selecionar tudo", "\u{E8B3}")]); if n > 0 { unsafe { let _ = SetForegroundWindow(hw); } com(|m| m.editar(hw, [Edita::Desfazer, Edita::Recortar, Edita::Copiar, Edita::Colar, Edita::Tudo][n - 1])); } }
        Feito::Abrir(s) if s.starts_with(COPIA) => { copiar(hw, &s[COPIA.len()..]); fechar() }
        Feito::Abrir(s) => { fechar(); win::abrir(s, vec![]); }
        Feito::Pasta(n) => match escolher(hw, &[("Abrir", "\u{E8B7}"), ("Mudar o nome", "\u{E70F}"), ("Desfazer a pasta", "\u{E8F4}")]) { 1 => { com(|m| m.abrir_pasta(Some(n))); } 2 => { unsafe { let _ = SetForegroundWindow(hw); } com(|m| m.renomear(n)); } 3 => { com(|m| m.mexer_mesa(|x| x.desfazer(n))); } _ => {} },
        Feito::Vazio if com(|m| m.mesa.is_some()) == Some(true) => {
            let Some((sim, mexida, escondidos)) = com(|m| (m.agrupa, m.mexida, m.mesa.as_ref().map_or(vec![], |x| x.ocultos.iter().filter_map(|id| m.apps.iter().find(|a| a.1 == *id).cloned()).collect::<Vec<_>>()))) else { return }; use menu::Item;
            let g = launchpad::guardadas(); let mut l = vec![Item::novo(3, "Arrumar os ícones").simb("\u{E7C2}"), Item::linha(), Item::novo(1, "Ordem automática").marca(!mexida && !sim), Item::novo(2, "Em grupos").marca(!mexida && sim)];
            for i in 0..g.mesas.len() { l.push(Item::novo(50 + i, &if g.mesas.len() == 1 { crate::idioma::t("Minha arrumação").to_string() } else { crate::idioma::f("Minha arrumação {}", &[&(i + 1).to_string()]) }).marca(g.usa == Some(i))) }
            if mexida || !escondidos.is_empty() { l.push(Item::linha()) } if !escondidos.is_empty() { l.push(Item::com("Mostrar de novo", "\u{E890}", escondidos.iter().take(40).enumerate().map(|(i, a)| Item::novo(100 + i, &a.0)).collect())) } if mexida { l.push(Item::com("Apagar esta arrumação", "\u{E74D}", vec![Item::novo(4, "Apagar de vez")])) }
            let troca = || com(|m| { m.pasta = None; m.tremer(false); m.por_mesa(); m.reordenar(); m.replanejar() });
            match escolher_de(hw, l) { 3 => { com(|m| m.tremer(true)); } n @ 1..=2 => { launchpad::usar(None); if sim != (n == 2) { crate::aplicar(crate::ajustes::GRUPOS_MAC, hw); com(|m| m.agrupa = n == 2); } troca(); } 4 => { launchpad::apagar(); troca(); } n @ 50..=99 => { launchpad::usar(Some(n - 50)); troca(); } n if n >= 100 => { let id = escondidos[n - 100].1.clone(); com(|m| m.mexer_mesa(|x| x.mostrar(&id))); } _ => {} }
        }
        Feito::Vazio => { let sim = com(|m| m.agrupa) == Some(true); if escolher_de(hw, vec![menu::Item::novo(1, "Separar os programas em grupos").marca(sim)]) == 1 { crate::aplicar(188, hw); com(|m| { m.agrupa = !sim; m.pasta = None; m.reordenar(); m.replanejar() }); } }
        Feito::Energia => { let n = escolher(hw, &ENERGIA); if n == 0 { return; } fechar(); energizar(n) }
        Feito::Arquivo(s) => match escolher(hw, &[("Abrir", "\u{E8A7}"), ("Abrir a pasta do arquivo", "\u{E838}"), ("Não mostrar arquivos recentes", "\u{ED1A}")]) { 1 => fazer(hw, Feito::Abrir(s)), 2 => { fechar(); crate::recentes::mostrar(s) } 3 => { fechar(); crate::aplicar(281, hw) } _ => {} },
        Feito::Opcoes(nome, id, fixo) => { let alvo = if fixo { id.clone() } else { format!("shell:AppsFolder\\{id}") }; let mut l = vec![menu::Item::novo(1, "Abrir").simb("\u{E8A7}"), menu::Item::novo(2, "Executar como administrador").simb("\u{E7EF}")];
            if !fixo { l.push(menu::Item::novo(3, "Fixar na barra").simb("\u{E718}")); if com(|m| m.agrupa) == Some(true) { let g = grupos::tipo(&simples(&nome), &id, &grupos::trocas()); l.push(menu::Item::com("Mover para o grupo", "\u{E8DE}", grupos::TIPOS.iter().enumerate().map(|(i, s)| menu::Item::novo(10 + i, s).marca(i == g)).collect())) } }
            if !fixo { if let Some((na_pasta, pastas)) = com(|m| m.mesa.as_ref().map(|x| (x.itens.iter().any(|i| matches!(i, launchpad::Item::Pasta { apps, .. } if apps.contains(&id))), x.itens.iter().enumerate().filter(|(_, i)| matches!(i, launchpad::Item::Pasta { apps, .. } if !apps.contains(&id))).map(|(n, _)| (n, x.nome(n).to_string())).collect::<Vec<_>>()))).flatten() {
                l.retain(|i| !i.abre_outro()); l.push(menu::Item::linha()); if na_pasta { l.push(menu::Item::novo(21, "Tirar da pasta").simb("\u{E8DE}")) } else { l.push(menu::Item::novo(22, "Nova pasta com este app").simb("\u{E8F4}")) } if !pastas.is_empty() { l.push(menu::Item::com("Mover para a pasta", "\u{E8B7}", pastas.into_iter().map(|(n, s)| menu::Item::novo(1000 + n, &s)).collect())) } l.push(menu::Item::novo(20, "Ocultar do menu").simb("\u{ED1A}")); l.push(menu::Item::linha())
            } }
            // fixado so aqui, sem ocupar a barra
            let no_inicio = crate::recentes::tem(&alvo); if !fixo || no_inicio { l.push(menu::Item::novo(4, if no_inicio { "Desafixar do Iniciar" } else { "Fixar só no Iniciar" }).simb(if no_inicio { "\u{E77A}" } else { "\u{E840}" })) } let arq = win::arquivo_de(&alvo); if arq.is_some() { l.push(menu::Item::linha()); l.push(menu::Item::novo(6, "Abrir o local do arquivo").simb("\u{E838}")); l.push(menu::Item::novo(7, "Propriedades").simb("\u{E946}")) } l.push(menu::Item::novo(5, "Desinstalar...").simb("\u{E74D}"));
            match escolher_de(hw, l) { n @ 6..=7 => if let Some(a) = arq { fechar(); if n == 6 { crate::recentes::mostrar(a) } else { win::propriedades(&a) } }, 20 => { com(|m| m.mexer_mesa(|x| x.esconder(&id))); } 21 => { com(|m| { let p = m.mesa.as_ref().and_then(|x| x.itens.iter().position(|i| matches!(i, launchpad::Item::Pasta { apps, .. } if apps.contains(&id)))); m.mexer_mesa(|x| x.levar(&id, Solta::Antes(p.map_or(usize::MAX, |p| p + 1)))) }); } 22 => { unsafe { let _ = SetForegroundWindow(hw); } com(|m| { let mut n = 0; m.pasta = None; m.mexer_mesa(|x| n = x.nova_pasta(&id)); m.renomear(n) }); } n if n >= 1000 => { com(|m| m.mexer_mesa(|x| x.levar(&id, Solta::Em(n - 1000)))); } 4 => { fechar(); crate::recentes::trocar(&nome, &alvo); } 5 => fazer(hw, Feito::Abrir("ms-settings:appsfeatures".into())), n @ 10..=19 => { grupos::mover(&id, n - 10); com(|m| { m.reordenar(); m.replanejar() }); }
            1 => fazer(hw, Feito::Abrir(alvo)), 2 => { fechar(); win::abrir_como_admin(alvo) }
            3 => { fechar(); if !registro::fixar(&nome, "", &id, true, &crate::tema::pasta()) { unsafe { MessageBoxW(None, &windows::core::HSTRING::from(crate::idioma::t("O Windows não deixou fixar esse app.")), w!("Lumaero"), MB_ICONWARNING); } } } _ => {}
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
        // logo depois de abrir, confere se o teclado veio para ca
        WM_TIMER if com(|m| m.saindo.is_none() && !m.ocupado && m.ini.elapsed().as_millis() < 1500) == Some(true) => { crate::original::tomar(hw); let _ = com(|m| m.quadro()); let _ = UpdateWindow(hw); None }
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
        WM_LBUTTONDOWN => com(|m| { m.engole = false; m.renomeado(true); if let Some(i) = m.planta.alvo(x as f32 / m.e, y as f32 / m.e, m.rol) { m.pegar(i, x as f32 / m.e, y as f32 / m.e) } else { m.tocar(x as f32 / m.e) } m.aperta = m.planta.alvo(x as f32 / m.e, y as f32 / m.e, m.rol); m.sujar_peca(m.aperta); Feito::Nada }),
        WM_MOUSEMOVE if com(|m| if wp.0 & 1 == 0 { if let Some(l) = m.leva.take().filter(|l| l.anda) { if l.fora { m.mexer_mesa(|_| {}) } m.fechar_sobra(); m.acelerar(); m.redesenhar() } false } else { m.arrastar(x as f32 / m.e, y as f32 / m.e) }) == Some(true) => { if GetCapture() != hw { SetCapture(hw); } None }
        WM_MOUSEMOVE if com(|m| if wp.0 & 1 == 0 { m.soltar_pagina(); m.dedo = None; false } else { m.puxar(x as f32 / m.e) }) == Some(true) => { if GetCapture() != hw { SetCapture(hw); } None }
        WM_LBUTTONUP if com(|m| m.soltar_pagina()) == Some(true) => { let _ = ReleaseCapture(); None }
        WM_LBUTTONUP if com(|m| m.largar_na_mesa()) == Some(true) => { let _ = ReleaseCapture(); None }
        WM_ACTIVATE if wp.0 & 0xffff == 0 => { if com(|m| m.ocupado) == Some(false) { let _ = PostMessageW(Some(hw), FECHAR, WPARAM(0), LPARAM(0)); } None }
        FECHAR => Some(Feito::Fechar),
        WM_MOUSEMOVE => com(|m| { if std::mem::take(&mut m.teclou) { m.sujar_peca(m.sel) } let (x, y) = (x as f32 / m.e, y as f32 / m.e); m.luz = x; let a = m.planta.alvo(x, y, m.rol); if a != m.sobre { m.sujar_peca(m.sobre); m.sobre = a; m.sujar_peca(a); if !m.quais.painel() && a.is_some_and(|i| m.planta.pecas[i].rola) { let s = std::mem::replace(&mut m.sel, a); m.sujar_peca(s) } } else if a.is_some_and(|i| matches!(m.planta.pecas[i].j, Jeito::Linha | Jeito::Lugar)) && !m.quais.opaco() { m.sujar_peca(a) } Feito::Nada }),
        WM_MOUSEWHEEL => com(|m| { m.rolar((wp.0 >> 16 & 0xffff) as i16 as f32); Feito::Nada }),
        WM_LBUTTONUP if com(|m| { let (x, y) = (x as f32 / m.e, y as f32 / m.e); m.clicar_tremendo(x, y) || m.planta.alvo(x, y, m.rol).is_none() && m.ponto_da_pagina(x, y).is_some_and(|k| { m.aperta = None; m.rol_fim = k as f32 * m.planta.lista.w; true }) }) == Some(true) => { let _ = ReleaseCapture(); None }
        // na tela cheia, clicar no vazio fecha
        WM_LBUTTONUP => com(|m| { let a = m.aperta.take(); m.sujar_peca(a); match m.planta.alvo(x as f32 / m.e, y as f32 / m.e, m.rol) { Some(i) if m.quais.painel() && m.planta.pecas[i].j == Jeito::Linha && matches!(m.planta.pecas[i].a, Alvo::App(_)) && x as f32 / m.e > m.planta.pecas[i].r.dir() - 32. => { m.sel = Some(i); m.redesenhar(); Feito::Nada } Some(i) => m.usar(i), None if m.pasta_do_mac() && m.planta.lista.tem(x as f32 / m.e, y as f32 / m.e) => Feito::Nada, None if m.planta.lado == Lado::Tela && m.pasta.is_some() => { m.abrir_pasta(None); Feito::Nada } None if m.planta.lado == Lado::Tela && !m.planta.busca.is_some_and(|r| r.tem(x as f32 / m.e, y as f32 / m.e)) => Feito::Fechar, None => Feito::Nada } }),
        // a rodinha abre o app (ou a pasta), igual ao botao esquerdo; no vazio nao faz nada
        WM_MBUTTONUP => com(|m| { if m.saindo.is_some() { return Feito::Nada; } m.acelerar(); let (x, y) = (x as f32 / m.e, y as f32 / m.e); match m.planta.alvo(x, y, m.rol) { Some(i) if matches!(m.planta.pecas[i].a, Alvo::App(_) | Alvo::Fixo(_) | Alvo::Recente(_) | Alvo::Grupo(_)) => m.usar(i), _ => Feito::Nada } }),
        WM_RBUTTONUP => com(|m| { let a = m.planta.alvo(x as f32 / m.e, y as f32 / m.e, m.rol); a.map_or(Feito::Vazio, |i| m.opcoes(i)) }),
        WM_CHAR => com(|m| { if let Some(c) = char::from_u32(wp.0 as u32).filter(|c| !c.is_control()) { let s = m.campo.inserir(c.encode_utf8(&mut [0; 4])); m.mudou(s) } Feito::Nada }),
        WM_KEYDOWN => { let t = |k: VIRTUAL_KEY| GetKeyState(k.0 as i32) < 0; com(|m| m.teclar(hw, VIRTUAL_KEY(wp.0 as u16), t(VK_CONTROL) && !t(VK_MENU), t(VK_SHIFT))) }
        _ => return DefWindowProcW(hw, m, wp, l),
    };
    if let Some(f) = f { fazer(hw, f) } LRESULT(0)
}

/// Poe o texto na area de transferencia.
pub fn copiar(hw: HWND, s: &str) -> bool {
    use windows::Win32::System::{DataExchange::*, Memory::*}; let t: Vec<u16> = s.encode_utf16().chain([0]).collect();
    unsafe { if OpenClipboard(Some(hw)).is_err() { return false; } let ok = (|| { EmptyClipboard().ok()?; let g = GlobalAlloc(GMEM_MOVEABLE, t.len() * 2).ok()?; let p = GlobalLock(g) as *mut u16; if p.is_null() { return None; } std::ptr::copy_nonoverlapping(t.as_ptr(), p, t.len()); let _ = GlobalUnlock(g); SetClipboardData(13, Some(HANDLE(g.0))).ok() })().is_some(); let _ = CloseClipboard(); ok }
}
/// Texto copiado, para Ctrl+V na busca.
pub fn colado(hw: HWND) -> String {
    use windows::Win32::System::{DataExchange::*, Memory::*};
    unsafe { if OpenClipboard(Some(hw)).is_err() { return String::new(); } let t = GetClipboardData(13).ok().and_then(|h| { let g = HGLOBAL(h.0); let p = GlobalLock(g) as *const u16; if p.is_null() { return None; } let max = GlobalSize(g) / 2; let v: Vec<u16> = (0..max.min(200)).map(|i| *p.add(i)).take_while(|c| *c != 0).collect(); let _ = GlobalUnlock(g); Some(String::from_utf16_lossy(&v)) }); let _ = CloseClipboard(); t.unwrap_or_default() }
}

// ---------- tecla Windows ----------
static SOZINHA: Sinal = Sinal::novo(); static NUMERO: Numero = Numero::novo(); static AVISAR: Numero = Numero::novo();
thread_local! { static ACIMA: Cell<isize> = const { Cell::new(0) }; }

/// So repara se a tecla Windows foi apertada sozinha. Nenhuma outra tecla e guardada.
unsafe extern "system" fn gancho(n: i32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let passa = || CallNextHookEx(None, n, wp, l); if n != 0 { return passa(); } let k = &*(l.0 as *const KBDLLHOOKSTRUCT); if k.flags.contains(LLKHF_INJECTED) { return passa(); }
    let win = k.vkCode == VK_LWIN.0 as u32 || k.vkCode == VK_RWIN.0 as u32; let solta = k.flags.contains(LLKHF_UP);
    // Ctrl+Esc tambem abre o Iniciar; com Shift e o Gerenciador de Tarefas, com Alt e do Windows
    let baixo = |k: VIRTUAL_KEY| GetAsyncKeyState(k.0 as i32) < 0; if k.vkCode == VK_ESCAPE.0 as u32 && !solta && baixo(VK_CONTROL) && !baixo(VK_SHIFT) && !baixo(VK_MENU) { let _ = PostMessageW(Some(win::h(AVISAR.get())), TECLA, WPARAM(0), LPARAM(0)); return LRESULT(1); }
    // Win+1 a Win+0: o app desse lugar da nossa barra (o Windows abriria pela barra escondida dele)
    if (0x30..=0x39).contains(&k.vkCode) { if solta { NUMERO.set(0) } else if (baixo(VK_LWIN) || baixo(VK_RWIN)) && !baixo(VK_CONTROL) && !baixo(VK_MENU) {
        SOZINHA.set(false); if NUMERO.replace(k.vkCode as isize) != k.vkCode as isize { let t = |f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0xE8), dwFlags: f, ..Default::default() } } }; SendInput(&[t(KEYBD_EVENT_FLAGS(0)), t(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32); let n = (k.vkCode as usize - 0x30 + 9) % 10 + 1; let _ = PostMessageW(Some(win::h(AVISAR.get())), TECLA, WPARAM(n), LPARAM(baixo(VK_SHIFT) as isize)); } return LRESULT(1);
    } }
    if !solta { SOZINHA.set(win && (SOZINHA.get() || GetAsyncKeyState(k.vkCode as i32) >= 0)); return passa(); }
    if !win || !SOZINHA.replace(false) { return passa(); }
    // uma tecla sem funcao no meio faz o Windows nao abrir o Iniciar dele
    let t = |v: u16, f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(v), dwFlags: f, ..Default::default() } } };
    let s = [t(0xE8, KEYBD_EVENT_FLAGS(0)), t(0xE8, KEYEVENTF_KEYUP), t(k.vkCode as u16, KEYEVENTF_KEYUP | KEYEVENTF_EXTENDEDKEY)]; if SendInput(&s, size_of::<INPUT>() as i32) != 3 { return passa(); }
    let _ = PostMessageW(Some(win::h(AVISAR.get())), TECLA, WPARAM(0), LPARAM(0)); LRESULT(1)
}
pub fn tecla(liga: bool, aviso: HWND) {
    AVISAR.set(aviso.0 as isize);
    crate::teclado::ligar(0, liga.then_some(gancho))
}

#[cfg(test)]
mod testes {
    use super::*;
    fn cobaia(q: MenuIni, t: &Tema, fixos: usize, espera: bool) -> Menu {
        let apps = APPS.lock().unwrap().clone(); let f = apps.iter().step_by(4).take(fixos).map(|a| (a.0.clone(), format!("shell:AppsFolder\\{}", a.1))).collect(); let mut m = Menu::novo(HWND::default(), Vidro::vazio(), q.no(t.estilo), (1366., 736.), if q.no(t.estilo).inteiro() { 32. } else { 0. }, apps, f, t, 1.).unwrap(); m.icone = Icone::Folha; m.mon = RECT { right: 1366, bottom: 768, ..Default::default() }; (m.topo, m.canto) = (736, 6); m.posicionar(); m.ini = Instant::now() - std::time::Duration::from_secs(1); if espera { m.carregar() } m
    }
    impl Menu { fn carregar(&mut self) { for _ in 0..400 { self.quadro(); if self.icones.len() == self.pedidos.len() && self.rol == self.rol_fim { break } std::thread::sleep(std::time::Duration::from_millis(10)) } } }
    fn lista_pronta() { atualizar_lista(); for _ in 0..100 { if !APPS.lock().unwrap().is_empty() { break } std::thread::sleep(std::time::Duration::from_millis(50)) } }
    #[test] fn launchpad_arrasta_e_vira_uma_pagina() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } let t = Tema::todos().into_iter().find(|t| t.estilo == Estilo::Mac).unwrap(); let mut m = cobaia(MenuIni::Launchpad, &t, 0, false); m.apps = (0..90).map(|i| (format!("App {i:02}"), format!("a{i:02}"))).collect(); m.por_mesa(); m.reordenar(); m.replanejar(); m.tremer(true); assert_eq!((m.casas.len(), m.planta.pecas.iter().filter(|p| p.rola).count()), (90, 90));
        let meio = |m: &Menu, a: Alvo| { let p = m.planta.pecas.iter().position(|p| p.a == a).unwrap(); let r = m.planta.onde(&m.planta.pecas[p], m.rol); (p, r.x + r.w / 2., r.y + r.a / 2.) }; let (i, x, y) = meio(&m, Alvo::App(0)); let (_, x2, y2) = meio(&m, Alvo::App(3)); m.pegar(i, x, y); assert!(!m.arrastar(x + 3., y)); assert!(m.arrastar(x2 + 1., y2)); assert_eq!(m.leva.as_ref().unwrap().solta, Some(Solta::Em(3))); assert!(m.largar_na_mesa()); assert_eq!((m.grupos.len(), m.vagas().len()), (1, 89)); assert_eq!(m.item(Alvo::App(m.grupos[0].1)).unwrap().1, "a03");
        let (i, x, y) = meio(&m, Alvo::Grupo(0)); assert!(matches!(m.opcoes(i), Feito::Pasta(2))); m.pegar(i, x, y); assert!(!m.largar_na_mesa()); m.usar(i); assert_eq!((m.pasta, m.vis.len()), (Some(2), 2)); m.renomear(2); m.campo.inserir("Jogos"); m.renomeado(true); assert_eq!(m.nome_do_grupo(2), "Jogos"); assert_eq!(m.vis.len(), 2);
        let (i, x, y) = meio(&m, Alvo::App(0)); m.pegar(i, x, y); m.arrastar(400., 90.); assert!(m.pasta.is_none() && m.leva.as_ref().unwrap().fora); assert!(m.largar_na_mesa()); assert_eq!((m.vagas().len(), m.grupos.len()), (90, 0));
        let l = m.planta.lista.w; for _ in 0..12 { m.rolar(-120.) } assert_eq!(m.rol_fim, l); m.roda = (0., None, None); for _ in 0..3 { m.rolar(-30.) } assert_eq!(m.rol_fim, l); m.rolar(-30.); assert_eq!(m.rol_fim, l * 2.);
        m.campo.texto = "app 1".into(); m.buscar(); assert!(m.casas.is_empty() && m.vis.len() >= 10); let i = m.planta.fila()[0]; m.pegar(i, 1., 1.); assert!(m.leva.is_none())
    }
    #[test] fn launchpad_puxa_a_pagina_no_vazio() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } let t = Tema::todos().into_iter().find(|t| t.estilo == Estilo::Mac).unwrap(); let mut m = cobaia(MenuIni::Launchpad, &t, 0, false); m.apps = (0..90).map(|i| (format!("App {i:02}"), format!("a{i:02}"))).collect(); m.por_mesa(); m.reordenar(); m.replanejar(); let l = m.planta.lista.w;
        let espera = |ms| std::thread::sleep(std::time::Duration::from_millis(ms)); let chega = |m: &mut Menu| { m.rol = m.rol_fim }; // um clique parado continua sendo clique
        m.tocar(700.); assert!(!m.puxar(704.)); assert!(!m.soltar_pagina()); m.tocar(900.); espera(10); assert!(m.puxar(500.)); assert_eq!(m.rol, 400.); espera(130); assert!(m.soltar_pagina()); assert_eq!(m.rol_fim, l); chega(&mut m);
        // curto e devagar volta; curto e rapido vira
        m.tocar(700.); espera(10); m.puxar(600.); espera(130); assert!(m.soltar_pagina()); assert_eq!(m.rol_fim, l); chega(&mut m); m.tocar(700.); espera(10); m.puxar(600.); assert!(m.soltar_pagina()); assert_eq!(m.rol_fim, l * 2.); chega(&mut m);
        // antes da primeira resiste e volta
        m.rol_fim = 0.; chega(&mut m); m.tocar(300.); espera(10); m.puxar(900.); assert!(m.rol < 0. && m.rol > -300.); assert!(m.soltar_pagina()); assert_eq!(m.rol_fim, 0.)
    }
    /// Tirar um app de uma pagina nao puxa ninguem das outras; cheia, so o ultimo dela sai; e da para comecar uma pagina nova.
    #[test] fn launchpad_congela_as_paginas() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } let t = Tema::todos().into_iter().find(|t| t.estilo == Estilo::Mac).unwrap(); let mut m = cobaia(MenuIni::Launchpad, &t, 0, false); let por = crate::plantas::por_pagina(m.espaco.1); let total = por * 2 + 5; m.apps = (0..total).map(|i| (format!("App {i:03}"), format!("a{i:03}"))).collect(); m.por_mesa(); m.reordenar(); m.replanejar(); m.tremer(true); assert_eq!(m.planta.por, por);
        let pags = |m: &Menu| { let mut v: Vec<Vec<usize>> = vec![]; for (i, c) in m.vagas().iter().zip(&m.planta.casa) { if v.len() <= c / por { v.resize(c / por + 1, vec![]) } v[c / por].push(m.item(m.planta.pecas[*i].a).unwrap().1[1..].parse().unwrap()) } v };
        let pega = |m: &mut Menu, id: &str| { let i = m.vagas().into_iter().find(|i| m.item(m.planta.pecas[*i].a).unwrap().1 == id).unwrap(); let r = m.planta.pecas[i].r; m.rol_fim = (r.x / m.planta.lista.w).floor() * m.planta.lista.w; m.rol = m.rol_fim; let (x, y) = (r.x - m.rol + r.w / 2., r.y + 50.); m.pegar(i, x, y); assert!(m.arrastar(x + 12., y)); };
        let vai = |m: &mut Menu, casa: usize, dx: f32| { let r = m.planta.vaga(casa); m.rol_fim = (casa / por) as f32 * m.planta.lista.w; m.rol = m.rol_fim; for _ in 0..3 { m.arrastar(r.x - m.rol + r.w / 2. + dx, r.y + 50.); } assert!(m.largar_na_mesa()) };
        let l = |a: usize, b: usize| (a..b).collect::<Vec<_>>(); let com = |mut v: Vec<usize>, onde: usize, x: usize| { v.insert(onde, x); v }; assert_eq!(pags(&m), [l(0, por), l(por, 2 * por), l(2 * por, total)]);
        // da primeira para o vazio da ultima: a do meio nao se mexe e a primeira fica com a vaga
        pega(&mut m, "a000"); vai(&mut m, 2 * por + 9, 0.); assert_eq!(pags(&m), [l(1, por), l(por, 2 * por), com(l(2 * por, total), 5, 0)]);
        // da ultima para a do meio, que esta cheia: so o ultimo dela vai adiante
        pega(&mut m, "a000"); vai(&mut m, por + 2, -45.); assert_eq!(pags(&m), [l(1, por), com(l(por, 2 * por - 1), 2, 0), com(l(2 * por, total), 5, 2 * por - 1)]);
        // para uma pagina nova, no fim, e a mesa guardada diz o mesmo
        pega(&mut m, "a001"); assert_eq!(m.planta.max_rol(), 3. * m.planta.lista.w); vai(&mut m, 3 * por, 0.); assert_eq!(pags(&m)[3], [1]); assert_eq!((pags(&m)[0].clone(), pags(&m)[1].len()), (l(2, por), por)); let antes = pags(&m); m.reordenar(); m.replanejar(); assert_eq!(pags(&m), antes);
        // desistir nao deixa a pagina de sobra; esconder so mexe na propria pagina; a pagina vazia some
        pega(&mut m, "a005"); m.largar_na_mesa(); assert_eq!((pags(&m), m.planta.max_rol()), (antes.clone(), 3. * m.planta.lista.w)); m.mexer_mesa(|x| x.esconder("a003")); assert_eq!((pags(&m)[0].len(), &pags(&m)[1..]), (por - 3, &antes[1..])); m.mexer_mesa(|x| x.esconder("a001")); assert_eq!(pags(&m).len(), 3);
        // numa tela menor cabe menos por pagina, e nada se perde
        m.espaco.1 -= 130.; m.reordenar(); m.replanejar(); assert_eq!(m.vagas().len(), total - 2); assert!(m.planta.por < por)
    }
    /// Segurar liga o modo de arrumar sem abrir o app; o X oculta; Esc e o vazio terminam; as bolinhas trocam de pagina.
    #[test] fn launchpad_treme_ao_segurar() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } let t = Tema::todos().into_iter().find(|t| t.estilo == Estilo::Mac).unwrap(); let mut m = cobaia(MenuIni::Launchpad, &t, 0, false); m.apps = (0..90).map(|i| (format!("App {i:02}"), format!("a{i:02}"))).collect(); m.por_mesa(); m.reordenar(); m.replanejar(); m.viva = false;
        let r = m.planta.vaga(1); let (x, y) = (r.x + r.w / 2., r.y + 50.); let i = m.planta.alvo(x, y, 0.).unwrap(); m.pegar(i, x, y); m.segurando(); assert!(m.treme.is_none()); assert!(!m.largar_na_mesa()); // toque curto continua sendo clique
        m.pegar(i, x, y); m.leva.as_mut().unwrap().desde = Instant::now() - std::time::Duration::from_secs(1); m.segurando(); assert!(m.treme.is_some() && m.mexendo()); assert!(m.largar_na_mesa()); assert!(!m.clicar_tremendo(x, y));
        if let Ok(p) = std::env::var("SAIDA") { m.treme = Some(Instant::now() - std::time::Duration::from_millis(330)); let i = Instant::now(); for _ in 0..10 { m.pintar(m.planta.lista) } println!("tremer: {:.1} ms", i.elapsed().as_secs_f32() * 100.); let s = &m.pincel.sup; let px: Vec<u8> = s.pixels().chunks_exact(4).flat_map(|c| { let k = 255 - c[3] as u32; [(c[0] as u32 + 150 * k / 255) as u8, (c[1] as u32 + 90 * k / 255) as u8, (c[2] as u32 + 60 * k / 255) as u8, 255] }).collect(); win::salvar_png(std::path::Path::new(&format!("{p}/treme.png")), &px, s.w as u32, s.a as u32).unwrap() }
        let z = m.xis(i).unwrap(); let total = m.vagas().len(); assert!(m.clicar_tremendo(z.x + 11., z.y + 11.)); assert_eq!(m.vagas().len(), total - 1); assert!(m.treme.is_some()); m.pegar(i, x, y); assert!(m.arrastar(x + 160., y)); assert!(m.largar_na_mesa() && m.treme.is_some());
        assert!(matches!(m.teclar(HWND::default(), VK_ESCAPE, false, false), Feito::Nada)); assert!(m.treme.is_none() && m.xis(i).is_none()); m.tremer(true); assert!(m.clicar_tremendo(5., m.planta.lista.base() - 5.)); assert!(m.treme.is_none() && !m.clicar_tremendo(5., 300.));
        let l = m.planta.lista; let n = (m.planta.conteudo / l.w).round() as usize; assert_eq!(m.ponto_da_pagina(l.x + l.w / 2. + (n as f32 - 1.) * 9., l.base() + 16.), Some(n - 1)); assert_eq!(m.ponto_da_pagina(l.x + 5., l.base() + 16.), None)
    }
    #[test] fn arquivo_do_programa() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } let n = crate::modelo::sistema("notepad.exe"); assert_eq!(win::arquivo_de(&n), Some(n)); assert_eq!(win::arquivo_de("shell:AppsFolder\\nao.existe!App"), None);
    }
    /// Tirar um app da pasta arrastando: ela fecha com ele na mao, ele cai onde a pessoa quiser, e parar em cima de uma pasta abre ela.
    /// Sem o modo de arrumar, arrastar um icone so puxa a pagina: a ordem fica igual e soltar nao abre nada.
    #[test] fn launchpad_so_arruma_no_modo() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } let t = Tema::todos().into_iter().find(|t| t.estilo == Estilo::Mac).unwrap(); let mut m = cobaia(MenuIni::Launchpad, &t, 0, false); m.apps = (0..90).map(|i| (format!("App {i:02}"), format!("a{i:02}"))).collect(); m.por_mesa(); m.reordenar(); m.replanejar(); m.viva = false; m.entra = Movimento::Zoom;
        let ids = |m: &Menu| m.vagas().iter().map(|i| m.item(m.planta.pecas[*i].a).map_or("pasta".into(), |a| a.1.clone())).collect::<Vec<String>>(); let antes = ids(&m); let v = m.vagas(); let r = m.lugar(v[4]); let (x, y) = (r.x + 50., r.y + 50.);
        m.pegar(v[4], x, y); m.aperta = Some(v[4]); assert!(!m.arrastar(x - 60., y)); assert!(m.leva.is_none() && m.aperta.is_none()); assert!(m.puxar(x - 60.)); std::thread::sleep(std::time::Duration::from_millis(8)); assert!(m.puxar(x - 500.)); assert!(m.rol > 400.); assert!(m.soltar_pagina()); assert_eq!(m.rol_fim, m.planta.lista.w); assert_eq!(ids(&m), antes);
        // para cima ou para baixo nao vira pagina nem abre o app
        m.rol_fim = 0.; m.rol = 0.; m.engole = false; m.pegar(v[4], x, y); assert!(!m.arrastar(x, y + 150.)); assert!(!m.puxar(x) && !m.soltar_pagina()); assert!(m.largar_na_mesa()); assert!(!m.largar_na_mesa()); assert_eq!(ids(&m), antes);
        // segurar liga o modo, e o mesmo gesto ja arrasta
        m.pegar(v[4], x, y); m.leva.as_mut().unwrap().desde = Instant::now() - std::time::Duration::from_secs(2); m.segurando(); assert!(m.treme.is_some()); assert!(m.arrastar(x + 330., y)); assert!(m.largar_na_mesa()); assert_ne!(ids(&m), antes)
    }
    /// Carimbar as folhas prontas da a mesma imagem que desenhar tudo de novo.
    #[test] #[ignore] fn lamina_igual_ao_desenho() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } lista_pronta(); let t = Tema::todos().into_iter().find(|t| t.estilo == Estilo::Mac).unwrap(); let mut m = cobaia(MenuIni::Launchpad, &t, 0, false); m.por_mesa(); m.reordenar(); m.replanejar(); m.carregar(); m.viva = false; m.chegando.clear(); let tudo = Ret::novo(0., 0., m.planta.w, m.planta.a); let w = m.planta.lista.w;
        for rol in [0., w, w * 0.37] { m.rol = rol; m.rol_fim = rol; m.chegando = vec![(Alvo::Nada, 1.)]; assert!(!m.laminado()); m.pintar(tudo); let a = m.pincel.sup.pixels().to_vec(); m.chegando.clear(); m.rol_fim = rol + 0.001; m.rol_fim = if m.rol_fim == rol { rol + 1. } else { m.rol_fim }; assert!(m.laminado()); m.pintar(tudo); let b = m.pincel.sup.pixels(); let ruins = a.iter().zip(b).filter(|(a, b)| a.abs_diff(**b) > 24).count(); println!("rol {rol}: {ruins} diferentes de {}", a.len()); assert!(ruins < if rol.fract() == 0. { 2000 } else { a.len() / 40 }) }
    }
    #[test] fn launchpad_entra_e_sai_da_pasta() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } let t = Tema::todos().into_iter().find(|t| t.estilo == Estilo::Mac).unwrap(); let mut m = cobaia(MenuIni::Launchpad, &t, 0, false); let por = crate::plantas::por_pagina(m.espaco.1); m.apps = (0..por * 2).map(|i| (format!("App {i:03}"), format!("a{i:03}"))).collect(); m.por_mesa(); m.reordenar(); m.replanejar(); m.tremer(true); m.viva = false;
        m.mexer_mesa(|x| { for i in 1..5 { let n = x.itens.iter().position(|q| matches!(q, launchpad::Item::App(a) if *a == format!("a{por:03}")) || matches!(q, launchpad::Item::Pasta { .. })).unwrap(); x.levar(&format!("a{:03}", por + i), Solta::Em(n)) } });
        let w = m.planta.lista.w; m.rol_fim = w; m.rol = w; let g = m.vagas().into_iter().find(|i| m.planta.pecas[*i].a == Alvo::Grupo(0)).unwrap(); let n = m.numero(g).unwrap(); m.abrir_pasta(Some(n)); assert!(m.nasce.is_some()); let q = m.planta.lista; assert!(q.w < w && q.y > 130. && q.base() < m.planta.a - 40. && m.planta.pecas.iter().filter(|p| p.rola).all(|p| q.tem(p.r.x, p.r.y) && q.tem(p.r.dir(), p.r.base())), "{q:?}");
        if let Ok(p) = std::env::var("SAIDA") { m.virada = None; m.pintar(Ret::novo(0., 0., m.planta.w, m.planta.a)); let s = &m.pincel.sup; let px: Vec<u8> = s.pixels().chunks_exact(4).flat_map(|c| { let k = 255 - c[3] as u32; [(c[0] as u32 + 150 * k / 255) as u8, (c[1] as u32 + 90 * k / 255) as u8, (c[2] as u32 + 60 * k / 255) as u8, 255] }).collect(); win::salvar_png(std::path::Path::new(&format!("{p}/pasta.png")), &px, s.w as u32, s.a as u32).unwrap() }
        let pagina1: Vec<String> = (0..por).map(|i| format!("a{i:03}")).collect(); let pega = |m: &mut Menu, id: &str| { let i = m.vagas().into_iter().find(|i| m.item(m.planta.pecas[*i].a).is_some_and(|a| a.1 == id)).unwrap(); let r = m.lugar(i); m.pegar(i, r.x + 50., r.y + 50.); assert!(m.arrastar(r.x + 62., r.y + 50.)) };
        let nomes = |m: &Menu, pg: usize| m.vagas().iter().zip(&m.planta.casa).filter(|x| *x.1 / por == pg).filter_map(|x| m.item(m.planta.pecas[*x.0].a).map(|a| a.1.clone())).collect::<Vec<_>>();
        let id = format!("a{:03}", por + 2); pega(&mut m, &id); assert!(m.pasta.is_some()); m.arrastar(q.x - 60., q.y + 20.); assert!(m.pasta.is_none() && m.leva.is_some()); assert_eq!(m.rol, w); // volta na pagina da pasta, com o app na mao
        let r = m.planta.vaga(9); for _ in 0..3 { m.arrastar(r.x + 5., r.y + 50.); } assert!(m.largar_na_mesa()); assert_eq!(m.grupos[0].2, 4); assert!(nomes(&m, 1).contains(&id)); assert_eq!(nomes(&m, 0), pagina1);
        // parado em cima da pasta ela abre, e soltar la dentro guarda
        pega(&mut m, &id); let g = m.vagas().into_iter().find(|i| m.planta.pecas[*i].a == Alvo::Grupo(0)).unwrap(); let r = m.lugar(g); m.arrastar(r.x + r.w / 2., r.y + r.a / 2.); assert!(matches!(m.leva.as_ref().unwrap().solta, Some(Solta::Em(_)))); m.segurando(); assert!(m.pasta.is_none()); m.leva.as_mut().unwrap().sob.as_mut().unwrap().1 = Instant::now() - std::time::Duration::from_secs(1); m.segurando(); assert!(m.pasta.is_some()); assert!(m.largar_na_mesa()); assert_eq!(m.vis.len(), 5); m.abrir_pasta(None); assert_eq!((m.grupos[0].2, m.rol), (5, w)); assert_eq!(nomes(&m, 0), pagina1);
        // juntar dois cria a pasta ja com nome, no lugar do app de baixo
        assert!(m.entra == Movimento::Nada); m.entra = Movimento::Zoom; pega(&mut m, &format!("a{:03}", por + 7)); let i = m.vagas().into_iter().find(|i| m.item(m.planta.pecas[*i].a).is_some_and(|a| a.1 == format!("a{:03}", por + 9))).unwrap(); let r = m.lugar(i); for _ in 0..2 { let r = m.lugar(i); m.arrastar(r.x + r.w / 2., r.y + r.a / 2.); } let _ = r; if matches!(m.leva.as_ref().unwrap().solta, Some(Solta::Em(_))) { m.largar_na_mesa(); assert_eq!(m.grupos.len(), 2); let g = m.vagas().into_iter().find(|i| m.planta.pecas[*i].a == Alvo::Grupo(1)).unwrap(); assert!((m.lugar(g).x - r.x).abs() < 1. && (m.lugar(g).y - r.y).abs() < 1., "a pasta pulou: {:?} em vez de {r:?}", m.lugar(g)); let n = m.grupos[1].0; assert!(!m.nome_do_grupo(n).is_empty() && m.nome_do_grupo(n) != "Nova pasta"); assert!(m.engolido.is_some() && m.mexendo()); m.levantar(0.2); assert!(m.pasta.is_none()); m.nova.as_mut().unwrap().1 = Instant::now() - std::time::Duration::from_secs(1); m.levantar(0.2); assert!(m.pasta.is_some() && m.nova.is_none()) } else { panic!("nao mirou") }
    }
    /// Passeando com um icone na mao, nenhum outro sai do lugar, nem ao trocar de pagina; so quando o mouse descansa.
    #[test] fn launchpad_nao_foge_do_mouse() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } let t = Tema::todos().into_iter().find(|t| t.estilo == Estilo::Mac).unwrap(); let mut m = cobaia(MenuIni::Launchpad, &t, 0, false); let por = crate::plantas::por_pagina(m.espaco.1); m.apps = (0..por * 3).map(|i| (format!("App {i:03}"), format!("a{i:03}"))).collect(); m.por_mesa(); m.reordenar(); m.replanejar(); m.tremer(true); m.viva = false;
        let r = m.planta.vaga(0); m.pegar(m.vagas()[0], r.x + 50., r.y + 50.); let quietos = |m: &Menu| m.destinos(&m.vagas()).iter().zip(&m.planta.casa).all(|(d, c)| d.1 == *c); let mut em = 0;
        for pg in 0..2 { m.rol_fim = pg as f32 * m.planta.lista.w; m.rol = m.rol_fim; for x in (70..1290).step_by(23) { for y in (100..680).step_by(37) { m.arrastar(x as f32, y as f32); m.deslizar(0.2); assert!(quietos(&m) && m.desliza.is_empty(), "pagina {pg} em {x},{y}"); em += matches!(m.leva.as_ref().unwrap().solta, Some(Solta::Em(_))) as usize } } } assert!(em > 20); // e da para mirar em qualquer app para fazer pasta
        let r = m.planta.vaga(por + 4); let (x, y) = (r.x - m.rol + 5., r.y + 50.); m.arrastar(x, y); assert!(quietos(&m)); m.leva.as_mut().unwrap().parou.1 = Instant::now() - std::time::Duration::from_millis(500); m.mirar(false); assert!(!quietos(&m)); assert_eq!(m.leva.as_ref().unwrap().vao, por + 4);
        // andou de novo: o espaco aberto espera, e soltar vale na hora
        let r = m.planta.vaga(por + 10); m.arrastar(r.x - m.rol + 5., r.y + 50.); assert_eq!(m.leva.as_ref().unwrap().vao, por + 4); m.largar_na_mesa(); let k = m.planta.casa.iter().position(|c| *c == por + 9 || *c == por + 10).unwrap(); let ids: Vec<_> = (k..k + 2).map(|k| m.item(m.planta.pecas[m.vagas()[k]].a).unwrap().1.clone()).collect(); assert!(ids.contains(&"a000".to_string()), "{ids:?}")
    }
    /// A curva passa pelos pontos medidos no Launchpad: fracao do caminho em cada instante de 0,33 s.
    #[test] fn curva_do_mac() { for (t, q) in [(0.06, 0.29), (0.12, 0.63), (0.19, 0.83), (0.26, 0.94), (0.32, 0.99)] { let c = curva(t / DESLIZE); assert!((c - q).abs() < 0.07, "{t}: {c} em vez de {q}") } assert_eq!((curva(1.), curva(2.)), (1., 1.)); assert!(curva(0.) < 0.001) }
    #[test] fn launchpad_abre_espaco_e_desliza() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } let t = Tema::todos().into_iter().find(|t| t.estilo == Estilo::Mac).unwrap(); let mut m = cobaia(MenuIni::Launchpad, &t, 0, false); m.apps = (0..90).map(|i| (format!("App {i:02}"), format!("a{i:02}"))).collect(); m.por_mesa(); m.reordenar(); m.replanejar(); m.tremer(true);
        m.entra = Movimento::Zoom; let v = m.vagas(); let casa = |m: &Menu, k: usize| m.planta.onde(&m.planta.pecas[v[k]], m.rol); let (a, b) = (casa(&m, 0), casa(&m, 3)); m.pegar(v[0], a.x + a.w / 2., a.y + a.a / 2.); m.arrastar(b.dir() + 4., b.y + b.a / 2.); assert_eq!(m.leva.as_ref().unwrap().vao, 0); m.mirar(true); assert_eq!(m.leva.as_ref().unwrap().vao, 3);
        m.deslizar(0.08); let r = m.lugar(v[1]); assert!(r.x < casa(&m, 1).x && r.x > casa(&m, 0).x); for _ in 0..60 { m.deslizar(0.2) } for k in 1..4 { assert_eq!(m.lugar(v[k]).x, casa(&m, k - 1).x) } assert_eq!(m.lugar(v[4]).x, casa(&m, 4).x);
        // parado no mesmo ponto, o espaco nao fica indo e voltando
        for _ in 0..4 { m.arrastar(b.dir() + 4., b.y + b.a / 2.); assert_eq!(m.leva.as_ref().unwrap().vao, 3) }
        assert!(m.largar_na_mesa()); let ids: Vec<String> = (0..5).map(|k| m.item(m.planta.pecas[v[k]].a).unwrap().1.clone()).collect(); assert_eq!(ids, ["a01", "a02", "a03", "a00", "a04"]); assert_eq!(m.desliza.keys().copied().collect::<Vec<_>>(), [v[3]]); assert_eq!(m.pousa, Some(v[3])); assert!(m.mexendo()); for _ in 0..60 { m.deslizar(0.2) } assert!(m.desliza.is_empty() && m.pousa.is_none());
        // soltar no proprio lugar volta deslizando, sem mudar a ordem; esconder fecha o buraco
        let a = casa(&m, 2); m.pegar(v[2], a.x + 50., a.y + 50.); m.arrastar(a.x + 62., a.y + 58.); assert!(m.largar_na_mesa()); assert!(m.desliza.contains_key(&v[2])); assert_eq!(m.item(m.planta.pecas[v[2]].a).unwrap().1, "a03"); m.mexer_mesa(|x| x.esconder("a01")); assert_eq!(m.lugar(v[0]).x, casa(&m, 1).x)
    }
    /// Custo de um quadro do modo de arrumar em tela cheia de verdade (1920x1080), parado, arrastando e virando a pagina.
    #[test] #[ignore] fn custo_de_arrumar() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } lista_pronta(); let t = Tema::todos().into_iter().find(|t| t.estilo == Estilo::Mac).unwrap(); let q = MenuIni::Launchpad; let apps = APPS.lock().unwrap().clone(); let mut m = Menu::novo(HWND::default(), Vidro::vazio(), q, (1920., 1048.), 32., apps, vec![], &t, 1.).unwrap(); m.mon = RECT { right: 1920, bottom: 1080, ..Default::default() }; m.posicionar(); m.ini = Instant::now() - std::time::Duration::from_secs(1); m.por_mesa(); m.reordenar(); m.replanejar(); m.carregar(); m.viva = false; m.chegando.clear();
        let mede = |m: &mut Menu, n: &str, passo: &dyn Fn(&mut Menu, usize)| { let mut v: Vec<f32> = (0..40).map(|i| { passo(m, i); let i = Instant::now(); m.pintar(Ret::novo(0., 0., m.planta.w, m.planta.a)); i.elapsed().as_secs_f32() * 1000. }).collect(); let primeiro = v[0]; v.sort_by(f32::total_cmp); println!("{n}: meio {:.1} ms, pior {:.1} ms, primeiro {primeiro:.1} ms", v[20], v[39]) };
        mede(&mut m, "parado", &|_, _| {}); m.tremer(true); mede(&mut m, "tremendo", &|_, _| {}); let v = m.vagas(); let r = m.lugar(v[1]); m.pegar(v[1], r.x + 50., r.y + 50.); mede(&mut m, "arrastando", &|m, i| { m.arrastar(r.x + 60. + i as f32 * 20., r.y + 60. + i as f32 * 9.); }); m.leva = None; let w = m.planta.lista.w; mede(&mut m, "virando a pagina", &|m, i| m.rol = w * i as f32 / 40.); m.tremer(false); mede(&mut m, "virando sem tremer", &|m, i| m.rol = w * i as f32 / 40.)
    }
    /// Foto do arraste no meio do caminho e o custo de cada quadro.
    #[test] #[ignore] fn foto_do_arraste() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } lista_pronta(); let t = Tema::todos().into_iter().find(|t| t.estilo == Estilo::Mac).unwrap(); let mut m = cobaia(MenuIni::Launchpad, &t, 0, false); m.por_mesa(); m.reordenar(); m.replanejar(); m.tremer(true); m.carregar(); m.entra = Movimento::Zoom; let v = m.vagas(); let casa = |m: &Menu, k: usize| m.planta.onde(&m.planta.pecas[v[k]], m.rol); let (a, b) = (casa(&m, 1), casa(&m, 10)); m.pegar(v[1], a.x + 50., a.y + 50.); m.arrastar(b.dir() + 4., b.y + 60.);
        let foto = |m: &Menu, n: &str| { let i = Instant::now(); m.pintar(Ret::novo(0., 0., m.planta.w, m.planta.a)); println!("{n}: {:.1} ms", i.elapsed().as_secs_f32() * 1000.); let s = &m.pincel.sup; let mut px = s.pixels().to_vec(); for c in px.chunks_exact_mut(4) { let f = 255 - c[3] as u32; for (k, v) in c[..3].iter_mut().enumerate() { *v = (*v as u32 + [190, 140, 80][k] * f / 255).min(255) as u8 } c[3] = 255 } win::salvar_png(std::path::Path::new(&format!("{}/arraste_{n}.png", std::env::var("SAIDA").unwrap())), &px, s.w as u32, s.a as u32).unwrap() };
        m.mirar(true); m.deslizar(0.09); foto(&m, "meio"); for _ in 0..60 { m.deslizar(0.2) } foto(&m, "aberto"); let c = m.lugar(v[17]); m.arrastar(c.x + 74., c.y + 62.); for _ in 0..40 { m.levantar(0.24) } assert!(m.mira.0.is_some()); foto(&m, "pasta"); m.largar_na_mesa(); m.deslizar(0.06); m.engolido.as_mut().unwrap().2 = Instant::now() - std::time::Duration::from_millis(80); foto(&m, "solto")
    }
    /// Abas, resultado escolhido e acoes do painel de pesquisa.
    #[test] fn painel_de_pesquisa() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } let t = Tema::todos().into_iter().find(|t| t.estilo == Estilo::Win10).unwrap();
        for q in [MenuIni::Busca10, MenuIni::Busca11] {
            let mut m = cobaia(q, &t, 6, false); m.apps = ["Console", "Contatos", "Pintura"].iter().map(|n| (n.to_string(), n.to_lowercase())).collect(); m.ligar_ajustes(); m.campo.texto = "con".into(); m.buscar(); let acha = |m: &Menu, a: Alvo| m.planta.pecas.iter().position(|p| p.a == a).unwrap(); assert!(m.sel.is_some() && m.planta.detalhe.is_some()); let i = acha(&m, Alvo::Acao(0)); assert!(matches!(m.usar(i), Feito::Abrir(_)));
            let i = acha(&m, Alvo::Aba(1)); m.usar(i); assert!(!m.vis.is_empty() && m.vis.iter().all(|i| *i < m.apps.len())); let i = acha(&m, Alvo::Acao(1)); assert!(matches!(m.usar(i), Feito::Admin(_)));
            let i = acha(&m, Alvo::Aba(2)); m.usar(i); assert!(!m.vis.is_empty() && m.vis.iter().all(|i| *i >= m.apps.len())); let i = acha(&m, Alvo::Acao(1)); assert!(matches!(m.usar(i), Feito::Nada));
            m.campo.limpar(); m.buscar(); assert!(m.planta.detalhe.is_none() && m.sel.is_none()); m.campo.texto = "zzqxj".into(); m.buscar(); assert!(m.vis.is_empty() && m.planta.detalhe.is_none());
        }
    }
    /// Nome que nao cabe ganha um balao, dentro do menu; o que cabe, nao. E ele espera o mouse parar.
    #[test] fn nome_cortado_aparece_inteiro() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        let mut vistos = 0; for q in [MenuIni::Launchpad, MenuIni::Win11, MenuIni::Win7, MenuIni::Metro, MenuIni::Bolhas, MenuIni::Lista] {
            let t = Tema::todos().into_iter().find(|t| t.nome == "Mac Claro").unwrap(); let mut m = cobaia(q, &t, 0, false); m.apps = (0..60).map(|i| (if i % 2 == 1 { "Ferramenta de Gravação de Ações do Usuário com Nome Enorme".into() } else { format!("App {i}") }, format!("a{i:02}"))).collect(); if q == MenuIni::Launchpad { m.por_mesa() } m.todos = true; m.agrupa = false; m.vis = (0..60).collect(); m.replanejar(); let nome = |m: &Menu, i: usize| m.item(m.planta.pecas[i].a).map(|a| a.0.clone()).unwrap_or_default();
            let acha = |m: &Menu, f: &str| (0..m.planta.pecas.len()).find(|i| nome(m, *i).starts_with(f)).unwrap_or_else(|| panic!("{q:?} sem {f}")); let (i, curto) = (acha(&m, "Ferr"), acha(&m, "App"));
            let Some((n, r)) = m.cortado(i) else { let l = m.lugar(i).w; assert!(l > 380., "{q:?} cortou sem avisar: {l}"); continue }; vistos += 1; assert!(n.ends_with("Enorme") && r.x >= 8. && r.dir() <= m.planta.w - 7. && r.y >= 0. && r.base() <= m.planta.a, "{q:?} {r:?}"); if m.planta.w > 420. { assert!(m.pincel.largura_de(n, 12.5) <= r.w - 16., "{q:?}") }
            assert!(m.cortado(curto).is_none(), "{q:?}");
            (m.viva, m.sobre) = (false, Some(i)); m.balancar(0.5); assert_eq!(m.balao.0, Some(i)); m.balancar(0.5); assert_eq!(m.balao.2, 0.); m.balao.1 = Instant::now() - std::time::Duration::from_millis(600); m.balancar(0.5); m.balancar(0.5); assert_eq!(m.balao.2, 1.);
            if let (true, Ok(p)) = (q == MenuIni::Launchpad, std::env::var("SAIDA")) { let tudo = Ret::novo(0., 0., m.planta.w, m.planta.a); m.pintar(tudo); let s = &m.pincel.sup; let px: Vec<u8> = s.pixels().chunks_exact(4).flat_map(|c| { let k = 255 - c[3] as u32; [(c[0] as u32 + 150 * k / 255) as u8, (c[1] as u32 + 90 * k / 255) as u8, (c[2] as u32 + 60 * k / 255) as u8, 255] }).collect(); win::salvar_png(std::path::Path::new(&format!("{p}/balao.png")), &px, s.w as u32, s.a as u32).unwrap() }
            m.sobre = None; m.balancar(0.5); assert_eq!(m.balao.2, 0.)
        } assert!(vistos >= 4, "so {vistos}")
    }
    /// Todos os menus sobre um fundo inventado, e quanto custa cada desenho. SAIDA=pasta cargo test menus_iniciar -- --ignored
    #[test] #[ignore] fn menus_iniciar() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } lista_pronta(); let pasta = std::env::var("SAIDA").unwrap(); let temas = Tema::todos(); let (w, a) = (1366usize, 768usize); let acha = |e: Estilo, n: usize| temas.iter().filter(|t| t.estilo == e).nth(n).unwrap();
        let casos = [(MenuIni::Win7, acha(Estilo::Win7, 0), ""), (MenuIni::Vista, acha(Estilo::Vista, 0), ""), (MenuIni::Xp, acha(Estilo::Xp, 0), ""), (MenuIni::Win95, acha(Estilo::Metal, 0), ""), (MenuIni::Metro, acha(Estilo::Win8, 0), ""), (MenuIni::Win10, acha(Estilo::Neon, 0), ""), (MenuIni::Win11, acha(Estilo::Liquid, 0), ""), (MenuIni::Launchpad, acha(Estilo::Mac, 1), ""), (MenuIni::Spotlight, acha(Estilo::Mac, 0), "con"), (MenuIni::Bolhas, acha(Estilo::Frutiger, 0), ""), (MenuIni::Lista, acha(Estilo::Mac, 1), ""), (MenuIni::Lumaero, acha(Estilo::Frutiger, 1), ""), (MenuIni::Win7, acha(Estilo::Win7, 1), "win"), (MenuIni::Metro, acha(Estilo::Frutiger, 0), "e"), (MenuIni::Win10, acha(Estilo::Win10, 0), ""), (MenuIni::Win10, acha(Estilo::Win10, 1), ""), (MenuIni::Win11, acha(Estilo::Win11, 0), ""), (MenuIni::Win11, acha(Estilo::Win11, 1), ""), (MenuIni::Win10, acha(Estilo::Win10, 1), "con"), (MenuIni::Win10, acha(Estilo::Novo10, 0), ""), (MenuIni::Win11, acha(Estilo::Novo11, 0), ""), (MenuIni::Win11, acha(Estilo::Novo11, 1), ""), (MenuIni::Busca10, acha(Estilo::Win10, 0), "con"), (MenuIni::Busca10, acha(Estilo::Win10, 1), ""), (MenuIni::Busca11, acha(Estilo::Win11, 0), "con"), (MenuIni::Busca11, acha(Estilo::Win11, 1), ""), (MenuIni::Busca10, acha(Estilo::Novo10, 0), "con"), (MenuIni::Busca11, acha(Estilo::Novo11, 1), "con")];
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
    /// Paginas do Windows na busca, em todos os menus: acha, abre a certa e nao vira programa.
    #[test] fn configuracoes_na_busca() {
        { let mut l = APPS.lock().unwrap(); if l.is_empty() { *l = (0..5).map(|i| (format!("Programa {i}"), format!("id{i}"))).collect() } } let temas = Tema::todos();
        for (q, _) in &MenuIni::TODOS[1..] { let mut m = cobaia(*q, &temas[0], 3, false); m.apps = vec![("Som do Mar".into(), "mar".into()), ("Fontes Legais".into(), "fl".into()), ("Resom".into(), "re".into())]; m.ligar_ajustes();
            let mut acha = |t: &str| { m.campo.texto = t.into(); m.buscar(); m.sel.map(|i| (m.item(m.planta.pecas[i].a).unwrap().0.clone(), matches!(m.usar(i), Feito::Abrir(s) if s.starts_with("ms-settings:") || s.ends_with(".cpl")))) };
            for (t, n) in [("personaliz", "Personalização"), ("aplicativo padrao", "Aplicativos padrão"), ("MODO de jogo", "Modo de Jogo"), ("tela", "Tela"), ("wallpaper", "Tela de fundo"), ("modo escuro", "Cores do Windows")] { assert_eq!(acha(t), Some((n.into(), true)), "{q:?} {t}") }
            assert_eq!(acha("12*3"), Some(("= 36  (copiar)".into(), false)), "{q:?}"); assert_eq!(acha("som"), Some(("Som do Mar".into(), false)), "{q:?}"); let som: Vec<String> = (0..m.vis.len()).filter_map(|i| m.item(Alvo::App(i)).map(|a| a.0.clone())).collect(); assert!(som.iter().position(|s| s == "Som") < som.iter().position(|s| s == "Resom"), "{som:?}");
            if let (Ok(d), MenuIni::Spotlight | MenuIni::Win11 | MenuIni::Win7) = (std::env::var("SAIDA"), q) { unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } m.campo.texto = "15% de 80".into(); m.buscar(); m.carregar(); m.pintar(Ret::novo(0., 0., m.planta.w, m.planta.a)); let s = &m.pincel.sup; let mut px = s.pixels().to_vec(); for q in px.chunks_exact_mut(4) { let k = 1. - q[3] as f32 / 255.; for (c, f) in [110., 80., 50.].iter().enumerate() { q[c] = (q[c] as f32 + f * k).min(255.) as u8 } q[3] = 255 } win::salvar_png(std::path::Path::new(&format!("{d}/acha_{q:?}.png")), &px, s.w as u32, s.a as u32).unwrap(); m.campo.texto = "som".into(); m.buscar() }
            let i = m.planta.pecas.iter().position(|p| m.e_pagina(p.a)).unwrap(); assert!(matches!(m.opcoes(i), Feito::Nada)); assert_eq!(m.figura_vem(m.planta.pecas[i].a), Some(icone_do_lugar(5))); m.campo.texto.clear(); m.buscar(); assert_eq!(m.vis.len(), 3);
        }
    }
    #[test] fn busca_perdoa_acento_e_ordena() { let a: Vec<(String, String)> = ["Configurações", "Gerenciador de Configuração", "Paint", "Reconfigurar"].iter().map(|n| (n.to_string(), String::new())).collect(); assert_eq!(filtrar(&a, "CONFIGURAC"), [0, 1]); assert_eq!(filtrar(&a, "config"), [0, 1, 3]); assert_eq!(filtrar(&a, " ").len(), 4); assert!(filtrar(&a, "zzz").is_empty()); }
}
