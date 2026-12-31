//! Lumaero: barra de tarefas Frutiger Aero para Windows.
#![cfg_attr(not(test), windows_subsystem = "windows")]
mod ajustes;
mod avisos;
mod bandeja;
mod barra;
mod campo;
mod conta;
mod composto;
mod efeito;
mod estilo;
mod flutuante;
mod ilha;
mod grupos;
mod icones;
mod idioma;
mod inicio;
mod instalar;
mod atualizar;
mod launchpad;
mod menu;
mod recentes;
mod registro;
mod tarefas;
mod sons;
mod desenho;
mod diario;
mod modelo;
mod musica;
mod plantas;
mod originais;
mod original;
mod painel; mod pergunta;
mod guardadas;
mod luz;
mod amostra;
mod teclado;
mod previa;
mod desce; mod recado; mod rede;
mod volume;
mod tema;
mod titulos;
mod tocador;
mod troca;
mod vidro;
mod win;

use barra::{Papel, Alvo, Barra, ALT, CENA};
use menu::Item;
use tema::{AoAbrir, AoClicar, AoMinimizar, Estilo};
use modelo::{App, Modelo};
use previa::Previa;
use vidro::Vidro;
use std::{cell::RefCell, path::{Path, PathBuf}, time::{Duration, Instant}};
use tema::{Config, Tema};
use windows::{
    core::{implement, w, Ref, Result, BOOL, PCWSTR, PWSTR},
    Win32::{
        Foundation::*, Graphics::Gdi::*,
        System::{Com::*, LibraryLoader::GetModuleHandleW, Ole::*, SystemInformation::GetLocalTime, SystemServices::MODIFIERKEYS_FLAGS, Threading::CreateMutexW},
        UI::{Accessibility::{SetWinEventHook, HWINEVENTHOOK}, Controls::{Dialogs::*, WM_MOUSELEAVE}, HiDpi::*, Input::KeyboardAndMouse::*, Shell::{DragQueryFileW, HDROP}, WindowsAndMessaging::*},
    },
};

type Imagem = Option<(Vec<u8>, u32, u32)>;
struct Prog { cfg: Config, encaixe: (f32, f32, f32), base: Tema, tema: Tema, espiando: bool, modelo: Modelo, barras: Vec<Barra>, previa: Option<Previa>, iniciar: Imagem, hora: (String, String), ciclo: HWND, telas: Vec<(RECT, i32, f32)>, estado: isize, espera: u32, frente: (isize, [i32; 4], bool), musica: Musica, /// Apps que mandamos abrir e ainda nao tem janela: o alvo, quando, e quem estava na frente.
    lancados: Vec<(String, Instant, isize)> }
/// O que toca, a altura do som e o painel aberto.
#[derive(Default)]
struct Musica { luz: luz::Som, faixa: Option<musica::Faixa>, som: Option<musica::Medidor>, painel: Option<tocador::Painel>, solto: Option<flutuante::Flutuante>, bate: bool, ultimo: Option<Instant>, estante: Vec<std::sync::Arc<ilha::Arquivo>>, conta: ilha::Conta, acabou: Option<u32>, medida: ilha::Medida, volume: Option<ilha::Som>, pc: ilha::Estado, mesa: volume::Mesa, lida: u32, ouvido: volume::Ouvido, /// Ha som saindo do PC sem ser musica; e ha quantas conferidas ele parou.
    soando: bool, quieto: u32 }

/// O que fazer fora do estado do programa, porque o Windows pode chamar a barra de volta no meio.
/// Segundos que a barra espera a vista depois de chamada pela tecla.
const CHAMADA: u64 = 4;
enum Acao { Nada, Inicio(Option<usize>), /// So a caixa de pesquisar, em qualquer tema.
    Buscar(usize), Teclas(Option<u8>), Desktop, Abrir(String, Vec<String>), Admin(String), Ativar(isize), Trazer(isize), Minimizar(isize), Fechar(isize), Bandeja(isize, u32, u32, u32, bool), Tocar(musica::Pedido) }
fn executar(a: Acao) {
    if !matches!(a, Acao::Nada | Acao::Inicio(_) | Acao::Buscar(_)) && inicio::aberto() { inicio::fechar() }
    match a {
        Acao::Nada => {}
        Acao::Inicio(_) | Acao::Buscar(_) => {
            let (i, so_busca) = match a { Acao::Buscar(i) => (Some(i), true), Acao::Inicio(i) => (i, false), _ => (None, false) };
            let d = com(|p| { if p.barras.is_empty() { return None; } inicio::com_ajustes(p.cfg.busca_ajustes); recentes::ligar(p.cfg.recentes); if !p.cfg.inicio && !so_busca { return Some(None); } let i = i.or_else(|| { let mut q = POINT::default(); unsafe { let _ = GetCursorPos(&mut q); } p.barras.iter().position(|b| q.x >= b.monitor.left && q.x < b.monitor.right && q.y >= b.monitor.top && q.y < b.monitor.bottom) }).unwrap_or(0); p.previa = None; if p.barras[i].oculta { p.mostrar_barra(i, true) } let b = &p.barras[i]; b.levantar(); let teto = p.barras.iter().find(|t| t.papel == Papel::Topo && t.monitor == b.monitor).map_or(b.monitor.top, |t| t.base); let q = if so_busca { plantas::busca_de(p.tema.estilo, p.cfg.menu_inicio) } else { p.cfg.menu_inicio }; let dez = q == plantas::MenuIni::Busca10; let (lupa, caixa) = b.lugar_da_busca(); let o = inicio::Origem { na_barra: dez && caixa, x: b.monitor.left + if dez { lupa * b.e } else { (b.m.orbe.x - 6.) * b.e } as i32, topo: b.topo_a_vista(&p.tema), teto, solta: b.papel == Papel::Dock || b.flutua && !b.encher, acima: b.vidros.first().map_or(0, |v| v.hwnd.0 as isize), mon: b.monitor, e: b.e / b.porte, entra: p.cfg.menu_entra, sai: p.cfg.menu_sai, agrupa: if q.no(p.tema.estilo) == plantas::MenuIni::Launchpad { p.cfg.grupos_mac } else { p.cfg.grupos } }; let fixos = recentes::juntar(p.modelo.apps.iter().filter(|a| a.fixo).map(|a| (a.nome.clone(), a.alvo())).collect()); Some(Some((o, q, fixos, p.tema.clone(), b.tipo_iniciar, p.iniciar.clone()))) }).flatten();
            match d { Some(Some((o, q, f, t, i, g))) => inicio::alternar(o, q, f, &t, i, &g), Some(None) => win::tecla_windows(None), None => {} }
        }
        Acao::Teclas(l) => win::tecla_windows(l),
        Acao::Desktop => win::alternar_desktop(),
        Acao::Abrir(p, f) => { sons::tocar(sons::Som::Abrir); win::abrir(p, f); }
        Acao::Admin(p) => win::abrir_como_admin(p),
        Acao::Ativar(j) => efeito::ativar(j), Acao::Trazer(j) => subir(j),
        Acao::Bandeja(d, u, m, v, dir) => bandeja::clicar(d, u, m, v, dir),
        Acao::Tocar(p) => musica::pedir(p),
        Acao::Minimizar(j) => efeito::minimizar(j),
        Acao::Fechar(j) => win::fechar(win::h(j)),
    }
}

thread_local! { static PROG: RefCell<Option<Prog>> = const { RefCell::new(None) }; }
fn com<R>(f: impl FnOnce(&mut Prog) -> R) -> Option<R> { PROG.with(|p| p.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f))) }

fn agora() -> (String, String) { let t = unsafe { GetLocalTime() }; (format!("{:02}:{:02}", t.wHour, t.wMinute), win::data_curta()) }
/// Como na barra de menus do Mac: "seg. 28 de dez.  12:00".
fn agora_mac() -> (String, String) { let t = unsafe { GetLocalTime() }; let (d, m) = (["dom.", "seg.", "ter.", "qua.", "qui.", "sex.", "sáb."], ["jan.", "fev.", "mar.", "abr.", "mai.", "jun.", "jul.", "ago.", "set.", "out.", "nov.", "dez."]); (String::new(), idioma::f("{} {} de {}  {}", &[&idioma::t(d[t.wDayOfWeek as usize % 7]), &t.wDay, &idioma::t(m[(t.wMonth as usize + 11) % 12]), &format!("{:02}:{:02}", t.wHour, t.wMinute)])) }
fn pasta_guardadas() -> PathBuf { tema::pasta().join("predefinicoes") }
fn arq_icone() -> PathBuf { tema::pasta().join("icone-iniciar.img") }
fn arq_topo() -> PathBuf { tema::pasta().join("icone-topo.img") }
/// A imagem da pessoa para o canto da barra de cima, se ela escolheu uma.
fn imagem_de_cima(c: &Config) -> Option<(Vec<u8>, u32, u32)> { (c.icone_topo == Some(icones::Icone::Imagem)).then(|| win::imagem(&arq_topo()).ok()).flatten() }

fn janela(classe: PCWSTR, ex: WINDOW_EX_STYLE, dono: Option<HWND>) -> Result<HWND> {
    unsafe { CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | ex, classe, w!("Lumaero"), WS_POPUP, 0, 0, 1, 1, dono, None, Some(GetModuleHandleW(None)?.into()), None) }
}

fn monitores() -> Vec<(RECT, i32, f32)> {
    unsafe extern "system" fn cada(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() }; let (mut x, mut y) = (96, 96); let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        if GetMonitorInfoW(m, &mut i).as_bool() { (*(l.0 as *mut Vec<(RECT, i32, f32)>)).push((i.rcMonitor, i.rcWork.bottom, x as f32 / 96.)) } TRUE
    }
    let mut v: Vec<(RECT, i32, f32)> = vec![]; unsafe { let _ = EnumDisplayMonitors(None, None, Some(cada), LPARAM(&mut v as *mut _ as isize)); } v
}

