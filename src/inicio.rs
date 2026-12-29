//! Menu Iniciar proprio: programas, busca, pastas e desligar, no vidro do tema.
use crate::{desenho::{Pincel, Ret}, estilo, icones::{self, Icone}, menu, registro, tema::{Cor, Tema}, vidro::Vidro, win};
use std::{cell::{Cell, RefCell}, collections::HashMap, sync::Mutex, time::Instant};
use windows::{
    core::w,
    Win32::{
        Foundation::*, Graphics::{Direct2D::ID2D1Bitmap, Gdi::*},
        System::{Com::*, LibraryLoader::GetModuleHandleW},
        UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};

const W: f32 = 540.;
const A: f32 = 540.;
const LISTA: Ret = Ret { x: 10., y: 10., w: 324., a: 470. };
const BUSCA: Ret = Ret { x: 10., y: 490., w: 324., a: 38. };
const DIR: f32 = 346.;
const LINHA: f32 = 36.;
const FECHAR: u32 = WM_APP + 2;
pub const TECLA: u32 = WM_APP + 3;
const LUGARES: [(&str, &str); 8] = [("Documentos", "shell:Personal"), ("Imagens", "shell:My Pictures"), ("Músicas", "shell:My Music"), ("Downloads", "shell:Downloads"), ("Este Computador", "shell:MyComputerFolder"), ("Configurações", "ms-settings:"), ("Painel de Controle", "control.exe"), ("Gerenciador de Tarefas", "taskmgr.exe")];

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
        if let (Ok(l), Ok(mut a)) = (l, APPS.lock()) { *a = l } CoUninitialize();
    });
}

/// Minusculas e sem acento, para a busca perdoar.
fn simples(s: &str) -> String { s.to_lowercase().chars().map(|c| match c { 'á' | 'à' | 'ã' | 'â' | 'ä' => 'a', 'é' | 'ê' | 'è' => 'e', 'í' | 'ì' => 'i', 'ó' | 'õ' | 'ô' | 'ö' => 'o', 'ú' | 'ü' => 'u', 'ç' => 'c', c => c }).collect() }
/// Primeiro quem comeca com o texto, depois quem tem uma palavra que comeca, depois o resto.
fn filtrar(apps: &[(String, String)], f: &str) -> Vec<usize> {
    let f = simples(f.trim()); if f.is_empty() { return (0..apps.len()).collect(); }
    let mut v: Vec<(u8, usize)> = apps.iter().enumerate().filter_map(|(i, a)| { let n = simples(&a.0); if n.starts_with(&f) { Some((0, i)) } else if n.split_whitespace().any(|p| p.starts_with(&f)) { Some((1, i)) } else if n.contains(&f) { Some((2, i)) } else { None } }).collect(); v.sort(); v.into_iter().map(|x| x.1).collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Alvo { Nada, App(usize), Lugar(usize), Energia }

struct Menu { hwnd: HWND, vidro: Vidro, icone: Icone, seu: Option<(ID2D1Bitmap, f32, f32)>, pincel: Pincel, tema: Tema, e: f32, x: i32, y: i32, apps: Vec<(String, String)>, vis: Vec<usize>, filtro: String, sel: usize, rol: f32, rol_fim: f32, sobre: Alvo, icones: HashMap<usize, Option<ID2D1Bitmap>>, ini: Instant, ocupado: bool }
thread_local! { static M: RefCell<Option<Menu>> = const { RefCell::new(None) }; static FECHOU: Cell<Option<Instant>> = const { Cell::new(None) }; }

enum Feito { Nada, Fechar, Abrir(String), Energia, Opcoes(String, String) }

pub fn aberto() -> bool { M.with(|m| m.try_borrow().map_or(true, |m| m.is_some())) }
pub fn fechar() { let m = M.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.take())); if let Some(m) = m { FECHOU.set(Some(Instant::now())); let h = m.hwnd; drop(m); unsafe { let _ = DestroyWindow(h); } } }

