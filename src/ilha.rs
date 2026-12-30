//! A ilha do tema do Mac: preta, nasce da borda de cima da tela (ou fica solta, em capsula) e muda de tamanho para mostrar musica, volume, bateria,
//! apps que chamam e os arquivos que soltaram nela.
use crate::{desenho::{Pincel, Ret}, musica::{tempo, Faixa, Medidor, COLUNAS}, tema::{Cor, Estilo, Tema}, tocador::{pode, simbolo, Botao, Imagem}, volume::Canal, win};
use std::{sync::Arc, time::Instant};
use windows::{core::implement, Win32::{Foundation::*, Graphics::Direct2D::ID2D1Bitmap, Media::Audio::{eConsole, eRender, Endpoints::*, IMMDeviceEnumerator, MMDeviceEnumerator, AUDIO_VOLUME_NOTIFICATION_DATA}, System::{Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL}, Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS}, SystemInformation::GetLocalTime}, UI::WindowsAndMessaging::*}};

/// O volume mudou: WPARAM = milesimos, LPARAM = 1 sem som.
pub const VOLUME: u32 = WM_APP + 41;
/// Relogios da janela: quadros e fim do aviso.
pub const QUADRO: usize = 1; pub const FIM: usize = 2;
pub const W: f32 = 410.; pub const A: f32 = 312.; const TOPO: f32 = 3.;
/// Altura da fileira de arquivos, quantos cabem nela e o tamanho das figuras.
const ESTANTE: f32 = 62.; const CABEM: usize = 6; pub const FIG: i32 = 64;
/// Uma linha para cada programa com som.
const LINHA: f32 = 26.;

/// Um arquivo na ilha. So o caminho: nada e copiado nem apagado.
pub struct Arquivo { pub caminho: String, pub nome: String, pub px: Option<Vec<u8>> }
/// Junta os novos aos guardados, sem repetir. `figura` le o icone, so dos que vao aparecer.
pub fn juntar(ja: &[Arc<Arquivo>], novos: Vec<String>, figura: impl Fn(&str) -> Option<Vec<u8>>) -> Vec<Arc<Arquivo>> {
    let mut v: Vec<Arc<Arquivo>> = ja.to_vec(); for c in novos { if !c.is_empty() && !v.iter().any(|a| a.caminho.eq_ignore_ascii_case(&c)) { let nome = c.trim_end_matches('\\').rsplit('\\').next().unwrap_or(&c).to_string(); v.push(Arc::new(Arquivo { nome, caminho: c, px: None })) } }
    let n = v.len().saturating_sub(CABEM); for a in &mut v[n..] { if a.px.is_none() { *a = Arc::new(Arquivo { caminho: a.caminho.clone(), nome: a.nome.clone(), px: figura(&a.caminho) }) } } v
}
/// Contagem regressiva: quando acaba e quantos segundos tinha.
pub type Conta = Option<(Instant, u32)>;
fn falta(c: Conta) -> Option<f32> { c.map(|c| c.0.saturating_duration_since(Instant::now()).as_secs_f32().ceil()) }
/// O que se faz no painel. `Virar` troca entre a musica e o painel.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mando { /// Volume de um programa (posicao na lista) e deixar ele mudo.
    Canal(usize, f32), CalarCanal(usize), Volume(f32), Mudo, Acordado, Contar(u32), Mais, Parar, Virar }
impl Mando { fn arrasta(self) -> bool { matches!(self, Mando::Volume(_) | Mando::Canal(..)) } fn igual(self, o: Mando) -> bool { if let (Mando::Canal(a, _), Mando::Canal(b, _)) = (self, o) { return a == b; } std::mem::discriminant(&self) == std::mem::discriminant(&o) && (matches!(self, Mando::Volume(_)) || self == o) } }
const MINUTOS: [u32; 4] = [5, 15, 25, 60];
fn ficha(i: usize) -> Ret { Ret::novo(66. + i as f32 * 68., TOPO + 78., 62., 24.) }
fn mandos(m: Modo, bateria: bool, contando: bool, musica: bool) -> Vec<(Mando, Ret)> {
    let v = TOPO + if bateria { 20. } else { 32. }; let mut l = vec![]; if m == Musica { return vec![(Mando::Virar, Ret::novo(338., TOPO + 91., 24., 24.))]; } if m != Painel { return l; }
    l.extend([(Mando::Volume(0.), Ret::novo(242., v - 9., 64., 18.)), (Mando::Mudo, Ret::novo(213., v - 10., 24., 20.))]); l.push((Mando::Acordado, Ret::novo(156., TOPO + 14., 24., 24.))); if musica { l.push((Mando::Virar, Ret::novo(182., TOPO + 14., 24., 24.))) }
    if contando { l.extend([(Mando::Mais, Ret::novo(236., TOPO + 78., 52., 24.)), (Mando::Parar, Ret::novo(294., TOPO + 78., 42., 24.))]) } else { l.extend(MINUTOS.iter().enumerate().map(|(i, n)| (Mando::Contar(*n), ficha(i)))) } l
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cel { Todos, Um(usize), Limpar }

#[derive(Clone, PartialEq, Debug)]
pub enum Aviso { Fim(u32), Guardou, Volume, Bateria, Faixa, App { nome: String, janela: isize } }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Modo { Linha, Conta, Acabou, Repouso, Toca, Faixa, Volume, Bateria, App, Solte, Guardou, Musica, Painel }
use Modo::*;
impl Modo {
    #[cfg(test)] pub const TODOS: [Modo; 13] = [Repouso, Toca, Faixa, Volume, Bateria, App, Solte, Guardou, Musica, Painel, Conta, Acabou, Linha];
    pub fn tam(self) -> (f32, f32) { match self { Repouso => (96., 22.), Toca => (156., 22.), Faixa => (300., 22.), Volume => (216., 22.), Bateria => (216., 22.), App => (290., 48.), Solte => (290., 62.), Guardou => (216., 22.), Musica => (350., 124.), Painel => (310., 112.), Conta => (108., 22.), Linha => (110., 2.), Acabou => (290., 48.) } }
    /// Com arquivos guardados, o que abre ganha mais uma fileira.
    fn tam_com(self, n: usize, canais: usize) -> (f32, f32) { let (w, a) = self.tam(); if !matches!(self, Musica | Painel) { return (w, a); } (w, a + if n > 0 { ESTANTE } else { 0. } + if canais > 0 { canais as f32 * LINHA + 9. } else { 0. }) }
}
const BOTOES: [Botao; 4] = [Botao::Volta, Botao::Toca, Botao::Pula, Botao::Regua];
fn lugar(b: Botao) -> Option<Ret> { let c = |x: f32, r: f32| Some(Ret::novo(x - r, TOPO + 103. - r, r * 2., r * 2.)); match b { Botao::Volta => c(W / 2. - 50., 14.), Botao::Toca => c(W / 2., 16.), Botao::Pula => c(W / 2. + 50., 14.), Botao::Regua => Some(Ret::novo(83., TOPO + 71., 244., 12.)), _ => None } }
/// Lugar da i-esima figura; o `x` de esvaziar vem depois da ultima.
fn celula(m: Modo, i: usize) -> Ret { let y = TOPO + m.tam().1 + 6.; if i >= CABEM { Ret::novo(321., y + 8., 24., 24.) } else { Ret::novo(62. + i as f32 * 42., y, 40., 48.) } }
/// Contorno da ilha presa no alto: cantos de cima abertos para fora, como o recorte de um MacBook.
fn silhueta(r: Ret, raio: f32, orelha: f32) -> Vec<(f32, f32)> {
    let base = r.base(); let mut v = vec![]; let mut arco = |cx: f32, cy: f32, raio: f32, de: f32| for i in 0..=9 { let g = (de + i as f32 * 10. * if raio < 0. { -1. } else { 1. }).to_radians(); v.push((cx + raio.abs() * g.cos(), cy + raio.abs() * g.sin())) };
    arco(r.dir() + orelha, orelha, -orelha, 270.); arco(r.dir() - raio, base - raio, raio, 0.); arco(r.x + raio, base - raio, raio, 90.); arco(r.x - orelha, orelha, -orelha, 0.); v
}
fn b(a: f32) -> Cor { Cor::BRANCO.com(a) }
fn clara(c: Cor, k: f32) -> Cor { let m = |v: f32| v + (1. - v) * k; Cor { r: m(c.r), g: m(c.g), b: m(c.b), a: 1. } }
const LARANJA: Cor = Cor { r: 1., g: 0.62, b: 0.04, a: 1. }; const VERDE: Cor = Cor { r: 0.2, g: 0.82, b: 0.35, a: 1. }; const VERMELHO: Cor = Cor { r: 1., g: 0.27, b: 0.23, a: 1. };

/// O material da ilha. Sempre escuro o bastante para o texto branco.
struct Pele { cima: Cor, baixo: Cor, beira: Cor, lustro: f32, aura: f32 }
const PRETA: Pele = Pele { cima: Cor::PRETO, baixo: Cor::PRETO, beira: Cor { a: 0., ..Cor::PRETO }, lustro: 0., aura: 0. };
fn escura(c: Cor, teto: f32) -> Cor { let l = c.r * 0.3 + c.g * 0.59 + c.b * 0.11; let k = (teto / l.max(0.001)).min(1.); Cor { r: c.r * k, g: c.g * k, b: c.b * k, a: 1. } }
fn pele(t: &Tema) -> Pele {
    let o = t.orbe_escuro; let g = |v: f32| Cor { r: v, g: v, b: v * 1.04, a: 1. };
    match t.estilo {
        Estilo::Win7 | Estilo::Vista | Estilo::Novo7 | Estilo::Frutiger => Pele { cima: escura(o, 0.3).com(0.95), baixo: escura(o, 0.1).com(0.96), beira: t.luz.com(0.75), lustro: 0.3, aura: 0.35 },
        Estilo::Xp => Pele { cima: Cor { r: 0.12, g: 0.33, b: 0.8, a: 1. }, baixo: Cor { r: 0.05, g: 0.18, b: 0.5, a: 1. }, beira: b(0.5), lustro: 0.3, aura: 0. }, Estilo::Win8 => { let c = escura(o, 0.2); Pele { cima: c, baixo: c, beira: t.luz.com(0.6), lustro: 0., aura: 0. } }
        Estilo::Liquid => Pele { cima: g(0.2).com(0.88), baixo: g(0.09).com(0.84), beira: b(0.7), lustro: 0.16, aura: 0.15 },
        Estilo::Neon => Pele { cima: escura(o, 0.07).com(0.97), baixo: g(0.02).com(0.97), beira: t.luz.com(1.), lustro: 0.05, aura: 1. },
        Estilo::Metal => Pele { cima: g(0.36), baixo: g(0.13), beira: b(0.6), lustro: 0.22, aura: 0. },
        Estilo::Win10 => Pele { cima: g(0.12), baixo: g(0.12), beira: g(0.26), lustro: 0., aura: 0. }, Estilo::Win11 => Pele { cima: g(0.15), baixo: g(0.13), beira: g(0.3), lustro: 0., aura: 0. },
        Estilo::Novo10 | Estilo::Novo11 => Pele { cima: escura(o, 0.24).com(0.95), baixo: escura(o, 0.09).com(0.95), beira: t.luz.com(0.7), lustro: 0.14, aura: 0.5 }, Estilo::Mac => Pele { cima: g(0.17).com(0.95), baixo: g(0.1).com(0.95), beira: b(0.25), lustro: 0.06, aura: 0. },
    }
}

/// Volume e bateria do PC, iguais em todas as telas. Bateria: (por cento, na tomada); sem bateria, None.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub struct Estado { /// O PC esta impedido de dormir.
    pub acordado: bool, pub volume: f32, pub mudo: bool, pub bateria: Option<(u8, bool)>, pub rede: u8 }
