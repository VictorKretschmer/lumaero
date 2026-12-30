//! Apps fixados na barra do Windows + janelas abertas.
use crate::{avisos, bandeja, registro, tema::Cor, win};
use std::{collections::HashMap, path::{Path, PathBuf}, time::Instant};
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

pub struct App { pub id: String, pub nome: String, pub exe: String, pub aumid: String, pub atalho: Option<String>, pub p: Vec<u8>, pub m: Vec<u8>, pub g: Vec<u8>, pub cor: Cor, pub janelas: Vec<isize>, pub fixo: bool, /// Desde quando pede atencao, e o titulo da janela quando ha uma so.
    /// Selo que o programa mandou, numero do titulo e progresso.
    pub selo: Option<std::sync::Arc<avisos::Selo>>, pub conta: u32, pub prog: Option<avisos::Prog>,
    pub chama: Option<Instant>, pub titulo: String, nasceu: Option<Instant>, saindo: Option<Instant> }

/// O proprio Lumaero, que so aparece na barra pela janela Personalizar.
pub fn e_nosso(exe: &str) -> bool { std::env::current_exe().is_ok_and(|e| e.to_string_lossy().eq_ignore_ascii_case(exe)) }
pub const PEQ: i32 = 24;
pub const MED: i32 = 32;
pub const GRD: i32 = 48;
const ENTRA: f32 = 0.32;

fn termina(s: &str, fim: &str) -> bool { s.to_lowercase().ends_with(fim) }
fn e_loja(exe: &str) -> bool { termina(exe, "applicationframehost.exe") }

impl App {
    fn novo(id: String, nome: String, exe: String, aumid: String, atalho: Option<String>, fontes: &[String]) -> App {
        let img = |t| fontes.iter().find_map(|f| win::icone(f, t)).or_else(|| win::icone(&sistema("imageres.dll"), t)).unwrap_or_else(|| vec![0; (t * t * 4) as usize]);
        let (p, m, g) = (img(PEQ), img(MED), img(GRD)); let cor = cor_media(&g); let fixo = atalho.is_some();
        App { id, nome, exe, aumid, atalho, p, m, g, cor, janelas: vec![], selo: None, conta: 0, prog: None, chama: None, titulo: String::new(), fixo, nasceu: None, saindo: None }
    }
    /// 0 = fora da barra, 1 = no lugar. Icones entram e saem deslizando.
    pub fn presenca(&self) -> f32 {
        let suave = |i: Instant| { let k = (i.elapsed().as_secs_f32() / ENTRA).min(1.); 1. - (1. - k).powi(3) };
        match (self.saindo, self.nasceu) { (Some(s), _) => 1. - suave(s), (None, Some(n)) => suave(n), _ => 1. }
    }
    pub fn de_programa(nome: &str, exe: &str) -> App { App::novo(exe.into(), nome.into(), exe.into(), String::new(), None, &[exe.into()]) }

    pub fn casa(&self, exe: &str, id: &str) -> bool {
        if !id.is_empty() && self.aumid.eq_ignore_ascii_case(id) { return true; }
        if exe.is_empty() || self.exe.is_empty() || e_loja(exe) { return false; }
        if self.exe.to_lowercase() == exe.to_lowercase() { return true; }
        if termina(&self.exe, "\\steam.exe") && termina(exe, "\\steamwebhelper.exe") { return true; } // a janela da Steam e de um ajudante
        // Discord e parecidos: o atalho aponta para Update.exe na pasta de cima
        termina(&self.exe, "\\update.exe") && exe.to_lowercase().starts_with(&self.exe.to_lowercase()[..self.exe.len() - "update.exe".len()])
    }
    /// O Explorador executaria o arquivo em vez de abrir com ele, e apps da loja nao recebem arquivos assim.
    pub fn aceita_arquivo(&self) -> bool { !self.exe.is_empty() && !e_loja(&self.exe) && !termina(&self.exe, "\\explorer.exe") }
    /// Encerrar o Explorador derrubaria a area de trabalho, e apps da loja dividem um processo so.
    pub fn pode_finalizar(&self) -> bool { !self.janelas.is_empty() && !self.exe.is_empty() && !e_loja(&self.exe) && !termina(&self.exe, "\\explorer.exe") && !termina(&self.exe, "\\update.exe") }
    pub fn loja(&self) -> bool { e_loja(&self.exe) || (self.exe.to_lowercase().contains("\\windowsapps\\") && self.aumid.contains('!')) }
    pub fn alvo(&self) -> String { if let Some(a) = &self.atalho { a.clone() } else if e_loja(&self.exe) { format!("shell:AppsFolder\\{}", self.aumid) } else { self.exe.clone() } }
}