impl Prog {
    fn novo(ciclo: HWND) -> Prog {
        let cfg = Config::ler(); idioma::usar(cfg.idioma); sons::ligar(false, Estilo::Win7, 0); let ts = Tema::todos(); let tema = ts.iter().find(|t| t.nome == cfg.tema).unwrap_or(&ts[0]).clone(); let base = tema; let mut cfg = cfg; if base.medido() && cfg.guardado.is_none() { cfg.trocar_tema(&base); cfg.salvar() } vidro::VIVO.store(cfg.vidro_vivo, std::sync::atomic::Ordering::Relaxed); let tema = base.ajustado(&cfg);
        let mut p = Prog { cfg, encaixe: (0., 0., 0.), base, tema, espiando: false, modelo: Modelo::novo(), barras: vec![], previa: None, iniciar: win::imagem(&arq_icone()).ok(), hora: agora(), ciclo, telas: vec![], estado: win::estado_da_barra(), espera: 0, frente: Default::default(), musica: Default::default(), lancados: vec![] }; p.modelo.atualizar(&p.hora.0); p
    }
    /// Fecha as nossas janelas e devolve a barra do Windows.
    fn desligar(&mut self) { sons::ligar(false, self.base.estilo, 0); musica::ligar(false, self.ciclo); troca::desligar(); self.desmontar(); self.acordar_pc(false); titulos::ligar(false, &self.tema); inicio::tecla(false, self.ciclo); original::soltar(); efeito::animar_janelas(false); avisos::desligar(); bandeja::desligar(); self.modelo.atualizar_bandeja(); win::devolver_barra_do_windows(self.estado) }
    /// Monitores e onde fica a base da barra em cada um.
    fn medir_telas(&self) -> Vec<(RECT, i32, f32)> { let k = self.cfg.escala() * self.tema.estilo.porte(); monitores().into_iter().map(|(m, util, e)| (m, if self.cfg.substituir { m.bottom } else { util }, e * k)).collect() }
    fn desmontar(&mut self) {
        self.previa = None; self.musica.painel = None; self.musica.solto = None; self.musica.volume = None; self.parar_espiada();
        for b in self.barras.drain(..) { unsafe { if let Some(i) = &b.ilha { let _ = RevokeDragDrop(i.hwnd); } for l in &b.lados { win::liberar(*l); let _ = DestroyWindow(*l); } win::liberar(b.hwnd); let _ = RevokeDragDrop(b.hwnd); for j in b.tocador.iter().map(|t| t.hwnd).chain(b.ilha.iter().map(|i| i.hwnd)).chain([b.hwnd, b.pulso, b.cena]).filter(|j| !j.is_invalid()) { let _ = DestroyWindow(j); } } }
    }
    fn montar(&mut self) {
        efeito::animar_janelas(self.cfg.anima_janelas); self.desmontar(); if self.cfg.substituir { bandeja::ligar(self.ciclo); if let Some(b) = bandeja::janela() { avisos::ligar(b, self.ciclo) } win::esconder_barra_do_windows(); original::cuidar() } else { original::soltar(); avisos::desligar(); bandeja::desligar(); win::devolver_barra_do_windows(self.estado) } self.modelo.banda_toda = self.cfg.bandeja_toda; self.modelo.atualizar_bandeja();
        self.telas = self.medir_telas(); inicio::tecla(self.cfg.inicio, self.ciclo); troca::ligar(self.cfg.troca, self.ciclo);
        let enc = self.cfg.folga(self.tema.estilo); self.encaixe = enc;
        // o jogo mudou a resolucao: a barra nova ja nasce escondida, sem piscar na frente dele
        let cheias = win::telas_cheias(&self.telas.iter().map(|t| t.0).collect::<Vec<_>>(), true); let ocupada = |m: &RECT| self.telas.iter().zip(&cheias).any(|(t, c)| *c && t.0 == *m); let ocupadas: Vec<RECT> = self.telas.iter().map(|t| t.0).filter(ocupada).collect();
        for (m, base, e) in self.telas.clone() {
            let base = if self.cfg.substituir { base - (enc.0 * e).round() as i32 } else { base };
            let r = (|| -> Result<Barra> {
                let (re, r) = (self.tema.receita(), self.tema.estilo.redondo()); let v0 = Vidro::novo(None, true, r, re)?; let v1 = Vidro::novo(Some(v0.hwnd), true, r, re)?; let ce = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT | WS_EX_LAYERED, Some(v1.hwnd))?; let pu = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT | WS_EX_LAYERED, Some(ce))?; let hw = janela(w!("LumaeroBarra"), WS_EX_LAYERED, Some(pu))?;
                let mut b = Barra::nova(hw, vec![v0, v1], m, base, e)?; (b.cena, b.pulso) = (ce, pu); if self.tema.estilo != Estilo::Mac { b.tocador = self.novo_tocador(hw, e) } for j in [hw, ce, pu] { win::fora_da_espiada(j) } b.porte = self.cfg.porte(&self.tema); if self.tema.estilo == Estilo::Mac { b.papel = Papel::Dock; b.lixeira() } else if self.cfg.com_ilha(self.tema.estilo) { b.ilha = self.nova_ilha(hw, e / b.porte, m); if let Some(i) = &mut b.ilha { i.recolher(win::no_alto(&m)) } } b.rente = self.cfg.rente; b.flutua = self.cfg.substituir && self.cfg.encaixe == tema::Encaixe::Cheia && self.tema.estilo != Estilo::Mac; b.icone_iniciar(&self.iniciar); b.tipo_iniciar = self.cfg.icone(self.iniciar.is_some(), self.tema.estilo); b.aplicar_tema(&self.tema);
                let alvo: IDropTarget = Solto(hw).into(); unsafe { RegisterDragDrop(hw, &alvo)?; } if self.cfg.substituir && enc.1 > 0. {
                    win::reservar(hw, RECT { top: m.bottom - (enc.1 * e) as i32, ..m }); let f = (enc.2 * e) as i32;
                    if f > 0 { for (q, r) in [(windows::Win32::UI::Shell::ABE_LEFT, RECT { right: m.left + f, ..m }), (windows::Win32::UI::Shell::ABE_TOP, RECT { bottom: m.top + f, ..m }), (windows::Win32::UI::Shell::ABE_RIGHT, RECT { left: m.right - f, ..m })] { let l = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT, None)?; win::reservar_em(l, r, q); b.lados.push(l) } }
                } Ok(b)
            })();
            if let Ok(mut b) = r { if b.flutua && !self.cfg.esconder { b.encher = win::encosta(&b.monitor, m.bottom - (enc.1 * e) as i32); b.acordar() } if ocupadas.contains(&m) { b.tela = true; b.esconder(true) } else { b.pintar(&self.modelo, &self.tema, &self.cfg, &self.hora, false, false); unsafe { let _ = ShowWindow(b.hwnd, SW_SHOWNOACTIVATE); } } self.barras.push(b) }
        }
        // depois dos docks, para quem procura a barra de um monitor achar o dock primeiro
        if self.tema.estilo == Estilo::Mac { for (m, _, e) in self.telas.clone() { if let Ok(mut b) = self.barra_de_menus(m, e / self.tema.estilo.porte() * 0.875) { if ocupadas.contains(&m) { b.tela = true; b.esconder(true) } else { let mac = agora_mac(); b.pintar(&self.modelo, &self.tema, &self.cfg, &mac, false, false); unsafe { let _ = ShowWindow(b.hwnd, SW_SHOWNOACTIVATE); } } self.barras.push(b) } } }
        self.ouvir_pc(); musica::ligar(self.cfg.escuta(self.tema.estilo), self.ciclo); self.musica_mudou(); self.aquecer();
    }
    fn nova_ilha(&self, dono: HWND, e: f32, m: RECT) -> Option<ilha::Ilha> {
        let h = janela(w!("LumaeroIlha"), WS_EX_LAYERED, Some(dono)).ok()?; win::fora_da_espiada(h); let mut i = ilha::Ilha::nova(h, e, m).ok()?; (i.solta, i.guarda, i.cores) = (self.cfg.ilha_solta, self.cfg.ilha_guarda, self.cfg.ilha_cores); i.por_arquivos(&self.musica.estante); i.contar(self.musica.conta);
        if i.guarda { let a: IDropTarget = Recebe(h).into(); let _ = unsafe { RegisterDragDrop(h, &a) }; } Some(i)
    }
    /// A barra de menus do Mac: maca, nome do app da frente, icones de segundo plano e relogio.
    fn barra_de_menus(&self, m: RECT, e: f32) -> Result<Barra> {
        let v = Vidro::novo(None, true, false, self.tema.receita())?; let hw = janela(w!("LumaeroBarra"), WS_EX_LAYERED, Some(v.hwnd))?; let alt = (ALT * e).round() as i32;
        let mut b = Barra::nova(hw, vec![v], m, m.top + alt, e)?; b.papel = Papel::Topo; if self.cfg.ilha { b.ilha = self.nova_ilha(hw, e / 0.875, m) } if b.ilha.is_none() { b.tocador = self.novo_tocador(hw, e) } let im = imagem_de_cima(&self.cfg); b.icone_iniciar(&im); b.tipo_iniciar = self.cfg.icone_de_cima(im.is_some()); win::fora_da_espiada(hw); b.aplicar_tema(&self.tema); if self.cfg.substituir { win::reservar_em(hw, RECT { bottom: m.top + alt, ..m }, windows::Win32::UI::Shell::ABE_TOP) } Ok(b)
    }
    fn i(&self, hw: HWND) -> Option<usize> { self.barras.iter().position(|b| b.hwnd == hw) }
    fn pintar(&mut self, i: usize) { self.barras[i].pc = self.do_pc(); self.pintar_parte(i, false) }
    fn novo_tocador(&self, dono: HWND, e: f32) -> Option<tocador::Tocador> { let h = janela(w!("LumaeroMusica"), WS_EX_LAYERED, Some(dono)).ok()?; win::fora_da_espiada(h); tocador::Tocador::novo(h, e).ok() }
    fn pintar_parte(&mut self, i: usize, parte: bool) { let pv = self.previa.is_some(); let mac; let h = if self.barras[i].papel == Papel::Topo { mac = agora_mac(); &mac } else { &self.hora }; self.barras[i].pintar(&self.modelo, &self.tema, &self.cfg, h, pv, parte); self.barras[i].por_tocador(self.musica.faixa.as_ref().filter(|_| self.cfg.player(self.tema.estilo)), self.musica.som.as_ref(), &self.tema, !parte) }
    fn fechar_previa(&mut self) { if let Some(v) = &mut self.previa { v.fechar() } }
    fn mudou(&mut self) { self.cfg.salvar(); self.refazer(); self.aquecer(); if !self.barras.is_empty() && (self.encaixe != self.cfg.folga(self.tema.estilo) || (self.barras[0].papel == Papel::Dock) != (self.tema.estilo == Estilo::Mac)) { self.montar() } if !self.barras.is_empty() { titulos::ligar(self.cfg.titulos, &self.tema) } musica::ligar(self.cfg.escuta(self.tema.estilo), self.ciclo); self.musica_mudou() }
    /// Muda a cor do vidro deste tema do 7, partindo da que ele tem agora.
    fn pintar7(&mut self, f: impl FnOnce(&mut tema::Aero)) { let q = self.cfg.aero.entry(self.base.nome.clone()).or_insert_with(|| tema::Aero::de(self.base.cor7())); f(q); if q.ligada { self.cfg.transparencia = None } }
    fn refazer(&mut self) { sons::ligar(self.cfg.sons, self.base.estilo, self.cfg.sons_forca); vidro::VIVO.store(self.cfg.vidro_vivo, std::sync::atomic::Ordering::Relaxed); self.tema = self.base.ajustado(&self.cfg); let ic = self.cfg.icone(self.iniciar.is_some(), self.tema.estilo); let cima = self.cfg.icone_de_cima(self.barras.iter().any(|b| b.papel == Papel::Topo && b.tem_imagem())); for i in 0..self.barras.len() { self.barras[i].tipo_iniciar = if self.barras[i].papel == Papel::Topo { cima } else { ic }; if self.barras[i].papel != Papel::Topo { self.barras[i].porte = self.cfg.porte(&self.tema) } self.barras[i].aplicar_tema(&self.tema); let some = self.barras[i].tela; if let Some(q) = &mut self.barras[i].ilha { q.cores = self.cfg.ilha_cores; if !some { q.acordar() } } self.pintar(i) } }
    /// Alt+Tab: junta as janelas abertas com o nome e o icone que a barra ja conhece.
    fn trocar_janela(&mut self, volta: bool, real: bool) {
        self.previa = None; self.parar_espiada(); let f = self.cfg.troca_formato.no(self.tema.estilo);
        let itens = troca::em_ordem().into_iter().map(|j| { let a = self.modelo.apps.iter().find(|a| a.janelas.contains(&j)); let nome = a.map_or_else(|| win::titulo(win::h(j)), |a| a.nome.clone()); let grande = a.and_then(|a| [if a.aumid.is_empty() { String::new() } else { format!("shell:AppsFolder\\{}", a.aumid) }, a.exe.clone()].iter().filter(|s| !s.is_empty()).find_map(|s| inicio::figura_de(s, 96)));
            let (icone, lado) = match (grande, a) { (Some(g), _) => (g.to_vec(), 96), (_, Some(a)) => (a.g.clone(), modelo::GRD as u32), _ => (vec![0; 4], 1) }; troca::Item { j, nome, icone, lado } }).collect();
        let r = win::lugar_real(unsafe { GetForegroundWindow() }).filter(|r| r.right > r.left).unwrap_or_default(); let r = if f == tema::Formato::Roda { troca::no_cursor() } else { r }; let mon = win::monitor_de(&r).0; let e = self.barras.iter().find(|b| b.monitor == mon).map_or(1., |b| b.e / self.tema.estilo.porte() / self.cfg.escala()); troca::comecar(itens, volta, real, f, self.cfg.troca_entra, self.tema.clone(), mon, e)
    }
    fn dados(&self) -> ajustes::Dados { ajustes::Dados { cfg: self.cfg.clone(), tema: self.tema.clone(), temas: Tema::todos(), icone: self.cfg.icone(self.iniciar.is_some(), self.tema.estilo), guardadas: guardadas::todas(&pasta_guardadas(), &self.cfg, &arq_icone()), antes: guardadas::uma(&pasta_guardadas(), guardadas::ANTES).is_some(), renomeia: None, obra: None, dela: Tema::dela().into_iter().map(|t| t.1.nome).collect() } }
    fn parar_espiada(&mut self) { if std::mem::take(&mut self.espiando) { win::espiar_desktop(false, HWND::default()); } }

    /// A barra solta encosta quando uma janela chega nela. `sempre` = confere mesmo se a janela da frente nao mudou.
    fn encostar(&mut self, sempre: bool) {
        let solta = !self.cfg.esconder && self.barras.iter().any(|b| b.flutua); if !solta && !self.barras.iter().any(|b| b.papel == Papel::Normal && b.ilha.is_some()) { return; } let f = win::marca_da_frente(); if !sempre && f == self.frente { return; } self.frente = f;
        for b in self.barras.iter_mut().filter(|b| b.papel == Papel::Normal && !b.tela) { let m = b.monitor; if let Some(i) = &mut b.ilha { i.recolher(win::no_alto(&m)) } }
        if solta { for b in &mut self.barras { let q = win::encosta(&b.monitor, b.base - (ALT * b.e) as i32); if q != b.encher { b.encher = q; b.acordar() } } }
    }
    /// Barras na frente das janelas. O Launchpad cobre a barra de menus e fica atras do dock.
    fn levantar(&self) { for b in self.barras.iter().filter(|b| !b.oculta && !(b.papel == Papel::Topo && inicio::cobre(&b.monitor))) { match b.cede { Some(w) => b.ficar_atras(w), None => b.levantar() } } }
    /// Tira o que outros programas puseram embaixo da barra de menus do Mac. O que nao aceita descer fica na frente dela, inteiro.
    fn limpar_o_topo(&mut self) {
        let l: Vec<(usize, RECT, i32, i32)> = self.barras.iter().enumerate().filter(|(_, b)| b.papel == Papel::Topo && (!b.oculta || win::sob_o_topo(&b.monitor, b.base))).map(|(i, b)| (i, b.monitor, b.base, win::monitor_de(&b.monitor).1.bottom)).collect(); if l.is_empty() { return; } let v = desce::passo(&l.iter().map(|(_, m, b, c)| (*m, *b, *c)).collect::<Vec<_>>());
        for ((i, ..), w) in l.into_iter().zip(v) { let b = &mut self.barras[i]; if b.cede != w { b.cede = w; match w { Some(w) => b.ficar_atras(w), None => b.levantar() } } }
    }
    /// A janela mais baixa entre as das barras.
    fn chao_das_barras(&self) -> isize {
        let nossas: Vec<isize> = self.barras.iter().filter(|b| !b.oculta).flat_map(|b| b.janelas()).map(|h| h.0 as isize).collect(); let mut ultima = 0; let mut j = unsafe { GetTopWindow(None) }; let mut n = 0;
        while let Ok(h) = j { if nossas.contains(&(h.0 as isize)) { ultima = h.0 as isize; n += 1; if n == nossas.len() { break } } j = unsafe { GetWindow(h, GW_HWNDNEXT) } } ultima
    }
    /// Deixa prontos os icones do menu escolhido, no tamanho de cada tela.
    fn aquecer(&self) { if !self.cfg.inicio || self.barras.is_empty() { return; } inicio::aquecer(self.cfg.menu_inicio.no(self.tema.estilo), self.barras.iter().filter(|b| b.papel != Papel::Topo).map(|b| b.e / b.porte).collect(), self.modelo.apps.iter().filter(|a| a.fixo).map(|a| a.alvo()).collect()) }
    // ---------- musica ----------
    /// Chegou outra faixa, ou ela parou, voltou ou sumiu.
    /// Cria, mostra ou esconde o player flutuante, conforme os ajustes, a musica e a tela cheia no monitor dele.
    fn arrumar_solto(&mut self) {
        if !self.cfg.flutua || self.barras.is_empty() { self.musica.solto = None; return; } let Some(f) = self.musica.faixa.clone() else { if let Some(s) = &mut self.musica.solto { s.esconder() } return }; let d = self.cfg.flutua_forma.no(self.tema.estilo); let mon = self.cfg.flutua_em.map_or(self.telas[0].0, |q| win::monitor_de(&RECT { left: q[0], top: q[1], right: q[0] + 80, bottom: q[1] + 60 }).0); let e = self.telas.iter().find(|t| t.0 == mon).unwrap_or(&self.telas[0]).2 / self.cfg.escala() / self.tema.estilo.porte() * self.cfg.flutua_escala();
        if self.musica.solto.as_ref().is_none_or(|s| s.d != d || (s.e - e).abs() > 0.01) { self.musica.solto = None; self.musica.solto = janela(w!("LumaeroFlutua"), WS_EX_LAYERED, None).and_then(|h| flutuante::Flutuante::novo(h, d, e, self.cfg.flutua_em, mon)).ok(); if let Some(s) = &self.musica.solto { s.camada(self.cfg.flutua_frente) } }
        if let Some(s) = &mut self.musica.solto { let m = s.monitor(); if self.barras.iter().any(|b| b.tela && b.monitor == m) { s.esconder() } else { s.pintar(&f, self.musica.som.as_ref(), &self.tema); self.bater() } }
    }
    // ---------- ilha ----------
    fn com_ilha(&self) -> bool { self.barras.iter().any(|b| b.ilha.is_some()) }
    /// Volume e bateria, para a ilha. So escuta com ela na tela.
    fn ouvir_pc(&mut self) {
        if !self.com_ilha() { self.acordar_pc(false) } self.musica.pc.rede = win::rede(); if self.musica.volume.as_ref().is_none_or(ilha::Som::velho) { self.musica.volume = ilha::Som::novo(self.ciclo).ok(); if let Some(v) = &self.musica.volume { (self.musica.pc.volume, self.musica.pc.mudo) = v.ler() } }
        let (antes, bat) = (self.musica.pc.bateria, ilha::bateria()); self.musica.pc.bateria = bat; self.contar_pc(ilha::avisa_bateria(antes, bat).then_some(ilha::Aviso::Bateria))
    }
    fn acordar_pc(&mut self, sim: bool) { if self.musica.pc.acordado != sim { self.musica.pc.acordado = sim; ilha::acordado(sim); self.contar_pc(None) } }
    fn volume_mudou(&mut self, v: f32, mudo: bool) { let pc = &mut self.musica.pc; if (pc.volume - v).abs() < 0.0005 && pc.mudo == mudo { return; } (pc.volume, pc.mudo) = (v, mudo); self.contar_pc(Some(ilha::Aviso::Volume)) }
    /// O que pediram no painel da ilha.
    fn mandar(&mut self, i: isize, m: ilha::Mando) {
        use ilha::Mando::*; let d = |n: u32| Duration::from_secs(n as u64); let c = &mut self.musica.conta;
        if let Canal(n, _) | CalarCanal(n) = m { let q = self.barras.iter().filter_map(|b| b.ilha.as_ref()).find(|q| q.hwnd.0 as isize == i).and_then(|q| q.nome_do_canal(n)); if let Some(q) = q { if let Canal(_, k) = m { self.musica.mesa.por(&q, k) } else { self.musica.mesa.calar(&q) } self.mostrar_canais() } return; }
        match m { Canal(..) | CalarCanal(_) => {} Acordado => { let q = !self.musica.pc.acordado; return self.acordar_pc(q); } Volume(k) => { if let Some(v) = &self.musica.volume { v.por(k) } } Mudo => { if let Some(v) = &self.musica.volume { v.calar() } } Virar => { if let Some(q) = self.barras.iter_mut().filter_map(|b| b.ilha.as_mut()).find(|q| q.hwnd.0 as isize == i) { q.virar() } }
            Contar(n) => { *c = Some((Instant::now() + d(n * 60), n * 60)); self.musica.acabou = None } Mais => if let Some((f, t)) = c { *f += d(300); *t += 300 }, Parar => *c = None }
        let c = self.musica.conta; for q in self.barras.iter_mut().filter_map(|b| b.ilha.as_mut()) { q.contar(c) }
    }
    fn mostrar_canais(&mut self) { let l = self.musica.mesa.canais(); for q in self.barras.iter_mut().filter_map(|b| b.ilha.as_mut()) { q.por_canais(l.clone()) } }
    /// So com a ilha aberta: procura os programas com som a cada 3 segundos e le a altura de cada um.
    fn cuidar_da_mesa(&mut self) { if self.barras.iter().filter_map(|b| b.ilha.as_ref()).any(|i| i.a_vista()) { let m = &mut self.musica; if m.lida % 6 == 0 { m.mesa.procurar() } else { m.mesa.medir() } m.lida += 1; self.mostrar_canais() } else { self.musica.lida = 0 } }
    /// A luz tambem acende com voz, video e jogo. Aqui so se le a altura; a escuta comeca quando ha som.
    fn ouvir_som(&mut self) {
        let quer = self.cfg.luz_tudo && self.cfg.acende(self.tema.estilo) != tema::Luz::Nada && self.barras.iter().any(|b| !b.oculta) && !self.musica.faixa.as_ref().is_some_and(|f| f.tocando); let m = &mut self.musica; if !quer { (m.soando, m.quieto) = (false, 0); return; }
        if m.ouvido.altura() > 0.003 { m.quieto = 0; m.soando = true } else { m.quieto += 1; if m.quieto > 4 { m.soando = false } } if m.soando { self.bater() }
    }
    /// Meio segundo do timer. O fim toca um som; com tudo em tela cheia, o aviso espera a ilha voltar.
    fn contagem(&mut self) {
        if let Some((f, t)) = self.musica.conta { if Instant::now() >= f { self.musica.conta = None; self.musica.acabou = Some(t / 60); unsafe { use windows::Win32::Media::Audio::*; let _ = PlaySoundW(w!("SystemExclamation"), None, SND_ALIAS | SND_ASYNC | SND_NODEFAULT); } } }
        if self.barras.iter().filter_map(|b| b.ilha.as_ref()).any(|i| i.medindo()) { self.musica.medida.medir() } let (c, m) = (self.musica.conta, &self.musica); let mut viu = false; for q in self.barras.iter_mut().filter(|b| !b.tela).filter_map(|b| b.ilha.as_mut()) { q.contar(c); if let Some(n) = m.acabou { q.avisar(ilha::Aviso::Fim(n), None); viu = true } else { q.relogio(m.medida.uso, m.faixa.as_ref(), m.som.as_ref(), &self.tema) } } if viu { self.musica.acabou = None }
    }
    fn contar_pc(&mut self, a: Option<ilha::Aviso>) { let (pc, a) = (self.musica.pc, a.filter(|_| self.cfg.ilha_avisos)); for b in self.barras.iter_mut().filter(|b| !b.tela) { if let Some(i) = &mut b.ilha { let mudou = i.estado != pc; i.estado = pc; if let Some(a) = &a { i.avisar(a.clone(), None) } else if mudou { i.acordar() } } } for i in 0..self.barras.len() { if self.barras[i].pc != self.do_pc() && !self.barras[i].oculta { self.pintar(i) } } }
    fn do_pc(&self) -> (f32, bool, u8, Option<(u8, bool)>) { let q = &self.musica.pc; ((q.volume * 100.).round() / 100., q.mudo, q.rede, q.bateria) }
    fn musica_mudou(&mut self) {
        let f = if self.cfg.ouve(self.tema.estilo) { musica::faixa() } else { None }; let tinha = self.musica.faixa.is_some(); let tem = f.is_some(); self.musica.faixa = f; if !tem { if let Some(p) = &mut self.musica.painel { p.fechar() } } self.vestir_painel();
        for i in 0..self.barras.len() { let ve = tem && self.cfg.player(self.tema.estilo); let mudou = self.barras[i].tem_musica != ve; self.barras[i].tem_musica = ve; if tem != tinha || mudou { self.pintar(i); self.barras[i].acordar() } else { self.barras[i].por_tocador(self.musica.faixa.as_ref().filter(|_| self.cfg.player(self.tema.estilo)), self.musica.som.as_ref(), &self.tema, true) } if !self.barras[i].tela { if let Some(q) = &mut self.barras[i].ilha { q.musica(self.musica.faixa.as_ref()) } } } if tem { self.bater() } self.arrumar_solto()
    }
    fn bater(&mut self) { if !self.musica.bate && !self.barras.is_empty() { self.musica.bate = true; self.musica.ultimo = None; { win::relogio(self.ciclo, 5, 33); } } }
    /// Um quadro do player: ondas, batida e realces. Parado, o relogio dele desliga.
    fn batida(&mut self) {
        let dt = self.musica.ultimo.map_or(0.033, |u| u.elapsed().as_secs_f32()).min(0.1); self.musica.ultimo = Some(Instant::now()); let m = &mut self.musica; let toca = m.soando || m.faixa.as_ref().is_some_and(|f| f.tocando); let ve = self.barras.iter().any(|b| !b.oculta) || m.solto.as_ref().is_some_and(|s| s.visivel());
        let mut vivo = false; if toca && ve { let s = m.som.get_or_insert_with(musica::Medidor::novo); s.quer = self.cfg.acende(self.tema.estilo) != tema::Luz::Nada; s.ler(dt); vivo = true } else if let Some(s) = &mut m.som { vivo = s.calar(dt) } let luz = self.cfg.acende(self.tema.estilo); let nada = [0.; musica::BANDAS]; m.luz.andar(m.som.as_ref().filter(|_| luz != tema::Luz::Nada).map_or(&nada, |s| &s.bandas), m.som.as_ref().filter(|_| luz != tema::Luz::Nada).map_or(0., |s| s.batida), dt); vivo |= m.luz.vivo(); let quadro = luz::Quadro { luz, som: &m.luz, forca: self.cfg.luz_forca, cores: luz::cores(self.cfg.luz_cor, m.faixa.as_ref().and_then(|f| f.capa.as_ref()).map(|c| c.cor), &self.tema) };
        let tocando = vivo; let anda: Vec<bool> = self.barras.iter_mut().map(|b| b.tocador.as_mut().is_some_and(|t| t.passo(dt))).collect();
        for i in 0..self.barras.len() { let q = anda[i]; let (antes, resto) = self.barras.split_at_mut(i); let b = &mut resto[0]; if tocando || q { if let Some(f) = &m.faixa { if !(tocando && antes.iter().any(|o| b.copiar_tocador(o, &self.tema))) { b.repintar_tocador(f, m.som.as_ref(), &self.tema) } } } if vivo && !b.tela { if let Some(i) = &mut b.ilha { i.onda(m.faixa.as_ref(), m.som.as_ref(), &self.tema) } } b.iluminar(&quadro, &self.tema); vivo |= q }
        if let (Some(s), Some(f)) = (m.solto.as_mut().filter(|s| s.visivel()), &m.faixa) { vivo |= s.passo(dt, f, m.som.as_ref(), &self.tema, self.cfg.flutua_apaga) }
        if !vivo && !(toca && ve) { m.bate = false; m.som = None; m.luz = Default::default(); let q = luz::Quadro { luz: tema::Luz::Nada, som: &m.luz, forca: 0, cores: [self.tema.luz; 3] }; for b in &mut self.barras { b.iluminar(&q, &self.tema) } win::parar(self.ciclo, 5); }
    }
    fn app_da_musica(&self) -> Option<usize> { let f = &self.musica.faixa.as_ref()?.fonte; self.modelo.apps.iter().position(|a| musica::e_de(f, &a.exe, &a.aumid)) }
    fn vestir_painel(&mut self) { let a = self.app_da_musica(); let Some(f) = self.musica.faixa.as_ref() else { return }; let a = a.map(|i| &self.modelo.apps[i]); if let Some(p) = &mut self.musica.painel { p.fonte(&f.fonte, a.map_or_else(|| musica::nome_da_fonte(&f.fonte), |a| a.nome.clone()), a.map(|a| &a.m[..]), modelo::MED as u32); p.sujar() } }
    fn abrir_painel(&mut self, i: usize) {
        if let Some(p) = &mut self.musica.painel { return p.fechar(); } let acima = self.chao_das_barras(); let b = &self.barras[i]; let Some(q) = &b.tocador else { return }; let (org, e, mon, desce) = (q.lugar(), b.e / b.porte, b.monitor, b.papel == Papel::Topo); self.previa = None;
        self.musica.painel = Vidro::novo(None, true, self.tema.raio_painel() > 0., self.tema.receita_painel()).and_then(|v| Ok((janela(w!("LumaeroPainel"), WINDOW_EX_STYLE(0), Some(v.hwnd))?, v))).and_then(|(hwnd, vidro)| { win::cantos(hwnd, self.tema.raio_painel() > 0.); tocador::Painel::novo(previa::Casa { hwnd, vidro }, org, mon, e, desce, acima) }).ok(); self.vestir_painel()
    }
    /// O que cada botao do player faz. `p` e o ponto da linha do tempo.
    fn tocar(&mut self, b: tocador::Botao, i: Option<usize>, p: f32) -> Acao {
        use musica::Pedido::*; use tocador::Botao; let Some(f) = &self.musica.faixa else { return Acao::Nada };
        match b { Botao::Volta if f.volta => Acao::Tocar(Anterior), Botao::Pula if f.pula => Acao::Tocar(Proxima), Botao::Toca => Acao::Tocar(Tocar), Botao::Regua if f.busca => { let s = p * f.dura; if let Some(f) = &mut self.musica.faixa { f.ir(s) } Acao::Tocar(Ir(s)) }
            Botao::Fonte if f.fontes.len() > 1 => { let k = f.fontes.iter().position(|x| *x == f.fonte).map_or(0, |k| (k + 1) % f.fontes.len()); Acao::Tocar(Fonte(f.fontes[k].clone())) }
            Botao::Abrir => if let Some(i) = i { self.abrir_painel(i); Acao::Nada } else { if let Some(p) = &mut self.musica.painel { p.fechar() } self.ir_para_a_fonte() }, _ => Acao::Nada }
    }
    /// Traz a janela de quem esta tocando, ou abre o programa.
    fn ir_para_a_fonte(&self) -> Acao { let Some(f) = &self.musica.faixa else { return Acao::Nada }; match self.app_da_musica().map(|i| &self.modelo.apps[i]) { Some(a) => a.janelas.first().map_or_else(|| Acao::Abrir(a.alvo(), vec![]), |j| Acao::Trazer(*j)), None => Acao::Abrir(format!("shell:AppsFolder\\{}", f.fonte), vec![]) } }
    fn chamou(&mut self, j: isize) { if !self.modelo.chamar(j) { return; } if self.cfg.ilha_avisos { if let Some(a) = self.modelo.apps.iter().find(|a| a.janelas.contains(&j)) { for b in self.barras.iter_mut().filter(|b| !b.tela) { if let Some(i) = &mut b.ilha { i.avisar(ilha::Aviso::App { nome: a.nome.clone(), janela: j }, Some((&a.g, modelo::GRD as u32))) } } } } self.meio_segundo(); for b in &mut self.barras { b.acordar() } }
    fn meio_segundo(&mut self) {
        if self.cfg.esconder && self.cfg.fica_no_desktop { for b in self.barras.iter_mut().filter(|b| b.papel != Papel::Topo) { b.vazia = win::vazio(&b.monitor) } }
        (self.modelo.com_nome, self.modelo.com_avisos) = (self.cfg.etiquetas, self.cfg.avisos); self.encostar(true); vidro::conferir();
        if self.cfg.substituir { win::esconder_barra_do_windows(); bandeja::cuidar() } // o Windows tenta mostrar de novo
        self.contagem(); self.cuidar_da_mesa(); self.ouvir_som(); self.espera += 1; if self.espera % 10 == 1 { self.ouvir_pc(); if self.cfg.substituir { original::cuidar() } } if self.cfg.substituir && self.espera % 4 == 0 { self.garantir_espaco() } if self.espera % 40 == 0 { for b in self.barras.iter_mut().filter(|b| b.papel == Papel::Dock) { b.lixeira() } } // cheia ou vazia
        let antes = self.modelo.ativa; self.hora = agora(); let m = self.modelo.atualizar(&self.hora.0); self.chegaram(); efeito::lembrar(&self.modelo.apps.iter().flat_map(|a| a.janelas.iter().copied()).collect::<Vec<_>>()); if self.modelo.ativa != antes { self.levantar() } let desliza = self.modelo.deslizando();
        self.conferir_telas(true); if m { for i in 0..self.barras.len() { if desliza { self.barras[i].acordar() } self.pintar(i) } }
    }
    /// Some na frente de jogos e videos em tela cheia e volta na hora em que eles saem.
    fn conferir_telas(&mut self, sempre: bool) { let m: Vec<RECT> = self.barras.iter().map(|b| b.monitor).collect(); let mut mudou = false; for (i, cheia) in win::telas_cheias(&m, sempre).into_iter().enumerate() {
            let b = &mut self.barras[i]; let cheia = cheia || b.papel == Papel::Topo && !inicio::aberto_em(&b.monitor) && win::sob_o_topo(&b.monitor, b.base); let troca = b.tela != cheia; b.tela = cheia; let some = cheia || b.recolhida(); if some != b.oculta { self.mostrar_barra(i, !some); mudou = true } else if troca { if cheia { b.esconder(true) } else if let Some(q) = &mut b.ilha { q.acordar() } mudou = true }
        } if mudou { self.arrumar_solto() } }
    /// Um recado no canto da tela em que o mouse esta, acima da barra.
    fn recado(&self, r: recado::Recado) {
        let mut q = POINT::default(); unsafe { let _ = GetCursorPos(&mut q); } let Some(b) = self.barras.iter().filter(|b| b.papel != Papel::Topo).find(|b| q.x >= b.monitor.left && q.x < b.monitor.right && q.y >= b.monitor.top && q.y < b.monitor.bottom).or(self.barras.first()) else { return }; recado::mostrar(r, &self.tema, b.monitor, b.topo_a_vista(&self.tema), b.e / b.porte, self.ciclo)
    }
    /// A tecla Windows com a barra escondida: mostra a barra da tela em que o mouse esta. false = ela ja esta a vista, e a vez e do menu.
    fn chamar_barra(&mut self, q: POINT) -> bool {
        if !self.cfg.pela_tecla() { return false; } let i = self.barras.iter().position(|b| q.x >= b.monitor.left && q.x < b.monitor.right && q.y >= b.monitor.top && q.y < b.monitor.bottom).unwrap_or(0); let Some(b) = self.barras.get_mut(i) else { return false }; if b.tela || !b.recua { return false; } b.chamada = Some(Instant::now()); self.recolher(q); true
    }
    /// Barra que se esconde: desce meio segundo depois que o mouse sai e sobe quando ele encosta na borda da tela.
    fn recolher(&mut self, q: POINT) {
        if !self.cfg.esconder || self.barras.is_empty() { return; } let menu = menu::aberto(); let presa = menu || self.previa.is_some() || self.musica.painel.is_some() || self.espiando; let so = self.cfg.pela_tecla();
        for i in 0..self.barras.len() {
            let b = &mut self.barras[i]; if b.papel == Papel::Topo || b.tela { continue; } let quer = b.perto(q.x, q.y) && !(b.recua && so) || b.chamada.is_some_and(|c| c.elapsed().as_secs() < CHAMADA) || self.cfg.fica_no_desktop && b.vazia || inicio::aberto_em(&b.monitor) || !b.recua && (presa || b.levando() || b.arrasto.is_some() || b.pulando().is_some());
            if quer { b.saiu = None; if b.recua { b.recua = false; if b.oculta { self.mostrar_barra(i, true) } else { b.acordar() } } } else if !b.recua { let t = *b.saiu.get_or_insert_with(Instant::now); if t.elapsed().as_millis() > 550 { b.recua = true; b.acordar() } }
        }
    }
    fn mostrar_barra(&mut self, i: usize, sim: bool) { if sim { self.barras[i].recua = false; self.barras[i].saiu = None } self.barras[i].esconder(!sim); if sim { self.pintar(i); self.barras[i].pintar_cena(&self.tema); self.barras[i].levantar(); self.barras[i].acordar(); if self.musica.faixa.is_some() { self.bater() } } else { self.previa = None; self.musica.painel = None } }
    /// Outra janela veio para a frente: a barra acompanha sem esperar a proxima conferida.
    fn frente_mudou(&mut self, nossa: bool) { if self.barras.is_empty() { return; } if nossa { return self.conferir_telas(false); } self.meio_segundo(); self.levantar() }
    /// So redesenha quando muda algo que aparece: ha programas que atualizam o icone o tempo todo.
    /// Chegou um selo ou o progresso andou.
    fn avisos_mudaram(&mut self) { if self.barras.is_empty() { return; } let hora = self.hora.0.clone(); if self.modelo.atualizar(&hora) { for i in 0..self.barras.len() { self.pintar(i); self.barras[i].acordar() } } }
    fn bandeja_mudou(&mut self) {
        let ver = |m: &Modelo| (m.seta, m.aberta, m.band.iter().map(|i| i.chave).collect::<Vec<_>>()); let antes = ver(&self.modelo); self.modelo.atualizar_bandeja(); let depois = ver(&self.modelo); if antes == depois { return; }
        for i in 0..self.barras.len() { self.pintar(i); if antes.2.len() != depois.2.len() || antes.0 != depois.0 { self.barras[i].acordar() } }
    }
    /// Guarda onde esta o icone, para a janela ser sugada para ele.
    fn mirar(&self, i: usize, n: usize) {
        self.levantar(); // a animacao fica logo abaixo da barra, e a barra precisa estar acima de todos os apps
        let b = &self.barras[i]; if let Some(c) = b.m.cel.get(n) { let x = |v: f32| b.monitor.left + (v * b.e) as i32; let meio = c.x + c.w / 2.; let l = if b.papel == Papel::Dock { 9. } else { 14. }; efeito::DESTINO.set(Some(efeito::Destino { barra: self.chao_das_barras(), icone: RECT { left: x(meio - l), top: b.base - ((ALT - 4.) * b.e) as i32, right: x(meio + l), bottom: b.base - (6. * b.e) as i32 }, monitor: b.monitor, tipo: self.cfg.animacao(self.tema.estilo).0, volta: self.cfg.animacao(self.tema.estilo).1 })) }
    }
    /// O mesmo, para uma janela minimizada pelo botao dela.
    fn mirar_janela(&self, j: isize) -> bool {
        let Some(n) = self.modelo.apps.iter().position(|a| a.janelas.contains(&j)) else { return false }; let Some(m) = efeito::lugar(j).map(|r| win::monitor_de(&r).0) else { return false };
        let Some(i) = self.barras.iter().position(|b| b.monitor == m && !b.oculta) else { return false }; self.mirar(i, n); true
    }
    /// Confere se o Windows guardou o espaco da barra em cada monitor.
    fn garantir_espaco(&self) {
        // a barra de menus tambem: sem o espaco dela, o titulo das janelas maximizadas fica coberto
        for b in self.barras.iter().filter(|b| b.papel == Papel::Topo) { if win::monitor_de(&b.monitor).1.top < b.base - 2 { diario::anotar("o Windows perdeu o espaco da barra de menus; guardei de novo"); win::liberar(b.hwnd); win::reservar_em(b.hwnd, RECT { bottom: b.base, ..b.monitor }, windows::Win32::UI::Shell::ABE_TOP) } }
        for (m, util, _) in monitores() { if let Some(b) = self.barras.iter().find(|b| b.monitor == m) { let topo = m.bottom - (self.encaixe.1 * b.e) as i32; if util > topo { win::liberar(b.hwnd); win::reservar(b.hwnd, RECT { top: topo, ..m }) } } }
    }
    fn quadro(&mut self, i: usize) {
        let abre = match self.barras[i].sobre { Alvo::App(a) => self.tema.estilo != Estilo::Xp && (self.cfg.previa_dock || self.barras[i].papel != Papel::Dock) && !menu::aberto() && self.barras[i].dentro && self.previa.as_ref().is_none_or(Previa::saindo) && self.barras[i].parado.is_some() && self.modelo.apps.get(a).is_some_and(|a| !a.janelas.is_empty()), Alvo::Desktop => !menu::aberto() && self.cfg.espiar && self.barras[i].dentro && self.barras[i].arrasto.is_none() && self.barras[i].parado.is_some(), _ => false };
        if abre && self.barras[i].sobre == Alvo::Desktop { if self.barras[i].parado.is_some_and(|t| t.elapsed() > Duration::from_millis(500)) { self.barras[i].parado = None; self.espiando = win::espiar_desktop(true, self.barras[i].hwnd) } } else
        if abre && self.barras[i].parado.is_some_and(|t| t.elapsed() > Duration::from_millis(380)) { self.abrir_previa(i) }
        let desliza = self.modelo.deslizando(); if !desliza { self.modelo.limpar() } if self.barras[i].pulando().is_some_and(|n| self.modelo.apps.get(n).is_none_or(|a| !a.janelas.is_empty())) { self.barras[i].pousar() }
        let descia = self.barras[i].recuo; if !self.barras[i].passo(abre || desliza || self.modelo.piscando()) { self.barras[i].dormir() } if self.barras[i].recuo != descia { if self.barras[i].recolhida() { return self.mostrar_barra(i, false); } self.barras[i].pintar_cena(&self.tema) } self.pintar_parte(i, true); self.acompanhar(i)
    }
    /// O app que mandamos abrir ganhou janela: ela vem para a frente, se a pessoa nao foi para outro lugar enquanto isso.
    fn chegaram(&mut self) {
        if self.lancados.is_empty() { return; } let fg = unsafe { GetForegroundWindow() }.0 as isize;
        for (q, t, antes) in std::mem::take(&mut self.lancados) { match self.modelo.apps.iter().position(|a| !a.janelas.is_empty() && a.alvo() == q) {
            Some(n) => { for b in &mut self.barras { b.chegou_o_app(n) } let j = self.modelo.apps[n].janelas[0]; if fg == antes && fg != j && !unsafe { IsIconic(win::h(j)) }.as_bool() { std::thread::spawn(move || win::ativar(win::h(j))); } }
            None => if t.elapsed().as_secs() < 15 { self.lancados.push((q, t, antes)) }
        } }
    }
    /// Uma das janelas da miniatura fechou: as outras se juntam, sem o painel sumir.
    fn encolher_previa(&mut self) {
        let Some(v) = self.previa.as_mut().filter(|v| v.faltando()) else { return }; let (js, o) = (v.janelas.clone(), v.origem()); let hora = self.hora.0.clone(); self.modelo.atualizar(&hora); for i in 0..self.barras.len() { self.pintar(i); self.barras[i].acordar() }
        let n = self.modelo.apps.iter().position(|a| a.janelas.iter().any(|j| js.contains(j))); let i = self.barras.iter().position(|b| b.papel != Papel::Topo && b.monitor == win::monitor_de(&o).0); if let (Some(n), Some(i)) = (n, i) { self.abrir_previa_de(i, n) } else { self.fechar_previa() }
    }
    fn abrir_previa(&mut self, i: usize) { let Alvo::App(n) = self.barras[i].sobre else { self.barras[i].parado = None; return }; self.abrir_previa_de(i, n) }
    fn abrir_previa_de(&mut self, i: usize, n: usize) {
        if menu::aberto() { self.barras[i].parado = None; return; } // a miniatura cobriria o menu e roubaria o clique
        self.barras[i].parado = None; let b = &self.barras[i]; self.mirar(i, n);
        if self.previa.as_ref().zip(self.modelo.apps.get(n)).is_some_and(|(v, a)| !v.saindo() && !v.janelas.is_empty() && a.janelas.starts_with(&v.janelas)) { return; }
        // a mesma janela desliza para o app novo, se for no mesmo monitor
        let acima = self.chao_das_barras(); let velha = self.previa.take().and_then(Previa::passar_adiante).filter(|(c, r, _)| { let ok = win::monitor_de(r).0 == b.monitor; if !ok { unsafe { let _ = DestroyWindow(c.hwnd); } } ok }); let (Some(a), Some(org)) = (self.modelo.apps.get(n), self.lugar_do_icone(i, n)) else { return };
        self.previa = match velha { Some((hw, r, v)) => Previa::nova(hw, a, &self.tema, org, b.monitor, b.e / b.porte, Some((r, v)), acima, self.cfg.folga_da_miniatura(), self.cfg.mandos), None => Vidro::novo(None, true, self.tema.raio_painel() > 0., self.tema.receita_painel()).and_then(|v| Ok((janela(w!("LumaeroPrevia"), WINDOW_EX_STYLE(0), Some(v.hwnd))?, v))).and_then(|(hw, vidro)| { let alvo: IDropTarget = Solto(hw).into(); unsafe { let _ = RegisterDragDrop(hw, &alvo); } Previa::nova(previa::Casa { hwnd: hw, vidro }, a, &self.tema, org, b.monitor, b.e / b.porte, None, acima, self.cfg.folga_da_miniatura(), self.cfg.mandos) }) }.ok();
    }
    /// O botao do app na tela, agora.
    fn lugar_do_icone(&self, i: usize, n: usize) -> Option<RECT> { let b = &self.barras[i]; b.m.cel.get(n)?; let c = b.lugar(n); let sobe = if b.papel == Papel::Dock { (6.4 + 23. * (1. + self.cfg.cresce(self.cfg.ampliar.unwrap_or(true))) - ALT).max(0.) } else { 0. }; let x = |v: f32| b.monitor.left + (v * b.e).round() as i32; Some(RECT { left: x(c.x), top: b.base - ((ALT + sobe) * b.e) as i32, right: x(c.dir()), bottom: b.base }) }
    /// A miniatura aberta acompanha o icone enquanto o mouse passeia na barra.
    fn acompanhar(&mut self, i: usize) { let Alvo::App(n) = self.barras[i].sobre else { return }; if !self.barras[i].dentro { return; } let Some(r) = self.lugar_do_icone(i, n) else { return }; if let (Some(v), Some(a)) = (&mut self.previa, self.modelo.apps.get(n)) { if !v.janelas.is_empty() && a.janelas.starts_with(&v.janelas) { v.seguir(r) } } }
    fn mexer(&mut self, i: usize, x: i32) {
        let e = self.barras[i].e; let mudou = self.barras[i].mexer(x as f32 / e, &self.tema); if mudou {
            self.parar_espiada();
            let tem = matches!(self.barras[i].sobre, Alvo::App(n) if self.modelo.apps.get(n).is_some_and(|a| !a.janelas.is_empty()));
            if tem && self.previa.as_ref().is_some_and(|v| !v.saindo()) { self.abrir_previa(i) } else { self.fechar_previa(); self.barras[i].parado = Some(Instant::now()) }
        }
    }
    /// Leva o icone apertado para outro lugar da barra. true = o arrasto cuidou deste movimento.
    fn levar(&mut self, i: usize, x: i32) -> bool {
        let e = self.barras[i].e; let antes = self.barras[i].levando(); let trocas = self.barras[i].levar(x as f32 / e, &mut self.modelo.apps); if !self.barras[i].levando() { return false; }
        if !antes { self.parar_espiada(); self.previa = None } if !trocas.is_empty() { for j in (0..self.barras.len()).filter(|j| *j != i) { for (a, b) in &trocas { self.barras[j].trocar(*a, *b) } self.pintar(j) } } true
    }
    /// true = era um arrasto, entao nao conta como clique.
    fn largar_icone(&mut self, i: usize) -> bool { let foi = self.barras[i].pousar_icone(); if foi { self.modelo.guardar_ordem(); } foi }
    fn soltar_botao(&mut self, i: usize, x: i32, meio: bool) -> Acao {
        self.parar_espiada(); self.barras[i].largar(); let alvo = self.barras[i].alvo(x as f32 / self.barras[i].e, &self.tema); self.fechar_previa(); if let Alvo::App(n) = alvo { self.mirar(i, n) } let b = &mut self.barras[i]; b.parado = None;
        match alvo {
            Alvo::Seta => { self.modelo.aberta ^= true; self.bandeja_mudou(); Acao::Nada }
            Alvo::Bandeja(n) => self.icone_bandeja(n, false),
            Alvo::Lixo => Acao::Abrir("shell:RecycleBinFolder".into(), vec![]), Alvo::Iniciar if !meio => Acao::Inicio(Some(i)), Alvo::Busca if !meio => Acao::Buscar(i), Alvo::Sistema if !meio => Acao::Teclas(Some(b'A')), Alvo::Relogio | Alvo::Avisos if !meio => Acao::Teclas(Some(b'N')), Alvo::Tarefas if !meio => Acao::Teclas(Some(VK_TAB.0 as u8)), Alvo::Desktop if !meio => Acao::Desktop,
            Alvo::App(n) => {
                let a = &self.modelo.apps[n]; let seg = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0; let (shift, ctrl) = (seg(VK_SHIFT), seg(VK_CONTROL));
                // como no 7: Shift abre outra janela, Ctrl+Shift abre como administrador, Ctrl passa de uma janela para a outra
                if shift && ctrl { return Acao::Admin(a.alvo()); } if shift { b.clicar(alvo, true); return Acao::Abrir(a.alvo(), vec![]); }
                if ctrl && a.janelas.len() > 1 { let fg = win::em_uso(); let k = a.janelas.iter().position(|j| *j == fg).map_or(0, |k| (k + 1) % a.janelas.len()); return Acao::Ativar(a.janelas[k]); }
                if a.janelas.is_empty() || meio {
                    let (q, vazio) = (a.alvo(), a.janelas.is_empty()); b.clicar(alvo, true); if self.cfg.ao_abrir.no(self.tema.estilo) == AoAbrir::Mac { b.pular_ate_abrir() } else if vazio { b.esperar(n) }
                    // clicar varias vezes enquanto ele abre nao abre outro
                    if vazio && !meio { if self.lancados.iter().any(|l| l.0 == q && l.1.elapsed().as_secs() < 4) { return Acao::Nada; } self.lancados.retain(|l| l.0 != q); self.lancados.push((q.clone(), Instant::now(), unsafe { GetForegroundWindow() }.0 as isize)) }
                    return Acao::Abrir(q, vec![]);
                }
                clicar_no_app(&a.janelas)
            }
            _ => Acao::Nada,
        }
    }
    /// Win+numero: abre, mostra, minimiza ou passa para a proxima janela do app; com Shift abre outra.
    fn numero(&self, n: usize, outra: bool) -> Acao {
        let Some(a) = self.modelo.apps.get(n) else { return Acao::Nada }; if outra || a.janelas.is_empty() { return Acao::Abrir(a.alvo(), vec![]); }
        let fg = win::em_uso(); match a.janelas.iter().position(|j| *j == fg) { _ if a.janelas.len() == 1 => clicar_no_app(&a.janelas), Some(k) => Acao::Ativar(a.janelas[(k + 1) % a.janelas.len()]), None => Acao::Ativar(a.janelas[0]) }
    }
    fn icone_bandeja(&self, n: usize, direito: bool) -> Acao { self.modelo.band.get(n).map_or(Acao::Nada, |i| Acao::Bandeja(i.dono, i.uid, i.msg, i.versao, direito)) }
    /// Arquivo passando por cima: devolve (pode soltar aqui, o que fazer agora).
    fn arrastar(&mut self, i: usize, x: i32, arquivos: bool) -> (bool, Acao) {
        if self.barras[i].papel == Papel::Topo && self.barras[i].ilha.as_ref().is_some_and(|q| q.guarda) { let q = self.barras[i].ilha.as_mut().unwrap(); q.receber(arquivos); return (arquivos, Acao::Nada); }
        let (e, esq) = (self.barras[i].e, self.barras[i].monitor.left); let trocou = self.barras[i].mexer((x - esq) as f32 / e, &self.tema); self.barras[i].parado = None;
        if trocou || self.barras[i].arrasto.is_none() { self.fechar_previa(); self.barras[i].arrasto = Some((Instant::now(), false)) }
        let alvo = self.barras[i].sobre; let app = if let Alvo::App(n) = alvo { self.modelo.apps.get(n) } else { None }; let aceita = arquivos && app.is_some_and(|a| a.aceita_arquivo()); let js = app.map(|a| a.janelas.clone()).unwrap_or_default();
        // parou em cima: traz a janela para a frente ou mostra a area de trabalho, para soltar la dentro
        let mut acao = Acao::Nada;
        if let Some((t, false)) = self.barras[i].arrasto { if t.elapsed() > Duration::from_millis(480) {
            self.barras[i].arrasto = Some((t, true));
            if alvo == Alvo::Desktop { self.barras[i].clicar(alvo, false); acao = Acao::Desktop } else if js.len() == 1 { acao = Acao::Ativar(js[0]) } else if js.len() > 1 { self.abrir_previa(i) }
        } }
        (aceita, acao)
    }
    fn soltar(&mut self, i: usize, x: i32, arqs: Vec<String>) -> Acao {
        let b = &mut self.barras[i]; let alvo = b.alvo((x - b.monitor.left) as f32 / b.e, &self.tema); let mut r = Acao::Nada;
        if let Alvo::App(n) = alvo { let a = &self.modelo.apps[n]; if a.aceita_arquivo() && !arqs.is_empty() { b.clicar(alvo, true); r = Acao::Abrir(a.alvo(), arqs) } }
        b.sair(); self.fechar_previa(); r
    }
}