/// `x` e a esquerda do botao, `topo` o topo da barra; o menu fica sempre inteiro dentro do monitor.
pub fn alternar(x: i32, topo: i32, mon: RECT, e: f32, tema: &Tema, icone: Icone, seu: &Option<(Vec<u8>, u32, u32)>) {
    if aberto() { return fechar(); } if FECHOU.get().is_some_and(|t| t.elapsed().as_millis() < 250) { return; }
    let (w, a) = ((W * e) as i32, ((A * e) as i32).min(topo - mon.top - 8)); let x = x.min(mon.right - w - 6).max(mon.left + 6); let y = (topo - a - (6. * e) as i32).max(mon.top + 2);
    unsafe {
        let redondo = tema.raio_painel() > 0.; let Ok(vidro) = Vidro::novo(None, true, redondo, tema.receita_painel()) else { return }; let Ok(m) = GetModuleHandleW(None) else { return }; let Ok(hw) = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, w!("LumaeroInicio"), w!("Menu Iniciar"), WS_POPUP, x, y + 24, w, a, Some(vidro.hwnd), None, Some(m.into()), None) else { return };
        let Ok(pincel) = Pincel::novo(w, a, e) else { let _ = DestroyWindow(hw); return }; let apps = APPS.lock().map(|a| a.clone()).unwrap_or_default(); let vis = filtrar(&apps, "");
        win::cantos(hw, redondo); win::transparente(hw); vidro.mover(RECT { left: x, top: y + 24, right: x + w, bottom: y + 24 + a }); let seu = seu.as_ref().filter(|_| icone == Icone::Imagem).and_then(|(p, w, a)| pincel.bitmap(p, *w, *a).map(|b| (b, *w as f32, *a as f32)));
        M.set(Some(Menu { hwnd: hw, vidro, icone, seu, pincel, tema: tema.clone(), e, x, y, apps, vis, filtro: String::new(), sel: 0, rol: 0., rol_fim: 0., sobre: Alvo::Nada, icones: HashMap::new(), ini: Instant::now(), ocupado: false }));
        let _ = ShowWindow(hw, SW_SHOW); if !SetForegroundWindow(hw).as_bool() || GetForegroundWindow() != hw { SwitchToThisWindow(hw, true) } let _ = SetFocus(Some(hw)); SetTimer(Some(hw), 1, 15, None);
    }
    atualizar_lista();
}