pub fn sistema(arq: &str) -> String { format!("{}\\System32\\{arq}", std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into())) }

/// Cor mais viva do icone, usada na luz do botao.
pub fn cor_media(px: &[u8]) -> Cor {
    let (mut s, mut n) = ([0f32; 3], 0.001);
    for p in px.chunks_exact(4).step_by(3).filter(|p| p[3] > 80) {
        let c = [p[2] as f32, p[1] as f32, p[0] as f32]; let (mx, mn) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2])); let k = 0.02 + (mx - mn) / 255.;
        for i in 0..3 { s[i] += c[i] * k } n += k;
    }
    let c = s.map(|v| v / n); let k = 235. / c[0].max(c[1]).max(c[2]).max(60.); let f = |v: f32| (v * k / 255.).min(1.);
    Cor { r: f(c[0]), g: f(c[1]), b: f(c[2]), a: 1. }
}

/// Segue a ordem da lista; quem nao esta nela vai para o fim, na ordem em que ja estava.
fn ordenar(apps: &mut [App], lista: &[String]) { apps.sort_by_key(|a| lista.iter().position(|i| *i == a.id).unwrap_or(usize::MAX)) }

#[derive(Default)]
pub struct Modelo { pub apps: Vec<App>, pub ativa: isize, cache: HashMap<isize, (String, String)>, resumo: String, fixados: Vec<u8>, nossos: Option<registro::Nossos>, volta: u32, pub band: Vec<bandeja::Icone>, pub seta: bool, pub aberta: bool, /// Todos os icones de segundo plano a vista.
    pub banda_toda: bool, chamando: HashMap<isize, Instant>, pub com_nome: bool, pub com_avisos: bool }

impl Modelo {
    /// Uma janela piscou para chamar a pessoa.
    /// true = e um chamado novo; quem ja esta chamando repete o aviso a cada piscada.
    pub fn chamar(&mut self, j: isize) -> bool { if j == win::em_uso() || self.chamando.contains_key(&j) { return false; } self.chamando.insert(j, Instant::now()); true }
    pub fn piscando(&self) -> bool { self.apps.iter().any(|a| a.chama.is_some_and(|c| c.elapsed().as_secs_f32() < crate::barra::PISCA)) }
    pub fn atualizar_bandeja(&mut self) { (self.band, self.seta) = bandeja::lista(self.aberta, self.banda_toda) }