// ---------- arrastar arquivos ----------
#[implement(IDropTarget)]
struct Solto(HWND);
const ARQUIVOS: FORMATETC = FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
thread_local! { static TEM_ARQ: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

impl Solto_Impl {
    fn passar(&self, pt: &POINTL, ef: *mut DROPEFFECT) {
        let hw = self.0; let permitido = unsafe { *ef };
        let (ok, acao) = com(|p| {
            if let Some(i) = p.i(hw) { return p.arrastar(i, pt.x, TEM_ARQ.get()); }
            let mut acao = Acao::Nada;
            if let Some(v) = p.previa.as_mut().filter(|v| v.hwnd == hw) {
                let mut q = POINT { x: pt.x, y: pt.y }; unsafe { let _ = ScreenToClient(hw, &mut q); } let n = v.qual(q.x, q.y); if n != v.sobre { v.arrasto = Some(Instant::now()) } v.mexer(n);
                if let (Some(n), Some(t)) = (n, v.arrasto) { if t.elapsed() > Duration::from_millis(480) { v.arrasto = None; acao = Acao::Ativar(v.janelas[n]) } }
            }
            (false, acao)
        }).unwrap_or((false, Acao::Nada));
        let e = if !ok { DROPEFFECT_NONE } else if permitido.contains(DROPEFFECT_LINK) { DROPEFFECT_LINK } else { permitido & DROPEFFECT_COPY }; unsafe { *ef = e } executar(acao);
    }
}
impl IDropTarget_Impl for Solto_Impl {
    fn DragEnter(&self, d: Ref<'_, IDataObject>, _: MODIFIERKEYS_FLAGS, pt: &POINTL, ef: *mut DROPEFFECT) -> Result<()> { TEM_ARQ.set(d.as_ref().is_some_and(|d| unsafe { d.QueryGetData(&ARQUIVOS) } == S_OK)); self.passar(pt, ef); Ok(()) }
    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, pt: &POINTL, ef: *mut DROPEFFECT) -> Result<()> { self.passar(pt, ef); Ok(()) }
    fn DragLeave(&self) -> Result<()> { let hw = self.0; com(|p| if let Some(i) = p.i(hw) { p.barras[i].sair(); if let Some(q) = &mut p.barras[i].ilha { q.receber(false) } }); Ok(()) }
    fn Drop(&self, d: Ref<'_, IDataObject>, _: MODIFIERKEYS_FLAGS, pt: &POINTL, ef: *mut DROPEFFECT) -> Result<()> {
        let arqs = d.as_ref().map(lista).unwrap_or_default(); let hw = self.0; self.passar(pt, ef);
        if com(|p| p.i(hw).is_some_and(|i| p.barras[i].papel == Papel::Topo && p.barras[i].ilha.as_ref().is_some_and(|q| q.guarda))) == Some(true) { guardar(arqs); return Ok(()); }
        let a = com(|p| p.i(hw).map(|i| p.soltar(i, pt.x, arqs))).flatten(); executar(a.unwrap_or(Acao::Nada)); Ok(())
    }
}
// ---------- arquivos na ilha ----------
// Saindo da propria ilha: ela nao se oferece para guardar.
thread_local! { static SAINDO: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
fn guardar(arqs: Vec<String>) { let Some(ja) = com(|p| p.musica.estante.clone()) else { return }; let n = ja.len(); let v = ilha::juntar(&ja, arqs, |c| win::icone(c, ilha::FIG)); let novo = v.len() > n; por_estante(v, novo) }
fn por_estante(v: Vec<std::sync::Arc<ilha::Arquivo>>, avisa: bool) { com(|p| { for i in p.barras.iter_mut().filter_map(|b| b.ilha.as_mut()) { i.receber(false); i.por_arquivos(&v); if avisa { i.avisar(ilha::Aviso::Guardou, None) } } p.musica.estante = v; }); }
/// Tira da ilha os que nao existem mais no disco e devolve os outros.
fn ainda_existem(c: Vec<String>) -> Vec<String> { let (ha, sumiu): (Vec<_>, Vec<_>) = c.into_iter().partition(|c| std::path::Path::new(c).exists()); if !sumiu.is_empty() { if let Some(v) = com(|p| p.musica.estante.iter().filter(|a| !sumiu.contains(&a.caminho)).cloned().collect()) { por_estante(v, false) } } ha }
/// Os arquivos como o Explorador os entrega.
fn pacote(c: &[String]) -> Result<IDataObject> { unsafe {
    use windows::Win32::UI::Shell::{BHID_DataObject, Common::ITEMIDLIST, ILFree, SHCreateShellItemArrayFromIDLists, SHParseDisplayName}; let mut l: Vec<*const ITEMIDLIST> = vec![]; for s in c { let mut q = std::ptr::null_mut(); if SHParseDisplayName(&windows::core::HSTRING::from(s.as_str()), None, &mut q, 0, None).is_ok() { l.push(q) } }
    let r = SHCreateShellItemArrayFromIDLists(&l).and_then(|a| a.BindToHandler(None, &BHID_DataObject)); for q in l { ILFree(Some(q)) } r
} }
/// Leva arquivos da ilha para outro programa. So copia ou atalho: o original nunca sai do lugar.
fn levar(hw: HWND, c: Vec<String>) { let c = ainda_existem(c); if c.is_empty() { return; } if let Ok(d) = pacote(&c) { SAINDO.set(true); unsafe { let _ = windows::Win32::UI::Shell::SHDoDragDrop(Some(hw), &d, None, DROPEFFECT_COPY | DROPEFFECT_LINK); } SAINDO.set(false) } }
#[implement(IDropTarget)]
struct Recebe(HWND);
impl Recebe_Impl { fn oferecer(&self, sim: bool, ef: *mut DROPEFFECT) { let hw = self.0; com(|p| { if let Some(i) = p.barras.iter_mut().filter_map(|b| b.ilha.as_mut()).find(|i| i.hwnd == hw) { i.receber(sim) } }); unsafe { let q = *ef; *ef = if !sim { DROPEFFECT_NONE } else if q.contains(DROPEFFECT_LINK) { DROPEFFECT_LINK } else { q & DROPEFFECT_COPY } } } }
impl IDropTarget_Impl for Recebe_Impl {
    fn DragEnter(&self, d: Ref<'_, IDataObject>, _: MODIFIERKEYS_FLAGS, _: &POINTL, ef: *mut DROPEFFECT) -> Result<()> { TEM_ARQ.set(!SAINDO.get() && d.as_ref().is_some_and(|d| unsafe { d.QueryGetData(&ARQUIVOS) } == S_OK)); self.oferecer(TEM_ARQ.get(), ef); Ok(()) }
    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, _: &POINTL, ef: *mut DROPEFFECT) -> Result<()> { self.oferecer(TEM_ARQ.get(), ef); Ok(()) }
    fn DragLeave(&self) -> Result<()> { let mut e = DROPEFFECT_NONE; self.oferecer(false, &mut e); Ok(()) }
    fn Drop(&self, d: Ref<'_, IDataObject>, _: MODIFIERKEYS_FLAGS, _: &POINTL, ef: *mut DROPEFFECT) -> Result<()> { let sim = TEM_ARQ.get(); let v = if sim { d.as_ref().map(lista).unwrap_or_default() } else { vec![] }; self.oferecer(sim, ef); if sim { guardar(v) } Ok(()) }
}
fn lista(d: &IDataObject) -> Vec<String> {
    unsafe {
        let Ok(mut m) = d.GetData(&ARQUIVOS) else { return vec![] }; let q = HDROP(m.u.hGlobal.0); let n = DragQueryFileW(q, u32::MAX, None);
        let v = (0..n).map(|i| { let mut b = vec![0u16; DragQueryFileW(q, i, None) as usize + 1]; let t = DragQueryFileW(q, i, Some(&mut b)); String::from_utf16_lossy(&b[..t as usize]) }).collect(); ReleaseStgMedium(&mut m); v
    }
}

// ---------- menu ----------
fn menu(hw: HWND, x: i32) {
    if menu::aberto() { menu::cancelar(); unsafe { let _ = PostMessageW(Some(hw), WM_RBUTTONUP, WPARAM(0), LPARAM(x as isize & 0xffff)); } return; }
    let band = com(|p| { let i = p.i(hw)?; if let Alvo::Bandeja(n) = p.barras[i].alvo(x as f32 / p.barras[i].e, &p.tema) { p.previa = None; Some(p.icone_bandeja(n, true)) } else { None } }).flatten(); if let Some(a) = band { return executar(a); }
    let (mut onde, mut dados) = (Alvo::Nada, None); let Some((apps, atual, (area, e))) = com(|p| { p.previa = None; let i = p.i(hw)?; p.barras[i].parado = None; let b = &p.barras[i]; let a = if let Alvo::App(n) = b.alvo(x as f32 / b.e, &p.tema) { p.modelo.apps.get(n).map(|a| (a.nome.clone(), a.alvo(), a.janelas.clone(), a.fixo, (a.exe.clone(), a.aumid.clone(), a.loja()), a.pode_finalizar(), a.g.clone())) } else { None }; p.parar_espiada(); let b = &p.barras[i]; onde = b.alvo(x as f32 / b.e, &p.tema); dados = Some(p.dados()); Some((a, p.tema.clone(), (RECT { left: b.monitor.left + 4, top: b.monitor.top + 4, right: b.monitor.right - 4, bottom: b.base - ((ALT + 5.) * b.e) as i32 }, b.e / b.porte))) }).flatten() else { return };
    let desce = com(|p| p.i(hw).filter(|i| p.barras[*i].papel == Papel::Topo).map(|i| (p.barras[i].base, p.barras[i].monitor))).flatten(); let area = desce.map_or(area, |(b, m)| RECT { left: m.left + 4, top: b + 3, right: m.right - 4, bottom: m.bottom - 4 });
    let lista = apps.as_ref().map(|a| { let mut ids: Vec<String> = a.2.iter().take(1).map(|j| win::id_da_janela(win::h(*j))).collect(); ids.extend([a.4.1.clone(), tarefas::id_do_caminho(&a.4.0), a.4.0.clone()]); tarefas::do_app(&ids) }).unwrap_or_default();
    let da_frente = com(|p| { let j = p.modelo.ativa; p.modelo.apps.iter().find(|a| a.janelas.contains(&j)).map(|a| (a.nome.clone(), a.janelas.clone(), j, a.alvo())) }).flatten();
    let mut m: Vec<Item> = vec![];
    if let Some((nome, _, _, _, _, _, g)) = apps.as_ref().filter(|a| modelo::e_nosso(&a.4.0)) { m = vec![Item::novo(18, nome).imagem(g, modelo::GRD as u32), Item::novo(2, "Fechar janela").simb("\u{E8BB}")]; }
    else if let Some((nome, _, js, fixo, _, fim, g)) = &apps {
        for (i, t) in lista.iter().enumerate() { match t { tarefas::Item::Titulo(s) => { if i > 0 { m.push(Item::linha()) } m.push(Item::titulo(s)) } tarefas::Item::Linha => m.push(Item::linha()), tarefas::Item::Atalho(s, _) => m.push(Item::novo(1000 + i, s).simb("\u{E8A7}")), tarefas::Item::Arquivo(s, _) => m.push(Item::novo(1000 + i, s).simb("\u{E8A5}")) } }
        if !m.is_empty() { m.push(Item::linha()) } m.push(Item::novo(1, nome).imagem(g, modelo::GRD as u32));
        m.push(if *fixo { Item::novo(10, "Desafixar da barra de tarefas").simb("\u{E77A}") } else { Item::novo(10, "Fixar na barra de tarefas").simb("\u{E718}") });
        if *fim { m.push(Item::novo(11, "Finalizar tarefa").simb("\u{E71A}")) } if !js.is_empty() { m.push(Item::novo(2, if js.len() > 1 { "Fechar todas as janelas" } else { "Fechar janela" }).simb("\u{E8BB}")) }
    } else if let (Alvo::Nome, Some((nome, js, ativa, alvo))) = (onde, &da_frente) {
        let w = win::h(*ativa); let grande = unsafe { IsZoomed(w) }.as_bool(); m = vec![Item::titulo(nome), Item::novo(5004, "Nova janela").simb("\u{E78B}"), Item::linha(), Item::novo(5000, "Minimizar").simb("\u{E921}"), Item::novo(5001, if grande { "Restaurar o tamanho" } else { "Maximizar" }).simb(if grande { "\u{E923}" } else { "\u{E922}" }), Item::novo(5002, "Ocultar os outros apps").simb("\u{ED1A}"), Item::novo(5003, "Mostrar todos").simb("\u{E7B3}")];
        if alvo.is_empty() { m.remove(1); } if js.len() > 1 { m.push(Item::linha()); m.extend(js.iter().take(12).enumerate().map(|(i, j)| Item::novo(5100 + i, &win::titulo(win::h(*j))).marca(j == ativa))) } m.extend([Item::linha(), Item::novo(5005, "Fechar esta janela").simb("\u{E8BB}")]); if js.len() > 1 { m.push(Item::novo(5006, &idioma::f("Encerrar {}", &[&nome])).simb("\u{E7E8}")) }
    } else if onde == Alvo::Nome { m = vec![Item::novo(5003, "Mostrar todos os apps").simb("\u{E7B3}"), Item::novo(18, "Personalizar...").simb("\u{E771}")];
    } else if onde == Alvo::Iniciar {
        m = SISTEMA.iter().enumerate().flat_map(|(i, (n, s, _))| { let x = Item::novo(900 + i, n).simb(s); if matches!(i, 4 | 7) { vec![Item::linha(), x] } else { vec![x] } }).collect();
        m.extend([Item::com("Desligar ou sair", "\u{E7E8}", inicio::ENERGIA.iter().enumerate().map(|(i, (n, s))| Item::novo(951 + i, n).simb(s)).collect()), Item::linha(), if desce.is_some() { Item::com("Trocar este ícone", "\u{E8B9}", itens_de_cima(&dados.unwrap())) } else { Item::com("Ícone do Iniciar", "\u{E8B9}", itens_icone(&dados.unwrap())) }, Item::novo(18, "Personalizar...").simb("\u{E771}")]);
    } else if matches!(onde, Alvo::Sistema | Alvo::Relogio | Alvo::Avisos | Alvo::Tarefas) {
        let mudo = com(|p| p.musica.pc.mudo) == Some(true);
        m = match onde { Alvo::Sistema => { let mut v = vec![Item::novo(979, "Mudo").marca(mudo), Item::linha()]; v.extend(atalhos(&[0, 1, 2])); v } Alvo::Tarefas => vec![Item::novo(282, "Esconder o botão de visão de tarefas").simb("\u{ED1A}")], Alvo::Avisos => { let mut v = atalhos(&[4, 5]); v.push(Item::novo(283, "Esconder o botão de notificações").simb("\u{ED1A}")); v } _ => atalhos(&[3, 4]) };
        m.extend([Item::linha(), Item::novo(18, "Personalizar...").simb("\u{E771}")]);
    } else if onde == Alvo::Desktop {
        let d = dados.unwrap(); m = vec![Item::novo(15, "Mostrar a área de trabalho").simb("\u{E7F4}"), Item::novo(17, "Espiar a área de trabalho ao parar o mouse").marca(d.cfg.espiar)];
    } else {
        let d = dados.unwrap(); m = vec![Item::novo(18, "Personalizar...").simb("\u{E771}"), Item::com("Ajustes rápidos", "\u{E713}", itens_rapidos(&d)), Item::linha(), Item::com("Organizar janelas", "\u{E737}", vec![Item::novo(976, "Em cascata"), Item::novo(977, "Lado a lado"), Item::novo(978, "Uma sobre a outra")]), Item::novo(15, "Mostrar a área de trabalho").simb("\u{E7F4}"), Item::novo(12, "Gerenciador de Tarefas").simb("\u{E9D9}"), Item::novo(13, "Configurações da barra de tarefas").simb("\u{E713}"), Item::linha(), Item::novo(7, "Desligar a barra").atalho("Ctrl+Alt+B").simb("\u{E7E8}"), Item::novo(8, "Fechar o Lumaero").simb("\u{E711}")];
    }
    let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } let id = menu::mostrar(p.x - 20, if desce.is_some() { area.top } else { area.bottom }, area, e, &atual, m); if id == 0 { return; }
    match id {
        1 => executar(Acao::Abrir(apps.unwrap().1, vec![])),
        2 => for j in apps.unwrap().2 { executar(Acao::Fechar(j)) },
        11 => win::finalizar(&apps.unwrap().2),
        n @ 5000..=5199 => {
            if n == 5003 { let v: Vec<isize> = win::janelas().into_iter().filter(|j| unsafe { IsIconic(win::h(*j)) }.as_bool()).collect(); for j in v { win::comando(win::h(j), SC_RESTORE) } return; }
            let Some((_, js, j, alvo)) = da_frente else { return }; let w = win::h(j);
            match n { 5000 => executar(Acao::Minimizar(j)), 5001 => win::comando(w, if unsafe { IsZoomed(w) }.as_bool() { SC_RESTORE } else { SC_MAXIMIZE }), 5002 => for q in win::janelas() { if !js.contains(&q) && !unsafe { IsIconic(win::h(q)) }.as_bool() { win::minimizar(win::h(q)) } }, 5004 => executar(Acao::Abrir(alvo, vec![])), 5005 => executar(Acao::Fechar(j)), 5006 => for q in js { executar(Acao::Fechar(q)) }, _ => if let Some(q) = js.get(n - 5100) { executar(Acao::Ativar(*q)) } }
        }
        n if n >= 1000 => tarefas::executar(&lista[n - 1000]),
        10 => { let (nome, alvo, _, fixo, (exe, id, loja), _, _) = apps.unwrap(); let ok = if fixo { let _ = registro::desafixar(&alvo); com(|p| p.modelo.fixar(|n| n.tirar(&alvo))) } else { let _ = registro::fixar(&nome, &exe, &id, loja, &tema::pasta().join("atalhos")); let (exe, alvo) = registro::estavel(&exe).unwrap_or((exe, alvo)); com(|p| p.modelo.fixar(|n| n.por(registro::Extra { nome, exe, aumid: id, alvo }))) } == Some(true); com(|p| p.meio_segundo()); if !ok { avisar(HWND::default(), "Não consegui salvar esse app fixado.") } }
        id => aplicar(id, hw),
    }
}
/// Botao direito no Iniciar: (nome, simbolo, o que abre).
const SISTEMA: [(&str, &str, &str); 10] = [("Aplicativos instalados", "\u{E71D}", "ms-settings:appsfeatures"), ("Opções de energia", "\u{E945}", "ms-settings:powersleep"), ("Sistema", "\u{E770}", "ms-settings:about"), ("Rede", "\u{E701}", "ms-settings:network"), ("Gerenciador de Dispositivos", "\u{E772}", "devmgmt.msc"), ("Gerenciamento de Disco", "\u{EDA2}", "diskmgmt.msc"), ("Terminal", "\u{E756}", "powershell.exe"), ("Gerenciador de Tarefas", "\u{E9D9}", "taskmgr.exe"), ("Configurações", "\u{E713}", "ms-settings:"), ("Explorador de Arquivos", "\u{EC50}", "explorer.exe")];
/// Botao direito no volume, no relogio e nas notificacoes: (nome, simbolo, o que abre).
const ATALHOS: [(&str, &str, &str); 6] = [("Configurações de som", "\u{E767}", "ms-settings:sound"), ("Misturador de volume", "\u{E9E9}", "ms-settings:apps-volume"), ("Configurações de rede e internet", "\u{E774}", "ms-settings:network"), ("Ajustar data e hora", "\u{E823}", "ms-settings:dateandtime"), ("Configurações de notificação", "\u{EA8F}", "ms-settings:notifications"), ("Não perturbe", "\u{E708}", "ms-settings:quiethours")];
fn atalhos(l: &[usize]) -> Vec<Item> { l.iter().map(|i| Item::novo(960 + i, ATALHOS[*i].0).simb(ATALHOS[*i].1)).collect() }
fn itens_icone(d: &ajustes::Dados) -> Vec<Item> {
    let mut v: Vec<Item> = icones::Icone::TODOS.iter().enumerate().map(|(i, (k, n))| Item::novo(icones::ID + i, n).imagem(&icones::pixels(*k, 48, &d.tema), 48).marca(d.icone == *k)).collect();
    v.extend([Item::linha(), Item::novo(3, "Escolher uma imagem minha...").simb("\u{E8B9}").marca(d.icone == icones::Icone::Imagem), Item::novo(4, "Combinar com o tema").marca(d.cfg.icone_inicio.is_none())]); v
}
fn itens_de_cima(d: &ajustes::Dados) -> Vec<Item> {
    let atual = d.cfg.icone_topo; let mut v: Vec<Item> = icones::Icone::TODOS.iter().enumerate().map(|(i, (k, n))| Item::novo(ajustes::CIMA + i, n).imagem(&icones::pixels(*k, 48, &d.tema), 48).marca(atual == Some(*k))).collect();
    v.extend([Item::linha(), Item::novo(ajustes::CIMA_MEU, "Escolher uma imagem minha...").simb("\u{E8B9}").marca(atual == Some(icones::Icone::Imagem)), Item::novo(ajustes::CIMA_TEMA, "Combinar com o tema").marca(atual.is_none())]); v
}
fn itens_rapidos(d: &ajustes::Dados) -> Vec<Item> {
    let (cfg, atual, temas) = (&d.cfg, &d.tema, &d.temas);
    let mut mt: Vec<Item> = Estilo::TODOS.iter().map(|(e, nome)| { let l = temas.iter().enumerate().filter(|(_, t)| t.estilo == *e).map(|(i, t)| Item::novo(300 + i, &t.nome).marca(t.nome == atual.nome).cores(t.orbe_claro, t.orbe_escuro)).collect(); let c = temas.iter().find(|t| t.estilo == *e).unwrap_or(atual); Item::com(nome, "", l).marca(*e == atual.estilo).cores(c.orbe_claro, c.orbe_escuro) }).collect();
    mt.extend([Item::linha(), Item::novo(16, "Mais temas na internet...").simb("\u{E774}")]);
    let clicar = AoClicar::TODOS.iter().enumerate().map(|(i, (v, n))| Item::novo(255 + i, n).marca(cfg.ao_clicar == *v)).collect(); let abrir = AoAbrir::TODOS.iter().enumerate().map(|(i, (v, n))| Item::novo(270 + i, n).marca(cfg.ao_abrir == *v)).collect();
    let minim = AoMinimizar::TODOS.iter().enumerate().map(|(i, (v, n))| Item::novo(20 + i, n).marca(cfg.ao_minimizar == *v)).collect(); let mut volta = vec![Item::novo(200, "Igual à de minimizar").marca(cfg.ao_mostrar.is_none()), Item::linha()]; volta.extend(AoMinimizar::TODOS.iter().enumerate().map(|(i, (v, n))| Item::novo(284 + i, n).marca(cfg.ao_mostrar == Some(*v))));
    let mut minhas: Vec<Item> = d.guardadas.iter().map(|g| Item::novo(ajustes::USAR + g.id as usize, &g.nome).marca(g.atual)).collect(); if !minhas.is_empty() { minhas.push(Item::linha()) } minhas.push(Item::novo(ajustes::PAGINA, "Guardar a de agora...").simb("\u{E74E}"));
    vec![Item::com("Minhas configurações", "\u{E74E}", minhas), Item::com("Temas", "\u{E790}", mt), Item::novo(19, "Borrão e transparência...").simb("\u{EB42}"), Item::com("Ícone do Iniciar", "\u{E8B9}", itens_icone(d)), Item::novo(ajustes::ESCONDE, "Esconder a barra sozinha").marca(cfg.esconder), Item::com("Menu Iniciar", "\u{E8FC}", plantas::MenuIni::TODOS.iter().enumerate().map(|(i, (q, n))| Item::novo(100 + i, n).marca(cfg.menu_inicio == *q)).collect()), Item::linha(), Item::com("Ao clicar", "\u{E7C9}", clicar), Item::com("Ícone, ao abrir um app", "\u{E8A7}", abrir), Item::com("Janela, ao minimizar", "\u{E921}", minim), Item::com("Janela, ao voltar", "\u{E923}", volta)]
}
pub fn avisar(hw: HWND, s: &str) { pergunta::fazer(hw, s, "Entendi", pergunta::Tom::Aviso); }
fn perguntar(hw: HWND, s: &str, sim: &str) -> bool { pergunta::fazer(hw, s, sim, if matches!(sim, "Apagar" | "Resetar") { pergunta::Tom::Apaga } else { pergunta::Tom::Normal }) }
pub fn tema_atual() -> Option<Tema> { com(|p| p.tema.clone()) }
/// Guardar, usar, renomear, atualizar e apagar as configuracoes da pessoa.
fn guardada(id: usize, hw: HWND) {
    let (dir, icone) = (pasta_guardadas(), arq_icone()); let Some(cfg) = com(|p| p.cfg.clone()) else { return }; let lista = guardadas::todas(&dir, &cfg, &icone); let n = (id % 100) as u32; let qual = || lista.iter().find(|g| g.id == n); let deu = |r: std::io::Result<()>| if let Err(e) = r { avisar(hw, &idioma::f("Não consegui mexer no arquivo da configuração.\n{}", &[&e])); false } else { true };
    let usar = |g: &guardadas::Guardada| {
        let Some(t) = Tema::todos().into_iter().find(|t| t.nome == g.cfg.tema) else { return avisar(hw, &idioma::f("O tema {} não está mais instalado, então deixei tudo como estava.", &[&g.cfg.tema])) }; if !deu(guardadas::trocar(&dir, &cfg, &icone, g)) { return; }
        com(|p| { p.cfg = Config { versao_vista: p.cfg.versao_vista.clone(), idioma: p.cfg.idioma, apresentado: true, ..g.cfg.clone() }; p.base = t; p.iniciar = win::imagem(&icone).ok(); p.cfg.salvar(); p.refazer(); p.montar(); titulos::ligar(p.cfg.titulos, &p.tema) });
    };
    match id {
        ajustes::GUARDAR => {
            let (nome, muda) = ajustes::nome();
            if let Some(g) = muda.and_then(|i| lista.iter().find(|g| g.id == i)) { if nome.is_empty() { return avisar(hw, "Escreva o novo nome primeiro."); } if guardadas::com_nome(&lista, &nome).is_some_and(|o| o.id != g.id) { return avisar(hw, &idioma::f("Já existe uma configuração chamada {}.", &[&nome])); } if deu(guardadas::renomear(&dir, g, &nome)) { ajustes::renomear(None) } return; }
            let nome = if nome.is_empty() { guardadas::nome_novo(&lista, &cfg.tema) } else { nome };
            let n = if let Some(g) = guardadas::com_nome(&lista, &nome) { if !perguntar(hw, &idioma::f("Já existe uma configuração chamada {}. Trocar pela que está em uso agora?", &[&g.nome]), "Trocar") { return; } g.id } else { match guardadas::livre(&dir) { Some(i) => i, None => return avisar(hw, "Já são 99 configurações guardadas. Apague alguma primeiro.") } };
            if deu(guardadas::guardar(&dir, n, &nome, &cfg, &icone)) { ajustes::renomear(None) }
        }
        ajustes::DESISTIR => ajustes::renomear(None), ajustes::VOLTAR => if let Some(g) = guardadas::uma(&dir, guardadas::ANTES) { usar(&g) },
        1001..=1099 => if let Some(g) = qual().filter(|g| !g.atual) { usar(g) }, 1101..=1199 => ajustes::renomear(qual()),
        1201..=1299 => if let Some(g) = qual() { if perguntar(hw, &idioma::f("Apagar a configuração {}? Não dá para desfazer. O que está em uso agora não muda.", &[&g.nome]), "Apagar") { deu(guardadas::apagar(&dir, g.id)); } },
        1301..=1399 => if let Some(g) = qual().filter(|g| !g.atual) { if perguntar(hw, &idioma::f("Trocar o que está guardado em {} pelo que está em uso agora?", &[&g.nome]), "Trocar") { deu(guardadas::guardar(&dir, g.id, &g.nome, &cfg, &icone)); } },
        _ => {}
    }
}
/// Muda uma opcao. Os numeros sao os mesmos no menu e na janela de personalizacao.
pub fn aplicar(id: usize, hw: HWND) {
    let salvo = |f: &dyn Fn(&mut Config, Estilo)| { com(|p| { f(&mut p.cfg, p.tema.estilo); p.mudou() }); };
    match id {
        3 => if let Some(a) = escolher(hw) { if win::imagem(&a).is_ok() && std::fs::copy(&a, arq_icone()).is_ok() { com(|p| p.cfg.icone_inicio = Some(icones::Icone::Imagem)); recarregar_icone() } else { avisar(HWND::default(), "Não consegui abrir essa imagem.") } },
        4 => { let _ = std::fs::remove_file(arq_icone()); com(|p| p.cfg.icone_inicio = None); recarregar_icone() }
        5 => salvo(&|c, e| c.ampliar = Some(!c.ampliar.unwrap_or(e.ampliar()))), 6 => salvo(&|c, e| c.centralizado = Some(!c.centralizado.unwrap_or(e.centro()))),
        7 => { com(|p| p.desligar()); } 8 => { com(|p| p.desligar()); unsafe { PostQuitMessage(0) } }
        9 => { com(|p| { p.cfg.substituir ^= true; p.cfg.salvar(); p.montar() }); }
        12 => executar(Acao::Abrir(modelo::sistema("taskmgr.exe"), vec![])), 13 => executar(Acao::Abrir("ms-settings:taskbar".into(), vec![])),
        14 => { com(|p| { p.cfg.inicio ^= true; p.cfg.salvar(); inicio::tecla(p.cfg.inicio, p.ciclo) }); }
        15 => executar(Acao::Desktop), 16 => executar(Acao::Abrir("https://github.com/VictorKretschmer/lumaero-temas".into(), vec![])),
        ajustes::LICENCAS => { let a = tema::pasta().join("licencas.txt"); match std::fs::write(&a, include_str!("../LICENCAS-DE-TERCEIROS.txt")) { Ok(_) => { win::abrir(a.to_string_lossy().into(), vec![]); } Err(e) => diario::anotar(&format!("licencas: {e}")) } }
        ajustes::REGISTRO => { diario::anotar("registro aberto pela pessoa"); win::abrir(diario::arquivo().to_string_lossy().into(), vec![]); } ajustes::PROCURAR => atualizar::agora(com(|p| p.ciclo).unwrap_or(hw)), ajustes::ENTRAR => entrar_na_nova(), recado::NOVIDADES => { win::abrir(concat!("https://github.com/VictorKretschmer/lumaero/releases/tag/v", env!("CARGO_PKG_VERSION")).into(), vec![]); } ajustes::ATUALIZA => { salvo(&|c, _| c.atualiza ^= true); com(|p| atualizar::ligar(p.cfg.atualiza)); }
        ajustes::COM_WINDOWS => { salvo(&|c, _| c.com_windows ^= true); if let Some(s) = com(|p| p.cfg.com_windows) { instalar::com_o_windows(s) } }
        ajustes::AVISOS => { salvo(&|c, _| c.avisos ^= true); com(|p| { p.modelo.com_avisos = p.cfg.avisos; p.avisos_mudaram() }); }
        ajustes::MANDOS => { salvo(&|c, _| c.mandos ^= true); com(|p| musica::ligar(p.cfg.escuta(p.tema.estilo), p.ciclo)); }
        // a arrumacao da pessoa sai de cena, mas continua guardada
        ajustes::GRUPOS_MAC => { launchpad::usar(None); salvo(&|c, _| c.grupos_mac ^= true) }
        ajustes::SO_TECLA => salvo(&|c, _| c.so_tecla ^= true), ajustes::NO_DESKTOP => salvo(&|c, _| c.fica_no_desktop ^= true), ajustes::RENTE => { com(|p| { p.cfg.rente ^= true; p.cfg.salvar(); p.montar() }); } n @ ajustes::VAO..=ajustes::VAO_FIM => salvo(&|c, _| c.vao = (n - ajustes::VAO) as u8), ajustes::LUZ_TUDO => salvo(&|c, _| c.luz_tudo ^= true),
        ajustes::BANDEJA => { com(|p| { p.cfg.bandeja_toda ^= true; p.cfg.salvar(); p.modelo.banda_toda = p.cfg.bandeja_toda; p.bandeja_mudou() }); }
        17 => salvo(&|c, _| c.espiar ^= true), 71 => { com(|p| { let n = p.base.nome.clone(); p.cfg.aero.remove(&n); (p.cfg.borrao, p.cfg.transparencia) = (None, None); p.mudou() }); }
        ajustes::ESCONDE => { com(|p| { p.cfg.esconder ^= true; p.cfg.salvar(); p.refazer(); if !p.barras.is_empty() { p.montar() } }); }
        n @ (ajustes::LUZ..=ajustes::LUZ_FIM | ajustes::COR_LUZ..=ajustes::COR_LUZ_FIM) => { com(|p| { if n >= ajustes::COR_LUZ { p.cfg.luz_cor = tema::CorLuz::TODOS[(n - ajustes::COR_LUZ).min(2)].0 } else { let l = tema::Luz::TODOS[(n - ajustes::LUZ).min(7)].0; p.cfg.pulso = l != tema::Luz::Nada; if p.cfg.pulso { p.cfg.luz = l } } p.cfg.salvar(); musica::ligar(p.cfg.escuta(p.tema.estilo), p.ciclo); p.musica_mudou() }); }
        ajustes::VIVO => { com(|p| { p.cfg.vidro_vivo ^= true; p.mudou() }); }
        ajustes::LIGA7 => { com(|p| { let tem = p.cfg.aero.contains_key(&p.base.nome); p.pintar7(|q| q.ligada = !tem || !q.ligada); p.mudou() }); }
        n @ ajustes::COR7..=ajustes::VIDRO7 => { com(|p| { p.pintar7(|q| if n == ajustes::VIDRO7 { q.vidro ^= true } else { *q = tema::Aero { vidro: q.vidro, ..tema::Aero::pronta((n - ajustes::COR7).min(15)) } }); p.mudou() }); }
        72 => salvo(&|c, _| c.titulos ^= true),
        ajustes::SONS => { salvo(&|c, _| c.sons ^= true); if com(|p| p.cfg.sons) == Some(true) { sons::tocar(sons::Som::Ligar) } }
        ajustes::OUVIR => { com(|p| sons::provar(p.base.estilo, p.cfg.sons_forca)); }
        n @ ajustes::IDIOMA..=ajustes::IDIOMA_FIM => { let i = idioma::Idioma::TODOS[n - ajustes::IDIOMA].0; idioma::usar(i); com(|p| { p.cfg.idioma = i; p.hora = (String::new(), String::new()); p.mudou(); p.meio_segundo() }); }
        ajustes::SETUP_FIM => return ajustes::fechar(), ajustes::SETUP_MAIS => return aplicar(18, hw),
        ajustes::SALVA_TEMA..=ajustes::IMPORTA | ajustes::APAGA_TEMA..=1799 => { tema_da_pessoa(id, hw) }
        18 | 19 | 230 | ajustes::MOSTRAR_SETUP | ajustes::PAGINA | ajustes::PAGINA_ILHA | ajustes::PAGINA_SOLTO => { let Some((d, area, e)) = com(|p| { let mut q = POINT::default(); unsafe { let _ = GetCursorPos(&mut q); } let area = win::monitor_de(&RECT { left: q.x, top: q.y, right: q.x + 1, bottom: q.y + 1 }).1; let e = p.barras.iter().find(|b| b.monitor.left <= q.x && q.x < b.monitor.right).map_or(1., |b| b.e / b.porte / p.cfg.escala()); (p.dados(), area, e) }) else { return }; return ajustes::abrir(d, match id { 230 => 8, ajustes::MOSTRAR_SETUP => ajustes::SETUP, ajustes::PAGINA_ILHA => ajustes::ILHA, ajustes::PAGINA_SOLTO => ajustes::SOLTO, ajustes::PAGINA => ajustes::GUARDADAS, _ => id - 18 }, area, e); }
        n @ 255..=265 => salvo(&|c, _| c.ao_clicar = AoClicar::TODOS[n - 255].0), n @ 270..=278 => salvo(&|c, _| c.ao_abrir = AoAbrir::TODOS[n - 270].0),
        n @ 40..=42 => { com(|p| { p.cfg.altura = 32 + (n as u32 - 40) * 8; p.cfg.salvar(); p.montar() }); }
        n @ 20..=35 => salvo(&|c, _| c.ao_minimizar = AoMinimizar::TODOS[n - 20].0), 200 => salvo(&|c, _| c.ao_mostrar = None), n @ 284..=299 => salvo(&|c, _| c.ao_mostrar = Some(AoMinimizar::TODOS[n - 284].0)),
        n @ 64..=68 => { com(|p| { p.cfg.encaixe = tema::Encaixe::TODOS[n - 64].0; p.cfg.salvar(); p.montar() }); }
        icones::ID_TODOS => { if let Some(a) = com(|p| p.ciclo) { originais::baixar(hw, a, None) } return; }
        ajustes::CIMA_MEU => if let Some(a) = escolher(hw) { if win::imagem(&a).is_ok() && std::fs::copy(&a, arq_topo()).is_ok() { com(|p| p.cfg.icone_topo = Some(icones::Icone::Imagem)); recarregar_icone() } else { avisar(HWND::default(), "Não consegui abrir essa imagem.") } },
        ajustes::DESFAZER => {
            let Some(c) = ajustes::desfeita() else { return }; let Some(t) = Tema::todos().into_iter().find(|t| t.nome == c.tema) else { return };
            com(|p| { p.cfg = Config { versao_vista: p.cfg.versao_vista.clone(), apresentado: true, ..c }; p.base = t; idioma::usar(p.cfg.idioma); p.cfg.salvar(); p.refazer(); p.montar(); titulos::ligar(p.cfg.titulos, &p.tema); troca::ligar(p.cfg.troca, p.ciclo); inicio::tecla(p.cfg.inicio, p.ciclo); atualizar::ligar(p.cfg.atualiza); instalar::com_o_windows(p.cfg.com_windows); musica::ligar(p.cfg.escuta(p.tema.estilo), p.ciclo) }); recarregar_icone()
        }
        ajustes::CIMA_TEMA => salvo(&|c, _| c.icone_topo = None),
        n @ ajustes::CIMA..ajustes::CIMA_MEU if n - ajustes::CIMA < icones::Icone::TODOS.len() => { let i = icones::Icone::TODOS[n - ajustes::CIMA].0; if i.original() && !originais::tem(i) { MACA.set(false); NO_TOPO.set(true); if let Some(a) = com(|p| p.ciclo) { originais::baixar(hw, a, Some(i)) } return; } salvo(&|c, _| c.icone_topo = Some(i)) }
        n @ icones::ID..icones::ID_TODOS if n - icones::ID < icones::Icone::TODOS.len() => { MACA.set(false); NO_TOPO.set(false); let i = icones::Icone::TODOS[n - icones::ID].0; if i.original() && !originais::tem(i) { if let Some(a) = com(|p| p.ciclo) { originais::baixar(hw, a, Some(i)) } return; } salvo(&|c, _| c.icone_inicio = Some(i)) }
        182 => { com(|p| { p.cfg.etiquetas ^= true; p.cfg.salvar(); p.meio_segundo(); for i in 0..p.barras.len() { p.pintar(i) } }); }
        251 => { salvo(&|c, _| c.anima_janelas ^= true); com(|p| efeito::animar_janelas(p.cfg.anima_janelas)); } 187 => salvo(&|c, _| c.previa_dock ^= true), 281 => salvo(&|c, _| c.recentes ^= true), 282 => salvo(&|c, e| c.botao_tarefas = Some(!c.botao_tarefas.unwrap_or(e.liso()))), 283 => salvo(&|c, e| c.botao_avisos = Some(!c.botao_avisos.unwrap_or(e.liso()))), 231 => salvo(&|c, e| c.botao_busca = Some(!c.botao_busca.unwrap_or(e.lupa()))), 232 => salvo(&|c, _| c.busca_ajustes ^= true),
        n @ (233..=252) => { com(|p| { let c = &mut p.cfg; match n { 233 => { c.flutua ^= true; } 234 => c.flutua_apaga ^= true, 235 => c.flutua_preso ^= true, 236 => c.flutua_frente ^= true, 237..=239 => c.flutua_tam = (n - 237) as u8, 252 => c.flutua_em = None, _ => { c.flutua_forma = flutuante::Forma::TODOS[n - 240].0; c.flutua = true } } c.salvar(); if n == 252 { p.musica.solto = None } if let Some(s) = p.musica.solto.as_ref().filter(|_| n == 236) { s.camada(p.cfg.flutua_frente) } musica::ligar(p.cfg.escuta(p.tema.estilo), p.ciclo); p.musica_mudou() }); }
        268 => por_estante(vec![], false),
        279 => { com(|p| { p.cfg.ilha_cores = Some(!p.cfg.ilha_cores.unwrap_or(p.tema.estilo != Estilo::Mac)); p.mudou() }); }
        n @ (253 | 266 | 267 | 269) => { com(|p| { let q = match n { 269 => &mut p.cfg.ilha_sempre, 253 => &mut p.cfg.ilha, 266 => &mut p.cfg.ilha_solta, _ => &mut p.cfg.ilha_guarda }; *q ^= true; p.cfg.salvar(); if (p.cfg.com_ilha(p.tema.estilo) || matches!(n, 253 | 269)) && !p.barras.is_empty() { p.montar() } }); } 254 => salvo(&|c, _| c.ilha_avisos ^= true),
        189 => { com(|p| { p.cfg.troca ^= true; p.cfg.salvar(); troca::ligar(p.cfg.troca, p.ciclo) }); } n @ (214..=221 | 280) => { com(|p| { p.cfg.troca_formato = tema::Formato::TODOS[if n == 280 { 8 } else { n - 214 }].0; p.cfg.troca = true; p.cfg.salvar(); troca::ligar(true, p.ciclo) }); } n @ 222..=226 => salvo(&|c, _| c.troca_entra = tema::Chegada::TODOS[n - 222].0), 188 => salvo(&|c, _| c.grupos ^= true),
        186 => executar(Acao::Abrir("https://github.com/VictorKretschmer/lumaero".into(), vec![])),
        183 => {
            if !perguntar(hw, "Resetar todas as configurações do Lumaero?\n\nTema, vidro, efeitos, barra, menus, música e ícone do Iniciar voltam ao padrão. As suas configurações guardadas e os apps fixados continuam.\n\nSe mudar de ideia: Minhas configurações, Voltar aos ajustes que eu não tinha guardado.", "Resetar") { return; }
            let (dir, icone) = (pasta_guardadas(), arq_icone()); let Some(cfg) = com(|p| p.cfg.clone()) else { return };
            // sem conseguir guardar o que esta em uso, nada e apagado
            if let Err(e) = guardadas::resetar(&dir, &cfg, &icone) { return avisar(hw, &idioma::f("Não consegui guardar os ajustes de agora, então não mudei nada.\n{}", &[&e])); }
            com(|p| { p.cfg = Config { versao_vista: p.cfg.versao_vista.clone(), idioma: p.cfg.idioma, apresentado: true, ..Config::default() }; p.iniciar = None; if let Some(t) = Tema::todos().into_iter().find(|t| t.nome == p.cfg.tema) { p.base = t } p.cfg.salvar(); p.refazer(); p.montar(); titulos::ligar(p.cfg.titulos, &p.tema) });
        }
        113 => salvo(&|c, _| c.menu_entra = None), n @ 114..=119 => salvo(&|c, _| c.menu_entra = Some(tema::Movimento::TODOS[n - 114].0)), n @ 184..=185 => salvo(&|c, _| c.menu_entra = Some(tema::Movimento::TODOS[n - 178].0)),
        190 => salvo(&|c, _| c.menu_sai = None), n @ 191..=198 => salvo(&|c, _| c.menu_sai = Some(tema::Movimento::TODOS[n - 191].0)),
        n @ 227..=229 => { com(|p| { match n { 227 => p.cfg.musica = Some(!p.cfg.player(p.tema.estilo)), 228 => p.cfg.musica_curta ^= true, _ => { let e = p.tema.estilo; p.cfg.pulso = p.cfg.acende(e) == tema::Luz::Nada; if p.cfg.pulso && p.cfg.acende(e) == tema::Luz::Nada { p.cfg.luz = tema::Luz::Aurora } } } p.cfg.salvar(); musica::ligar(p.cfg.escuta(p.tema.estilo), p.ciclo); p.musica_mudou(); for i in 0..p.barras.len() { p.pintar(i); p.barras[i].acordar() } }); }
        n @ 100..=112 => { com(|p| { p.cfg.menu_inicio = plantas::MenuIni::TODOS[n - 100].0; p.cfg.inicio = true; p.cfg.salvar(); p.aquecer(); inicio::tecla(true, p.ciclo) }); }
        n @ 300..=899 => {
            // o Raiz (e a saida dele) mexe tambem na altura, entao a barra e montada de novo
            let raiz = com(|p| if let Some(t) = Tema::todos().into_iter().nth(n - 300) { let antes = p.cfg.altura; let raiz = t.fiel; p.cfg.trocar_tema(&t); p.base = t; p.mudou(); if p.cfg.altura != antes { p.montar() } inicio::tecla(p.cfg.inicio, p.ciclo); raiz } else { false }) == Some(true);
            // o Raiz usa a bola original; o Mac, a maca na barra de menus (sem mexer no botao do dock)
            let falta = if !raiz || ajustes::em_setup() { None } else { com(|p| match p.tema.estilo { Estilo::Mac => Some(icones::Icone::Apple), Estilo::Win7 => Some(icones::Icone::Win7Original), Estilo::Xp => Some(icones::Icone::XpOriginal), _ => None }).flatten() }.filter(|i| !originais::tem(*i));
            if let Some(f) = falta { MACA.set(f == icones::Icone::Apple); NO_TOPO.set(false); if let Some(d) = com(|p| p.dados()) { ajustes::atualizar(d) } if let Some(a) = com(|p| p.ciclo) { originais::baixar(hw, a, Some(f)) } return; }
        }
        n @ 1000..=1402 => guardada(n, hw),
        n @ 900..=909 => executar(Acao::Abrir(SISTEMA[n - 900].2.into(), vec![])), n @ 951..=955 => inicio::energizar(n - 950), n @ 960..=965 => executar(Acao::Abrir(ATALHOS[n - 960].2.into(), vec![])), n @ 976..=978 => win::organizar(n - 976), 979 => { com(|p| if let Some(v) = &p.musica.volume { v.calar() }); }
        _ => {}
    }
    if let Some(d) = com(|p| p.dados()) { ajustes::atualizar(d) }
}
/// Uma das reguas da janela de personalizacao andou; so grava quando a pessoa solta.
pub fn ajustar_vidro(id: usize, v: u8, fim: bool) { let d = com(|p| { let f = v as f32 / 100.; match id { ajustes::BORRAO => p.cfg.borrao = Some(v), ajustes::FORCA7 => p.pintar7(|q| q.a = f), ajustes::MATIZ => p.pintar7(|q| q.h = f), ajustes::SATURA => p.pintar7(|q| q.s = f), ajustes::BRILHO => p.pintar7(|q| q.v = f), ajustes::ZOOM => { p.cfg.zoom = v; if fim { p.cfg.salvar() } for i in 0..p.barras.len() { p.pintar(i) } return p.dados(); } ajustes::SONS_FORCA => { p.cfg.sons_forca = v; sons::ligar(p.cfg.sons, p.base.estilo, v); if fim { p.cfg.salvar(); sons::provar(p.base.estilo, v) } return p.dados(); } ajustes::FORCA_LUZ => { p.cfg.luz_forca = v; if fim { p.cfg.salvar() } return p.dados(); } _ => p.cfg.transparencia = Some(v) } if fim { p.mudou() } else { p.refazer() } p.dados() }); if let Some(d) = d { ajustes::atualizar(d) } }
fn recarregar_icone() { com(|p| { p.iniciar = win::imagem(&arq_icone()).ok(); let topo = imagem_de_cima(&p.cfg); for b in &mut p.barras { b.icone_iniciar(if b.papel == Papel::Topo { &topo } else { &p.iniciar }) } p.mudou() }); }
/// Caixa de abrir ou, com um nome sugerido, de salvar.
fn arquivo(dono: HWND, tipo: &str, filtro: &str, titulo: &str, sugere: Option<&str>) -> Option<PathBuf> {
    let mut b = [0u16; 1024]; if let Some(s) = sugere { for (o, c) in b.iter_mut().zip(s.chars().map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { '-' } else { c }).collect::<String>().encode_utf16().take(200)) { *o = c } }
    let filtro: Vec<u16> = format!("{}\0{filtro}\0\0", idioma::t(tipo)).encode_utf16().collect(); let titulo = windows::core::HSTRING::from(idioma::t(titulo));
    let mut o = OPENFILENAMEW { lStructSize: size_of::<OPENFILENAMEW>() as u32, hwndOwner: dono, lpstrFilter: PCWSTR(filtro.as_ptr()), lpstrFile: PWSTR(b.as_mut_ptr()), nMaxFile: 1024, lpstrTitle: PCWSTR(titulo.as_ptr()), lpstrDefExt: if sugere.is_some() { w!("json") } else { PCWSTR::null() }, Flags: OFN_NOCHANGEDIR | if sugere.is_some() { OFN_OVERWRITEPROMPT } else { OFN_FILEMUSTEXIST }, ..Default::default() };
    unsafe { if sugere.is_some() { GetSaveFileNameW(&mut o) } else { GetOpenFileNameW(&mut o) }.as_bool().then(|| PathBuf::from(String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]))) }
}
fn escolher(dono: HWND) -> Option<PathBuf> { arquivo(dono, "Imagens", "*.png;*.jpg;*.jpeg;*.ico;*.bmp;*.gif", "Imagem do botão Iniciar", None) }
/// Criar, mandar, receber e apagar temas da pessoa.
fn tema_da_pessoa(id: usize, hw: HWND) {
    let dir = tema::pasta().join("temas"); let dela = Tema::dela(); let usar = |nome: &str| if let Some(i) = Tema::todos().iter().position(|t| t.nome == nome) { aplicar(300 + i, hw) };
    let nosso = |nome: &str| Tema::todos().iter().any(|t| t.nome == nome) && !dela.iter().any(|d| d.1.nome == nome); let salva = |t: &Tema| match t.guardar(&dir) { Ok(()) => true, Err(e) => { avisar(hw, &idioma::f("Não consegui salvar o tema.\n{}", &[&e])); false } };
    match id {
        ajustes::SALVA_TEMA => {
            let Some((t, salvo)) = ajustes::obra() else { return }; if t.nome.is_empty() { return avisar(hw, "Dê um nome ao tema primeiro."); } if nosso(&t.nome) { return avisar(hw, "Já existe um tema do Lumaero com esse nome. Escolha outro."); }
            if dela.iter().any(|d| d.1.nome == t.nome) && salvo.as_ref() != Some(&t.nome) && !perguntar(hw, &idioma::f("Já existe um tema chamado {}. Trocar por este?", &[&t.nome]), "Trocar") { return; } if salva(&t) { ajustes::obra_salva(&t); usar(&t.nome) }
        }
        ajustes::EXPORTA => { let Some((mut t, _)) = ajustes::obra() else { return }; if t.nome.is_empty() { t.nome = idioma::t("Meu tema").into() } if let Some(a) = arquivo(hw, "Tema do Lumaero", "*.json", "Salvar o tema", Some(&t.nome)) { if let Err(e) = std::fs::write(a, t.escrito()) { avisar(hw, &idioma::f("Não consegui salvar o tema.\n{}", &[&e])) } } }
        ajustes::IMPORTA => {
            let Some(a) = arquivo(hw, "Tema do Lumaero", "*.json", "Abrir um tema", None) else { return }; let Some(mut t) = Tema::recebido(&a) else { return avisar(hw, "Esse arquivo não é um tema do Lumaero.") };
            let base: String = t.nome.chars().take(34).collect(); let ts = Tema::todos(); if ts.iter().any(|x| x.nome == t.nome) { t.nome = (2..).map(|i| format!("{base} ({i})")).find(|n| !ts.iter().any(|x| x.nome == *n)).unwrap_or_default() } if salva(&t) { usar(&t.nome) }
        }
        n => if let Some((a, t)) = dela.get(n - ajustes::APAGA_TEMA) { if perguntar(hw, &idioma::f("Apagar o tema {}? Não dá para desfazer.", &[&t.nome]), "Apagar") { let em_uso = com(|p| p.cfg.tema == t.nome) == Some(true); if std::fs::remove_file(a).is_ok() && em_uso { usar(tema::PADRAO) } } }
    }
}