pub fn bateria() -> Option<(u8, bool)> { let mut s = SYSTEM_POWER_STATUS::default(); unsafe { GetSystemPowerStatus(&mut s).ok()? } if s.BatteryFlag & 128 != 0 || s.BatteryLifePercent > 100 { return None; } Some((s.BatteryLifePercent, s.ACLineStatus == 1)) }
/// Vale avisar: entrou ou saiu da tomada, ou caiu para 20 ou 10 por cento.
pub fn avisa_bateria(antes: Option<(u8, bool)>, agora: Option<(u8, bool)>) -> bool { matches!((antes, agora), (Some(a), Some(d)) if a.1 != d.1 || !d.1 && [20, 10].iter().any(|n| a.0 > *n && d.0 <= *n)) }

/// Uso do processador (desde a leitura anterior) e da memoria, em por cento.
#[derive(Default)]
pub struct Medida { antes: Option<(Instant, u64, u64)>, pub uso: Option<(u8, u8)> }
impl Medida {
    /// Uma leitura por segundo basta; so roda com o painel aberto.
    pub fn medir(&mut self) {
        use windows::Win32::System::{SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX}, Threading::GetSystemTimes}; if self.antes.is_some_and(|a| a.0.elapsed().as_millis() < 900) { return; } let mut t = [FILETIME::default(); 3]; let [o, k, u] = &mut t; let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        unsafe { if GetSystemTimes(Some(o), Some(k), Some(u)).is_err() || GlobalMemoryStatusEx(&mut m).is_err() { return; } } let n = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64; let (livre, tudo) = (n(t[0]), n(t[1]) + n(t[2])); // o tempo do nucleo ja inclui o livre
        self.uso = self.antes.filter(|a| a.0.elapsed().as_secs() < 3 && tudo > a.2).map(|(_, l, q)| ((100 - (100 * livre.saturating_sub(l) / (tudo - q)).min(100)) as u8, m.dwMemoryLoad as u8)); self.antes = Some((Instant::now(), livre, tudo))
    }
}
/// Impede o PC e a tela de dormirem, ou solta. Vale so enquanto o Lumaero esta aberto.
pub fn acordado(sim: bool) { use windows::Win32::System::Power::*; unsafe { SetThreadExecutionState(if sim { ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED } else { ES_CONTINUOUS }); } }

/// Escuta o volume da saida de som em uso.
pub struct Som { v: IAudioEndpointVolume, c: IAudioEndpointVolumeCallback, id: String }
#[implement(IAudioEndpointVolumeCallback)] struct Ouvido(isize);
impl IAudioEndpointVolumeCallback_Impl for Ouvido_Impl { fn OnNotify(&self, p: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> windows::core::Result<()> { if let Some(d) = unsafe { p.as_ref() } { unsafe { let _ = PostMessageW(Some(win::h(self.0)), VOLUME, WPARAM((d.fMasterVolume * 1000.).round() as usize), LPARAM(d.bMuted.as_bool() as isize)); } } Ok(()) } }
impl Som {
    fn saida() -> windows::core::Result<(windows::Win32::Media::Audio::IMMDevice, String)> { unsafe { let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?; let d = e.GetDefaultAudioEndpoint(eRender, eConsole)?; let p = d.GetId()?; let s = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as _)); Ok((d, s)) } }
    pub fn novo(dono: HWND) -> windows::core::Result<Som> { unsafe { let (d, id) = Self::saida()?; let v: IAudioEndpointVolume = d.Activate(CLSCTX_ALL, None)?; let c: IAudioEndpointVolumeCallback = Ouvido(dono.0 as isize).into(); v.RegisterControlChangeNotify(&c)?; Ok(Som { v, c, id }) } }
    pub fn por(&self, n: f32) { unsafe { let _ = self.v.SetMasterVolumeLevelScalar(n.clamp(0., 1.), std::ptr::null()); if n > 0. { let _ = self.v.SetMute(false, std::ptr::null()); } } }
    pub fn calar(&self) { unsafe { if let Ok(m) = self.v.GetMute() { let _ = self.v.SetMute(!m.as_bool(), std::ptr::null()); } } }
    /// Trocaram de fone ou caixa de som.
    pub fn velho(&self) -> bool { Self::saida().map_or(true, |s| s.1 != self.id) }
    pub fn ler(&self) -> (f32, bool) { unsafe { (self.v.GetMasterVolumeLevelScalar().unwrap_or(0.), self.v.GetMute().is_ok_and(|m| m.as_bool())) } }
}
impl Drop for Som { fn drop(&mut self) { unsafe { let _ = self.v.UnregisterControlChangeNotify(&self.c); } } }

/// Mola: chega rapido, passa um pouquinho do ponto e assenta.
#[derive(Clone, Copy)]
struct Mola { v: f32, vel: f32 }
impl Mola { fn ir(&mut self, alvo: f32, dt: f32) -> bool { for _ in 0..4 { let h = dt / 4.; self.vel += ((alvo - self.v) * 420. - self.vel * 30.) * h; self.v += self.vel * h } if (alvo - self.v).abs() < 0.15 && self.vel.abs() < 2. { (self.v, self.vel) = (alvo, 0.); false } else { true } } }