impl Menu {
    fn max_rol(&self) -> f32 { (self.vis.len() as f32 * LINHA - LISTA.a).max(0.) }
    fn alvo(&self, x: i32, y: i32) -> Alvo {
        let (x, y) = (x as f32 / self.e, y as f32 / self.e);
        if LISTA.tem(x, y) { let i = ((y - LISTA.y + self.rol) / LINHA) as usize; return if i < self.vis.len() { Alvo::App(i) } else { Alvo::Nada }; }
        if energia().tem(x, y) { return Alvo::Energia; } (0..LUGARES.len()).find(|i| lugar(*i).tem(x, y)).map_or(Alvo::Nada, Alvo::Lugar)
    }
    fn redesenhar(&self) { unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); } }
    fn abrir(&self, i: usize) -> Feito { self.vis.get(i).map_or(Feito::Nada, |i| Feito::Abrir(format!("shell:AppsFolder\\{}", self.apps[*i].1))) }
    fn buscar(&mut self) { self.vis = filtrar(&self.apps, &self.filtro); self.sel = 0; self.rol = 0.; self.rol_fim = 0.; self.redesenhar() }
    fn selecionar(&mut self, d: i32) { if self.vis.is_empty() { return; } self.sel = (self.sel as i32 + d).clamp(0, self.vis.len() as i32 - 1) as usize; let y = self.sel as f32 * LINHA; self.rol_fim = self.rol_fim.min(y).max(y + LINHA - LISTA.a).clamp(0., self.max_rol()); self.redesenhar() }
    fn quadro(&mut self) {
        let k = (self.ini.elapsed().as_secs_f32() / 0.18).min(1.); let sobe = (24. * (1. - k).powi(3)) as i32;
        if self.ini.elapsed().as_millis() < 260 { let s = &self.pincel.sup; self.vidro.mover(RECT { left: self.x, top: self.y + sobe, right: self.x + s.w, bottom: self.y + sobe + s.a }); unsafe { let _ = SetWindowPos(self.hwnd, None, self.x, self.y + sobe, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); } }
        let mut muda = false; if (self.rol_fim - self.rol).abs() > 0.4 { self.rol += (self.rol_fim - self.rol) * 0.3; muda = true } else if self.rol != self.rol_fim { self.rol = self.rol_fim; muda = true }
        // icones chegam aos poucos, para o menu abrir na hora
        let ini = (self.rol / LINHA) as usize; let falta: Vec<usize> = self.vis.iter().skip(ini).take((LISTA.a / LINHA) as usize + 2).copied().filter(|i| !self.icones.contains_key(i)).take(2).collect();
        for i in falta { let b = win::icone(&format!("shell:AppsFolder\\{}", self.apps[i].1), 32).and_then(|p| self.pincel.bitmap(&p, 32, 32)); self.icones.insert(i, b); muda = true }
        if muda { self.redesenhar() }
    }
    fn pintar(&self) {
        let (p, t) = (&self.pincel, &self.tema); let b = |a: f32| Cor::BRANCO.com(a); let letra = t.letra(); let fundo = if letra.r < 0.5 { Cor::BRANCO } else { Cor { r: 0.02, g: 0.06, b: 0.12, a: 1. } }; let alt = p.sup.a as f32 / self.e; p.comecar();
        estilo::fundo(p, W, alt, t);
        p.cheio(LISTA, 6., fundo.com(0.3), fundo.com(0.3)); p.borda(LISTA, 6., b(0.35), b(0.15), 1.);
        p.dentro(LISTA, 6., || {
            let ini = (self.rol / LINHA) as usize;
            for (n, i) in self.vis.iter().enumerate().skip(ini).take((LISTA.a / LINHA) as usize + 2) {
                let r = Ret::novo(LISTA.x + 3., LISTA.y + n as f32 * LINHA - self.rol, LISTA.w - 12., LINHA); let forte = if self.sobre == Alvo::App(n) { 1. } else if self.sel == n { 0.65 } else { 0. };
                estilo::realce(p, Ret::novo(r.x + 1., r.y + 1., r.w - 2., r.a - 2.), forte, r.x + r.w / 2., t);
                if let Some(Some(ic)) = self.icones.get(i) { p.imagem(ic, Ret::novo(r.x + 7., r.y + 6., 24., 24.), 1.) } p.rotulo(&self.apps[*i].0, Ret::novo(r.x + 40., r.y, r.w - 46., r.a), t.letra_em(forte));
            }
            if self.vis.is_empty() { p.rotulo("Nenhum programa com esse nome. Enter procura nos arquivos.", Ret::novo(LISTA.x + 12., LISTA.y + 10., LISTA.w - 24., 30.), letra) }
            let m = self.max_rol(); if m > 0. { let h = (LISTA.a * LISTA.a / (m + LISTA.a)).max(24.); let y = LISTA.y + (LISTA.a - h) * (self.rol / m); p.cheio(Ret::novo(LISTA.dir() - 7., y + 2., 4., h - 4.), 2., letra.com(0.55), letra.com(0.4)) }
        });
        p.cheio(BUSCA, 6., b(0.92), b(0.82)); p.borda(BUSCA, 6., t.luz, t.luz.com(0.6), 1.2); let cinza = Cor { r: 0.12, g: 0.2, b: 0.3, a: 1. }; let campo = Ret::novo(BUSCA.x + 14., BUSCA.y, BUSCA.w - 28., BUSCA.a);
        p.rotulo_liso(&if self.filtro.is_empty() { "Pesquisar programas".to_string() } else { format!("{}|", self.filtro) }, campo, cinza.com(if self.filtro.is_empty() { 0.55 } else { 1. }));
        if let Some((b, w, a)) = &self.seu { let k = 58. / w.max(*a); p.imagem(b, Ret::novo(DIR + 92. - w * k / 2., 48. - a * k / 2., w * k, a * k), 1.) } else { icones::desenhar(p, self.icone, DIR + 92., 48., 58., 0., t) } p.linha(DIR + 6., 88., W - 16., 88., letra.com(0.25), 1.);
        for (i, (n, _)) in LUGARES.iter().enumerate() { let r = lugar(i); let q = if self.sobre == Alvo::Lugar(i) { 1. } else { 0. }; estilo::realce(p, r, q, r.x + r.w / 2., t); p.rotulo(n, Ret::novo(r.x + 12., r.y, r.w - 16., r.a), t.letra_em(q)) }
        let r = energia(); let k = if self.sobre == Alvo::Energia { 1. } else { 0.55 }; p.cheio(r, 6., Cor { r: 1., g: 0.5, b: 0.42, a: 0.75 * k }, Cor { r: 0.75, g: 0.1, b: 0.08, a: 0.9 * k }); p.cheio(Ret { a: r.a * 0.45, ..r }, 6., b(0.45), b(0.1)); p.borda(r, 6., b(0.7), b(0.35), 1.); p.rotulo("Desligar...", Ret::novo(r.x + 14., r.y, r.w - 20., r.a), Cor::BRANCO);
        p.terminar();
        unsafe { let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(self.hwnd, &mut ps); let _ = BitBlt(dc, 0, 0, p.sup.w, p.sup.a, Some(p.sup.dc), 0, 0, SRCCOPY); let _ = EndPaint(self.hwnd, &ps); }
    }
}
fn lugar(i: usize) -> Ret { Ret::novo(DIR, 98. + i as f32 * 40., W - DIR - 12., 36.) }
fn energia() -> Ret { Ret::novo(DIR, BUSCA.y, W - DIR - 12., BUSCA.a) }