    /// Mesmos apps e mesma ordem da barra do Windows. Chamado de novo quando ela muda.
    pub fn sincronizar(&mut self) -> bool {
        let b = registro::bruto(); if b.is_empty() || (b == self.fixados && self.nossos.is_some()) { return false; } let primeira = self.apps.is_empty(); self.fixados = b; let nossos = self.nossos.get_or_insert_with(registro::Nossos::ler).clone(); let mut antes: Vec<String> = if primeira { nossos.ordem.clone() } else { self.apps.iter().map(|a| a.id.clone()).collect() };
        let mut novos: Vec<App> = registro::fixados(&self.fixados).into_iter().filter(|f| !nossos.fora.contains(&f.alvo)).map(|f| {
            if let Some(i) = self.apps.iter().position(|a| a.fixo && a.id == f.alvo) { return self.apps.remove(i); }
            let mut a = App::novo(f.alvo.clone(), f.nome, f.exe, f.aumid, Some(f.alvo.clone()), &[f.alvo]); if !primeira { a.nasceu = Some(Instant::now()) } a
        }).collect();
        for x in nossos.mais { if novos.iter().any(|a| a.id == x.alvo || a.casa(&x.exe, &x.aumid)) { continue }
            // ja aberto: o mesmo icone passa a ser fixo, sem piscar
            let a = if let Some(i) = self.apps.iter().position(|a| if a.fixo { a.id == x.alvo } else { a.casa(&x.exe, &x.aumid) }) { let mut a = self.apps.remove(i); for v in antes.iter_mut().filter(|v| **v == a.id) { *v = x.alvo.clone() } (a.id, a.fixo, a.atalho, a.saindo) = (x.alvo.clone(), true, Some(x.alvo), None); a } else { let mut a = App::novo(x.alvo.clone(), x.nome, x.exe.clone(), x.aumid, Some(x.alvo.clone()), &[x.alvo, x.exe]); if !primeira { a.nasceu = Some(Instant::now()) } a };
            novos.push(a)
        }
        novos.extend(self.apps.drain(..).filter(|a| !a.fixo)); ordenar(&mut novos, &antes); self.apps = novos; true
    }
    /// Fixa ou desafixa. O Windows tambem e avisado, mas a nossa lista vale mesmo se ele ignorar.
    pub fn fixar(&mut self, muda: impl FnOnce(&mut registro::Nossos)) -> bool { let mut n = registro::Nossos::ler(); muda(&mut n); let ok = n.salvar(); if ok { let tinha = !n.ordem.is_empty(); self.nossos = None; self.sincronizar(); self.resumo.push('*'); if tinha { self.guardar_ordem(); } } ok }
    /// Grava a ordem atual dos fixados, para continuar igual depois de reiniciar.
    pub fn guardar_ordem(&mut self) -> bool { let mut n = registro::Nossos::ler(); n.ordem = self.apps.iter().filter(|a| a.fixo).map(|a| a.id.clone()).collect(); let ok = n.salvar(); if ok && self.nossos.is_some() { self.nossos = Some(n) } ok }
    pub fn com_apps(apps: Vec<App>) -> Modelo { Modelo { apps, ..Default::default() } }
    pub fn novo() -> Modelo {
        let mut m = Modelo::default(); if m.sincronizar() && !m.apps.is_empty() { return m; }
        let dir = PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("Microsoft\\Internet Explorer\\Quick Launch\\User Pinned\\TaskBar");
        let mut l: Vec<PathBuf> = std::fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "lnk")).collect()).unwrap_or_default(); l.sort();
        let apps = l.iter().map(|p| {
            let c = p.to_string_lossy().to_string(); let nome = p.file_stem().unwrap_or_default().to_string_lossy().to_string(); let (mut exe, id) = win::atalho(p);
            if exe.is_empty() && nome.contains("Explor") { exe = format!("{}\\explorer.exe", std::env::var("WINDIR").unwrap_or_default()) }
            App::novo(c.clone(), nome, exe, id, Some(c.clone()), &[c])
        }).collect();
        Modelo { apps, ..Default::default() }
    }

    /// Icones ainda deslizando? Tira os que ja terminaram de sair.
    pub fn deslizando(&self) -> bool { self.apps.iter().any(|a| a.presenca() < 1.) }
    pub fn limpar(&mut self) { self.apps.retain(|a| a.fixo || a.saindo.is_none() || a.presenca() > 0.) }

    /// true quando algo mudou e a barra precisa ser redesenhada.
    pub fn atualizar(&mut self, hora: &str) -> bool {
        self.volta += 1; if self.volta % 3 == 0 { self.sincronizar(); } let js = win::janelas(); self.cache.retain(|k, _| js.contains(k)); for a in &mut self.apps { a.janelas.clear() }
        for &j in &js {
            let (exe, id) = self.cache.entry(j).or_insert_with(|| (win::exe_de(win::h(j)), win::id_da_janela(win::h(j)))).clone();
            let loja = e_loja(&exe); let chave = if loja && !id.is_empty() { id.clone() } else if !exe.is_empty() { exe.clone() } else { j.to_string() };
            let i = self.apps.iter().position(|a| a.fixo && a.casa(&exe, &id)).or_else(|| self.apps.iter().position(|a| !a.fixo && a.id == chave)).unwrap_or_else(|| {
                let nome = if loja || exe.is_empty() { win::titulo(win::h(j)) } else if let Some(n) = win::nome_do_programa(&exe) { n } else { Path::new(&exe).file_stem().unwrap_or_default().to_string_lossy().to_string() };
                let pacote = format!("shell:AppsFolder\\{id}"); let fontes = if loja { vec![pacote] } else if id.is_empty() { vec![exe.clone()] } else { vec![exe.clone(), pacote] };
                let eu = e_nosso(&exe); let mut a = App::novo(chave, if eu { "Personalizar o Lumaero".into() } else { nome }, exe, id, None, &fontes); if eu { if let Some(t) = crate::tema::Tema::todos().first() { let f = |l| crate::icones::pixels(crate::icones::Icone::Folha, l, t); (a.p, a.m, a.g) = (f(PEQ), f(MED), f(GRD)); a.cor = cor_media(&a.g) } } if !self.resumo.is_empty() { a.nasceu = Some(Instant::now()) } self.apps.push(a); self.apps.len() - 1
            });
            self.apps[i].janelas.push(j);
        }
        for a in self.apps.iter_mut().filter(|a| !a.fixo) { if a.janelas.is_empty() { a.saindo.get_or_insert_with(Instant::now); } else { a.saindo = None } }
        self.limpar();
        let fg = unsafe { GetForegroundWindow() }; let f = win::em_uso();
        if js.contains(&f) { self.ativa = f } else if (f == 0 && !fg.is_invalid()) || !js.contains(&self.ativa) || win::e_desktop(fg) { self.ativa = 0 }
        self.chamando.retain(|j, _| js.contains(j) && *j != f); for a in &mut self.apps { a.chama = a.janelas.iter().filter_map(|j| self.chamando.get(j)).min().copied(); a.titulo = if self.com_nome && a.janelas.len() == 1 { win::titulo(win::h(a.janelas[0])) } else { String::new() } }
        for a in &mut self.apps { (a.selo, a.prog) = if self.com_avisos { avisos::de(&a.janelas) } else { (None, None) }; a.conta = if self.com_avisos && a.selo.is_none() && !avisos::navegador(&a.exe) { a.janelas.iter().map(|j| avisos::no_titulo(&win::titulo(win::h(*j)))).max().unwrap_or(0) } else { 0 } } avisos::visto();
        let r = format!("{hora}{}{}", self.ativa, self.apps.iter().map(|a| format!("|{}{:?}{}{}{:?}{}{:?}", a.id, a.janelas, a.chama.is_some(), a.titulo, a.selo.as_ref().map(|s| s.chave), a.conta, a.prog.map(|p| ((p.quanto * 100.) as i32, p.jeito)))).collect::<String>());
        let mudou = r != self.resumo; self.resumo = r; mudou
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn app(exe: &str, id: &str) -> App { App { id: String::new(), nome: String::new(), exe: exe.into(), aumid: id.into(), atalho: None, p: vec![], m: vec![], g: vec![], cor: Cor::BRANCO, janelas: vec![], selo: None, conta: 0, prog: None, chama: None, titulo: String::new(), fixo: true, nasceu: None, saindo: None } }
    #[test] fn janela_encontra_o_app() {
        assert!(app("C:\\A\\x.exe", "").casa("c:\\a\\X.EXE", ""));
        assert!(app("C:\\D\\Update.exe", "").casa("C:\\D\\app-1\\Discord.exe", ""));
        assert!(!app("C:\\D\\Update.exe", "").casa("C:\\Outro\\Discord.exe", ""));
        assert!(app("C:\\S\\steam.exe", "").casa("C:\\S\\bin\\cef\\steamwebhelper.exe", "")); assert!(!app("C:\\S\\steam.exe", "").casa("C:\\S\\steamapps\\jogo.exe", ""));
        assert!(app("", "Loja.App!x").casa("C:\\w\\ApplicationFrameHost.exe", "loja.app!x"));
        assert!(!app("C:\\w\\ApplicationFrameHost.exe", "a").casa("C:\\w\\ApplicationFrameHost.exe", "b"));
    }
    #[test] fn ordem_escolhida() { let mut l: Vec<App> = ["a", "b", "novo", "c", "outro"].iter().map(|i| { let mut a = app("", ""); a.id = i.to_string(); a }).collect(); ordenar(&mut l, &["c".into(), "sumiu".into(), "a".into(), "b".into()]); assert_eq!(l.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(), ["c", "a", "b", "novo", "outro"]); }
    #[test] fn quem_aceita_arquivos() { assert!(app("C:\\a.exe", "").aceita_arquivo()); assert!(!app("C:\\Windows\\explorer.exe", "").aceita_arquivo()); assert!(!app("", "x").aceita_arquivo()); }
}