pub struct Ilha {
    pub hwnd: HWND, p: Pincel, pub e: f32, mon: RECT, x: i32, larg: Mola, alt: Mola, modo: Modo, antes: Modo, funde: f32, aviso: Option<(Aviso, Instant)>, dentro: Option<Instant>, saiu: Option<Instant>, aberta: bool,
    capa: Imagem, icone: Option<ID2D1Bitmap>, titulo: String, calor: [f32; 4], sobre: Option<Botao>, segura: Option<Botao>, puxa: Option<f32>, nivel: f32, pub estado: Estado, visto: bool, pub rastreia: bool, anima: bool, ultimo: Instant, par: bool,
    /// Capsula solta, como no iPhone; e se guarda arquivos.
    pub solta: bool, pub guarda: bool, recebe: bool, arqs: Vec<(Arc<Arquivo>, Option<ID2D1Bitmap>)>, sobre_arq: Option<Cel>, segura_arq: Option<(Cel, i32, i32)>,
    conta: Conta, virada: bool, tem_musica: bool, sobre_mando: Option<Mando>, segura_mando: Option<Mando>, segundo: i32, uso: Option<(u8, u8)>,
    /// Cores do tema em vez de preta (None: preta so no Mac) e, sem barra embaixo dela, virar uma linha quando uma janela chega ao alto.
    pub cores: Option<bool>, recolhe: bool,
    /// O que pediram no painel, para quem cuida da janela executar.
    pub pedido: Option<Mando>,
    /// Os programas com som, com o volume de cada um.
    canais: Vec<Canal>,
}
impl Ilha {
    pub fn nova(hwnd: HWND, e: f32, mon: RECT) -> windows::core::Result<Ilha> {
        let p = Pincel::novo((W * e).round() as i32, (A * e).round() as i32, e)?; let (w, a) = Repouso.tam(); let m = |v| Mola { v, vel: 0. }; let x = (mon.left + mon.right - p.sup.w) / 2;
        Ok(Ilha { hwnd, p, e, mon, x, larg: m(w), alt: m(a), modo: Repouso, antes: Repouso, funde: 1., aviso: None, dentro: None, saiu: None, aberta: false, capa: Default::default(), icone: None, titulo: String::new(), calor: [0.; 4], sobre: None, segura: None, puxa: None, nivel: 0., estado: Default::default(), visto: false, rastreia: false, anima: false, ultimo: Instant::now(), par: false, solta: false, guarda: true, recebe: false, arqs: vec![], sobre_arq: None, segura_arq: None, conta: None, virada: false, tem_musica: false, sobre_mando: None, segura_mando: None, segundo: -1, uso: None, cores: None, recolhe: false, pedido: None, canais: vec![] })
    }
    fn tempo_do(a: &Aviso) -> f32 { match a { Aviso::Volume => 1.4, Aviso::Guardou => 2., Aviso::Fim(_) => 12., Aviso::Faixa => 2.8, Aviso::Bateria => 3., Aviso::App { .. } => 4.5 } }
    /// O que mostrar agora. Com o mouse em cima ela abre; um app chamando continua a vista, para dar para clicar.
    pub fn quer(&self, f: Option<&Faixa>) -> Modo {
        if self.recebe { return Solte; }
        let a = self.aviso.as_ref().filter(|a| self.puxa.is_none() && (a.1.elapsed().as_secs_f32() < Self::tempo_do(&a.0) || self.dentro.is_some() && matches!(a.0, Aviso::App { .. }))).map(|a| &a.0);
        if matches!(a, Some(Aviso::App { .. })) { return App; } if matches!(a, Some(Aviso::Fim(_))) { return Acabou; } if self.aberta { return if f.is_some() && !self.virada { Musica } else { Painel }; }
        match a { Some(Aviso::Volume) => Volume, Some(Aviso::Guardou) => Guardou, Some(Aviso::Bateria) => Bateria, Some(Aviso::Faixa) if f.is_some() => Faixa, _ => if self.recolhe { Linha } else if f.is_some_and(|f| f.tocando) { Toca } else if self.conta.is_some() { Conta } else { Repouso } }
    }
    pub fn avisar(&mut self, a: Aviso, icone: Option<(&[u8], u32)>) {
        // o app que chama nao some por causa do volume ou da musica
        if !matches!(a, Aviso::App { .. } | Aviso::Fim(_)) && matches!(&self.aviso, Some((q @ (Aviso::App { .. } | Aviso::Fim(_)), t)) if t.elapsed().as_secs_f32() < Self::tempo_do(q)) { return; } if let Some((px, l)) = icone { self.icone = self.p.bitmap(px, l, l) } self.aviso = Some((a, Instant::now())); self.acordar()
    }
    /// Chegou outra musica, ou ela parou.
    pub fn musica(&mut self, f: Option<&Faixa>) { let t = f.map_or(String::new(), |f| format!("{}|{}", f.titulo, f.artista)); if t != self.titulo { self.titulo = t; if f.is_some_and(|f| f.tocando) { self.avisar(Aviso::Faixa, None) } } self.acordar() }
    /// Os icones de segundo plano chegaram ao meio da barra: a ilha cede o lugar. `limite` em pixels da tela.
    pub fn ceder(&mut self, limite: i32) { let meio = (self.mon.left + self.mon.right) / 2; let x = meio.min(limite - ((Toca.tam().0 / 2. + 14.) * self.e) as i32) - self.p.sup.w / 2; if x != self.x { self.x = x; self.acordar() } }
    pub fn acordar(&mut self) { if !self.anima && !self.hwnd.is_invalid() { self.anima = true; self.ultimo = Instant::now(); { win::relogio(self.hwnd, QUADRO, 15); } } }
    pub fn esconder(&mut self) { self.visto = false; self.anima = false; (self.dentro, self.saiu, self.aberta, self.sobre, self.segura, self.puxa) = (None, None, false, None, None, None); (self.recebe, self.sobre_arq, self.segura_arq) = (false, None, None); (self.virada, self.sobre_mando, self.segura_mando, self.pedido) = (false, None, None, None); if !self.hwnd.is_invalid() { unsafe { for i in [QUADRO, FIM] { win::parar(self.hwnd, i); } let _ = ShowWindow(self.hwnd, SW_HIDE); } } }
    fn botao(&self, x: i32, y: i32) -> Option<Botao> { if self.modo != Musica || self.funde < 0.5 { return None; } let (x, y) = (x as f32 / self.e, y as f32 / self.e); BOTOES.into_iter().find(|b| lugar(*b).is_some_and(|r| r.tem(x, y))) }
    pub fn recolher(&mut self, sim: bool) { if self.recolhe != sim { self.recolhe = sim; self.acordar() } }
    // ---------- painel ----------
    pub fn contar(&mut self, c: Conta) { if self.conta != c { self.conta = c; self.acordar() } }
    pub fn medindo(&self) -> bool { self.visto && self.modo == Painel }
    /// De meio em meio segundo: redesenha so quando o numero muda e aparece.
    pub fn relogio(&mut self, uso: Option<(u8, u8)>, f: Option<&Faixa>, som: Option<&Medidor>, t: &Tema) { let s = falta(self.conta).map_or(-1, |s| s as i32); if s != self.segundo || self.modo == Painel && uso != self.uso { self.segundo = s; self.uso = uso; if self.visto && !self.anima && matches!(self.modo, Conta | Toca | Painel) { self.pintar(f, som, t) } } }
    pub fn a_vista(&self) -> bool { self.visto && matches!(self.modo, Musica | Painel) }
    /// Durante o arraste a lista nao muda, para a mao nao pular de um programa para outro.
    pub fn por_canais(&mut self, l: Vec<Canal>) { if self.canais == l { return; } if matches!(self.segura_mando, Some(Mando::Canal(..))) && (l.len() != self.canais.len() || l.iter().zip(&self.canais).any(|(a, b)| a.nome != b.nome)) { return; } self.canais = l; self.acordar() }
    pub fn nome_do_canal(&self, i: usize) -> Option<String> { self.canais.get(i).map(|c| c.nome.clone()) }
    fn linha_do(&self, m: Modo, i: usize) -> f32 { TOPO + m.tam().1 + if self.arqs.is_empty() { 0. } else { ESTANTE } + 4. + i as f32 * LINHA }
    fn dos_canais(&self, m: Modo) -> Vec<(Mando, Ret)> { if !matches!(m, Musica | Painel) { return vec![]; } (0..self.canais.len()).flat_map(|i| { let y = self.linha_do(m, i); [(Mando::Canal(i, 0.), Ret::novo(184., y + 2., 126., 22.)), (Mando::CalarCanal(i), Ret::novo(64., y + 2., 24., 22.))] }).collect() }
    fn mando_em(&self, x: i32, y: i32) -> Option<Mando> { if self.funde < 0.5 { return None; } let (x, y) = (x as f32 / self.e, y as f32 / self.e); mandos(self.modo, self.estado.bateria.is_some(), self.conta.is_some(), self.tem_musica).into_iter().chain(self.dos_canais(self.modo)).find(|m| m.1.tem(x, y)).map(|(m, r)| { let k = ((x - r.x) / r.w).clamp(0., 1.); match m { Mando::Volume(_) => Mando::Volume(k), Mando::Canal(i, _) => Mando::Canal(i, k), m => m } }) }
    fn volume_no(&self, m: Mando, x: i32) -> Mando { if let Mando::Canal(i, _) = m { return Mando::Canal(i, ((x as f32 / self.e - 184.) / 126.).clamp(0., 1.)); } Mando::Volume(((x as f32 / self.e - 242.) / 64.).clamp(0., 1.)) }
    pub fn virar(&mut self) { self.virada ^= true; self.acordar() }
    // ---------- arquivos ----------
    pub fn por_arquivos(&mut self, l: &[Arc<Arquivo>]) { self.arqs = l.iter().map(|a| (a.clone(), a.px.as_ref().and_then(|p| self.p.bitmap(p, FIG as u32, FIG as u32)))).collect(); (self.sobre_arq, self.segura_arq) = (None, None); self.acordar() }
    /// Um arquivo passa por cima, vindo de outro programa.
    pub fn receber(&mut self, sim: bool) { if self.recebe != sim { self.recebe = sim; self.acordar() } }
    /// Mais de um: a primeira figura leva todos de uma vez.
    fn celulas(&self) -> Vec<Cel> { let n = self.arqs.len(); let mut v = vec![]; if n > 1 { v.push(Cel::Todos) } v.extend((n.saturating_sub(CABEM - v.len())..n).map(Cel::Um)); v }
    fn arquivo_em(&self, x: i32, y: i32) -> Option<Cel> { if !matches!(self.modo, Musica | Painel) || self.funde < 0.5 || self.arqs.is_empty() { return None; } let (x, y) = (x as f32 / self.e, y as f32 / self.e); if celula(self.modo, CABEM).tem(x, y) { return Some(Cel::Limpar); } self.celulas().into_iter().enumerate().find(|(i, _)| celula(self.modo, *i).tem(x, y)).map(|c| c.1) }
    pub fn caminhos(&self, c: Cel) -> Vec<String> { match c { Cel::Todos => self.arqs.iter().map(|a| a.0.caminho.clone()).collect(), Cel::Um(i) => self.arqs.get(i).map(|a| a.0.caminho.clone()).into_iter().collect(), Cel::Limpar => vec![] } }
    /// Puxaram uma figura para fora: os arquivos que vao junto.
    pub fn puxar_fora(&mut self, x: i32, y: i32) -> Option<Vec<String>> { let (c, a, d) = self.segura_arq?; if c == Cel::Limpar || (x - a).abs().max((y - d).abs()) < 6 { return None; } self.segura_arq = None; Some(self.caminhos(c)) }
    pub fn largar_arquivo(&mut self, x: i32, y: i32) -> Option<Cel> { let (c, ..) = self.segura_arq.take()?; (self.arquivo_em(x, y) == Some(c)).then_some(c) }
    fn ponto(&self, x: i32) -> f32 { let r = lugar(Botao::Regua).unwrap(); ((x as f32 / self.e - r.x) / r.w).clamp(0., 1.) }
    pub fn mexer(&mut self, q: Option<(i32, i32)>) {
        match q { Some((x, y)) => { if self.dentro.is_none() { self.dentro = Some(Instant::now()) } self.saiu = None; if self.puxa.is_some() { self.puxa = Some(self.ponto(x)) } if let Some(m) = self.segura_mando.filter(|m| m.arrasta()) { self.pedido = Some(self.volume_no(m, x)) } self.sobre_mando = self.mando_em(x, y); self.sobre = self.botao(x, y); self.sobre_arq = self.arquivo_em(x, y) } None => { self.rastreia = false; self.dentro = None; self.saiu = Some(Instant::now()); self.sobre = None; self.sobre_arq = None; self.sobre_mando = None } } self.acordar()
    }
    pub fn apertar(&mut self, x: i32, y: i32, f: Option<&Faixa>) { if self.modo == Acabou { return self.dispensar(); } if let Some(m) = self.mando_em(x, y) { self.segura_mando = Some(m); if m.arrasta() { self.pedido = Some(m) } return self.acordar(); } if let Some(c) = self.arquivo_em(x, y) { self.segura_arq = Some((c, x, y)); return self.acordar(); } if self.modo == Painel { return; } match self.botao(x, y) { Some(Botao::Regua) => if f.is_some_and(|f| f.busca) { self.puxa = Some(self.ponto(x)) }, b => self.segura = Some(b.unwrap_or(Botao::Abrir)) } self.acordar() }
    /// Botao clicado e ponto da linha do tempo. Fora dos botoes, `Abrir`.
    pub fn largar(&mut self, x: i32, y: i32) -> Option<(Botao, f32)> { if let Some(m) = self.segura_mando.take() { if !m.arrasta() && self.mando_em(x, y).is_some_and(|q| q.igual(m)) { self.pedido = Some(m) } self.acordar(); return None; } let b = self.botao(x, y).unwrap_or(Botao::Abrir); let r = self.puxa.map(|p| (Botao::Regua, p)).or(self.segura.filter(|s| *s == b).map(|b| (b, 0.))); self.soltar(); r }
    pub fn soltar(&mut self) { self.segura_mando = None; self.segura_arq = None; self.puxa = None; self.segura = None; self.acordar() }
    /// A janela do app que esta chamando, se e isso que a ilha mostra.
    pub fn chamando(&self) -> Option<isize> { match &self.aviso { Some((Aviso::App { janela, .. }, _)) if self.modo == App => Some(*janela), _ => None } }
    pub fn dispensar(&mut self) { self.aviso = None; self.acordar() }