fn com<R>(f: impl FnOnce(&mut Menu) -> R) -> Option<R> { M.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.as_mut().map(f))) }

/// Menu no vidro do tema; devolve o numero escolhido (0 = nenhum). Enquanto ele esta aberto o Iniciar nao fecha.
fn escolher(hw: HWND, itens: &[(&str, &'static str)]) -> usize {
    let Some((t, e)) = com(|m| { m.ocupado = true; (m.tema.clone(), m.e) }) else { return 0 }; let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } let area = win::monitor_de(&RECT { left: p.x, top: p.y, right: p.x + 1, bottom: p.y + 1 }).1;
    let r = menu::mostrar(p.x, p.y, area, e, &t, itens.iter().enumerate().map(|(i, (s, ic))| menu::Item::novo(i + 1, s).simb(ic)).collect());
    if r == 0 { unsafe { let _ = SetForegroundWindow(hw); } } com(|m| m.ocupado = false); r
}

/// 1 bloquear, 2 sair, 3 reiniciar, 4 desligar.
pub fn energizar(n: usize) { if n == 1 { unsafe { let _ = windows::Win32::System::Shutdown::LockWorkStation(); } } else if (2..=4).contains(&n) { let _ = std::process::Command::new(crate::modelo::sistema("shutdown.exe")).args([&["/l"][..], &["/r", "/t", "0"], &["/s", "/t", "0"]][n - 2]).spawn(); } }
fn fazer(hw: HWND, f: Feito) {
    match f {
        Feito::Nada => {}
        Feito::Fechar => fechar(),
        Feito::Abrir(s) => { fechar(); win::abrir(s, vec![]); }
        Feito::Energia => { let n = escolher(hw, &[("Bloquear", "\u{E72E}"), ("Sair da conta", "\u{F3B1}"), ("Reiniciar", "\u{E777}"), ("Desligar", "\u{E7E8}")]); if n == 0 { return; } fechar(); energizar(n) }
        Feito::Opcoes(nome, id) => match escolher(hw, &[("Abrir", "\u{E8A7}"), ("Executar como administrador", "\u{E7EF}"), ("Fixar na barra", "\u{E718}")]) {
            1 => fazer(hw, Feito::Abrir(format!("shell:AppsFolder\\{id}"))), 2 => { fechar(); win::abrir_como_admin(format!("shell:AppsFolder\\{id}")) }
            3 => { fechar(); if !registro::fixar(&nome, "", &id, true, &crate::tema::pasta()) { unsafe { MessageBoxW(None, w!("O Windows não deixou fixar esse app."), w!("Lumaero"), MB_ICONWARNING); } } } _ => {}
        },
    }
}

pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (x, y) = ((l.0 & 0xffff) as i16 as i32, (l.0 >> 16 & 0xffff) as i16 as i32);
    let f = match m {
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => { if com(|m| m.pintar()).is_none() { return DefWindowProcW(hw, m, wp, l); } None }
        WM_TIMER => com(|m| { m.quadro(); Feito::Nada }),
        WM_ACTIVATE if wp.0 & 0xffff == 0 => { if com(|m| m.ocupado) == Some(false) { let _ = PostMessageW(Some(hw), FECHAR, WPARAM(0), LPARAM(0)); } None }
        FECHAR => Some(Feito::Fechar),
        WM_MOUSEMOVE => com(|m| { let a = m.alvo(x, y); if a != m.sobre { m.sobre = a; m.redesenhar() } Feito::Nada }),
        WM_MOUSEWHEEL => com(|m| { let d = (wp.0 >> 16 & 0xffff) as i16 as f32; m.rol_fim = (m.rol_fim - d).clamp(0., m.max_rol()); Feito::Nada }),
        WM_LBUTTONUP => com(|m| match m.alvo(x, y) { Alvo::App(i) => m.abrir(i), Alvo::Lugar(i) => Feito::Abrir(LUGARES[i].1.into()), Alvo::Energia => Feito::Energia, Alvo::Nada => Feito::Nada }),
        WM_RBUTTONUP => com(|m| if let Alvo::App(i) = m.alvo(x, y) { let a = &m.apps[m.vis[i]]; Feito::Opcoes(a.0.clone(), a.1.clone()) } else { Feito::Nada }),
        WM_CHAR => com(|m| { match char::from_u32(wp.0 as u32) { Some('\u{8}') => { m.filtro.pop(); m.buscar() } Some('\u{16}') => { m.filtro.extend(colado(hw).chars().filter(|c| !c.is_control()).take(60)); m.buscar() } Some(c) if !c.is_control() && m.filtro.chars().count() < 60 => { m.filtro.push(c); m.buscar() } _ => {} } Feito::Nada }),
        WM_KEYDOWN => com(|m| match VIRTUAL_KEY(wp.0 as u16) {
            VK_ESCAPE => Feito::Fechar, VK_DOWN => { m.selecionar(1); Feito::Nada } VK_UP => { m.selecionar(-1); Feito::Nada } VK_NEXT => { m.selecionar(12); Feito::Nada } VK_PRIOR => { m.selecionar(-12); Feito::Nada }
            VK_RETURN if m.vis.is_empty() => Feito::Abrir(format!("search-ms:query={}", m.filtro)), VK_RETURN => m.abrir(m.sel), _ => Feito::Nada,
        }),
        _ => return DefWindowProcW(hw, m, wp, l),
    };
    if let Some(f) = f { fazer(hw, f) } LRESULT(0)
}