// ---------- mensagens do Windows ----------
fn xy(l: LPARAM) -> (i32, i32) { ((l.0 & 0xffff) as i16 as i32, (l.0 >> 16 & 0xffff) as i16 as i32) }

unsafe extern "system" fn proc_barra(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (x, y) = xy(l);
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        // em cima da caixa de pesquisar o ponteiro vira o de texto; no botao da lupa, nao
        WM_SETCURSOR if l.0 as u32 & 0xffff == HTCLIENT => { let mut q = POINT::default(); let _ = GetCursorPos(&mut q); let _ = ScreenToClient(hw, &mut q); let t = com(|p| p.i(hw).is_some_and(|i| { let b = &p.barras[i]; b.na_caixa(q.x as f32 / b.e) })); win::ponteiro(if t == Some(true) { IDC_IBEAM } else { IDC_ARROW }); return LRESULT(1); }
        WM_MOUSEMOVE => { com(|p| if let Some(i) = p.i(hw) {
            if !p.barras[i].rastreia { p.barras[i].rastreia = true; let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 }); }
            if wp.0 & 1 == 0 { p.largar_icone(i); } if !p.levar(i, x) { p.mexer(i, x) }
        }); }
        WM_MOUSELEAVE => { com(|p| if let Some(i) = p.i(hw).filter(|i| !p.barras[*i].levando()) { p.parar_espiada(); p.barras[i].rastreia = false; p.barras[i].sair() }); }
        WM_TIMER if wp.0 == CENA => { com(|p| if let Some(i) = p.i(hw) { p.barras[i].pintar_cena(&p.tema) }); }
        WM_TIMER => { com(|p| if let Some(i) = p.i(hw) { p.quadro(i) }); }
        WM_LBUTTONDOWN | WM_MBUTTONDOWN => { com(|p| if let Some(i) = p.i(hw) { let a = p.barras[i].alvo(x as f32 / p.barras[i].e, &p.tema); p.barras[i].apertar(a) });
            if m == WM_LBUTTONDOWN && com(|p| p.i(hw).is_some_and(|i| { let b = &mut p.barras[i]; b.pegar(x as f32 / b.e, &p.modelo.apps) })) == Some(true) { SetCapture(hw); } }
        WM_CAPTURECHANGED => { com(|p| if let Some(i) = p.i(hw) { p.largar_icone(i); }); }
        WM_LBUTTONUP | WM_MBUTTONUP => {
            let mut r = RECT::default(); let _ = GetClientRect(hw, &mut r); let fora = x < 0 || y < 0 || x >= r.right || y >= r.bottom;
            let foi = com(|p| p.i(hw).is_some_and(|i| { let foi = p.largar_icone(i); if fora { p.barras[i].rastreia = false; p.barras[i].sair() } foi })) == Some(true); if GetCapture() == hw { let _ = ReleaseCapture(); } if foi || fora { return LRESULT(0); }
            // a maca abre o menu do sistema
            if com(|p| p.i(hw).is_some_and(|i| { let b = &mut p.barras[i]; let sim = b.papel == Papel::Topo && matches!(b.alvo(x as f32 / b.e, &p.tema), Alvo::Iniciar | Alvo::Nome); if sim { b.largar() } sim })) == Some(true) { menu(hw, x); return LRESULT(0); }
            let a = com(|p| p.i(hw).map(|i| p.soltar_botao(i, x, m == WM_MBUTTONUP))).flatten(); executar(a.unwrap_or(Acao::Nada)) }
        WM_RBUTTONUP => menu(hw, x), WM_MOUSEWHEEL if com(|p| p.i(hw).is_some_and(|i| p.barras[i].sobre == Alvo::Sistema)) == Some(true) => volume(wp),
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}