    /// Um quadro. true = ainda se mexe.
    fn andar(&mut self, dt: f32, f: Option<&Faixa>) -> bool {
        // espera um instante para abrir e para fechar: passar por cima nao abre, e escorregar para fora nao fecha
        if self.dentro.is_some_and(|d| d.elapsed().as_millis() > if self.modo == Linha { 350 } else { 110 }) { self.aberta = true } if self.puxa.is_none() && self.segura_mando.is_none() && self.saiu.is_some_and(|d| d.elapsed().as_millis() > 200) { self.aberta = false; self.virada = false; self.saiu = None } self.tem_musica = f.is_some();
        let m = self.quer(f); if m != self.modo { (self.antes, self.modo, self.funde) = (self.modo, m, 0.) } let (w, a) = m.tam_com(self.arqs.len(), self.canais.len()); let mut vivo = self.larg.ir(w, dt) | self.alt.ir(a, dt); self.funde = (self.funde + dt * 5.5).min(1.);
        let ir = |v: &mut f32, m: f32, vel: f32| { *v += (m - *v) * (1. - (-dt * vel).exp()); if (m - *v).abs() < 0.004 { *v = m; false } else { true } };
        for (i, b) in BOTOES.iter().enumerate() { vivo |= ir(&mut self.calor[i], if f.is_some_and(|f| pode(*b, f)) && (self.sobre == Some(*b) || *b == Botao::Regua && self.puxa.is_some()) { 1. } else { 0. }, 15.) } vivo |= ir(&mut self.nivel, if self.estado.mudo { 0. } else { self.estado.volume }, 22.);
        vivo || self.funde < 1. || self.saiu.is_some() || self.dentro.is_some() && !self.aberta || self.puxa.is_some()
    }
    /// O relogio de quadros da janela.
    pub fn passo(&mut self, f: Option<&Faixa>, som: Option<&Medidor>, t: &Tema) {
        let dt = self.ultimo.elapsed().as_secs_f32().min(0.05); self.ultimo = Instant::now(); let vivo = self.andar(dt, f); self.pintar(f, som, t); if vivo { return; }
        self.anima = false; unsafe { win::parar(self.hwnd, QUADRO); if let Some((a, q)) = &self.aviso { let resta = Self::tempo_do(a) - q.elapsed().as_secs_f32(); if resta > 0. { SetTimer(Some(self.hwnd), FIM, (resta * 1000.) as u32 + 20, None); } } }
    }
    /// Ondas e tempo da musica; se a ilha ja se mexe, o quadro dela cuida disso. Metade dos quadros basta.
    pub fn onda(&mut self, f: Option<&Faixa>, som: Option<&Medidor>, t: &Tema) { self.par = !self.par; if self.visto && !self.anima && self.par && matches!(self.modo, Toca | Faixa | Musica) { self.desenhar(f, som, t, true); self.p.sup.mostrar(self.hwnd, self.x, self.mon.top, Some(self.colunas())) } }
    /// Colunas que a ilha parada ocupa, com a sombra: so elas mudam com a musica.
    fn colunas(&self) -> (i32, i32) { let r = self.forma(); let k = self.p.escala(); ((((r.x - 20.) * k) as i32).max(0), (((r.dir() + 20.) * k) as i32 + 1).min(self.p.sup.w)) }
    pub fn pintar(&mut self, f: Option<&Faixa>, som: Option<&Medidor>, t: &Tema) { self.desenhar(f, som, t, false); self.p.sup.mostrar_com(self.hwnd, self.x, self.mon.top, 255); if !self.visto { self.visto = true; unsafe { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); } } }

    // ---------- desenho ----------
    fn forma(&self) -> Ret { let w = self.larg.v.clamp(40., W - if self.solta { 8. } else { 32. }); Ret::novo((W - w) / 2., TOPO, w, self.alt.v.clamp(1., A - TOPO - 8.)) }
    fn desenhar(&mut self, f: Option<&Faixa>, som: Option<&Medidor>, t: &Tema, parte: bool) {
        let cs = self.colunas(); self.capa.por(&self.p, f.and_then(|f| f.capa.as_ref())); let p = &self.p; let r = self.forma(); let raio = (r.a / 2.).min(26.); if parte { p.comecar_em(cs.0, cs.1) } else { p.comecar() } let alta = ((r.a - 22.) / 40.).clamp(0., 1.);
        let corpo = if self.solta { r } else { Ret::novo(r.x, 0., r.w, r.base() + 1.5 * (1. - alta)) }; let (canto, orelha) = ((10. + 14. * alta).min(corpo.a * 0.6), (6. + 4. * alta).min(corpo.a * 0.4)); let q = if self.cores.unwrap_or(t.estilo != Estilo::Mac) { pele(t) } else { PRETA };
        for i in 1..=4 { let i = i as f32; let k = Cor::PRETO.com(0.07 * alta); if alta <= 0. {} else if self.solta { p.cheio(Ret::novo(r.x - i, r.y - i + 2., r.w + i * 2., r.a + i * 2.), raio + i, k, k) } else { p.poligono(&silhueta(Ret::novo(corpo.x - i, 0., corpo.w + i * 2., corpo.a + i + 1.), canto + i, orelha), k, k) } }
        let mais = |i: f32, c: Cor| if self.solta { p.cheio(Ret::novo(r.x - i, r.y - i, r.w + i * 2., r.a + i * 2.), raio + i, c, c) } else { let z = silhueta(Ret::novo(corpo.x - i, 0., corpo.w + i * 2., corpo.a + i), canto + i, orelha); p.poligono(&z, c, c) };
        for i in 2..=4 { if q.aura > 0. { mais(i as f32, t.luz.com(0.13 * q.aura)) } }
        if self.solta { p.cheio(r, raio, q.cima, q.baixo); let v = q.beira.a > 0.; p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), raio, if v { q.beira } else { b(0.05) }, if v { q.beira.com(q.beira.a * 0.5) } else { b(0.13) }, 1.) } else { if q.beira.a > 0. { mais(1., q.beira) } p.poligono(&silhueta(corpo, canto, orelha), q.cima.com(1.), q.baixo.com(1.)) }
        let (molde, raio) = if self.solta { (r, raio) } else { (Ret::novo(r.x, -30., r.w, corpo.a + 30.), canto) };
        // reflexo do vidro na metade de cima, com o corte seco do Aero
        if q.lustro > 0. && corpo.a > 10. { let z = Ret::novo(corpo.x, corpo.y, corpo.w, (corpo.a * 0.46).min(34.)); if self.solta { p.dentro(molde, raio, || p.cheio(z, 0., b(q.lustro), b(q.lustro * 0.22))) } else { p.poligono(&silhueta(z, 0., orelha), b(q.lustro), b(q.lustro * 0.22)) } }
        // o conteudo antigo sai antes de o novo entrar, sempre dentro da capsula
        let (sai, entra) = (1. - (self.funde * 2.5).min(1.), ((self.funde - 0.25) / 0.6).clamp(0., 1.)); p.dentro(molde, raio, || { if sai > 0. { p.camada(molde, sai, || self.conteudo(self.antes, r, f, som, t)) } if entra > 0. { p.camada(molde, entra, || self.conteudo(self.modo, r, f, som, t)) } }); p.terminar()
    }
    fn ondas(&self, x: f32, meio: f32, alt: f32, c: Cor, som: Option<&Medidor>) { for i in 0..5 { let h = 2.6 + alt * som.map_or(0., |s| s.hist[COLUNAS - 10 + i * 2]) * [0.7, 1., 0.85, 1., 0.65][i]; self.p.cheio(Ret::novo(x + i as f32 * 3.6, meio - h / 2., 2.3, h), 1.1, clara(c, 0.45), clara(c, 0.1)) } }
    fn regua(&self, r: Ret, k: f32, c: Cor) { self.p.cheio(r, r.a / 2., b(0.22), b(0.22)); if k > 0.004 { self.p.cheio(Ret { w: (r.w * k).max(r.a), ..r }, r.a / 2., c, c) } }
    fn pilha(&self, x: f32, meio: f32, (n, tomada): (u8, bool)) { let p = &self.p; let c = if tomada { VERDE } else if n <= 20 { VERMELHO } else { b(1.) }; p.borda(Ret::novo(x + 0.5, meio - 5., 21., 10.), 3., b(0.55), b(0.55), 1.); p.cheio(Ret::novo(x + 22.5, meio - 2., 1.8, 4.), 0.8, b(0.55), b(0.55)); p.cheio(Ret::novo(x + 2.2, meio - 3.3, (17.6 * n as f32 / 100.).max(1.5), 6.6), 1.6, c, c) }
    fn alto_falante(&self) -> &'static str { if self.estado.mudo || self.estado.volume < 0.005 { "\u{E74F}" } else if self.estado.volume < 0.34 { "\u{E993}" } else if self.estado.volume < 0.67 { "\u{E994}" } else { "\u{E995}" } }
    fn lugar_de(&self, m: Modo, q: Mando) -> Option<(Ret, f32)> { let r = mandos(m, self.estado.bateria.is_some(), self.conta.is_some(), self.tem_musica).into_iter().find(|z| z.0.igual(q))?.1; Some((r, if self.segura_mando.is_some_and(|z| z.igual(q)) { 0.34 } else if self.sobre_mando.is_some_and(|z| z.igual(q)) { 0.24 } else { 0. })) }
    fn icone_de(&self, m: Modo, q: Mando, s: &str, t: f32) { if let Some((r, k)) = self.lugar_de(m, q) { if k > 0. { self.p.cheio(r, r.a / 2., b(k), b(k)) } if !s.is_empty() { self.p.simbolo_de(s, r, t, b(0.85)) } } }
    fn chapa(&self, m: Modo, q: Mando, s: &str) { if let Some((r, k)) = self.lugar_de(m, q) { let k = k.max(0.13); self.p.cheio(r, r.a / 2., b(k), b(k)); self.p.texto(s, r, 11.5, true, true, b(0.95)) } }
    /// A fileira de arquivos guardados, embaixo do que ja estava aberto.
    fn estante(&self, m: Modo) {
        if self.arqs.is_empty() { return; } let p = &self.p; let l = celula(m, 0); let f = (W - m.tam().0) / 2.; p.cheio(Ret::novo(f + 16., l.y - 5., m.tam().0 - 32., 1.), 0., b(0.14), b(0.14));
        for (i, c) in self.celulas().into_iter().enumerate() {
            let z = celula(m, i); if self.sobre_arq == Some(c) { p.cheio(z, 8., b(0.18), b(0.18)) } let g = Ret::novo(z.x + 6., z.y + 3., 28., 28.);
            let nome = match c { Cel::Um(n) => { let a = &self.arqs[n]; if let Some(q) = &a.1 { p.imagem(q, g, 1.) } else { p.simbolo_de("\u{E8A5}", g, 20., b(0.8)) } a.0.nome.as_str() } _ => { for k in [5., 0.] { p.cheio(Ret::novo(g.x + 5. + k, g.y + 6. - k, 17., 21.), 3., clara(VERDE, 0.75 - k * 0.06), clara(VERDE, 0.5 - k * 0.06)) } p.texto(&self.arqs.len().to_string(), Ret::novo(g.x + 3., g.y + 6., 21., 21.), 11.5, true, true, Cor::PRETO); "Todos" } }; p.texto(nome, Ret::novo(z.x + 1., z.y + 32., 38., 14.), 9., false, true, b(0.75))
        }
        let z = celula(m, CABEM); let q = if self.sobre_arq == Some(Cel::Limpar) { 0.28 } else { 0.12 }; p.cheio(z, 12., b(q), b(q)); p.simbolo_de("\u{E711}", z, 9., b(0.9))
    }
    /// Embaixo de tudo: nome, volume e mudo de cada programa.
    fn mesa(&self, m: Modo) {
        if self.canais.is_empty() { return; } let p = &self.p; let f = (W - m.tam().0) / 2.; p.cheio(Ret::novo(f + 16., self.linha_do(m, 0) - 3., m.tam().0 - 32., 1.), 0., b(0.14), b(0.14));
        for (i, c) in self.canais.iter().enumerate() {
            let y = self.linha_do(m, i); let v = if c.mudo { 0. } else { c.volume }; let k = if self.sobre_mando == Some(Mando::CalarCanal(i)) { 0.24 } else { 0. }; let z = Ret::novo(64., y + 1., 24., 24.); if k > 0. { p.cheio(z, 12., b(k), b(k)) } p.simbolo_de(if v < 0.005 { "\u{E74F}" } else if v < 0.5 { "\u{E994}" } else { "\u{E995}" }, z, 12.5, b(if c.mudo { 0.5 } else { 0.9 }));
            p.texto(&c.nome, Ret::novo(94., y, 84., LINHA), 12., true, false, b(0.92)); let g = if self.sobre_mando.is_some_and(|m| m.igual(Mando::Canal(i, 0.))) { 3.2 } else { 2.5 }; self.regua(Ret::novo(184., y + LINHA / 2. - g, 126., g * 2.), v, b(1.)); p.texto(&if c.mudo { "mudo".into() } else { format!("{:.0}%", c.volume * 100.) }, Ret::novo(314., y, 38., LINHA), 10.5, false, true, b(0.7))
        }
    }
    fn conteudo(&self, m: Modo, r: Ret, f: Option<&Faixa>, som: Option<&Medidor>, t: &Tema) {
        let p = &self.p; let vazia = Faixa::default(); let f = f.unwrap_or(&vazia); let c = f.capa.as_ref().map_or(t.luz, |c| c.cor).com(1.); let meio = r.y + r.a / 2.;
        match m {
            Repouso if self.estado.acordado && self.arqs.is_empty() => p.simbolo_de("\u{EC32}", Ret::novo(W / 2. - 10., r.y, 20., r.a), 12., LARANJA),
            Repouso => if !self.arqs.is_empty() { let s = self.arqs.len().to_string(); p.simbolo_de("\u{E8A5}", Ret::novo(W / 2. - 19., r.y, 16., r.a), 11., b(0.8)); p.texto(&s, Ret::novo(W / 2. + 1., r.y, 24., r.a), 11.5, true, false, b(0.9)) }
            Linha => {}
            Conta => { p.simbolo_de("\u{E916}", Ret::novo(r.x + 9., r.y, 18., r.a), 11.5, LARANJA); p.texto(&tempo(falta(self.conta).unwrap_or(0.)), Ret::novo(r.x + 32., r.y, r.w - 40., r.a), 12., true, true, b(1.)) }
            Acabou => { let n = if let Some((Aviso::Fim(n), _)) = &self.aviso { *n } else { 0 }; p.cheio(Ret::novo(r.x + 11., meio - 15., 30., 30.), 15., LARANJA, LARANJA); p.simbolo_de("\u{E916}", Ret::novo(r.x + 11., meio - 15., 30., 30.), 15., Cor::PRETO); p.texto("Tempo esgotado", Ret::novo(r.x + 52., meio - 17., r.w - 76., 18.), 13., true, false, b(1.)); p.texto(&if n == 1 { "1 minuto".into() } else { crate::idioma::f("{} minutos", &[&n]) }, Ret::novo(r.x + 52., meio, r.w - 76., 16.), 11., false, false, b(0.65)); p.simbolo_de("\u{E711}", Ret::novo(r.dir() - 30., r.y, 16., r.a), 10., b(0.5)) }
            Solte => { let z = Ret::novo(r.x + 9., r.y + 7., r.w - 18., r.a - 15.); let c = clara(t.luz.com(1.), 0.3); p.cheio(z, 14., c.com(0.18), c.com(0.1)); p.borda(z, 14., c.com(0.8), c.com(0.5), 1.4); p.simbolo_de("\u{E896}", Ret::novo(z.x + 14., z.y, 24., z.a), 17., b(1.)); p.texto("Solte para guardar aqui", Ret::novo(z.x + 46., z.y, z.w - 56., z.a), 13., true, false, b(1.)) }
            Guardou => { p.simbolo_de("\u{E73E}", Ret::novo(r.x + 9., r.y, 18., r.a), 11.5, VERDE); let n = self.arqs.len(); p.texto(&if n == 1 { "1 arquivo guardado".into() } else { crate::idioma::f("{} arquivos guardados", &[&n]) }, Ret::novo(r.x + 30., r.y, r.w - 40., r.a), 11.5, true, false, b(1.)) }
            Toca | Faixa => {
                let z = Ret::novo(r.x + 5., meio - 8., 16., 16.); p.dentro(z, 4.5, || self.capa.crua(p, z, t)); self.ondas(r.dir() - 25., meio, 12., c, som);
                if m == Toca { if let Some(q) = falta(self.conta) { p.texto(&tempo(q), Ret::novo(r.x + 28., r.y, r.w - 60., r.a), 12., true, true, LARANJA) } }
                if m == Faixa { let s = if f.artista.is_empty() { f.titulo.clone() } else { format!("{}  ·  {}", f.titulo, f.artista) }; p.texto(&s, Ret::novo(r.x + 28., r.y, r.w - 60., r.a), 11.5, true, true, b(1.)) }
            }
            Volume => { p.simbolo_de(self.alto_falante(), Ret::novo(r.x + 8., r.y, 18., r.a), 12.5, b(1.)); self.regua(Ret::novo(r.x + 34., meio - 2.5, r.w - 76., 5.), self.nivel, b(1.)); p.texto(&if self.estado.mudo { "Mudo".into() } else { format!("{:.0}%", self.estado.volume * 100.) }, Ret::novo(r.dir() - 42., r.y, 38., r.a), 11., true, true, b(0.9)) }
            Bateria => { let q = self.estado.bateria.unwrap_or((0, false)); p.texto(if q.1 { "Carregando" } else if q.0 <= 20 { "Bateria fraca" } else { "Fora da tomada" }, Ret::novo(r.x + 12., r.y, 110., r.a), 11.5, true, false, b(1.)); let k = if q.1 { VERDE } else if q.0 <= 20 { VERMELHO } else { b(1.) }; p.texto(&format!("{}%", q.0), Ret::novo(r.dir() - 74., r.y, 38., r.a), 11.5, true, true, k); self.pilha(r.dir() - 34., meio, q) }
            App => { let z = Ret::novo(r.x + 11., meio - 15., 30., 30.); if let Some(i) = &self.icone { p.imagem(i, z, 1.) } let nome = if let Some((Aviso::App { nome, .. }, _)) = &self.aviso { nome.as_str() } else { "" }; p.texto(nome, Ret::novo(r.x + 52., meio - 17., r.w - 76., 18.), 13., true, false, b(1.)); p.texto("está chamando você", Ret::novo(r.x + 52., meio, r.w - 76., 16.), 11., false, false, b(0.65)); p.simbolo_de("\u{E76C}", Ret::novo(r.dir() - 28., r.y, 16., r.a), 10., b(0.5)) }
            Musica => {
                self.estante(Musica); self.mesa(Musica); self.icone_de(m, Mando::Virar, "\u{E916}", 14.);
                let y = r.y; let fixo = (W - Musica.tam().0) / 2.; let x = r.x; let z = Ret::novo(x + 15., y + 13., 48., 48.); let v = if self.segura == Some(Botao::Abrir) { 0.94 } else { 1. }; let z = Ret::novo(z.x + 24. * (1. - v), z.y + 24. * (1. - v), 48. * v, 48. * v); p.dentro(z, 10., || self.capa.crua(p, z, t));
                if f.artista.is_empty() { p.texto(&f.titulo, Ret::novo(x + 76., y + 26., 218., 22.), 14.5, true, false, b(1.)) } else { p.texto(&f.titulo, Ret::novo(x + 76., y + 17., 218., 21.), 14.5, true, false, b(1.)); p.texto(&f.artista, Ret::novo(x + 76., y + 37., 218., 18.), 12.5, false, false, b(0.6)) } self.ondas(r.dir() - 37., y + 37., 20., c, som);
                if f.dura > 0. { let k = self.puxa.unwrap_or(f.agora() / f.dura); let g = lugar(Botao::Regua).unwrap(); let e = 2. + 1.2 * self.calor[3]; self.regua(Ret::novo(g.x, g.y + 6. - e, g.w, e * 2.), k, b(0.9)); p.texto(&tempo(k * f.dura), Ret::novo(fixo + 11., g.y - 2., 40., 16.), 10., false, true, b(0.6)); p.texto(&format!("-{}", tempo((1. - k) * f.dura)), Ret::novo(fixo + 299., g.y - 2., 42., 16.), 10., false, true, b(0.6)) }
                for (i, q) in BOTOES.iter().enumerate().take(3) { let z = lugar(*q).unwrap(); let k = if self.segura == Some(*q) { 0.86 } else { 1. }; let (cx, cy, l) = (z.x + z.w / 2., z.y + z.a / 2., z.w / 2. * k); if self.calor[i] > 0.01 { p.cheio(Ret::novo(cx - l, cy - l, l * 2., l * 2.), l, b(0.2 * self.calor[i]), b(0.2 * self.calor[i])) } p.simbolo_de(simbolo(*q, f.tocando), z, if i == 1 { 21. } else { 17. } * k, b(if pode(*q, f) { 1. } else { 0.3 })) }
            }
            Painel => {
                let h = unsafe { GetLocalTime() }; let x = (W - Painel.tam().0) / 2.; let y = r.y; p.texto(&format!("{:02}:{:02}", h.wHour, h.wMinute), Ret::novo(x + 20., y + 8., 110., 38.), 30., true, false, b(1.));
                let (d, s) = (["domingo", "segunda", "terça", "quarta", "quinta", "sexta", "sábado"], ["jan.", "fev.", "mar.", "abr.", "mai.", "jun.", "jul.", "ago.", "set.", "out.", "nov.", "dez."]); p.texto(&crate::idioma::f("{}, {} de {}", &[&crate::idioma::t(d[h.wDayOfWeek as usize % 7]), &h.wDay, &crate::idioma::t(s[(h.wMonth as usize + 11) % 12])]), Ret::novo(x + 21., y + 46., 140., 17.), 11.5, false, false, b(0.65));
                self.icone_de(m, Mando::Virar, "\u{E8D6}", 14.); self.icone_de(m, Mando::Mudo, "", 1.); if let Some((z, _)) = self.lugar_de(m, Mando::Acordado) { let on = self.estado.acordado; if on { p.cheio(z, 12., LARANJA.com(0.28), LARANJA.com(0.28)) } self.icone_de(m, Mando::Acordado, "", 1.); p.simbolo_de("\u{EC32}", z, 14., if on { LARANJA } else { b(0.85) }) }
                let uso = match self.uso { Some((c, r)) => format!("CPU {c}%   RAM {r}%"), None => "CPU ...   RAM ...".into() }; p.texto(&uso, Ret::novo(x + 166., y + 52., 132., 16.), 11., false, true, b(0.65));
                if let Some((_, total)) = self.conta { let q = falta(self.conta).unwrap_or(0.); let y = ficha(0).y; p.texto(&tempo(q), Ret::novo(66., y, 58., 24.), 17., true, false, LARANJA); self.regua(Ret::novo(130., y + 9.5, 94., 5.), q / total.max(1) as f32, LARANJA); self.chapa(m, Mando::Mais, "+5 min"); self.chapa(m, Mando::Parar, "Parar") } else { for n in MINUTOS { self.chapa(m, Mando::Contar(n), &format!("{n} min")) } }
                self.estante(Painel); self.mesa(Painel); let v = if self.estado.bateria.is_some() { y + 20. } else { y + 32. }; p.simbolo_de(self.alto_falante(), Ret::novo(x + 166., v - 9., 18., 18.), 12.5, b(1.)); self.regua(Ret::novo(x + 192., v - 2.5, 64., 5.), self.nivel, b(1.)); p.texto(&format!("{:.0}%", self.estado.volume * 100.), Ret::novo(x + 260., v - 9., 40., 18.), 11., false, true, b(0.75));
                if let Some(q) = self.estado.bateria { let v = y + 40.; self.pilha(x + 163., v, q); self.regua(Ret::novo(x + 192., v - 2.5, 64., 5.), q.0 as f32 / 100., if q.1 { VERDE } else if q.0 <= 20 { VERMELHO } else { b(1.) }); p.texto(&format!("{}%", q.0), Ret::novo(x + 260., v - 9., 40., 18.), 11., false, true, b(0.75)) }
            }
        }
    }
}
/// A capsula em repouso nas amostras dos temas. `px` em BGRA, `w` de largura; `s` = escala.
pub fn carimbar(px: &mut [u8], w: i32, s: f32, solta: bool) { let (lw, la) = Repouso.tam(); let r = la * s / 2.; let cx = w as f32 / 2.; let cy = TOPO * s + r; for y in 0..(cy + r + 1.) as i32 { for x in 0..w { let dx = ((x as f32 + 0.5 - cx).abs() - lw * s / 2. + r).max(0.); let dy = y as f32 + 0.5 - cy; let d = if !solta && dy < 0. { (x as f32 + 0.5 - cx).abs() - lw * s / 2. } else { (dx * dx + dy * dy).sqrt() - r }; let k = (0.5 - d).clamp(0., 1.); if k > 0. { let o = ((y * w + x) * 4) as usize; for q in &mut px[o..o + 3] { *q = (*q as f32 * (1. - k)) as u8 } } } } }