/// Texto copiado, para Ctrl+V na busca.
fn colado(hw: HWND) -> String {
    use windows::Win32::System::{DataExchange::*, Memory::*};
    unsafe { if OpenClipboard(Some(hw)).is_err() { return String::new(); } let t = GetClipboardData(13).ok().and_then(|h| { let g = HGLOBAL(h.0); let p = GlobalLock(g) as *const u16; if p.is_null() { return None; } let max = GlobalSize(g) / 2; let v: Vec<u16> = (0..max.min(200)).map(|i| *p.add(i)).take_while(|c| *c != 0).collect(); let _ = GlobalUnlock(g); Some(String::from_utf16_lossy(&v)) }); let _ = CloseClipboard(); t.unwrap_or_default() }
}

// ---------- tecla Windows ----------
thread_local! { static SOZINHA: Cell<bool> = const { Cell::new(false) }; static GANCHO: Cell<Option<HHOOK>> = const { Cell::new(None) }; static AVISAR: Cell<isize> = const { Cell::new(0) }; }

/// So repara se a tecla Windows foi apertada sozinha. Nenhuma outra tecla e guardada.
unsafe extern "system" fn gancho(n: i32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let passa = || CallNextHookEx(None, n, wp, l); if n != 0 { return passa(); } let k = &*(l.0 as *const KBDLLHOOKSTRUCT); if k.flags.contains(LLKHF_INJECTED) { return passa(); }
    let win = k.vkCode == VK_LWIN.0 as u32 || k.vkCode == VK_RWIN.0 as u32; let solta = k.flags.contains(LLKHF_UP);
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
    #[test] fn busca_perdoa_acento_e_ordena() { let a: Vec<(String, String)> = ["Configurações", "Gerenciador de Configuração", "Paint", "Reconfigurar"].iter().map(|n| (n.to_string(), String::new())).collect(); assert_eq!(filtrar(&a, "CONFIGURAC"), [0, 1]); assert_eq!(filtrar(&a, "config"), [0, 1, 3]); assert_eq!(filtrar(&a, " ").len(), 4); assert!(filtrar(&a, "zzz").is_empty()); }
}