unsafe extern "system" fn proc_previa(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (x, y) = xy(l);
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => { if com(|p| if let Some(v) = &p.previa { v.pintar() }).is_none() { return DefWindowProcW(hw, m, wp, l); } }
        WM_LBUTTONDOWN => { if com(|p| p.previa.as_mut().is_some_and(|v| v.apertar(x, y))) == Some(true) { SetCapture(hw); } }
        WM_LBUTTONUP if com(|p| p.previa.as_mut().is_some_and(|v| v.largar(x, y))) == Some(true) => { let _ = ReleaseCapture(); }
        WM_MOUSEMOVE => { com(|p| if let Some(v) = &mut p.previa { v.apontar(x, y, wp.0 & 1 != 0); let q = v.qual(x, y); v.mexer(q) }); }
        WM_TIMER => { com(|p| if p.previa.as_mut().is_some_and(|v| v.passo()) { p.previa = None } else { p.encolher_previa() }); }
        WM_LBUTTONUP | WM_MBUTTONUP => { let a = com(|p| { let v = p.previa.as_mut()?; let i = v.qual(x, y)?; let r = Some(if m == WM_MBUTTONUP || v.no_xis(i, x, y) { Acao::Fechar(v.janelas[i]) } else { Acao::Ativar(v.janelas[i]) }); if let Some(Acao::Fechar(j)) = r { v.vai_fechar(j) } else { v.fechar() } r }).flatten(); executar(a.unwrap_or(Acao::Nada)) }
        WM_DESTROY => { let _ = RevokeDragDrop(hw); }
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}

/// Botao direito no player.
fn menu_da_musica(hw: HWND) {
    if menu::aberto() { return menu::cancelar(); } let Some((f, nome, tema, area, e, desce, cfg)) = com(|p| { p.previa = None; let i = p.barras.iter().position(|b| b.tocador.as_ref().is_some_and(|t| t.hwnd == hw))?; let f = p.musica.faixa.clone()?; let n = p.app_da_musica().map_or_else(|| musica::nome_da_fonte(&f.fonte), |i| p.modelo.apps[i].nome.clone()); let b = &p.barras[i]; let m = b.monitor; let desce = b.papel == Papel::Topo; let v = (5. * b.e) as i32; let area = if desce { RECT { left: m.left + 4, top: b.base + 3, right: m.right - 4, bottom: m.bottom - 4 } } else { RECT { left: m.left + 4, top: m.top + 4, right: m.right - 4, bottom: b.topo(&p.tema) - v } }; Some((f, n, p.tema.clone(), area, b.e / b.porte, desce, p.cfg.clone())) }).flatten() else { return };
    let mut m = vec![Item::novo(1, &idioma::f("Mostrar {}", &[&nome])).simb("\u{E8A7}")]; if f.fontes.len() > 1 { m.push(Item::com("Controlar outro programa", "\u{E8AB}", f.fontes.iter().enumerate().map(|(i, x)| Item::novo(1000 + i, &musica::nome_da_fonte(x)).marca(*x == f.fonte)).collect())) }
    m.extend([Item::linha(), Item::novo(228, "Player pequeno").marca(cfg.musica_curta), Item::com("Luz da música na barra", "\u{E793}", tema::Luz::TODOS.iter().enumerate().map(|(i, (l, n))| Item::novo(ajustes::LUZ + i, n).marca(if cfg.pulso { cfg.luz == *l } else { *l == tema::Luz::Nada })).collect()), Item::linha(), Item::novo(227, "Esconder o player").simb("\u{ED1A}"), Item::novo(230, "Opções de música...").simb("\u{E771}")]);
    let mut q = POINT::default(); unsafe { let _ = GetCursorPos(&mut q); } match menu::mostrar(q.x - 20, if desce { area.top } else { area.bottom }, area, e, &tema, m) { 0 => {} 1 => executar(com(|p| p.ir_para_a_fonte()).unwrap_or(Acao::Nada)), n if n >= 1000 => musica::pedir(musica::Pedido::Fonte(f.fontes[n - 1000].clone())), n => aplicar(n, hw) }
}
fn volume(wp: WPARAM) { let d = (wp.0 >> 16) as i16 as f32 / 120. * 0.02; com(|p| { p.musica.som.get_or_insert_with(musica::Medidor::novo).volume(d); }); }
unsafe extern "system" fn proc_musica(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (x, _) = xy(l); let meu = |p: &Prog| p.barras.iter().position(|b| b.tocador.as_ref().is_some_and(|t| t.hwnd == hw));
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE | WM_MOUSELEAVE => { com(|p| if let Some(i) = meu(p) { let t = p.barras[i].tocador.as_mut().unwrap(); if m == WM_MOUSEMOVE && !t.rastreia { t.rastreia = true; let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 }); } if t.mexer((m == WM_MOUSEMOVE).then_some(x)) { p.fechar_previa(); p.bater() } }); }
        WM_LBUTTONDOWN => { com(|p| if let Some(i) = meu(p) { p.barras[i].tocador.as_mut().unwrap().apertar(x); p.bater() }); }
        WM_LBUTTONUP => { let a = com(|p| { let i = meu(p)?; let b = p.barras[i].tocador.as_mut().unwrap().largar(x)?; p.bater(); Some(p.tocar(b, Some(i), 0.)) }).flatten(); executar(a.unwrap_or(Acao::Nada)) }
        WM_RBUTTONUP => menu_da_musica(hw), WM_MOUSEWHEEL => volume(wp),
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}
fn menu_do_solto() {
    if menu::aberto() { return menu::cancelar(); } let Some((f, nome, tema, area, e, cfg)) = com(|p| { let s = p.musica.solto.as_ref()?; let f = p.musica.faixa.clone()?; let n = p.app_da_musica().map_or_else(|| musica::nome_da_fonte(&f.fonte), |i| p.modelo.apps[i].nome.clone()); let a = win::monitor_de(&s.monitor()).1; Some((f, n, p.tema.clone(), RECT { left: a.left + 4, top: a.top + 4, right: a.right - 4, bottom: a.bottom - 4 }, s.e / p.cfg.flutua_escala(), p.cfg.clone())) }).flatten() else { return };
    let mut m = vec![Item::com("Formato", "\u{E790}", flutuante::Forma::TODOS.iter().enumerate().map(|(i, (d, n))| Item::novo(240 + i, n).marca(cfg.flutua_forma == *d)).collect()), Item::com("Tamanho", "\u{E740}", ["Pequeno", "Médio", "Grande"].iter().enumerate().map(|(i, n)| Item::novo(237 + i, n).marca(cfg.flutua_tam as usize == i)).collect()), Item::linha(), Item::novo(236, "Na frente das janelas").marca(cfg.flutua_frente), Item::novo(234, "Mais transparente sem o mouse").marca(cfg.flutua_apaga), Item::novo(235, "Prender no lugar").marca(cfg.flutua_preso), Item::linha(), Item::novo(1, &idioma::f("Mostrar {}", &[&nome])).simb("\u{E8A7}")];
    if f.fontes.len() > 1 { m.push(Item::com("Controlar outro programa", "\u{E8AB}", f.fontes.iter().enumerate().map(|(i, x)| Item::novo(1000 + i, &musica::nome_da_fonte(x)).marca(*x == f.fonte)).collect())) } m.extend([Item::novo(233, "Esconder este player").simb("\u{ED1A}"), Item::novo(ajustes::PAGINA_SOLTO, "Opções deste player...").simb("\u{E771}")]);
    let mut q = POINT::default(); unsafe { let _ = GetCursorPos(&mut q); } match menu::mostrar(q.x, q.y, area, e, &tema, m) { 0 => {} 1 => executar(com(|p| p.ir_para_a_fonte()).unwrap_or(Acao::Nada)), n if n >= 1000 => musica::pedir(musica::Pedido::Fonte(f.fontes[n - 1000].clone())), n => aplicar(n, HWND::default()) }
}
unsafe extern "system" fn proc_flutua(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (x, y) = xy(l); let no = |f: &mut dyn FnMut(&mut flutuante::Flutuante, &musica::Faixa, bool)| { com(|p| { if let (Some(s), Some(q)) = (p.musica.solto.as_mut().filter(|s| s.hwnd == hw), &p.musica.faixa) { f(s, q, p.cfg.flutua_preso); p.bater() } }); };
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE => no(&mut |s, _, _| { if !s.rastreia { s.rastreia = true; let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 }); } s.mexer(Some((x, y))) }), WM_MOUSELEAVE => no(&mut |s, _, _| s.mexer(None)),
        WM_LBUTTONDOWN => { no(&mut |s, f, preso| s.apertar(x, y, f, preso)); SetCapture(hw); }
        WM_LBUTTONUP => { let mut r = (None, None); no(&mut |s, _, _| r = s.largar(x, y)); if GetCapture() == hw { let _ = ReleaseCapture(); } if r.1.is_some() { com(|p| { p.cfg.flutua_em = r.1; p.cfg.salvar(); p.arrumar_solto() }); } if let Some((b, k)) = r.0 { executar(com(|p| p.tocar(b, None, k)).unwrap_or(Acao::Nada)) } }
        WM_CAPTURECHANGED => no(&mut |s, _, _| s.soltar()), WM_RBUTTONUP => menu_do_solto(), WM_MOUSEWHEEL => volume(wp),
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}
/// Botao direito na ilha.
fn menu_da_ilha(hw: HWND) {
    if menu::aberto() { return menu::cancelar(); } let Some((f, nome, tema, area, e, (cfg, tem_arq))) = com(|p| { p.previa = None; let b = p.barras.iter().find(|b| b.ilha.as_ref().is_some_and(|i| i.hwnd == hw))?; let f = p.musica.faixa.clone(); let n = p.app_da_musica().map(|i| p.modelo.apps[i].nome.clone()).or(f.as_ref().map(|f| musica::nome_da_fonte(&f.fonte))).unwrap_or_default(); let m = b.monitor; Some((f, n, p.tema.clone(), RECT { left: m.left + 4, top: if b.papel == Papel::Topo { b.base + 3 } else { m.top + (30. * b.e / b.porte) as i32 }, right: m.right - 4, bottom: m.bottom - 4 }, b.e / b.porte, (p.cfg.clone(), !p.musica.estante.is_empty()))) }).flatten() else { return };
    let mut m = vec![]; let fontes = f.map(|f| (f.fonte, f.fontes)); if let Some((qual, todas)) = &fontes { m.push(Item::novo(1, &idioma::f("Mostrar {}", &[&nome])).simb("\u{E8A7}")); if todas.len() > 1 { m.push(Item::com("Controlar outro programa", "\u{E8AB}", todas.iter().enumerate().map(|(i, x)| Item::novo(1000 + i, &musica::nome_da_fonte(x)).marca(x == qual)).collect())) } m.push(Item::linha()) }
    if tem_arq { m.extend([Item::novo(268, "Esvaziar arquivos guardados").simb("\u{E711}"), Item::linha()]) }
    m.extend([Item::novo(266, "Solta da borda, como no iPhone").marca(cfg.ilha_solta), Item::novo(267, "Guardar arquivos soltos aqui").marca(cfg.ilha_guarda), Item::novo(254, "Avisar volume, bateria e apps").marca(cfg.ilha_avisos), Item::novo(279, "Cores do tema").marca(cfg.ilha_cores.unwrap_or(tema.estilo != Estilo::Mac)), Item::novo(if tema.estilo.capsula() { 253 } else { 269 }, "Esconder a ilha").simb("\u{ED1A}"), Item::novo(ajustes::PAGINA_ILHA, "Opções da ilha...").simb("\u{E771}")]);
    let mut q = POINT::default(); unsafe { let _ = GetCursorPos(&mut q); } match menu::mostrar(q.x - 20, q.y.max(area.top), area, e, &tema, m) { 0 => {} 1 => executar(com(|p| p.ir_para_a_fonte()).unwrap_or(Acao::Nada)), n if n >= 1000 => if let Some((_, t)) = fontes { musica::pedir(musica::Pedido::Fonte(t[n - 1000].clone())) }, n => aplicar(n, hw) }
}
unsafe extern "system" fn proc_ilha(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let r = gestos_da_ilha(hw, m, wp, l); if matches!(m, WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP) { com(|p| if let Some(q) = p.barras.iter_mut().filter_map(|b| b.ilha.as_mut()).find(|q| q.hwnd == hw).and_then(|q| q.pedido.take()) { p.mandar(hw.0 as isize, q) }); } r
}
unsafe fn gestos_da_ilha(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (x, y) = xy(l); let na = |f: &mut dyn FnMut(&mut ilha::Ilha, &Musica, &Tema)| { com(|p| { if let Some(i) = p.barras.iter_mut().filter(|b| !b.tela).filter_map(|b| b.ilha.as_mut()).find(|i| i.hwnd == hw) { f(i, &p.musica, &p.tema) } }); };
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_TIMER if wp.0 == ilha::QUADRO => na(&mut |i, m, t| i.passo(m.faixa.as_ref(), m.som.as_ref(), t)), WM_TIMER => { let _ = KillTimer(Some(hw), wp.0); na(&mut |i, _, _| i.acordar()) }
        WM_MOUSEMOVE => { com(|p| p.fechar_previa()); na(&mut |i, _, _| { if !i.rastreia { i.rastreia = true; let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 }); } i.mexer(Some((x, y))) }); let mut fora = None; na(&mut |i, _, _| fora = i.puxar_fora(x, y)); if let Some(c) = fora { let _ = ReleaseCapture(); levar(hw, c) } } WM_MOUSELEAVE => na(&mut |i, _, _| i.mexer(None)),
        WM_LBUTTONDOWN => { na(&mut |i, m, _| i.apertar(x, y, m.faixa.as_ref())); SetCapture(hw); }
        WM_LBUTTONUP => {
            let (mut era, mut arq) = (false, None); na(&mut |i, _, _| if let Some(c) = i.largar_arquivo(x, y) { era = true; arq = Some((c, i.caminhos(c))) });
            if era { if GetCapture() == hw { let _ = ReleaseCapture(); } match arq { Some((ilha::Cel::Limpar, _)) => por_estante(vec![], false), Some((ilha::Cel::Um(_), c)) => for c in ainda_existem(c) { executar(Acao::Abrir(c, vec![])) }, _ => {} } return LRESULT(0); }
            let (mut r, mut j) = (None, None); na(&mut |i, _, _| { r = i.largar(x, y); if r.is_some() { j = i.chamando(); if j.is_some() { i.dispensar() } } }); if GetCapture() == hw { let _ = ReleaseCapture(); }
            if let Some(j) = j { executar(Acao::Trazer(j)) } else if let Some((b, k)) = r { executar(com(|p| p.tocar(b, None, k)).unwrap_or(Acao::Nada)) }
        }
        WM_CAPTURECHANGED => na(&mut |i, _, _| i.soltar()), WM_RBUTTONUP => menu_da_ilha(hw), WM_MOUSEWHEEL => volume(wp),
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}
unsafe extern "system" fn proc_painel(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (x, y) = xy(l);
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize), WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => { if com(|p| p.musica.painel.as_ref().map(|v| v.pintar())).flatten().is_none() { return DefWindowProcW(hw, m, wp, l); } }
        WM_TIMER => { com(|p| { let f = p.musica.faixa.clone().unwrap_or_default(); if p.musica.painel.as_mut().is_some_and(|v| v.passo(&f, &p.tema)) { p.musica.painel = None } }); }
        WM_MOUSEMOVE => { com(|p| if let Some(v) = &mut p.musica.painel { v.mexer(x, y) }); }
        WM_LBUTTONDOWN => { if com(|p| { let f = p.musica.faixa.clone()?; Some(p.musica.painel.as_mut()?.apertar(x, y, &f)) }).flatten() == Some(true) { SetCapture(hw); } }
        WM_LBUTTONUP => { let a = com(|p| { let (b, k) = p.musica.painel.as_mut()?.largar(x, y)?; Some(p.tocar(b, None, k)) }).flatten(); if GetCapture() == hw { let _ = ReleaseCapture(); } executar(a.unwrap_or(Acao::Nada)) }
        WM_CAPTURECHANGED => { com(|p| if let Some(v) = &mut p.musica.painel { v.desistir() }); } WM_MOUSEWHEEL => volume(wp),
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}

/// O botao de minimizar da nossa janela usa a mesma animacao que a barra.
/// Traz uma janela sem ter clicado no icone dela (Alt+Tab, ilha, player). Minimizada, ela sai do icone; aberta, so passa para a frente, como no Mac.
pub fn subir(j: isize) { if unsafe { IsIconic(win::h(j)) }.as_bool() && com(|p| p.mirar_janela(j)) == Some(true) { efeito::ativar(j) } else { win::ativar(win::h(j)) } }
pub fn baixar(h: HWND) { let j = h.0 as isize; if com(|p| p.mirar_janela(j)) == Some(true) { efeito::minimizar(j) } else { win::minimizar(h) } }
/// Mouse no botao de minimizar de um app: a animacao ja fica pronta atras da janela.
fn olhar_botao() { match win::no_minimizar() { Some(j) if efeito::quente() == j => {} Some(j) if com(|p| !p.barras.is_empty() && p.mirar_janela(j)) == Some(true) => efeito::aquecer(j), _ => if efeito::quente() != 0 { efeito::esfriar() } } }
/// O clique pode chegar antes da proxima olhada.
unsafe extern "system" fn apertou(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) { olhar_botao() }
unsafe extern "system" fn minimizou(_: HWINEVENTHOOK, _: u32, hw: HWND, obj: i32, _: i32, _: u32, _: u32) { let j = hw.0 as isize; if obj == 0 && com(|p| p.mirar_janela(j)) == Some(true) { efeito::sumiu(j) } }

unsafe extern "system" fn veio_para_frente(_: HWINEVENTHOOK, _: u32, hw: HWND, _: i32, _: i32, _: u32, _: u32) {
    let n = win::nossa(hw);
    // com um programa de administrador na frente o gancho do teclado nao ve a tecla Windows; a pesquisa do Windows vindo para a frente avisa
    if !n { match original::frente(hw, inicio::aberto(), inicio::fechou_ha()) { original::Faz::Abre => { if let Some(c) = com(|p| p.ciclo) { let _ = PostMessageW(Some(c), inicio::TECLA, WPARAM(0), LPARAM(0)); } return; } original::Faz::Fecha => return inicio::fechar(), _ => {} } troca::usada(hw) } com(|p| p.frente_mudou(n)); vidro::acompanhar() }