#[cfg(test)]
mod testes {
    use super::*;
    fn nova() -> Ilha { unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } Ilha::nova(HWND::default(), 1., RECT { right: 1366, bottom: 768, ..Default::default() }).unwrap() }
    fn assentar(i: &mut Ilha, f: Option<&Faixa>) -> usize { let mut n = 0; while i.andar(0.016, f) && n < 400 { n += 1; let r = i.forma(); assert!(r.x >= 0. && r.dir() <= W && r.base() <= A) } n }
    #[test] fn tudo_cabe() { for m in Modo::TODOS { let (w, a) = m.tam(); assert!(w * 1.06 < W && a * 1.1 + TOPO < A) } for m in [Musica, Painel] { let (w, a) = m.tam_com(9, crate::volume::CABEM); assert!(a * 1.08 + TOPO < A); for i in 0..=CABEM { let c = celula(m, i); assert!(c.x > (W - w) / 2. + 8. && c.dir() < (W + w) / 2. - 6. && c.base() < TOPO + a) } } let (w, a) = Musica.tam(); let v: Vec<Ret> = BOTOES.iter().map(|b| lugar(*b).unwrap()).collect(); for (i, x) in v.iter().enumerate() { assert!(x.x > (W - w) / 2. && x.dir() < (W + w) / 2. && x.base() <= TOPO + a); for y in &v[i + 1..] { assert!(x.dir() <= y.x || y.dir() <= x.x || x.base() <= y.y || y.base() <= x.y) } } }
    #[test] fn mola_passa_um_pouco_e_assenta() { let mut m = Mola { v: 96., vel: 0. }; let (mut n, mut max) = (0, 0f32); while m.ir(350., 0.016) && n < 200 { n += 1; max = max.max(m.v) } assert!(m.v == 350. && n < 45 && max > 351. && max < 368., "{n} {max}") }
    #[test] fn mostra_a_coisa_certa() {
        let (f, _) = crate::flutuante::amostra(); let mut i = nova(); assert_eq!(i.quer(None), Repouso); i.musica(Some(&f)); assert_eq!(i.quer(Some(&f)), Faixa); i.aviso = None; assert_eq!(i.quer(Some(&f)), Toca); i.musica(Some(&f)); assert!(i.aviso.is_none()); // a mesma musica nao avisa de novo
        i.avisar(Aviso::Volume, None); assert_eq!(i.quer(Some(&f)), Volume); i.avisar(Aviso::App { nome: "x".into(), janela: 7 }, None); i.avisar(Aviso::Volume, None); assert_eq!(i.quer(Some(&f)), App); assentar(&mut i, Some(&f)); assert_eq!(i.chamando(), Some(7)); i.dispensar(); assert_eq!(i.quer(None), Repouso);
        let mut p = f.clone(); p.tocando = false; assert_eq!(i.quer(Some(&p)), Repouso); i.aberta = true; assert_eq!((i.quer(Some(&p)), i.quer(None)), (Musica, Painel));
    }
    #[test] fn abre_com_o_mouse_e_obedece() {
        let (f, _) = crate::flutuante::amostra(); let mut i = nova(); i.mexer(Some((205, 10))); i.andar(0.016, Some(&f)); assert_ne!(i.modo, Musica); std::thread::sleep(std::time::Duration::from_millis(130)); assentar(&mut i, Some(&f)); assert_eq!((i.modo, i.larg.v, i.alt.v), (Musica, 350., 124.));
        let c = |b: Botao| { let r = lugar(b).unwrap(); ((r.x + r.w / 2.) as i32, (r.y + r.a / 2.) as i32) }; for b in &BOTOES[..3] { let (x, y) = c(*b); i.apertar(x, y, Some(&f)); assert!(i.largar(x, y).unwrap().0 == *b); i.apertar(x, y, Some(&f)); assert!(i.largar(30, 20).is_none()) } let (x, y) = c(Botao::Regua); i.apertar(x, y, Some(&f)); let r = i.largar(x, y).unwrap(); assert!(r.0 == Botao::Regua && (r.1 - 0.5).abs() < 0.02);
        i.mexer(None); i.andar(0.016, Some(&f)); assert!(i.aberta); std::thread::sleep(std::time::Duration::from_millis(220)); i.andar(0.016, Some(&f)); assert!(!i.aberta)
    }
    #[test] fn cede_lugar_aos_icones() { let mut i = nova(); i.ceder(1200); assert_eq!(i.x, 478); i.ceder(700); assert_eq!(i.x + 205 + 78 + 14, 700) }
    #[test] fn mede_o_pc() { let mut m = Medida::default(); m.medir(); assert!(m.uso.is_none()); std::thread::sleep(std::time::Duration::from_millis(950)); m.medir(); let u = m.uso.unwrap(); assert!(u.0 <= 100 && (1..=100).contains(&u.1), "{u:?}") }
    #[test] fn recolhe_e_avisa() { let (f, _) = crate::flutuante::amostra(); let mut i = nova(); i.recolher(true); assert_eq!((i.quer(None), i.quer(Some(&f))), (Linha, Linha)); assentar(&mut i, None); assert_eq!(i.modo, Linha); i.avisar(Aviso::Volume, None); assert_eq!(i.quer(None), Volume); i.dispensar(); i.mexer(Some((205, 1))); std::thread::sleep(std::time::Duration::from_millis(150)); i.andar(0.016, None); assert!(!i.aberta); std::thread::sleep(std::time::Duration::from_millis(220)); i.andar(0.016, None); assert!(i.aberta); i.recolher(false); i.aberta = false; assert_eq!(i.quer(None), Repouso) }
    /// O texto e branco: nenhum tema pode deixar a ilha clara.
    #[test] fn pele_sempre_escura() { for t in Tema::todos() { let q = pele(&t); for c in [q.cima, q.baixo] { let v = |x: f32| x + (1. - x) * q.lustro * 0.6; let l = v(c.r) * 0.3 + v(c.g) * 0.59 + v(c.b) * 0.11; assert!(l < 0.5, "{} {l}", t.nome) } } }
    /// A ilha vestida com cada tema. SAIDA=pasta cargo test ilha_peles -- --ignored
    #[test] #[ignore] fn ilha_peles() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let (f, som) = crate::flutuante::amostra(); let ts = Tema::todos(); let (cw, ch, col) = (W as usize * 2, 270usize, 3usize); let (w, a) = (cw * col, ch * ts.len().div_ceil(col)); let mut out = vec![0u8; w * a * 4]; for (i, q) in out.chunks_exact_mut(4).enumerate() { let y = i / w % ch; q.copy_from_slice(&[215 - (y / 5) as u8, 170 - (y / 4) as u8, 120 - (y / 4) as u8, 255]) }
        for (k, t) in ts.iter().enumerate() { let mut i = Ilha::nova(HWND::default(), 2., RECT { right: 1366, bottom: 768, ..Default::default() }).unwrap(); i.modo = Musica; (i.larg.v, i.alt.v) = Musica.tam(); i.solta = matches!(t.estilo, Estilo::Liquid | Estilo::Novo11); i.cores = Some(true); i.desenhar(Some(&f), Some(&som), t, false); let px = i.p.sup.pixels(); for y in 0..ch { for x in 0..cw { let s = &px[(y * cw + x) * 4..][..4]; let o = ((k / col * ch + y) * w + k % col * cw + x) * 4; for c in 0..3 { out[o + c] = (s[c] as f32 + out[o + c] as f32 * (1. - s[3] as f32 / 255.)).min(255.) as u8 } } } }
        win::salvar_png(std::path::Path::new(&format!("{}/ilha_peles.png", std::env::var("SAIDA").unwrap())), &out, w as u32, a as u32).unwrap()
    }
    #[test] fn painel_manda() {
        for (bat, conta, mus) in [(false, false, false), (true, false, true), (true, true, true), (false, true, false)] { let v = mandos(Painel, bat, conta, mus); let (w, a) = Painel.tam(); for (k, (_, x)) in v.iter().enumerate() { assert!(x.x > (W - w) / 2. + 6. && x.dir() < (W + w) / 2. - 6. && x.base() < TOPO + a); for (_, y) in &v[k + 1..] { assert!(x.dir() <= y.x || y.dir() <= x.x || x.base() <= y.y || y.base() <= x.y) } } } let z = mandos(Musica, false, false, true)[0].1; assert!(BOTOES.iter().all(|b| { let r = lugar(*b).unwrap(); r.dir() <= z.x || r.base() <= z.y }));
        let mut i = nova(); i.aberta = true; assentar(&mut i, None); let c = |r: Ret| ((r.x + r.w / 2.) as i32, (r.y + r.a / 2.) as i32); let (x, y) = c(ficha(2)); i.apertar(x, y, None); assert!(i.pedido.is_none() && i.largar(x, y).is_none()); assert_eq!(i.pedido.take(), Some(Mando::Contar(25))); i.apertar(x, y, None); i.largar(x + 68, y); assert!(i.pedido.is_none());
        i.apertar(274, 35, None); assert_eq!(i.pedido.take(), Some(Mando::Volume(0.5))); i.mexer(Some((400, 90))); assert_eq!(i.pedido.take(), Some(Mando::Volume(1.))); i.largar(400, 90); assert!(i.pedido.is_none()); i.mexer(Some((400, 90))); assert!(i.pedido.is_none());
        i.contar(Some((Instant::now() + std::time::Duration::from_secs(90), 90))); assert_eq!(falta(i.conta), Some(90.)); i.aberta = false; assert_eq!(i.quer(None), Conta); let (f, _) = crate::flutuante::amostra(); assert_eq!(i.quer(Some(&f)), Toca); i.aberta = true; assert_eq!(i.quer(Some(&f)), Musica); i.virar(); assert_eq!(i.quer(Some(&f)), Painel);
        i.avisar(Aviso::Fim(25), None); i.avisar(Aviso::Volume, None); assert_eq!(i.quer(Some(&f)), Acabou); assentar(&mut i, Some(&f)); i.apertar(205, 20, Some(&f)); assert!(i.aviso.is_none() && i.largar(205, 20).is_none())
    }
    #[test] fn volume_de_cada_programa() {
        let c = |n: &str, v: f32| Canal { nome: n.into(), volume: v, mudo: false }; let mut i = nova(); i.por_canais(vec![c("Spotify", 0.4), c("Discord", 1.)]); i.aberta = true; assentar(&mut i, None); assert_eq!(i.alt.v, 112. + 2. * LINHA + 9.);
        let y = (i.linha_do(Painel, 1) + 13.) as i32; i.apertar(247, y, None); assert_eq!(i.pedido.take(), Some(Mando::Canal(1, 0.5))); i.por_canais(vec![c("Discord", 0.5)]); assert_eq!(i.canais.len(), 2); i.mexer(Some((900, y))); assert_eq!(i.pedido.take(), Some(Mando::Canal(1, 1.))); i.largar(900, y); assert!(i.pedido.is_none());
        i.apertar(76, y, None); assert!(i.pedido.is_none()); i.largar(76, y); assert_eq!(i.pedido.take(), Some(Mando::CalarCanal(1))); assert_eq!(i.nome_do_canal(0).as_deref(), Some("Spotify")); i.por_canais(vec![]); assentar(&mut i, None); assert_eq!(i.alt.v, 112.)
    }
    #[test] fn guarda_arquivos() {
        let l = std::cell::Cell::new(0); let fig = |_: &str| { l.set(l.get() + 1); None }; let v = juntar(&[], vec!["C:\\a\\um.txt".into(), "c:\\A\\UM.txt".into(), String::new()], fig); assert_eq!((v.len(), v[0].nome.as_str(), l.get()), (1, "um.txt", 1));
        let mut i = nova(); i.por_arquivos(&v); assert_eq!(i.celulas(), [Cel::Um(0)]); l.set(0); let v = juntar(&v, (0..20).map(|n| format!("C:\\b\\{n}.png")).collect(), fig); assert_eq!((v.len(), l.get()), (21, 6)); i.por_arquivos(&v); assert_eq!(i.celulas(), [Cel::Todos, Cel::Um(16), Cel::Um(17), Cel::Um(18), Cel::Um(19), Cel::Um(20)]);
        i.receber(true); assert_eq!(i.quer(None), Solte); i.receber(false); i.avisar(Aviso::Guardou, None); assert_eq!(i.quer(None), Guardou); i.dispensar(); i.aberta = true; assentar(&mut i, None); assert_eq!((i.modo, i.alt.v), (Painel, 112. + ESTANTE));
        let c = |k: usize| { let r = celula(Painel, k); ((r.x + 12.) as i32, (r.y + 12.) as i32) }; let (x, y) = c(1); i.apertar(x, y, None); assert!(i.puxar_fora(x + 2, y).is_none()); assert_eq!(i.puxar_fora(x + 9, y), Some(vec!["C:\\b\\15.png".to_string()])); assert!(i.largar_arquivo(x, y).is_none());
        let (x, y) = c(0); i.apertar(x, y, None); assert_eq!(i.puxar_fora(x, y + 20).unwrap().len(), 21); let (x, y) = c(CABEM); i.apertar(x, y, None); assert!(i.puxar_fora(x + 30, y).is_none()); assert_eq!(i.largar_arquivo(x, y), Some(Cel::Limpar)); i.por_arquivos(&[]); assentar(&mut i, None); assert_eq!(i.alt.v, 112.)
    }
    #[test] fn bateria_avisa_na_hora_certa() { let a = avisa_bateria; assert!(a(Some((50, false)), Some((50, true))) && a(Some((21, false)), Some((20, false))) && a(Some((11, false)), Some((9, false)))); assert!(!a(Some((20, false)), Some((19, false))) && !a(Some((19, true)), Some((20, true))) && !a(None, Some((5, false))) && !a(None, None)) }
    /// Todos os jeitos da ilha, e a mudanca de um para outro. SAIDA=pasta cargo test ilha_fotos -- --ignored --nocapture
    #[test] #[ignore] fn ilha_fotos() { unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); }
        let (f, som) = crate::flutuante::amostra(); let t = Tema::todos().into_iter().find(|t| t.nome == "Mac Escuro").unwrap(); let col = 3usize; let (cw, ch) = (W as usize * 2, A as usize * 2); let n = Modo::TODOS.len() + 6; let arqs = juntar(&[], ["notepad.exe", "calc.exe", "mspaint.exe", "explorer.exe", "cmd.exe", "control.exe", "write.exe"].iter().map(|s| crate::modelo::sistema(s)).collect(), |c| win::icone(c, FIG)); let (w, a) = (cw * col, ch * n.div_ceil(col)); let mut out = vec![0u8; w * a * 4]; for (i, q) in out.chunks_exact_mut(4).enumerate() { let y = i / w % ch; q.copy_from_slice(&if y < 56 { [70, 52, 44, 255] } else { [205, 160, 110, 255] }) }
        let ap = crate::modelo::App::de_programa("Bloco de Notas", &crate::modelo::sistema("notepad.exe"));
        for k in 0..n {
            let mut i = Ilha::nova(HWND::default(), 2., RECT { right: 1366, bottom: 768, ..Default::default() }).unwrap(); i.estado = Estado { acordado: matches!(k, 9 | 16), volume: 0.62, mudo: false, bateria: (k != 9).then_some((64, true)), rede: 1 }; i.uso = Some((12, 63)); i.nivel = 0.62; if matches!(k, 7..=9) { i.canais = [("Spotify", 0.45, false), ("Discord", 0.8, false), ("Chrome", 0.3, true)].map(|(n, v, m)| Canal { nome: n.into(), volume: v, mudo: m }).to_vec() } i.icone = i.p.bitmap(&ap.g, crate::modelo::GRD as u32, crate::modelo::GRD as u32); if k == 5 { i.aviso = Some((Aviso::App { nome: "Bloco de Notas".into(), janela: 1 }, Instant::now())) }
            i.solta = k == 18; if matches!(k, 10 | 16 | 17) { i.conta = Some((Instant::now() + std::time::Duration::from_secs(754), 1500)) } if k == 11 { i.aviso = Some((Aviso::Fim(25), Instant::now())) } if k == 16 { i.virada = true; i.sobre_mando = Some(Mando::Mais) }
            if matches!(k, 0 | 7 | 9 | 17) { i.por_arquivos(&arqs); i.sobre_arq = Some(Cel::Um(3)) }
            if let Some(m) = Modo::TODOS.get(k) { i.modo = *m; (i.larg.v, i.alt.v) = m.tam_com(i.arqs.len(), i.canais.len()); if *m == Musica { i.calor = [0., 1., 0., 0.6] } } else { i.modo = Toca; i.larg.v = 156.; i.aberta = true; for _ in 0..[2, 4, 8, 14, 99, 99][k - 13] { i.andar(0.016, Some(&f)); } }
            let q = Instant::now(); for _ in 0..20 { i.desenhar(Some(&f), Some(&som), &t, false) } println!("{:?} {:.2} ms", i.modo, q.elapsed().as_secs_f32() * 50.); let px = i.p.sup.pixels(); for y in 0..ch { for x in 0..cw { let s = &px[(y * cw + x) * 4..][..4]; let o = ((k / col * ch + y) * w + k % col * cw + x) * 4; for c in 0..3 { out[o + c] = (s[c] as f32 + out[o + c] as f32 * (1. - s[3] as f32 / 255.)).min(255.) as u8 } } }
        }
        win::salvar_png(std::path::Path::new(&format!("{}/ilha.png", std::env::var("SAIDA").unwrap())), &out, w as u32, a as u32).unwrap()
    }
}