/// Clique em um app aberto: minimiza a janela dele que esta em uso; se nenhuma esta, abre a primeira. As outras ficam na miniatura.
/// No meio de uma animacao, o clique so muda o sentido dela. `baixada`: a que o clique anterior minimizou volta antes da primeira.
fn clicada(js: &[isize], uso: isize, rumo: Option<(isize, bool)>, baixada: isize) -> (isize, bool) { if let Some(r) = rumo { r } else if js.contains(&uso) { (uso, true) } else if js.contains(&baixada) { (baixada, false) } else { (js[0], false) } }
fn clicar_no_app(js: &[isize]) -> Acao { let b = Some(efeito::baixada()).filter(|j| unsafe { IsIconic(win::h(*j)) }.as_bool()).unwrap_or(0); match clicada(js, win::em_uso(), efeito::rumo(js), b) { (j, true) => Acao::Minimizar(j), (j, false) => Acao::Ativar(j) } }
fn maca() -> icones::Icone { if originais::tem(icones::Icone::Apple) { icones::Icone::Apple } else { icones::Icone::Folha } }
thread_local! { /// O icone que esta sendo baixado vai para a barra de cima, e nao para o Iniciar.
    static NO_TOPO: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
thread_local! { static MACA: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
thread_local! { static CASCA: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
unsafe extern "system" fn proc_ciclo(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_TIMER if wp.0 == 2 => { let _ = KillTimer(Some(hw), 2); com(|p| if !p.barras.is_empty() && p.medir_telas() != p.telas { p.montar() }); }
        WM_TIMER if wp.0 == 3 => { com(|p| { p.limpar_o_topo(); p.encostar(false); p.conferir_telas(false); let mut q = POINT::default(); let _ = GetCursorPos(&mut q); p.recolher(q) }); olhar_botao() }
        WM_TIMER if wp.0 == 4 => { let _ = KillTimer(Some(hw), 4); troca::mostrar() }
        WM_TIMER if wp.0 == 5 => { com(|p| p.batida()); }
        WM_TIMER if wp.0 == 6 => { let _ = KillTimer(Some(hw), 6); trocar_versao() }
        WM_TIMER => { com(|p| if !p.barras.is_empty() { p.meio_segundo() }); // a versao nova so entra com o PC parado e sem nada em tela cheia
            // o aviso aparece uma vez, so com alguem mexendo no PC e nada em tela cheia
            if let Some(v) = atualizar::para_avisar() { if instalar::parado() < 20 && com(|p| { let livre = !p.barras.is_empty() && !p.barras.iter().any(|b| b.tela); if livre { p.recado(recado::Recado::Pronta(v)) } livre }) == Some(true) { atualizar::avisado() } }
            if atualizar::pronta() && instalar::parado() > 180 && com(|p| p.espera % 20 == 0 && !p.barras.iter().any(|b| b.tela) && !p.musica.faixa.as_ref().is_some_and(|f| f.tocando)) == Some(true) { entrar_na_nova() } }
        troca::AVISO if matches!(wp.0, troca::PROXIMA | troca::ANTERIOR) && !troca::aberta() => { com(|p| p.trocar_janela(wp.0 == troca::ANTERIOR, l.0 != 0)); SetTimer(Some(hw), 4, troca::ESPERA, None); }
        troca::AVISO => troca::pedir(wp.0), musica::AVISO => { com(|p| if !p.barras.is_empty() { p.musica_mudou() }); }
        ilha::VOLUME => { com(|p| p.volume_mudou(wp.0 as f32 / 1000., l.0 != 0)); }
        inicio::TECLA if wp.0 == 0 && !inicio::aberto() && { let mut q = POINT::default(); let _ = GetCursorPos(&mut q); com(|p| p.chamar_barra(q)) == Some(true) } => {}
        inicio::TECLA => executar(if wp.0 == 0 { Acao::Inicio(None) } else { com(|p| p.numero(wp.0 - 1, l.0 != 0)).unwrap_or(Acao::Nada) }),
        originais::AVISO => {
            originais::esquecer(); let (falhas, qual) = (wp.0, l.0 as usize); let topo = NO_TOPO.take(); com(|p| { if falhas == 0 && qual > 0 && !MACA.take() { let i = Some(icones::Icone::TODOS[qual - 1].0); if topo { p.cfg.icone_topo = i } else { p.cfg.icone_inicio = i } } p.mudou() }); if let Some(d) = com(|p| p.dados()) { ajustes::atualizar(d) }
            if falhas > 0 { std::thread::spawn(move || { let s = if qual > 0 { "Não consegui baixar o ícone, ou o arquivo não era o esperado. Nada foi trocado.".to_string() } else { idioma::f("{} ícones não vieram, ou o arquivo não era o esperado. Os outros já estão prontos.", &[&falhas]) }; MessageBoxW(None, &windows::core::HSTRING::from(s), w!("Lumaero"), MB_ICONWARNING | MB_SETFOREGROUND); }); }
        }
        instalar::SAIR => aplicar(8, hw), recado::AVISO => aplicar(wp.0, hw), atualizar::AVISO => { if let Some(d) = com(|p| p.dados()) { ajustes::atualizar(d) } }
        inicio::MUDOU => { com(|p| { p.conferir_telas(false); for b in &mut p.barras { b.acordar() } }); }
        m if m == CASCA.get() && m != 0 => if wp.0 == 0x8006 { com(|p| p.chamou(l.0)); }, // uma janela piscou
        avisos::AVISO => { com(|p| p.avisos_mudaram()); }
        bandeja::AVISO => { com(|p| p.bandeja_mudou()); }
        WM_HOTKEY => { com(|p| if p.barras.is_empty() { p.meio_segundo(); p.montar(); if p.cfg.titulos { titulos::ligar(true, &p.tema) } } else { p.desligar() }); }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => { SetTimer(Some(hw), 2, 700, None); } // espera o Windows acabar de arrumar os monitores
        _ => return DefWindowProcW(hw, m, wp, l),
    }
    LRESULT(0)
}

fn classe(nome: PCWSTR, f: WNDPROC) { unsafe { RegisterClassW(&WNDCLASSW { lpfnWndProc: f, hInstance: GetModuleHandleW(None).unwrap().into(), lpszClassName: nome, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0), ..Default::default() }); } }
#[cfg(test)] pub use proc_vidro as vidro_de_teste;
pub unsafe extern "system" fn proc_vidro(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(hw, m, wp, l) }

/// Reabre o programa, que ja foi trocado no disco.
fn entrar_na_nova() { com(|p| p.recado(recado::Recado::Trocando)); if let Some(c) = com(|p| p.ciclo) { unsafe { SetTimer(Some(c), 6, 900, None); } } }
fn trocar_versao() { if let Ok(e) = std::env::current_exe() { instalar::abrir(&e.with_file_name("lumaero.exe")); aplicar(8, HWND::default()) } }
const GENERICOS: [(u32, u32); 8] = [(0xFFC94A, 0xF08C1A), (0x7BD88F, 0x2E9E5B), (0xFF7A9A, 0xD63A6A), (0x6BC8FF, 0x1F7BE0), (0xA78BFA, 0x6D45DC), (0x5EEAD4, 0x149A92), (0xFF9B7A, 0xDB4B2B), (0xE8EDF3, 0xA9B4C2)];
/// Icones que nao imitam nenhum programa: um quadrado colorido com um desenho simples. O ultimo e a lixeira.
fn generico(i: usize, lado: i32) -> Vec<u8> {
    let Ok(p) = desenho::Pincel::novo(lado, lado, 1.) else { return vec![0; (lado * lado * 4) as usize] }; let l = lado as f32; let r = |x: f32, y: f32, w: f32, a: f32| desenho::Ret::novo(x * l, y * l, w * l, a * l); let c = |h: u32| { let f = |d: u32| ((h >> d) & 255) as f32 / 255.; tema::Cor { r: f(16), g: f(8), b: f(0), a: 1. } }; let b = tema::Cor::BRANCO; let q = |z, raio: f32| p.cheio(z, raio * l, b, b);
    p.comecar(); let z = r(0.08, 0.08, 0.84, 0.84); p.cheio(z, l * 0.2, c(GENERICOS[i].0), c(GENERICOS[i].1)); p.cheio(r(0.08, 0.08, 0.84, 0.36), l * 0.2, b.com(0.3), b.com(0.05));
    match i {
        0 => { q(r(0.24, 0.3, 0.24, 0.12), 0.03); q(r(0.24, 0.36, 0.52, 0.34), 0.05) }
        1 => for y in [0.32, 0.47, 0.62] { q(r(0.27, y, if y > 0.6 { 0.28 } else { 0.46 }, 0.07), 0.03) },
        2 => { p.disco(l * 0.39, l * 0.65, l * 0.1, l * 0.08, b, b); q(r(0.44, 0.27, 0.055, 0.38), 0.); q(r(0.44, 0.27, 0.25, 0.1), 0.02) }
        3 => for (x, y) in [(0.27, 0.52), (0.44, 0.38), (0.61, 0.28)] { q(r(x, y, 0.12, 0.72 - y), 0.02) },
        4 => { q(r(0.25, 0.29, 0.5, 0.33), 0.1); p.poligono(&[(l * 0.34, l * 0.58), (l * 0.52, l * 0.58), (l * 0.34, l * 0.75)], b, b) }
        5 => { p.disco(l * 0.64, l * 0.35, l * 0.07, l * 0.07, b, b); p.poligono(&[(l * 0.22, l * 0.72), (l * 0.42, l * 0.4), (l * 0.56, l * 0.6), (l * 0.64, l * 0.5), (l * 0.78, l * 0.72)], b, b) }
        6 => p.poligono(&[(l * 0.38, l * 0.29), (l * 0.73, l * 0.5), (l * 0.38, l * 0.71)], b, b),
        _ => { let k = c(0x5B6878); p.cheio(r(0.27, 0.3, 0.46, 0.07), l * 0.02, k, k); p.cheio(r(0.42, 0.24, 0.16, 0.06), l * 0.02, k, k); p.cheio(r(0.32, 0.4, 0.36, 0.36), l * 0.05, k, k) }
    }
    p.terminar(); p.sup.pixels().to_vec()
}
/// Apps inventados, para imagens que vao a publico.
fn inventado() -> Modelo {
    // apps inventados, com icones feitos aqui
    let mut m = Modelo::com_apps(["Arquivos", "Notas", "Música", "Gráficos", "Chat", "Fotos", "Vídeos"].iter().map(|n| App::de_programa(n, "")).collect());
    for (i, a) in m.apps.iter_mut().enumerate() { let c = |h: u32| { let f = |d: u32| ((h >> d) & 255) as f32 / 255.; tema::Cor { r: f(16), g: f(8), b: f(0), a: 1. } }; a.id = a.nome.clone(); a.cor = c(GENERICOS[i].0); for (v, l) in [(&mut a.p, modelo::PEQ), (&mut a.m, modelo::MED), (&mut a.g, modelo::GRD)] { *v = generico(i, l) } }
    barra::LIXO_DESENHADO.set(Some(generico(7, modelo::GRD)));
    for (i, a) in m.apps.iter_mut().enumerate() { if i % 2 == 0 { a.janelas = vec![i as isize + 1; 1 + i / 4] } } m.ativa = 1; m
}
/// Imagem com todos os temas, usando apps inventados.
fn folha(arq: &Path) -> Result<()> {
    let m = inventado();
    let (w, a, vao, col) = (820usize, 132usize, 14usize, 2usize); let nome = 28usize; let ts = Tema::todos(); let (larg, alt) = (col * (w + vao) + vao, ts.len().div_ceil(col) * (a + nome + vao) + vao); let mut out = vec![255u8; larg * alt * 4]; let letras = desenho::Pincel::novo(w as i32, nome as i32, 1.)?;
    for (k, t) in ts.iter().enumerate() {
        // logos de sistemas nao podem ir na imagem
        let mut cfg = Config::default(); cfg.trocar_tema(t); let i = cfg.icone(false, t.estilo); if i.original() && !(i == icones::Icone::XpOriginal && !originais::tem(i)) { cfg.icone_inicio = Some(icones::Icone::Folha) }
        let Some(px) = barra::retrato(t, &cfg, &m, w as i32, a as i32, 1., &("12:00".into(), "01/01/2027".into()), &(String::new(), "sex. 1 de jan.  12:00".into()), Some(None)) else { continue }; let (x0, y0) = (vao + (k % col) * (w + vao), vao + (k / col) * (a + nome + vao));
        letras.comecar(); letras.texto(&t.nome, desenho::Ret::novo(2., 2., w as f32 - 4., nome as f32 - 4.), 15., true, false, tema::Cor { r: 0.12, g: 0.2, b: 0.32, a: 1. }); letras.terminar();
        for (i, q) in letras.sup.pixels().chunks_exact(4).enumerate() { let d = ((y0 + a + i / w) * larg + x0 + i % w) * 4; for c in 0..3 { out[d + c] = (q[c] as u32 + 255 - q[3] as u32).min(255) as u8 } }
        for y in 0..a { let d = ((y0 + y) * larg + x0) * 4; out[d..d + w * 4].copy_from_slice(&px[y * w * 4..][..w * 4]) }
    }
    win::salvar_png(arq, &out, larg as u32, alt as u32)
}

fn main() -> Result<()> {
    unsafe {
        let args: Vec<String> = std::env::args().collect(); let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); OleInitialize(None)?; idioma::usar(Config::ler().idioma);
        if args.len() == 3 && args[1] == "--folha" { return folha(Path::new(&args[2])); }
        if args.len() == 4 && args[1] == "--vigia" { win::vigiar(args[2].parse().unwrap_or(0), args[3].parse().unwrap_or(0)); titulos::limpar_restos(); return Ok(()); }
        if args.len() == 2 && args[1] == "--icones" { let _ = inicio::entregar_icones(); return Ok(()); }
        if args.len() == 2 && args[1] == "--remover" { instalar::remover(); return Ok(()); }
        if args.len() == 4 && args[1] == "--limpar" { instalar::limpar(args[2].parse().unwrap_or(0), args[3] == "tudo"); return Ok(()); }
        if args.len() == 2 && args[1] == "--instalar" { match instalar::instalar(false) { Ok(e) => instalar::abrir(&e), Err(e) => { diario::anotar(&format!("a instalacao falhou: {e}")); eprintln!("{e}"); std::process::exit(1) } } return Ok(()); }
        if args.len() == 3 && args[1] == "--depois" { instalar::depois_de(args[2].parse().unwrap_or(0)) } else if instalar::oferecer() { return Ok(()); }
        let _unica = CreateMutexW(None, true, w!("Lumaero-unica"))?; if GetLastError() == ERROR_ALREADY_EXISTS { return Ok(()); }
        diario::vigiar(); titulos::limpar_restos(); original::valer(); win::menus_escuros(); classe(w!("LumaeroVidro"), Some(proc_vidro)); classe(w!("LumaeroPergunta"), Some(pergunta::procedimento)); classe(w!("LumaeroBarra"), Some(proc_barra)); classe(w!("LumaeroPrevia"), Some(proc_previa)); classe(w!("LumaeroAvisos"), Some(avisos::procedimento)); classe(w!("LumaeroMusica"), Some(proc_musica)); classe(w!("LumaeroPainel"), Some(proc_painel)); classe(w!("LumaeroFlutua"), Some(proc_flutua)); classe(w!("LumaeroIlha"), Some(proc_ilha)); classe(w!("LumaeroTroca"), Some(troca::procedimento)); classe(w!("LumaeroAjustes"), Some(ajustes::procedimento)); classe(w!("LumaeroTitulo"), Some(titulos::procedimento)); classe(w!("LumaeroCiclo"), Some(proc_ciclo)); classe(w!("LumaeroInicio"), Some(inicio::procedimento)); inicio::atualizar_lista(); classe(w!("LumaeroRecado"), Some(recado::procedimento)); classe(w!("LumaeroMenu"), Some(menu::procedimento)); classe(w!("LumaeroEfeito"), Some(efeito::procedimento)); classe(w!("Shell_TrayWnd"), Some(bandeja::procedimento));
        let ciclo = janela(w!("LumaeroCiclo"), WINDOW_EX_STYLE(0), None)?; let mut p = Prog::novo(ciclo); win::criar_vigia(p.estado); p.montar(); if p.cfg.titulos { titulos::ligar(true, &p.tema) } let ciclo = p.ciclo; atualizar::ligar(p.cfg.atualiza); instalar::com_o_windows(p.cfg.com_windows); PROG.set(Some(p)); atualizar::vigiar(ciclo); if instalar::aqui() { instalar::registrar() }
        let _ = RegisterHotKey(Some(ciclo), 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'B' as u32); SetTimer(Some(ciclo), 1, 500, None); SetTimer(Some(ciclo), 3, 140, None); CASCA.set(RegisterWindowMessageW(w!("SHELLHOOK"))); let _ = RegisterShellHookWindow(ciclo);
        let _gancho = SetWinEventHook(EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZESTART, None, Some(minimizou), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        let _aperto = SetWinEventHook(EVENT_SYSTEM_CAPTURESTART, EVENT_SYSTEM_CAPTURESTART, None, Some(apertou), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        vidro::vigiar();
        let _frente = SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(veio_para_frente), 0, 0, WINEVENT_OUTOFCONTEXT);
        // na primeira vez, as boas-vindas; fechar no X tambem vale como visto
        if com(|p| { let novo = !p.cfg.apresentado; p.cfg.apresentado = true; p.refazer(); if novo { p.cfg.salvar() } novo }) == Some(true) { aplicar(ajustes::MOSTRAR_SETUP, ciclo) } let v = env!("CARGO_PKG_VERSION"); if let Some(Some(antes)) = com(|p| (p.cfg.versao_vista != v).then(|| { let a = std::mem::replace(&mut p.cfg.versao_vista, v.into()); p.cfg.salvar(); a })) { if !ajustes::em_setup() && !antes.is_empty() { com(|p| p.recado(recado::Recado::Entrou(v.into()))); } } sons::tocar(sons::Som::Ligar);
        let mut m = MSG::default(); while GetMessageW(&mut m, None, 0, 0).as_bool() { let _ = TranslateMessage(&m); win::despachar(&m); }
        PROG.set(None); Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    /// Com varias janelas o clique ja abre a primeira, sem parar na miniatura.
    #[test] fn clique_abre_a_primeira() { let c = |js: &[isize], uso| clicada(js, uso, None, 0); assert_eq!(c(&[7, 9], 3), (7, false)); assert_eq!(c(&[7, 9], 9), (9, true)); assert_eq!(c(&[7], 7), (7, true)); assert_eq!(c(&[7], 0), (7, false)) }
    /// Clicar sem parar alterna a mesma janela, mesmo no meio da animacao.
    #[test] fn cliques_seguidos() { let js = [7, 9]; assert_eq!(clicada(&js, 3, Some((9, false)), 9), (9, false)); assert_eq!(clicada(&js, 3, Some((9, true)), 9), (9, true)); assert_eq!(clicada(&js, 3, None, 9), (9, false)); assert_eq!(clicada(&js, 3, None, 5), (7, false)) }
    /// Abrir e fechar menus muitas vezes nao pode acumular memoria: cargo test menu_memoria -- --ignored --nocapture
    #[test] #[ignore] fn menu_memoria() {
        unsafe {
            let _ = OleInitialize(None); classe(w!("LumaeroInicio"), Some(inicio::procedimento)); classe(w!("LumaeroVidro"), Some(proc_vidro)); classe(w!("LumaeroAjustes"), Some(ajustes::procedimento)); inicio::atualizar_lista(); let temas = Tema::todos();
            let bomba = |ms: u128| { let i = Instant::now(); let mut m = MSG::default(); while i.elapsed().as_millis() < ms { while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); } std::thread::sleep(Duration::from_millis(2)) } }; bomba(1500);
            let mem = || { let s = std::process::Command::new("powershell").args(["-NoProfile", "-Command", &format!("(Get-Process -Id {}).PrivateMemorySize64", std::process::id())]).output().unwrap(); String::from_utf8_lossy(&s.stdout).trim().parse::<f64>().unwrap_or(0.) / 1048576. }; println!("inicio {:.0} MB", mem()); { let t = &temas[0]; let m = Modelo::com_apps(vec![]); for t in std::iter::repeat_n(t, 40) { let _ = barra::retrato(t, &Config::default(), &m, 560, 180, 1., &("12:00".into(), "x".into()), &("".into(), "x".into()), None); } println!("40 pinceis {:.0} MB", mem()); }
            let tela = RECT { left: -9000, top: 0, right: -7080, bottom: 1080 }; let area = RECT { left: -9000, top: 0, right: -8000, bottom: 900 };
            let fig = || inicio::peso_das_figuras(); for q in [plantas::MenuIni::Win10, plantas::MenuIni::Win7, plantas::MenuIni::Launchpad, plantas::MenuIni::Metro, plantas::MenuIni::Xp] { inicio::aquecer(q, vec![1., 40. / 32.], vec![]); bomba(3500); println!("aquecido {q:?} {:.0} MB, figuras {:?} (KB)", mem(), fig()); }
            for _ in 0..3 { for t in &temas { let m = Modelo::com_apps(vec![]); let _ = barra::retrato(t, &Config::default(), &m, 1366, 180, 1., &("12:00".into(), "x".into()), &("".into(), "x".into()), None); } println!("todos os temas {:.0} MB", mem()) } for v in 0..2 { for (n, q) in [("metro", plantas::MenuIni::Metro), ("launchpad", plantas::MenuIni::Launchpad), ("win7", plantas::MenuIni::Win7)] { for _ in 0..4 { inicio::alternar(inicio::Origem { na_barra: false, x: -8900, topo: 1048, teto: tela.top, solta: false, acima: 0, mon: tela, e: 1., entra: None, sai: None, agrupa: true }, q, vec![], &temas[0], icones::Icone::Folha, &None); bomba(450); inicio::fechar(); bomba(270) } println!("volta {v} {n}: {:.0} MB", mem()) }
                for k in 0..4 { ajustes::abrir(ajustes::Dados { cfg: Config::default(), tema: temas[k].clone(), temas: temas.clone(), icone: icones::Icone::Folha, guardadas: vec![], antes: false, renomeia: None, obra: None, dela: vec![] }, 6, area, 1.); bomba(300); ajustes::fechar(); bomba(200) } println!("volta {v} ajustes: {:.0} MB", mem()) }
        }
    }
    /// Gasto de cada menu Iniciar aberto e parado, fora da tela: cargo test menu_parado -- --ignored --nocapture
    #[test] #[ignore] fn menu_parado() {
        unsafe {
            use windows::Win32::System::Threading::{GetCurrentThread, GetThreadTimes}; let _ = OleInitialize(None); classe(w!("LumaeroInicio"), Some(inicio::procedimento)); classe(w!("LumaeroVidro"), Some(proc_vidro)); inicio::atualizar_lista();
            let cpu = || { let mut f = [FILETIME::default(); 4]; let [a, b, c, d] = &mut f; let _ = GetThreadTimes(GetCurrentThread(), a, b, c, d); (f[2].dwLowDateTime as f64 + f[3].dwLowDateTime as f64) / 1e4 };
            let bomba = |ms: u128| { let i = Instant::now(); let mut m = MSG::default(); while i.elapsed().as_millis() < ms { while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); } std::thread::sleep(Duration::from_millis(2)) } }; bomba(1500);
            for (q, _) in &plantas::MenuIni::TODOS[1..] { inicio::alternar(inicio::Origem { na_barra: false, x: -8900, topo: 1048, teto: 0, solta: false, acima: 0, mon: RECT { left: -9000, top: 0, right: -7080, bottom: 1080 }, e: 1., entra: None, sai: None, agrupa: true }, *q, vec![], &Tema::todos()[0], icones::Icone::Folha, &None); let a = cpu(); bomba(900); let b = cpu(); bomba(1200); println!("{q:?}: abrir {:.0} ms, parado {:.1}% de um nucleo", b - a, (cpu() - b) / 12.); inicio::fechar(); bomba(280) }
        }
    }
    /// Mensagens de mouse de verdade em duas barras escondidas: arrastar troca a ordem nas duas e grava; soltar fora nao clica.
    #[test] fn arrastar_pela_janela() {
        unsafe {
            let _ = OleInitialize(None); classe(w!("LumaeroBarraTeste"), Some(proc_barra)); let arq = tema::pasta().join("fixados.json"); let _ = std::fs::remove_file(&arq);
            let apps = (0..6).map(|i| { let mut a = App::de_programa(&i.to_string(), &modelo::sistema("notepad.exe")); a.id = i.to_string(); a.fixo = i != 5; a }).collect(); let base = Tema::todos()[0].clone(); let cfg = Config::default();
            let telas = [RECT { left: -9000, top: 0, right: -7080, bottom: 1080 }, RECT { left: -7080, top: 0, right: -5714, bottom: 768 }]; let hs: Vec<HWND> = telas.iter().map(|r| CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED, w!("LumaeroBarraTeste"), w!(""), WS_POPUP, r.left, r.bottom - crate::barra::TELA as i32, r.right - r.left, crate::barra::TELA as i32, None, None, None, None).unwrap()).collect();
            let mut p = Prog { cfg, lancados: vec![], frente: Default::default(), encaixe: (0., 0., 0.), tema: base.clone(), base, espiando: false, modelo: Modelo::com_apps(apps), barras: telas.iter().zip(&hs).map(|(r, h)| Barra::nova(*h, vec![], *r, r.bottom, 1.).unwrap()).collect(), previa: None, iniciar: None, hora: agora(), ciclo: HWND::default(), telas: vec![], estado: 0, espera: 0, musica: Default::default() }; for i in 0..2 { p.pintar(i) } PROG.set(Some(p));
            let meio = |i: usize, n: usize| com(|p| (p.barras[i].m.cel[n].x + p.barras[i].m.cel[n].w / 2.) as i32).unwrap(); let ordem = || com(|p| p.modelo.apps.iter().map(|a| a.id.clone()).collect::<String>()).unwrap(); let manda = |h: HWND, m: u32, x: i32, y: i32, b: usize| { SendMessageW(h, m, Some(WPARAM(b)), Some(LPARAM((y as isize) << 16 | (x as isize & 0xffff)))); };
            let arrasta = |i: usize, de: i32, ate: i32, y: i32| { manda(hs[i], WM_MOUSEMOVE, de, 90, 0); manda(hs[i], WM_LBUTTONDOWN, de, 90, 1); for k in 1..=12 { manda(hs[i], WM_MOUSEMOVE, de + (ate - de) * k / 12, 90, 1); com(|p| p.quadro(i)); } if let Ok(d) = std::env::var("SAIDA") { com(|p| { let s = &p.barras[i].pincel.sup; let mut px = s.pixels().to_vec(); for q in px.chunks_exact_mut(4) { let a = 1. - q[3] as f32 / 255.; for (c, f) in [150., 110., 60.].iter().enumerate() { q[c] = (q[c] as f32 + f * a).min(255.) as u8 } q[3] = 255 } win::salvar_png(Path::new(&format!("{d}/arrasto{i}.png")), &px, s.w as u32, s.a as u32).unwrap() }); } manda(hs[i], WM_LBUTTONUP, ate, y, 0); };
            arrasta(0, meio(0, 0), meio(0, 3) + 4, 90); assert_eq!(ordem(), "123045"); let n = registro::Nossos::ler(); assert_eq!(n.ordem, ["1", "2", "3", "0", "4"]); // so os fixados ficam gravados
            arrasta(1, meio(1, 4), meio(1, 1) - 4, -300); assert_eq!(ordem(), "142305"); assert!(com(|p| !p.barras[1].levando() && !p.barras[1].dentro).unwrap()); assert!(GetCapture() != hs[1]);
            // botao solto sem a barra saber (outro programa roubou o mouse): o arrasto termina sozinho
            manda(hs[0], WM_LBUTTONDOWN, meio(0, 2), 90, 1); manda(hs[0], WM_MOUSEMOVE, meio(0, 2) + 20, 90, 1); assert!(com(|p| p.barras[0].levando()).unwrap()); manda(hs[0], WM_MOUSEMOVE, meio(0, 2), 90, 0); assert!(!com(|p| p.barras[0].levando()).unwrap());
            PROG.set(None); for h in hs { let _ = DestroyWindow(h); } let _ = std::fs::remove_file(arq);
        }
    }
    /// O player em uma barra de verdade, sobre um fundo nosso: aparece, acende, recebe cliques e abre o painel. SAIDA=pasta cargo test player_ao_vivo -- --ignored --nocapture
    /// Barra, nome e miniatura de cada sistema sobre uma foto, no segundo monitor: SAIDA=pasta FOTO=arquivo cargo test fidelidade_ao_vivo -- --ignored
    #[test] #[ignore] fn fidelidade_ao_vivo() { unsafe {
        use composto::prova::{bombear, cria, foto}; let _ = OleInitialize(None); for (n, f) in [(w!("LumaeroVidro"), proc_vidro as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT), (w!("LumaeroBarra"), proc_barra), (w!("LumaeroPrevia"), proc_previa), (w!("LumaeroCicloTeste"), proc_ciclo)] { classe(n, Some(f)) }
        thread_local! { static QUADRO: std::cell::RefCell<Option<win::Superficie>> = const { std::cell::RefCell::new(None) }; } unsafe extern "system" fn quadro(h: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { if m == WM_PAINT { let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(h, &mut ps); QUADRO.with_borrow(|s| if let Some(s) = s { let _ = BitBlt(dc, 0, 0, s.w, s.a, Some(s.dc), 0, 0, SRCCOPY); }); let _ = EndPaint(h, &ps); return LRESULT(0) } DefWindowProcW(h, m, a, l) }
        let mon = RECT { left: 2000, top: 420, right: 3200, bottom: 900 }; let (w, h) = (1200i32, 480i32); let (px, iw, ih) = win::imagem_ate(std::path::Path::new(&std::env::var("FOTO").unwrap()), 1200., true).unwrap(); let s = win::Superficie::nova(w, h).unwrap(); let tela = std::slice::from_raw_parts_mut(s.pixels().as_ptr() as *mut u8, s.pixels().len()); for (i, q) in tela.chunks_exact_mut(4).enumerate() { let (x, y) = (i as u32 % w as u32 * iw / w as u32, i as u32 / w as u32 * ih / h as u32); q.copy_from_slice(&px[((y * iw + x) * 4) as usize..][..4]) } QUADRO.set(Some(s));
        let atras = cria(WINDOW_EX_STYLE(0), mon.left, mon.top, w, h, 0); SetWindowLongPtrW(atras, GWLP_WNDPROC, quadro as *const () as isize); let _ = InvalidateRect(Some(atras), None, false); let alheia = cria(WINDOW_EX_STYLE(0), 2560, 480, 320, 200, 1); let temas = Tema::todos();
        for nome in ["Windows 7 Raiz", "Vista Preto", "Windows XP", "Windows 8", "Windows 10", "Windows 10 Claro", "Windows 11 Claro", "Windows 11 Escuro", "Mac Claro", "Liquid Glass", "Aquário"] {
            let base = temas.iter().find(|t| t.nome == nome).unwrap().clone(); let mac = base.estilo == Estilo::Mac; let ciclo = janela(w!("LumaeroCicloTeste"), WINDOW_EX_STYLE(0), None).unwrap(); let mut cfg = Config { substituir: false, ilha: false, ..Default::default() }; cfg.trocar_tema(&base); (cfg.substituir, cfg.ilha) = (false, false); let e = cfg.escala() * base.estilo.porte(); let apps: Vec<App> = ["mspaint.exe", "notepad.exe", "cmd.exe", "taskmgr.exe"].iter().enumerate().map(|(i, n)| { let mut a = App::de_programa(["Paint", "Bloco de Notas", "Prompt", "Gerenciador"][i], &modelo::sistema(n)); a.id = i.to_string(); if i == 1 { a.janelas = vec![alheia.0 as isize] } a }).collect();
            let p = Prog { cfg, lancados: vec![], frente: Default::default(), encaixe: (0., 0., 0.), tema: base.clone(), base, espiando: false, modelo: Modelo::com_apps(apps), barras: vec![], previa: None, iniciar: None, hora: ("19:50".into(), "29/12/2026".into()), ciclo, telas: vec![], estado: 0, espera: 0, musica: Default::default() }; let (r, red) = (p.tema.receita(), p.tema.estilo.redondo());
            let v0 = Vidro::novo(None, true, red, r).unwrap(); let v1 = Vidro::novo(Some(v0.hwnd), true, red, r).unwrap(); let ce = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT | WS_EX_LAYERED, Some(v1.hwnd)).unwrap(); let pu = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT | WS_EX_LAYERED, Some(ce)).unwrap(); let hw = janela(w!("LumaeroBarra"), WS_EX_LAYERED, Some(pu)).unwrap();
            let mut p = p; let mut b = Barra::nova(hw, vec![v0, v1], mon, mon.bottom - if mac { 8 } else { 0 }, e).unwrap(); (b.cena, b.pulso, b.porte) = (ce, pu, p.cfg.porte(&p.tema)); b.tipo_iniciar = p.cfg.icone(false, p.tema.estilo); if mac { b.papel = Papel::Dock; b.lixeira() } b.aplicar_tema(&p.tema); p.barras.push(b); p.pintar(0); let _ = ShowWindow(hw, SW_SHOWNOACTIVATE); PROG.set(Some(p)); bombear(350);
            let arq = nome.replace(' ', "_"); for (k, i) in [(0, 0usize), (1, 1)] { com(|p| { let b = &p.barras[0]; let x = ((b.m.cel[i].x + b.m.cel[i].w / 2.) * b.e) as i32; p.barras[0].dentro = true; p.mexer(0, x); p.barras[0].parado = None; p.barras[0].acordar(); if i == 1 { p.barras[0].parado = Some(Instant::now()); p.abrir_previa(0) } }); bombear(if i == 1 { 330 } else { 420 }); if k == 0 { com(|p| p.pintar(0)); } foto(mon.left, mon.bottom - 260, 760, 260, &format!("fi{k}_{arq}")) }
            foto(mon.left, mon.bottom - 60, w, 60, &format!("fib_{arq}")); let p = PROG.take().unwrap(); drop(p); let _ = DestroyWindow(ciclo); bombear(60)
        }
        for h in [alheia, atras] { let _ = DestroyWindow(h); }
    } }
    #[test] #[ignore] fn abrir_e_fechar_ao_vivo() { unsafe {
        use composto::prova::bombear; let _ = OleInitialize(None); for (n, f) in [(w!("LumaeroVidro"), proc_vidro as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT), (w!("LumaeroBarra"), proc_barra), (w!("LumaeroPrevia"), proc_previa), (w!("LumaeroCicloTeste"), proc_ciclo)] { classe(n, Some(f)) }
        let mon = RECT { left: 1920, top: 195, right: 3286, bottom: 963 }; let base = Tema::todos().into_iter().find(|t| t.nome == "Windows 7 Azul").unwrap(); let ciclo = janela(w!("LumaeroCicloTeste"), WINDOW_EX_STYLE(0), None).unwrap(); let e = base.estilo.porte();
        // tres janelas de outro programa, no segundo monitor, sem tomar o teclado
        let forma = "Add-Type -Ref System.Windows.Forms,System.Drawing 'public class Q : System.Windows.Forms.Form { protected override bool ShowWithoutActivation { get { return true; } } }'; 0..2 | % { $f=New-Object Q; $f.Text='Teste do Lumaero'; $f.StartPosition='Manual'; $f.Left=2000+60*$_; $f.Top=260+40*$_; $f.Width=420; $f.Height=260; $f.Show() }; $t=New-Object System.Windows.Forms.Timer; $t.Interval=25000; $t.Add_Tick({[Environment]::Exit(0)}); $t.Start(); [System.Windows.Forms.Application]::Run()";
        let mut outro = std::process::Command::new("powershell").args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", forma]).spawn().unwrap(); let dele = || win::janelas().into_iter().filter(|j| win::titulo(win::h(*j)) == "Teste do Lumaero").collect::<Vec<_>>(); let t0 = Instant::now(); while dele().len() < 3 && t0.elapsed().as_secs() < 15 { std::thread::sleep(Duration::from_millis(50)) } let js = dele(); assert_eq!(js.len(), 3);
        let mut p = Prog { cfg: Config { substituir: false, ilha: false, ..Default::default() }, lancados: vec![], frente: Default::default(), encaixe: (0., 0., 0.), tema: base.clone(), base, espiando: false, modelo: Modelo::com_apps(vec![App::de_programa("Nada", "C:\\nao-existe\\nada.exe")]), barras: vec![], previa: None, iniciar: None, hora: agora(), ciclo, telas: vec![], estado: 0, espera: 0, musica: Default::default() };
        let v = Vidro::novo(None, true, true, p.tema.receita()).unwrap(); let hw = janela(w!("LumaeroBarra"), WS_EX_LAYERED, Some(v.hwnd)).unwrap(); let mut b = Barra::nova(hw, vec![v], mon, mon.bottom - 60, e).unwrap(); b.aplicar_tema(&p.tema); p.barras.push(b); let hora = p.hora.0.clone(); p.modelo.atualizar(&hora); p.pintar(0);
        // app fechado: quatro cliques seguidos abrem uma vez so
        let n0 = p.modelo.apps.iter().position(|a| a.nome == "Nada").unwrap(); let c = p.barras[0].m.cel[n0]; let x = ((c.x + c.w / 2.) * e) as i32; let abriu = (0..4).filter(|_| matches!(p.soltar_botao(0, x, false), Acao::Abrir(..))).count(); assert_eq!(abriu, 1); assert!(matches!(p.soltar_botao(0, x, true), Acao::Abrir(..)), "o botao do meio sempre abre outro");
        let n = p.modelo.apps.iter().position(|a| a.janelas.contains(&js[0])).unwrap(); assert_eq!(p.modelo.apps[n].janelas.len(), 3); p.abrir_previa_de(0, n); PROG.set(Some(p));
        let espera = |ms: u128| { let i = Instant::now(); while i.elapsed().as_millis() < ms { bombear(8); com(|p| if let Some(v) = &mut p.previa { v.segurar() }); } }; let quantas = || com(|p| p.previa.as_ref().filter(|v| !v.saindo()).map_or(0, |v| v.janelas.len())).unwrap(); espera(500); assert_eq!(quantas(), 3);
        for resta in [2, 1] { let j = com(|p| { let v = p.previa.as_mut().unwrap(); let j = v.janelas[0]; v.vai_fechar(j); j }).unwrap(); assert_eq!(quantas(), resta + 1, "o painel sumiu"); win::fechar(win::h(j)); espera(700); println!("fechou uma: {} na miniatura", quantas()); assert_eq!(quantas(), resta); }
        let j = com(|p| { let v = p.previa.as_mut().unwrap(); let j = v.janelas[0]; v.vai_fechar(j); j }).unwrap(); win::fechar(win::h(j)); espera(500); assert!(com(|p| p.previa.is_none()).unwrap(), "a ultima leva o painel junto"); PROG.set(None); let _ = outro.kill();
    } }
    #[test] #[ignore] fn player_ao_vivo() { unsafe {
        use composto::prova::{bombear, cria, foto}; use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes}; let _ = OleInitialize(None);
        for (n, f) in [(w!("LumaeroVidro"), proc_vidro as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT), (w!("LumaeroBarra"), proc_barra), (w!("LumaeroMusica"), proc_musica), (w!("LumaeroPainel"), proc_painel), (w!("LumaeroFlutua"), proc_flutua), (w!("LumaeroCicloTeste"), proc_ciclo)] { classe(n, Some(f)) }
        let mon = RECT { left: 2100, top: 220, right: 3100, bottom: 840 }; let fundo = cria(WINDOW_EX_STYLE(0), 2100, 220, 1000, 620, 1); let temas = Tema::todos(); let l = 64u32; let px: Vec<u8> = (0..l * l).flat_map(|i| [40, (i / l * 3) as u8, 250, 255]).collect(); let cor = modelo::cor_media(&px); let capa = std::sync::Arc::new(musica::Capa { px, lado: l, cor });
        let media = |x: i32, y: i32, w: i32, h: i32| { let s = win::Superficie::nova(w, h).unwrap(); let t = GetDC(None); let _ = BitBlt(s.dc, 0, 0, w, h, Some(t), x, y, SRCCOPY); ReleaseDC(None, t); let mut v = [0u64; 3]; for q in s.pixels().chunks_exact(4) { for c in 0..3 { v[c] += q[c] as u64 } } v.map(|c| c as f32 / (w * h) as f32) };
        for nome in ["Windows 7 Azul", "Revitalizado Noite", "Mac Escuro"] {
            let base = temas.iter().find(|t| t.nome == nome).unwrap().clone(); let mac = base.estilo == Estilo::Mac; let ciclo = janela(w!("LumaeroCicloTeste"), WINDOW_EX_STYLE(0), None).unwrap(); let e = base.estilo.porte();
            let mut p = Prog { cfg: Config { substituir: false, ilha: false, musica: Some(true), ..Default::default() }, lancados: vec![], frente: Default::default(), encaixe: (0., 0., 0.), tema: base.clone(), base, espiando: false, modelo: Modelo::com_apps(["notepad.exe", "cmd.exe", "taskmgr.exe"].iter().map(|n| App::de_programa(n, &modelo::sistema(n))).collect()), barras: vec![], previa: None, iniciar: None, hora: agora(), ciclo, telas: vec![], estado: 0, espera: 0, musica: Default::default() };
            let r = p.tema.receita(); let v0 = Vidro::novo(None, true, true, r).unwrap(); let v1 = Vidro::novo(Some(v0.hwnd), true, true, r).unwrap(); let ce = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT | WS_EX_LAYERED, Some(v1.hwnd)).unwrap(); let pu = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT | WS_EX_LAYERED, Some(ce)).unwrap(); let hw = janela(w!("LumaeroBarra"), WS_EX_LAYERED, Some(pu)).unwrap();
            let mut b = Barra::nova(hw, vec![v0, v1], mon, mon.bottom, e).unwrap(); (b.cena, b.pulso, b.porte, b.flutua) = (ce, pu, e, !mac); if mac { b.papel = Papel::Dock } else { b.tocador = p.novo_tocador(hw, e) } b.aplicar_tema(&p.tema); p.barras.push(b); if mac { let t = p.barra_de_menus(mon, 0.875).unwrap(); p.barras.push(t) }
            for i in 0..p.barras.len() { p.pintar(i); let _ = ShowWindow(p.barras[i].hwnd, SW_SHOWNOACTIVATE); } PROG.set(Some(p)); bombear(300); assert!(com(|p| !IsWindowVisible(p.barras.iter().find_map(|b| b.tocador.as_ref()).unwrap().hwnd).as_bool()).unwrap(), "player sem musica");
            // chega uma musica: o mesmo caminho de verdade, com o relogio de 33 ms
            musica::por_de_teste(Some(musica::Faixa::de_teste("Céu de vidro", "Banda Aurora", Some(capa.clone())))); com(|p| p.musica_mudou()); bombear(700);
            let (tk, lugar, fim) = com(|p| { let b = p.barras.iter().find(|b| b.tocador.is_some()).unwrap(); let t = b.tocador.as_ref().unwrap(); (t.hwnd, t.lugar(), b.m.cel.last().map_or(0, |c| mon.left + (c.dir() * b.e) as i32)) }).unwrap(); let mut z = RECT::default(); let _ = GetWindowRect(tk, &mut z); println!("{nome}: player em {z:?}"); assert!(IsWindowVisible(tk).as_bool() && z == lugar && z.left >= fim && z.right <= mon.right && z.bottom <= mon.bottom);
            let _ = KillTimer(Some(ciclo), 5); let atras = || { let v = com(|p| p.barras[0].vidros[0].hwnd).unwrap(); let _ = SetWindowPos(fundo, Some(v), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER); }; let pulsa = |f: f32| { atras(); com(|p| { let t = p.tema.clone(); let s = { let mut s = luz::Som::exemplo(0.); s.b.fill(f); (s.nivel, s.bate) = (f, f); s }; let q = luz::Quadro { luz: tema::Luz::Clarao, som: &s, forca: 100, cores: [cor; 3] }; for b in &mut p.barras { b.iluminar(&q, &t) } }); bombear(120); let (x, w) = if mac { (com(|p| mon.left + (p.barras[0].m.cel[1].x * e) as i32).unwrap(), 30) } else { (mon.left + 60, 200) }; media(x, mon.bottom - 10, w, 5) };
            // quem usa o PC pode passar algo por cima no meio da medida: tenta de novo
            let mut tenta = 0; let (a, m, c) = loop { let v = (pulsa(0.), pulsa(0.35), pulsa(1.)); let z = pulsa(0.); tenta += 1; if (z[2] - v.0[2]).abs() < 3. && v.1[2] > v.0[2] + 2. && v.2[2] > v.1[2] + 2. || tenta == 6 { break v } bombear(1500) }; println!("  vermelho no chao da barra: {:.0} {:.0} {:.0}", a[2], m[2], c[2]); pulsa(1.); foto(mon.left, mon.bottom - 160, 1000, 160, &format!("player_{}", nome.replace(' ', "_"))); if mac { foto(mon.left, mon.top, 1000, 40, "player_mac_topo") } assert!(m[2] > a[2] + 2. && c[2] > m[2] + 2.); let d = pulsa(0.); assert!((d[2] - a[2]).abs() < 3.);
            let manda = |h: HWND, m: u32, x: i32, y: i32| { SendMessageW(h, m, Some(WPARAM(0)), Some(LPARAM((y as isize) << 16 | x as isize))); }; let q = lugar.right - lugar.left; // abrir tem que funcionar sempre; um clique de verdade fora dele fecha o painel, e ai abre de novo
            let mut tenta = 0; let pn = loop { tenta += 1; manda(tk, WM_LBUTTONDOWN, q / 4, 10); manda(tk, WM_LBUTTONUP, q / 4, 10); assert!(com(|p| p.musica.painel.is_some()).unwrap(), "painel nao abriu"); bombear(450); if let Some(h) = com(|p| p.musica.painel.as_ref().filter(|v| !v.saindo()).map(|v| v.hwnd)).flatten() { break h } bombear(300); println!("  um clique de fora fechou o painel"); assert!(tenta < 8) }; let _ = GetWindowRect(pn, &mut z); println!("  painel em {z:?}"); assert!(z.left >= mon.left && z.right <= mon.right && z.top >= mon.top && z.bottom <= mon.bottom && (z.bottom <= lugar.top || z.top >= lugar.bottom)); foto(z.left - 20, z.top - 20, z.right - z.left + 40, z.bottom - z.top + 40, &format!("painel_{}", nome.replace(' ', "_")));
            // regua: apertar no meio e soltar leva a musica para la
            let k = (z.right - z.left) as f32 / tocador::PW; manda(pn, WM_LBUTTONDOWN, (232. * k) as i32, (82. * k) as i32); manda(pn, WM_LBUTTONUP, (232. * k) as i32, (82. * k) as i32); let s = com(|p| p.musica.faixa.as_ref().unwrap().agora()).unwrap(); assert!((s - 107.5).abs() < 3., "{s}"); assert!(matches!(com(|p| p.tocar(tocador::Botao::Pula, None, 0.)), Some(Acao::Tocar(musica::Pedido::Proxima))));
            manda(tk, WM_LBUTTONDOWN, q / 4, 10); manda(tk, WM_LBUTTONUP, q / 4, 10); bombear(350); assert!(com(|p| p.musica.painel.is_none()).unwrap(), "segundo clique fecha");
            com(|p| { p.musica.bate = false; p.bater() }); let cpu = || { let mut f = [FILETIME::default(); 4]; let [a, b, c, d] = &mut f; let _ = GetProcessTimes(GetCurrentProcess(), a, b, c, d); (f[2].dwLowDateTime as f64 + f[3].dwLowDateTime as f64) / 1e4 }; let a = cpu(); bombear(2500); println!("  tocando: {:.1}% de um nucleo", (cpu() - a) / 25.);
            // player flutuante: aparece sem tirar o foco, obedece a regua, some em tela cheia e com a opcao desligada
            let foco = GetForegroundWindow(); com(|p| { p.telas = vec![(mon, 0, 1.)]; p.cfg.flutua = true; p.cfg.flutua_forma = flutuante::Forma::Vidro; p.cfg.flutua_em = Some([2400, 330]); p.arrumar_solto() }); bombear(500); let so = com(|p| p.musica.solto.as_ref().map(|s| (s.hwnd, s.e, s.xy))).unwrap().expect("sem flutuante"); println!("  flutuante {:?} escala {} foco igual {}", so.2, so.1, foco == GetForegroundWindow()); assert!(IsWindowVisible(so.0).as_bool() && GetForegroundWindow() != so.0 && so.2 == (2400, 330));
            let q = |v: f32| (v * so.1) as i32; manda(so.0, WM_LBUTTONDOWN, q(196.), q(54.)); manda(so.0, WM_LBUTTONUP, q(196.), q(54.)); let s = com(|p| p.musica.faixa.as_ref().unwrap().agora()).unwrap(); assert!((s - 107.5).abs() < 3., "{s}"); foto(2380, 310, 360, 160, &format!("solto_{}", nome.replace(' ', "_")));
            for (d, n) in flutuante::Forma::TODOS { com(|p| { p.cfg.flutua_forma = d; p.arrumar_solto() }); let a = cpu(); bombear(1000); println!("  {n}: {:.1}% de um nucleo", (cpu() - a) / 10.) }
            com(|p| { let m = p.musica.solto.as_ref().unwrap().monitor(); let b = &mut p.barras[0]; (b.tela, b.monitor) = (true, m); p.arrumar_solto(); assert!(!p.musica.solto.as_ref().unwrap().visivel()); let b = &mut p.barras[0]; (b.tela, b.monitor) = (false, mon); p.arrumar_solto(); assert!(p.musica.solto.as_ref().unwrap().visivel()); p.cfg.flutua = false; p.arrumar_solto(); assert!(p.musica.solto.is_none()) });
            musica::por_de_teste(None); com(|p| p.musica_mudou()); bombear(1900); assert!(!IsWindowVisible(tk).as_bool() && com(|p| !p.musica.bate && p.musica.som.is_none()).unwrap(), "tudo para sem musica"); com(|p| p.desmontar()); PROG.set(None); let _ = DestroyWindow(ciclo);
        }
        let _ = DestroyWindow(fundo);
    } }
    /// A janela que chega ao alto e percebida; so le, nao abre nada.
    #[test] fn alto_da_tela() { let m = RECT { left: 90000, top: 90000, right: 91000, bottom: 90600 }; assert!(!win::no_alto(&m)) }
    /// Fora do Mac, sem barra em cima: vira linha quando a janela de outro programa chega ao alto, e volta. SAIDA=pasta
    /// A barra que se esconde, no segundo monitor: desce sem o mouse, volta na borda e nunca aparece em tela cheia.
    #[test] #[ignore] fn esconde_ao_vivo() { unsafe {
        use composto::prova::{bombear, cria, foto}; let _ = OleInitialize(None);
        for (n, f) in [(w!("LumaeroVidro"), proc_vidro as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT), (w!("LumaeroBarra"), proc_barra), (w!("LumaeroMusica"), proc_musica), (w!("LumaeroCicloTeste"), proc_ciclo)] { classe(n, Some(f)) }
        let mon = RECT { left: 2100, top: 220, right: 3100, bottom: 840 }; let fundo = cria(WINDOW_EX_STYLE(0), 2100, 220, 1000, 740, 1); let temas = Tema::todos();
        for nome in ["Windows 7 Raiz", "Revitalizado Noite", "Mac Claro"] {
            let base = temas.iter().find(|t| t.nome == nome).unwrap().clone(); let mac = base.estilo == Estilo::Mac; let ciclo = janela(w!("LumaeroCicloTeste"), WINDOW_EX_STYLE(0), None).unwrap(); let mut cfg = Config { substituir: false, ilha: false, ..Default::default() }; cfg.trocar_tema(&base); (cfg.substituir, cfg.ilha, cfg.esconder) = (false, false, true); let e = base.estilo.porte();
            let p = Prog { cfg, lancados: vec![], frente: Default::default(), encaixe: (0., 0., 0.), tema: base.clone(), base, espiando: false, modelo: Modelo::com_apps(["notepad.exe", "cmd.exe", "taskmgr.exe"].iter().map(|n| App::de_programa(n, &modelo::sistema(n))).collect()), barras: vec![], previa: None, iniciar: None, hora: agora(), ciclo, telas: vec![], estado: 0, espera: 0, musica: Default::default() }; let mut p = p;
            let r = p.tema.receita(); let v0 = Vidro::novo(None, true, true, r).unwrap(); let v1 = Vidro::novo(Some(v0.hwnd), true, true, r).unwrap(); let ce = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT | WS_EX_LAYERED, Some(v1.hwnd)).unwrap(); let pu = janela(w!("LumaeroVidro"), WS_EX_TRANSPARENT | WS_EX_LAYERED, Some(ce)).unwrap(); let hw = janela(w!("LumaeroBarra"), WS_EX_LAYERED, Some(pu)).unwrap();
            let mut b = Barra::nova(hw, vec![v0, v1], mon, mon.bottom - if mac { 3 } else { 0 }, e).unwrap(); (b.cena, b.pulso, b.porte) = (ce, pu, e); if mac { b.papel = Papel::Dock; b.lixeira() } b.aplicar_tema(&p.tema); p.barras.push(b); p.pintar(0); let _ = ShowWindow(hw, SW_SHOWNOACTIVATE); PROG.set(Some(p)); bombear(400);
            let lugar = || { let mut z = RECT::default(); let _ = GetWindowRect(hw, &mut z); z.top }; let topo = lugar(); let ve = || com(|p| (p.barras[0].oculta, p.barras[0].recuo)).unwrap(); let vidro = com(|p| p.barras[0].vidros[0].hwnd).unwrap(); let anda = |x: i32, y: i32| { com(|p| p.recolher(POINT { x, y })); }; let arq = nome.replace(' ', "_");
            let meio = (mon.left + mon.right) / 2; anda(meio, mon.bottom - 10); bombear(700); anda(meio, mon.bottom - 10); bombear(100); assert!(!ve().0, "com o mouse nela, fica"); foto(2100, 740, 1000, 120, &format!("esc_{arq}a"));
            anda(2500, 400); bombear(200); assert!(!ve().0); bombear(420); anda(2500, 400); bombear(110); foto(2100, 740, 1000, 120, &format!("esc_{arq}b")); let desce = lugar(); bombear(400); assert!(desce > topo && ve() == (true, 1.) && !IsWindowVisible(hw).as_bool() && !IsWindowVisible(vidro).as_bool(), "{nome}: {topo} {desce} {:?}", ve()); foto(2100, 740, 1000, 120, &format!("esc_{arq}c"));
            anda(2500, mon.bottom - 8); bombear(80); assert!(ve().0, "so na borda"); com(|p| p.barras[0].tela = true); anda(2500, mon.bottom - 1); bombear(80); assert!(ve().0, "tela cheia manda"); com(|p| p.barras[0].tela = false);
            anda(2500, mon.bottom - 1); bombear(500); assert!(ve() == (false, 0.) && IsWindowVisible(hw).as_bool() && IsWindowVisible(vidro).as_bool() && lugar() == topo, "{nome}: voltou em {} e nao {topo}", lugar()); foto(2100, 740, 1000, 120, &format!("esc_{arq}d")); 
            // so pela tecla: a borda nao traz, um toque mostra, com ela a vista o toque seguinte e do menu, e ela desce sozinha
            anda(2500, 400); bombear(700); anda(2500, 400); bombear(500); assert!(ve().0); com(|p| p.cfg.so_tecla = true); anda(2500, mon.bottom - 1); bombear(200); assert!(ve().0, "a borda trouxe"); let toque = || com(|p| p.chamar_barra(POINT { x: 2500, y: 400 })).unwrap(); com(|p| p.barras[0].tela = true); assert!(!toque(), "em tela cheia vai direto ao menu"); com(|p| p.barras[0].tela = false);
            assert!(toque()); bombear(500); assert!(ve() == (false, 0.) && lugar() == topo); assert!(!toque(), "o segundo e do menu"); anda(2500, 400); bombear(900); anda(2500, 400); bombear(100); assert!(!ve().0, "cedo demais"); com(|p| p.barras[0].chamada = Some(Instant::now() - Duration::from_secs(CHAMADA))); anda(2500, 400); bombear(700); anda(2500, 400); bombear(500); assert!(ve().0, "nao desceu"); println!("{nome}: ok");
            com(|p| p.desmontar()); PROG.set(None); let _ = DestroyWindow(ciclo);
        } let _ = DestroyWindow(fundo);
    } }
    #[test] #[ignore] fn ilha_sozinha_ao_vivo() { unsafe {
        use composto::prova::{bombear, cria, foto}; use std::os::windows::process::CommandExt; let _ = OleInitialize(None);
        for (n, f) in [(w!("LumaeroVidro"), proc_vidro as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT), (w!("LumaeroBarra"), proc_barra), (w!("LumaeroIlha"), proc_ilha), (w!("LumaeroCicloTeste"), proc_ciclo)] { classe(n, Some(f)) }
        let mon = RECT { left: 2100, top: 420, right: 3100, bottom: 940 }; let fundo = cria(WINDOW_EX_STYLE(0), 2100, 420, 1000, 520, 1); let base = Tema::todos().into_iter().find(|t| t.estilo == Estilo::Win7).unwrap(); let ciclo = janela(w!("LumaeroCicloTeste"), WINDOW_EX_STYLE(0), None).unwrap(); let foco = GetForegroundWindow();
        let mut p = Prog { cfg: Config { substituir: false, ilha_sempre: true, ..Default::default() }, lancados: vec![], frente: Default::default(), encaixe: (0., 0., 0.), tema: base.clone(), base, espiando: false, modelo: Modelo::com_apps(vec![]), barras: vec![], previa: None, iniciar: None, hora: agora(), ciclo, telas: vec![], estado: 0, espera: 0, musica: Default::default() };
        let hw = janela(w!("LumaeroBarra"), WS_EX_LAYERED, None).unwrap(); let mut b = Barra::nova(hw, vec![], mon, 940, 1.).unwrap(); assert!(b.papel == Papel::Normal && !b.flutua); b.ilha = p.nova_ilha(hw, 1., mon); let h = b.ilha.as_ref().unwrap().hwnd; let _ = ShowWindow(hw, SW_SHOWNOACTIVATE); b.monitor = RECT { left: 2100, top: 1400, right: 3100, bottom: 1920 }; p.barras.push(b); p.ouvir_pc(); PROG.set(Some(p)); // a conta e feita fora da tela, onde as janelas da pessoa nao entram
        let linha = || com(|p| { p.encostar(true); p.barras[0].ilha.as_mut().unwrap().quer(None) == ilha::Modo::Linha }).unwrap(); let _ = SetWindowPos(fundo, Some(hw), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER); com(|p| p.musica_mudou()); let antes = linha(); println!("antes: linha {antes}"); bombear(600); foto(2350, 415, 500, 170, "so_0"); assert!(IsWindowVisible(h).as_bool());
        let cod = "Add-Type -A System.Windows.Forms; Add-Type -R System.Windows.Forms -T 'public class F:System.Windows.Forms.Form{protected override bool ShowWithoutActivation{get{return true;}}}'; $f=New-Object F; $f.Text='prova'; $f.StartPosition='Manual'; $f.FormBorderStyle='None'; $f.SetBounds(2200,1400,800,400); $f.Show(); $t=[DateTime]::Now; while(([DateTime]::Now-$t).TotalSeconds -lt 12){[System.Windows.Forms.Application]::DoEvents(); Start-Sleep -m 30}";
        let mut filho = std::process::Command::new("powershell").args(["-NoProfile", "-Command", cod]).creation_flags(0x08000000).spawn().unwrap(); let mut virou = false; for _ in 0..50 { bombear(200); if linha() { virou = true; break; } } bombear(700); foto(2350, 415, 500, 170, "so_1"); com(|p| p.volume_mudou(0.4, false)); bombear(500); foto(2350, 415, 500, 170, "so_2");
        let _ = filho.kill(); let _ = filho.wait(); bombear(400); let depois = linha(); bombear(500); foto(2350, 415, 500, 170, "so_3"); println!("virou {virou} depois: linha {depois} foco igual {}", foco == GetForegroundWindow()); com(|p| p.desligar()); PROG.set(None); let _ = DestroyWindow(fundo); assert!(!antes && virou && !depois);
    } }
    /// Quanto custa cada pedaco do player por quadro (processador deste programa, desenhar e exibir), no segundo monitor.
    #[test] #[ignore] fn custo_da_musica_ao_vivo() {
        unsafe { use composto::prova::bombear; classe(w!("LumaeroMusica"), Some(proc_vidro));
            use windows::Win32::System::Threading::*; let _ = OleInitialize(None); let cpu = || { let (mut c, mut s, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default()); let _ = GetProcessTimes(GetCurrentProcess(), &mut c, &mut s, &mut k, &mut u); let q = |f: FILETIME| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 10000.; q(k) + q(u) };
            let t = Tema::todos().into_iter().find(|t| t.nome == "Revitalizado Noite").unwrap(); let (f, mut som) = flutuante::amostra(); let mon = RECT { left: 1920, top: 195, right: 3286, bottom: 963 };
            let mede = |nome: &str, g: &mut dyn FnMut(usize)| { let n = 120; let c = cpu(); let i = Instant::now(); for k in 0..n { g(k); bombear(0); std::thread::sleep(Duration::from_millis(15)); } println!("{nome}: {:.2} ms de processador por quadro ({:.1} s)", (cpu() - c) / n as f64, i.elapsed().as_secs_f32()) };
            let nada = |_: usize| {}; mede("nada", &mut { nada });
            let mut m = musica::Medidor::novo(); mede("ler o som", &mut |_| m.ler(0.033));
            let hw = janela(w!("LumaeroMusica"), WS_EX_LAYERED, None).unwrap(); let mut q = tocador::Tocador::novo(hw, 1.).unwrap(); q.por(2600, 700, tocador::LARGO, 1., Some(&f), Some(&som), &t, 0., true); mede("player da barra", &mut |k| { som.batida = (k % 9) as f32 / 9.; q.repintar(&f, Some(&som), &t, 0.) }); let h2 = janela(w!("LumaeroMusica"), WS_EX_LAYERED, None).unwrap(); let mut q2 = tocador::Tocador::novo(h2, 1.).unwrap(); q2.por(3000, 700, tocador::LARGO, 1., Some(&f), Some(&som), &t, 0., true); mede("copia na outra tela", &mut |_| assert!(q2.repintar_de(&q))); let _ = DestroyWindow(h2); let _ = DestroyWindow(hw);
            for d in [flutuante::Forma::Midia, flutuante::Forma::Vidro, flutuante::Forma::Vinil] { let hw = janela(w!("LumaeroMusica"), WS_EX_LAYERED, None).unwrap(); let mut x = flutuante::Flutuante::novo(hw, d, 1., Some([2200, 400]), mon).unwrap(); x.pintar(&f, Some(&som), &t); mede(&format!("solto {d:?}"), &mut |_| x.pintar(&f, Some(&som), &t)); }
            let sup = desenho::Pincel::novo(1366, 40, 1.).unwrap(); sup.comecar(); sup.cheio(desenho::Ret::novo(0., 0., 1366., 40.), 0., t.luz.com(0.1), t.luz.com(0.5)); sup.terminar(); let hw = janela(w!("LumaeroMusica"), WS_EX_LAYERED, None).unwrap(); sup.sup.mostrar_com(hw, 1920, 700, 90); let _ = ShowWindow(hw, SW_SHOWNOACTIVATE); mede("clarao so alfa", &mut |k| win::so_alfa(hw, 60 + (k % 40) as u8 * 3)); mede("clarao reenviado", &mut |k| sup.sup.mostrar_com(hw, 1920, 700, 60 + (k % 40) as u8 * 3)); let _ = DestroyWindow(hw);
        }
    }
    /// A ilha de verdade no segundo monitor: abre, obedece, avisa e some em tela cheia. SAIDA=pasta cargo test ilha_ao_vivo -- --ignored --nocapture
    #[test] #[ignore] fn ilha_ao_vivo() { unsafe {
        use composto::prova::{bombear, cria, foto}; use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes}; let _ = OleInitialize(None);
        for (n, f) in [(w!("LumaeroVidro"), proc_vidro as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT), (w!("LumaeroBarra"), proc_barra), (w!("LumaeroIlha"), proc_ilha), (w!("LumaeroCicloTeste"), proc_ciclo)] { classe(n, Some(f)) }
        let mon = RECT { left: 2100, top: 220, right: 3100, bottom: 840 }; let fundo = cria(WINDOW_EX_STYLE(0), 2100, 220, 1000, 620, 1); let base = Tema::todos().into_iter().find(|t| t.nome == "Mac Escuro").unwrap(); let ciclo = janela(w!("LumaeroCicloTeste"), WINDOW_EX_STYLE(0), None).unwrap(); let foco = GetForegroundWindow();
        let mut p = Prog { cfg: Config { substituir: false, ..Default::default() }, lancados: vec![], frente: Default::default(), encaixe: (0., 0., 0.), tema: base.clone(), base, espiando: false, modelo: Modelo::com_apps(vec![App::de_programa("Bloco de Notas", &modelo::sistema("notepad.exe"))]), barras: vec![], previa: None, iniciar: None, hora: agora(), ciclo, telas: vec![], estado: 0, espera: 0, musica: Default::default() };
        p.modelo.apps[0].janelas = vec![0x7ffffff1]; let mut b = p.barra_de_menus(mon, 0.875).unwrap(); let h = b.ilha.as_ref().unwrap().hwnd; assert!(b.tocador.is_none()); let mac = agora_mac(); b.pintar(&p.modelo, &p.tema, &p.cfg, &mac, false, false); let _ = ShowWindow(b.hwnd, SW_SHOWNOACTIVATE); let vidro = b.vidros[0].hwnd; p.barras.push(b); p.ouvir_pc(); println!("pc {:?} ouvindo {}", p.musica.pc, p.musica.volume.is_some()); assert!(p.musica.volume.is_some()); PROG.set(Some(p));
        let _ = SetWindowPos(fundo, Some(vidro), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER); com(|p| p.musica_mudou()); bombear(500); assert!(IsWindowVisible(h).as_bool() && GetForegroundWindow() != h); println!("foco igual {}", foco == GetForegroundWindow()); foto(2350, 215, 500, 170, "ilha_vivo_0");
        let manda = |m: u32, x: i32, y: i32| { SendMessageW(h, m, Some(WPARAM(0)), Some(LPARAM((y as isize) << 16 | x as isize))); }; let marca = || { com(|p| p.barras[0].ilha.as_mut().unwrap().rastreia = true); }; let cpu = || { let mut f = [FILETIME::default(); 4]; let [a, b, c, d] = &mut f; let _ = GetProcessTimes(GetCurrentProcess(), a, b, c, d); (f[2].dwLowDateTime as f64 + f[3].dwLowDateTime as f64) / 1e4 };
        let a = cpu(); bombear(1500); println!("parada: {:.1}% de um nucleo", (cpu() - a) / 15.); let (f, _) = flutuante::amostra(); musica::por_de_teste(Some(f)); com(|p| p.musica_mudou()); bombear(700); foto(2350, 215, 500, 170, "ilha_vivo_1"); bombear(2800); let a = cpu(); bombear(2500); println!("tocando: {:.1}% de um nucleo", (cpu() - a) / 25.);
        marca(); manda(WM_MOUSEMOVE, 205, 10); bombear(900); foto(2350, 215, 500, 170, "ilha_vivo_2"); manda(WM_LBUTTONDOWN, 205, 80); manda(WM_LBUTTONUP, 205, 80); let s = com(|p| p.musica.faixa.as_ref().unwrap().agora()).unwrap(); assert!((s - 107.5).abs() < 4., "{s}"); manda(WM_MOUSELEAVE, 0, 0); bombear(800);
        // volume e app chamando, sem mexer no volume de verdade
        com(|p| { let m = p.musica.pc.mudo; let v = if p.musica.pc.volume > 0.5 { 0.3 } else { 0.7 }; p.volume_mudou(v, m) }); bombear(500); foto(2350, 215, 500, 170, "ilha_vivo_3"); com(|p| p.chamou(0x7ffffff1)); bombear(600); foto(2350, 215, 500, 170, "ilha_vivo_4"); assert_eq!(com(|p| p.barras[0].ilha.as_ref().unwrap().chamando()).unwrap(), Some(0x7ffffff1));
        // arquivos: entram pela barra e pela ilha como o Windows entrega, e saem num pacote igual
        let cam = [modelo::sistema("notepad.exe"), modelo::sistema("cmd.exe")]; let d = pacote(&cam).unwrap(); assert_eq!(lista(&d).len(), 2); let alvo: IDropTarget = Recebe(h).into(); let pt = POINTL { x: 2600, y: 230 }; let mut ef = DROPEFFECT_COPY | DROPEFFECT_LINK | DROPEFFECT_MOVE; com(|p| p.barras[0].ilha.as_mut().unwrap().dispensar());
        alvo.DragEnter(&d, MODIFIERKEYS_FLAGS(1), pt, &mut ef).unwrap(); assert_eq!(ef, DROPEFFECT_LINK); bombear(500); foto(2350, 215, 500, 170, "ilha_vivo_5"); alvo.Drop(&d, MODIFIERKEYS_FLAGS(0), pt, &mut ef).unwrap(); assert_eq!(com(|p| p.musica.estante.len()).unwrap(), 2); guardar(vec![cam[0].clone(), "C:\\nao\\existe.txt".into()]); assert_eq!(com(|p| p.musica.estante.len()).unwrap(), 3); assert_eq!(ainda_existem(com(|p| p.musica.estante.iter().map(|a| a.caminho.clone()).collect()).unwrap()).len(), 2); assert_eq!(com(|p| p.musica.estante.len()).unwrap(), 2);
        marca(); manda(WM_MOUSEMOVE, 205, 10); bombear(800); foto(2350, 215, 500, 210, "ilha_vivo_6"); manda(WM_LBUTTONDOWN, 333, 150); manda(WM_LBUTTONUP, 333, 150); assert_eq!(com(|p| p.musica.estante.len()).unwrap(), 0); manda(WM_MOUSELEAVE, 0, 0); bombear(600);
        // timer: comeca pelo painel, conta e avisa no fim; no volume nao se mexe
        marca(); manda(WM_MOUSEMOVE, 205, 10); bombear(700); manda(WM_LBUTTONDOWN, 350, 106); manda(WM_LBUTTONUP, 350, 106); bombear(600); for sim in [true, false] { manda(WM_LBUTTONDOWN, 168, 29); manda(WM_LBUTTONUP, 168, 29); assert_eq!(com(|p| p.musica.pc.acordado).unwrap(), sim) } com(|p| p.contagem()); bombear(950); com(|p| p.contagem()); println!("uso {:?}", com(|p| p.musica.medida.uso).unwrap()); assert!(com(|p| p.musica.medida.uso.is_some()).unwrap()); manda(WM_LBUTTONDOWN, 97, 93); manda(WM_LBUTTONUP, 97, 93); assert_eq!(com(|p| p.musica.conta.map(|c| c.1)).unwrap(), Some(300)); bombear(500); foto(2350, 215, 500, 170, "ilha_vivo_7"); manda(WM_MOUSELEAVE, 0, 0); bombear(700); com(|p| p.contagem()); foto(2350, 215, 500, 170, "ilha_vivo_8");
        com(|p| { p.musica.conta = None; p.musica.acabou = Some(5); p.contagem() }); bombear(600); foto(2350, 215, 500, 170, "ilha_vivo_9"); manda(WM_LBUTTONDOWN, 205, 20); manda(WM_LBUTTONUP, 205, 20); bombear(400);
        com(|p| p.barras[0].esconder(true)); assert!(!IsWindowVisible(h).as_bool()); bombear(200); assert!(!IsWindowVisible(h).as_bool(), "voltou em tela cheia"); com(|p| { p.barras[0].esconder(false); p.pintar(0) }); let i = std::time::Instant::now(); while !IsWindowVisible(h).as_bool() && i.elapsed().as_secs() < 3 { bombear(20) } println!("voltou da tela cheia em {} ms", i.elapsed().as_millis()); assert!(IsWindowVisible(h).as_bool());
        musica::por_de_teste(None); com(|p| p.musica_mudou()); bombear(300); com(|p| p.desmontar()); assert!(!IsWindow(Some(h)).as_bool()); PROG.set(None); let _ = DestroyWindow(ciclo); let _ = DestroyWindow(fundo);
    } }
    #[test] fn nome_bonito() { assert!(win::nome_do_programa(&modelo::sistema("notepad.exe")).is_some()); }
    /// Quanto custa cada quadro, por tema: cargo test --release custo -- --ignored --nocapture
    /// Tempo de relogio e de processador (todas as linhas) por quadro. LINHAS=n limita as linhas do desenhista; TEMA=nome.
    #[test] #[ignore] fn custo_total() { unsafe {
        use windows::Win32::System::Threading::*; let _ = OleInitialize(None); let eu = GetCurrentProcess(); let (mut a, mut b0) = (0usize, 0usize); let _ = GetProcessAffinityMask(eu, &mut a, &mut b0); if let Ok(n) = std::env::var("LINHAS") { let _ = SetProcessAffinityMask(eu, (1usize << n.parse::<u32>().unwrap()) - 1); }
        let gasto = || { let mut t = [windows::Win32::Foundation::FILETIME::default(); 4]; let [c, s, k, u] = &mut t; let _ = GetProcessTimes(eu, c, s, k, u); let v = |f: &windows::Win32::Foundation::FILETIME| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 1e4; v(k) + v(u) };
        let m = Modelo::com_apps((0..18).map(|i| { let mut a = App::de_programa(&i.to_string(), &modelo::sistema("notepad.exe")); a.id = i.to_string(); a.janelas = vec![i + 1]; a }).collect()); let h = agora();
        let nomes = std::env::var("TEMA").unwrap_or("Mac Escuro,Windows 7 Raiz,Aquário".into()); for t in Tema::todos().iter().filter(|t| nomes.split(',').any(|n| n == t.nome)) { let mut c = Config::default(); c.trocar_tema(t);
            let mut b = Barra::nova(HWND::default(), vec![], RECT { right: 1920, bottom: 1080, ..Default::default() }, 1080, c.escala() * t.estilo.porte()).unwrap(); if t.estilo == Estilo::Mac { b.papel = Papel::Dock; b.lixeira() } b.entrada = 1.; b.dentro = true;
            let mut roda = |n: u32| for q in 0..n { b.fase = q as f32 * 0.016; b.luz = 600. + ((q as f32 * 0.05).sin() + 1.) * 250.; b.sobre = b.alvo(b.luz, t); b.desenhar(&m, t, &c, &h, false, true) }; roda(20); let _ = SetProcessAffinityMask(eu, a); let ciclos = || { #[link(name = "kernel32")] extern "system" { fn QueryProcessCycleTime(h: HANDLE, c: *mut u64) -> i32; fn QueryThreadCycleTime(h: HANDLE, c: *mut u64) -> i32; } let (mut p, mut l) = (0u64, 0u64); QueryProcessCycleTime(eu, &mut p); QueryThreadCycleTime(GetCurrentThread(), &mut l); (p, l) }; let (i, g, k) = (Instant::now(), gasto(), ciclos()); roda(600); let q = ciclos(); println!("{:<16} relogio {:.2} ms, processador {:.2} ms por quadro; ciclos: tudo {:.2} M, esta linha {:.2} M", t.nome, i.elapsed().as_secs_f32() * 1000. / 600., (gasto() - g) / 600., (q.0 - k.0) as f64 / 6e8, (q.1 - k.1) as f64 / 6e8) }
        let n = { use windows::Win32::System::Diagnostics::ToolHelp::*; let z = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0).unwrap(); let mut t = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..Default::default() }; let mut n = 0; let mut ok = Thread32First(z, &mut t).is_ok(); while ok { if t.th32OwnerProcessID == GetCurrentProcessId() { n += 1 } ok = Thread32Next(z, &mut t).is_ok() } n }; println!("linhas {n}");
    } }
    /// Quanto custa mudar um pedaco pequeno de uma folha grande (DC=1: do jeito antigo).
    #[test] #[ignore] fn custo_do_pedaco() { unsafe {
        #[link(name = "kernel32")] extern "system" { fn QueryProcessCycleTime(h: windows::Win32::Foundation::HANDLE, c: *mut u64) -> i32; } let ciclos = || { let mut p = 0u64; QueryProcessCycleTime(windows::Win32::System::Threading::GetCurrentProcess(), &mut p); p }; let _ = OleInitialize(None);
        for (w, a) in [(1366, 104), (900, 620), (1366, 768), (1920, 1080)] { let p = desenho::Pincel::novo(w, a, 1.).unwrap(); let z = desenho::Ret::novo(300., 20., 220., 70.); let f = |i: i32| { p.comecar_area(z); p.cheio(z, 6., tema::Cor::BRANCO.com(0.5), tema::Cor::PRETO.com(0.3)); p.halo(300. + (i % 200) as f32, 60., 80., 30., tema::Cor::BRANCO, 0.6); p.terminar_area() }; for i in 0..20 { f(i) }
            let (q, c) = (Instant::now(), ciclos()); for i in 0..200 { f(i) } println!("{w}x{a}: {:.2} ms, {:.2} M ciclos", q.elapsed().as_secs_f32() * 5., (ciclos() - c) as f32 / 2e8) }
    } }
    /// Todos os temas em varios momentos, em pixels crus, para comparar duas versoes do desenho. SAIDA=arquivo
    #[test] #[ignore] fn prova_do_desenho() { unsafe { let _ = OleInitialize(None); }
        let m = Modelo::com_apps((0..12).map(|i| { let mut a = App::de_programa(["Bloco", "Paint", "Prompt"][i as usize % 3], &modelo::sistema(["notepad.exe", "mspaint.exe", "cmd.exe"][i as usize % 3])); a.id = i.to_string(); a.janelas = (0..i % 4).map(|k| i * 10 + k + 1).collect(); a }).collect()); let h = ("19:50".to_string(), "29/12/2026".to_string()); let mac = ("".to_string(), "ter 29 de dez  19:50".to_string()); let mut out = vec![];
        for t in Tema::todos() { let mut c = Config::default(); c.trocar_tema(&t); let e = c.escala() * t.estilo.porte(); for papel in if t.estilo == Estilo::Mac { vec![Papel::Dock, Papel::Topo] } else { vec![Papel::Normal] } {
            let mut b = Barra::nova(HWND::default(), vec![], RECT { right: 1366, bottom: 768, ..Default::default() }, 768, e).unwrap(); b.papel = papel; b.tipo_iniciar = if papel == Papel::Topo { maca() } else { c.icone(false, t.estilo) }; if papel == Papel::Dock { b.lixeira() } b.fase = 1.5;
            for q in 0..8 { b.entrada = if q == 0 { 0. } else { 1. }; b.dentro = q > 0; b.luz = 420. + q as f32 * 61.; b.desenhar(&m, &t, &c, if papel == Papel::Topo { &mac } else { &h }, false, false); b.sobre = b.alvo(b.luz, &t); b.calores = (0..12).map(|i| if b.sobre == Alvo::App(i) { 0.7 } else { 0. }).collect(); b.desenhar(&m, &t, &c, if papel == Papel::Topo { &mac } else { &h }, false, false);
                let px = b.pincel.sup.pixels(); out.extend((px.len() as u32).to_le_bytes()); out.extend_from_slice(px) }
        } } std::fs::write(std::env::var("SAIDA").unwrap(), out).unwrap();
    }
    #[test] #[ignore] fn custo_por_quadro() {
        unsafe { let _ = OleInitialize(None); } let m = Modelo::com_apps((0..14).map(|i| { let mut a = App::de_programa(&i.to_string(), &modelo::sistema("notepad.exe")); a.id = i.to_string(); a.janelas = vec![i + 1]; a }).collect());
        let mut b = Barra::nova(HWND::default(), vec![], RECT { right: 1920, bottom: 1080, ..Default::default() }, 1080, 1.).unwrap(); b.entrada = 1.; b.luz = 900.; b.sobre = Alvo::App(6); let h = agora();
        let mede = |n: &str, f: &mut dyn FnMut()| { let i = Instant::now(); for _ in 0..60 { f() } println!("{n:<22} {:.2} ms", i.elapsed().as_secs_f32() * 1000. / 60.) };
        mede("vazio inteiro", &mut || { b.pincel.comecar(); b.pincel.terminar() }); mede("vazio faixa", &mut || { b.pincel.comecar_em(640, 1088); b.pincel.terminar() });
        let r = desenho::Ret::novo(700., 74., 48., 28.); let br = tema::Cor::BRANCO;
        mede("20 degrades", &mut || { b.pincel.comecar_em(640, 1088); for _ in 0..20 { b.pincel.cheio(r, 3., br.com(0.5), br.com(0.1)) } b.pincel.terminar() });
        mede("20 bordas", &mut || { b.pincel.comecar_em(640, 1088); for _ in 0..20 { b.pincel.borda(r, 3., br.com(0.5), br.com(0.1), 1.) } b.pincel.terminar() });
        mede("20 halos", &mut || { b.pincel.comecar_em(640, 1088); for _ in 0..20 { b.pincel.halo(720., 90., 48., 36., br, 0.5) } b.pincel.terminar() });
        mede("5 recortes redondos", &mut || { b.pincel.comecar_em(640, 1088); for _ in 0..5 { b.pincel.dentro(r, 3., || b.pincel.halo(720., 90., 48., 36., br, 0.5)) } b.pincel.terminar() });
        for parte in [false, true] { println!("parte {parte}"); for t in Tema::todos() { let i = Instant::now(); for q in 0..60 { b.fase = q as f32 * 0.016; b.desenhar(&m, &t, &Config::default(), &h, false, parte); b.luz = 700. + q as f32 * 4.; b.sobre = b.alvo(b.luz, &t) } println!("{:<22} {:.2} ms", t.nome, i.elapsed().as_secs_f32() * 1000. / 60.) } }
    }
    /// Bolhas, nuvens e aurora: quanto custa cada quadro, e se elas se movem mesmo sem ninguem mexer na barra.
    #[test] fn paisagem_se_move() {
        unsafe { let _ = OleInitialize(None); let ex = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT; let mut b = Barra::nova(HWND::default(), vec![], RECT { right: 1920, bottom: 1080, ..Default::default() }, 1080, 1.).unwrap(); b.cena = CreateWindowExW(ex, w!("STATIC"), None, WS_POPUP, 0, -500, 1, 1, None, None, None, None).unwrap(); b.monitor.top = -5000; b.base = -3000;
            for t in Tema::todos().iter().filter(|t| t.cena != tema::Cena::Nenhuma) { b.pintar_cena(t); let a = b.cena_pixels(); std::thread::sleep(Duration::from_millis(400)); let i = Instant::now(); for _ in 0..20 { b.pintar_cena(t) } println!("{:<14} {:.2} ms por quadro", t.nome, i.elapsed().as_secs_f32() * 50.); assert!(a.iter().zip(b.cena_pixels()).filter(|(x, y)| x.abs_diff(*y) > 4).count() > 200, "{} parada", t.nome) }
            let _ = DestroyWindow(b.cena); }
    }
    /// O arquivo solto precisa chegar inteiro ao programa, com espaco e acento, passando por um atalho.
    #[test] fn arquivo_chega_ao_programa() {
        let d = std::env::temp_dir().join(format!("lumaero-teste-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); let (a, eco, cmd) = (d.join("ação com espaço.txt"), d.join("eco.txt"), d.join("eco.cmd"));
        std::fs::write(&a, "x").unwrap(); std::fs::write(&cmd, "@echo off\r\nif exist %1 (echo ok> \"%~dp0eco.txt\") else (echo nao> \"%~dp0eco.txt\")\r\n").unwrap();
        win::abrir(cmd.to_string_lossy().into(), vec![a.to_string_lossy().into()]).join().unwrap(); for _ in 0..50 { if eco.exists() { break } std::thread::sleep(Duration::from_millis(100)) }
        std::thread::sleep(Duration::from_millis(200)); assert_eq!(std::fs::read_to_string(&eco).unwrap().trim(), "ok"); let _ = std::fs::remove_dir_all(d);
    }
    /// Menu, Iniciar e personalizacao com vidro de verdade, sobre um fundo listrado nosso. Depois mede o mouse andando na janela. SAIDA=pasta cargo test telas_ao_vivo -- --ignored
    #[test] #[ignore] fn telas_ao_vivo() { unsafe {
        use composto::prova::{bombear, cria, foto}; use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes}; let _ = OleInitialize(None);
        for (n, f) in [(w!("LumaeroVidro"), proc_vidro as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT), (w!("LumaeroMenu"), menu::procedimento), (w!("LumaeroInicio"), inicio::procedimento), (w!("LumaeroAjustes"), ajustes::procedimento)] { classe(n, Some(f)) } inicio::atualizar_lista(); bombear(1500);
        thread_local! { static N: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; } unsafe extern "system" fn tirar(_: HWND, _: u32, id: usize, _: u32) { let _ = KillTimer(None, id); foto(2100, 220, 780, 620, &format!("menu{}", N.get())); menu::cancelar() }
        let temas = Tema::todos(); let area = RECT { left: 2100, top: 220, right: 2880, bottom: 840 }; let fundo = cria(WINDOW_EX_STYLE(0), 2100, 220, 780, 620, 1);
        let so = std::env::var("SO").is_ok(); for t in if so { vec![] } else { vec![0usize, 3, 7, 11] } {
            let d = ajustes::Dados { cfg: Config::default(), tema: temas[t].clone(), temas: temas.clone(), icone: icones::Icone::Folha, guardadas: vec![], antes: false, renomeia: None, obra: None, dela: vec![] }; let mut m = itens_rapidos(&d); m.push(Item::novo(12, "Gerenciador de Tarefas").simb("\u{E9D9}")); m.extend(itens_icone(&d)); N.set(t); SetTimer(None, 0, 500, Some(tirar)); menu::mostrar(2300, 820, area, 1., &temas[t], m); bombear(80);
            inicio::alternar(inicio::Origem { na_barra: false, x: 2110, topo: 830, teto: area.top, solta: false, acima: 0, mon: area, e: 1., entra: None, sai: None, agrupa: true }, plantas::MenuIni::Original, vec![], &temas[t], icones::Icone::Folha, &None); bombear(700); foto(2100, 220, 780, 620, &format!("inicio{t}")); inicio::fechar(); bombear(500);
        }
        for (q, t) in [(plantas::MenuIni::Metro, 0), (plantas::MenuIni::Launchpad, 9), (plantas::MenuIni::Spotlight, 8), (plantas::MenuIni::Xp, 0)].into_iter().filter(|_| !so) {
            let i = Instant::now(); inicio::alternar(inicio::Origem { na_barra: false, x: 2110, topo: 830, teto: area.top, solta: false, acima: 0, mon: area, e: 1., entra: None, sai: None, agrupa: true }, q, vec![("Bloco de notas".into(), modelo::sistema("notepad.exe")), ("Terminal".into(), modelo::sistema("cmd.exe"))], &temas[t], icones::Icone::Folha, &None); let abriu = i.elapsed().as_millis(); let hw = FindWindowW(w!("LumaeroInicio"), None).unwrap(); if q == plantas::MenuIni::Spotlight { bombear(60); for c in "pain".encode_utf16() { let _ = PostMessageW(Some(hw), WM_CHAR, WPARAM(c as usize), LPARAM(0)); } }
            bombear(900); println!("{q:?}: abriu em {abriu} ms"); foto(2100, 220, 780, 620, &format!("vivo_{q:?}")); let _ = PostMessageW(Some(hw), WM_MOUSEWHEEL, WPARAM((-120i16 as u16 as usize) << 16), LPARAM(0)); bombear(400); if q == plantas::MenuIni::Launchpad { foto(2100, 220, 780, 620, "vivo_pagina2") } inicio::fechar(); bombear(400);
        }
        let d = ajustes::Dados { cfg: Config::default(), tema: temas[0].clone(), temas: temas.clone(), icone: icones::Icone::Folha, guardadas: vec![], antes: false, renomeia: None, obra: None, dela: vec![] }; ajustes::abrir(d, 6, area, 1.); let hw = FindWindowW(w!("LumaeroAjustes"), None).unwrap(); let _ = SetWindowPos(hw, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); bombear(300);
        let cpu = || { let mut f = [FILETIME::default(); 4]; let [a, b, c, d] = &mut f; let _ = GetProcessTimes(GetCurrentProcess(), a, b, c, d); (f[2].dwLowDateTime as f64 + f[3].dwLowDateTime as f64) / 1e4 }; let (i, c) = (Instant::now(), cpu()); let mut q = 0; while i.elapsed().as_secs() < 3 { q += 1; let (x, y) = (200 + (q * 3) % 520, 60 + (q / 40 * 7) % 400); let _ = PostMessageW(Some(hw), WM_MOUSEMOVE, WPARAM(0), LPARAM((y << 16 | x) as isize)); bombear(1) }
        println!("mouse andando na janela: {:.0}% de um nucleo ({q} movimentos)", (cpu() - c) / 30.); bombear(200); foto(2100, 220, 780, 620, "ajustes_vivo"); let _ = PostMessageW(Some(hw), WM_CLOSE, WPARAM(0), LPARAM(0)); bombear(100); let _ = DestroyWindow(fundo);
    } }
    /// O menu, mesmo ativado de novo, fica entre a barra e o resto. Fora da tela.
    #[test] fn menu_fica_atras_da_barra() { unsafe {
        let _ = OleInitialize(None); classe(w!("LumaeroInicio"), Some(inicio::procedimento)); classe(w!("LumaeroVidro"), Some(proc_vidro)); let mon = RECT { left: -9000, top: 0, right: -7080, bottom: 1080 }; let nova = || { let h = janela(w!("LumaeroVidro"), WINDOW_EX_STYLE(0), None).unwrap(); let _ = SetWindowPos(h, None, -9000, 1040, 1920, 40, SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_NOZORDER); h }; let topo = nova(); let barra = nova();
        inicio::alternar(inicio::Origem { na_barra: false, x: -8900, topo: 1040, teto: 28, solta: true, acima: barra.0 as isize, mon, e: 1., entra: None, sai: None, agrupa: true }, plantas::MenuIni::Launchpad, vec![], &Tema::todos()[0], icones::Icone::Folha, &None);
        let ordem = || { let mut v = vec![]; let mut j = GetTopWindow(None); while let Ok(h) = j { let mut n = [0u16; 40]; let k = GetClassNameW(h, &mut n) as usize; let mut p = 0; GetWindowThreadProcessId(h, Some(&mut p)); if p == std::process::id() && String::from_utf16_lossy(&n[..k]) == "LumaeroInicio" { v.push(0) } else if h == barra { v.push(1) } else if h == topo { v.push(2) } else if p == std::process::id() && GetWindow(inicio::mao(), GW_OWNER).is_ok_and(|d| d == h) { v.push(3) } j = GetWindow(h, GW_HWNDNEXT) } v };
        assert_eq!(ordem(), [1, 0, 3, 2]); win::por_cima(inicio::mao()); assert_eq!(ordem(), [1, 0, 3, 2]); let _ = SetForegroundWindow(inicio::mao()); assert_eq!(ordem(), [1, 0, 3, 2]); assert!(inicio::cobre(&mon)); let mut r = RECT::default(); let _ = GetWindowRect(inicio::mao(), &mut r); assert_eq!(r, mon);
        let h = inicio::mao(); let _ = SendMessageW(h, WM_CLOSE, None, None); let i = Instant::now(); let mut m = MSG::default(); while i.elapsed().as_millis() < 500 { while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); } std::thread::sleep(Duration::from_millis(3)) } assert!(!IsWindow(Some(h)).as_bool() && !inicio::cobre(&mon)); for j in [topo, barra] { let _ = DestroyWindow(j); }
    } }
    /// Botoes do 7 (fechado, aberto, ativo; sem e com o mouse) e o Iniciar normal, aceso e apertado, em tamanho dobrado. SAIDA=pasta cargo test brilho_do_7 -- --ignored
    #[test] #[ignore] fn brilho_do_7() {
        unsafe { let _ = OleInitialize(None); } let (w, a) = (640usize, 200usize); let mut out = vec![0u8; w * a * 7 * 4]; let t = &Tema::todos()[0]; let cfg = Config::default(); let h = ("12:00".to_string(), "28/12/2026".to_string());
        let m = Modelo::com_apps(["explorer.exe", "notepad.exe", "cmd.exe"].iter().enumerate().map(|(i, n)| { let mut a = App::de_programa(&i.to_string(), &if i == 0 { format!("{}\\explorer.exe", std::env::var("WINDIR").unwrap()) } else { modelo::sistema(n) }); a.id = i.to_string(); if i > 0 { a.janelas = vec![i as isize] } a }).collect());
        for (k, (alvo, aperta)) in [(Alvo::Nada, 0.), (Alvo::App(0), 0.), (Alvo::App(1), 0.), (Alvo::App(2), 0.), (Alvo::App(0), 1.), (Alvo::Iniciar, 0.), (Alvo::Iniciar, 1.)].into_iter().enumerate() {
            let mut b = Barra::nova(HWND::default(), vec![], RECT { right: w as i32, bottom: 700, ..Default::default() }, 700, 2.).unwrap(); b.tipo_iniciar = icones::Icone::Win7Original; b.testar(alvo, aperta, &m, t, &cfg, &h); let px = b.pincel.sup.pixels(); let y0 = b.pincel.sup.a as usize - a;
            for y in 0..a { for x in 0..w { let s = &px[((y0 + y) * w + x) * 4..][..4]; let o = ((k * a + y) * w + x) * 4; let f = [t.vidro.b, t.vidro.g, t.vidro.r]; for c in 0..3 { let base = 120. * 0.6 + f[c] * 255. * 0.4; out[o + c] = (s[c] as f32 + base * (1. - s[3] as f32 / 255.)).min(255.) as u8 } out[o + 3] = 255 } }
        }
        win::salvar_png(Path::new(&format!("{}/brilho.png", std::env::var("SAIDA").unwrap())), &out, w as u32, a as u32 * 7).unwrap();
    }
}
