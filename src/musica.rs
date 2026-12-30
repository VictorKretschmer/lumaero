//! O que esta tocando, segundo o proprio Windows: Spotify, navegadores e qualquer programa que avise o sistema.
//! Uma linha separada escuta os avisos; a barra so le o ultimo estado. O som em si nunca e gravado nem enviado: ele so passa pela memoria, para separar grave, medio e agudo.
use crate::{modelo::cor_media, tema::Cor, win};
use std::{cell::RefCell, sync::{mpsc::{channel, Receiver, RecvTimeoutError, Sender}, Arc, Mutex}, time::{Duration, Instant}};
use windows::{
    core::Result,
    Foundation::TypedEventHandler,
    Media::Control::{GlobalSystemMediaTransportControlsSession as Sessao, GlobalSystemMediaTransportControlsSessionManager as Gerente, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Situacao},
    Storage::Streams::DataReader,
    Win32::{Foundation::*, Media::Audio::{eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDevice, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, Endpoints::{IAudioEndpointVolume, IAudioMeterInformation}, IMMDeviceEnumerator, MMDeviceEnumerator}, System::{Com::*, SystemInformation::GetSystemTimeAsFileTime}, UI::WindowsAndMessaging::{PostMessageW, WM_APP}},
};

pub const AVISO: u32 = WM_APP + 22;
const CAPA: f32 = 224.;

pub struct Capa { pub px: Vec<u8>, pub lado: u32, pub cor: Cor }
/// Uma musica (ou video) e o que da para fazer com ela.
#[derive(Clone, Default)]
pub struct Faixa { pub fonte: String, pub fontes: Vec<String>, pub titulo: String, pub artista: String, pub tocando: bool, pub capa: Option<Arc<Capa>>, pub volta: bool, pub pula: bool, pub busca: bool, pub dura: f32, onde: f32, quando: Option<Instant> }
impl Faixa {
    /// Segundos ja tocados, contando o tempo desde o ultimo aviso.
    pub fn agora(&self) -> f32 { let a = self.onde + if self.tocando { self.quando.map_or(0., |q| q.elapsed().as_secs_f32()) } else { 0. }; if self.dura > 0. { a.clamp(0., self.dura) } else { a.max(0.) } }
    /// Mostra o ponto novo sem esperar o programa confirmar.
    pub fn ir(&mut self, s: f32) { self.onde = s; self.quando = Some(Instant::now()) }
    fn aparencia(&self) -> (&str, &[String], &str, &str, [bool; 4], usize, i32) { (&self.fonte, &self.fontes, &self.titulo, &self.artista, [self.tocando, self.volta, self.pula, self.busca], self.capa.as_ref().map_or(0, |c| Arc::as_ptr(c) as usize), self.dura as i32) }
    /// Uma musica parada no tempo, para as amostras.
    pub fn exemplo(titulo: &str, artista: &str, capa: Arc<Capa>) -> Faixa { Faixa { titulo: titulo.into(), artista: artista.into(), tocando: true, capa: Some(capa), volta: true, pula: true, busca: true, dura: 215., onde: 83., ..Default::default() } }
    #[cfg(test)] pub fn de_teste(titulo: &str, artista: &str, capa: Option<Arc<Capa>>) -> Faixa { Faixa { fonte: "Spotify.exe".into(), fontes: vec!["Spotify.exe".into(), "MSEdge".into()], titulo: titulo.into(), artista: artista.into(), tocando: true, capa, volta: true, pula: true, busca: true, dura: 215., onde: 83., quando: Some(Instant::now()) } }
}
pub fn tempo(s: f32) -> String { let s = s.max(0.) as u32; if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) } }

#[derive(Debug)]
pub enum Pedido { Ver, Lista, Tocar, Proxima, Anterior, Ir(f32), Fonte(String), /// Para este programa, mesmo que o player mostre outro.
    Em(String, Box<Pedido>), Fim }
static ESTADO: Mutex<Option<Faixa>> = Mutex::new(None);
pub fn faixa() -> Option<Faixa> { ESTADO.lock().ok().and_then(|e| e.clone()) }
/// Todos que tocam ou estao pausados, sem a capa: cada miniatura mostra o do programa dela.
static TODAS: Mutex<Vec<Faixa>> = Mutex::new(Vec::new());
/// O que toca neste programa. O Windows chama cada um pelo AUMID ou pelo nome do arquivo.
pub fn de(exe: &str, aumid: &str) -> Option<Faixa> { let v = TODAS.lock().ok()?; let mut m: Vec<&Faixa> = v.iter().filter(|f| e_de(&f.fonte, exe, aumid)).collect(); m.sort_by_key(|f| !f.tocando); m.first().map(|f| (*f).clone()) }
/// O Firefox e outros usam um codigo no lugar do nome do arquivo: ai vale o nome conhecido.
pub fn e_de(fonte: &str, exe: &str, aumid: &str) -> bool { if fonte.is_empty() { return false; } if fonte.eq_ignore_ascii_case(aumid) { return true; } let e = exe.to_lowercase(); let arq = e.rsplit('\\').next().unwrap_or(""); if arq.is_empty() { return false; } let raiz = arq.trim_end_matches(".exe"); fonte.to_lowercase().rsplit('\\').next() == Some(arq) || nome_da_fonte(fonte).to_lowercase() == if raiz == "msedge" { "edge" } else { raiz } }
#[cfg(test)] pub fn por_de_teste(f: Option<Faixa>) { *TODAS.lock().unwrap() = f.iter().cloned().collect(); *ESTADO.lock().unwrap() = f }
thread_local! { static CANAL: RefCell<Option<Sender<Pedido>>> = const { RefCell::new(None) }; }
pub fn pedir(p: Pedido) { CANAL.with(|c| if let Some(c) = &*c.borrow() { let _ = c.send(p); }) }
pub fn ligar(sim: bool, dono: HWND) {
    CANAL.with(|c| { let mut c = c.borrow_mut(); match (sim, c.is_some()) {
        (true, false) => { let (vai, vem) = channel(); let eu = vai.clone(); let j = dono.0 as isize; std::thread::spawn(move || { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } let _ = escutar(vem, eu, j); if let Ok(mut e) = ESTADO.lock() { *e = None } if let Ok(mut e) = TODAS.lock() { e.clear() } avisar(j) }); *c = Some(vai) }
        (false, true) => { if let Some(c) = c.take() { let _ = c.send(Pedido::Fim); } }
        _ => {}
    } })
}
fn avisar(j: isize) { unsafe { let _ = PostMessageW(Some(win::h(j)), AVISO, WPARAM(0), LPARAM(0)); } }

/// Sessao e os avisos ligados a ela, desfeitos ao trocar.
struct Ouvido { s: Sessao, id: String, t: [i64; 3] }
impl Ouvido {
    fn novo(s: Sessao, canal: &Sender<Pedido>) -> Result<Ouvido> {
        let id = s.SourceAppUserModelId()?.to_string(); let (a, b, c) = (canal.clone(), canal.clone(), canal.clone());
        let t = [s.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| { let _ = a.send(Pedido::Ver); Ok(()) }))?, s.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| { let _ = b.send(Pedido::Ver); Ok(()) }))?, s.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| { let _ = c.send(Pedido::Ver); Ok(()) }))?];
        Ok(Ouvido { s, id, t })
    }
    fn tocando(&self) -> bool { self.s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|s| s == Situacao::Playing) }
}
impl Drop for Ouvido { fn drop(&mut self) { let _ = self.s.RemoveMediaPropertiesChanged(self.t[0]); let _ = self.s.RemovePlaybackInfoChanged(self.t[1]); let _ = self.s.RemoveTimelinePropertiesChanged(self.t[2]); } }

/// Quem aparece: a escolhida pela pessoa; senao a que ja aparecia, se toca; senao outra que toca; senao a do Windows.
fn escolher(ids: &[(String, bool)], fixa: Option<&str>, antes: &str, atual: &str) -> Option<usize> {
    let acha = |s: &str| ids.iter().position(|i| i.0 == s); if let Some(i) = fixa.and_then(acha) { return Some(i); }
    if let Some(i) = acha(antes).filter(|i| ids[*i].1) { return Some(i); } if let Some(i) = acha(atual).filter(|i| ids[*i].1) { return Some(i); }
    ids.iter().position(|i| i.1).or_else(|| acha(antes)).or_else(|| acha(atual)).or(if ids.is_empty() { None } else { Some(0) })
}

fn escutar(vem: Receiver<Pedido>, eu: Sender<Pedido>, dono: isize) -> Result<()> {
    let g = Gerente::RequestAsync()?.get()?; let (a, b) = (eu.clone(), eu.clone());
    let t1 = g.SessionsChanged(&TypedEventHandler::new(move |_, _| { let _ = a.send(Pedido::Lista); Ok(()) }))?; let t2 = g.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| { let _ = b.send(Pedido::Lista); Ok(()) }))?;
    let mut ouvidos: Vec<Ouvido> = vec![]; let mut lista = true; let mut fixa: Option<String> = None; let mut antes = String::new(); let mut capa = (String::new(), None::<Arc<Capa>>, 0u8);
    'fora: loop {
        if std::mem::take(&mut lista) { ouvidos = g.GetSessions()?.into_iter().filter_map(|s| Ouvido::novo(s, &eu).ok()).collect() }
        let ids: Vec<(String, bool)> = ouvidos.iter().map(|o| (o.id.clone(), o.tocando())).collect(); if fixa.as_ref().is_some_and(|f| !ids.iter().any(|i| i.0 == *f)) { fixa = None }
        let atual = g.GetCurrentSession().and_then(|s| s.SourceAppUserModelId()).map(|s| s.to_string()).unwrap_or_default(); let qual = escolher(&ids, fixa.as_deref(), &antes, &atual);
        let nova = qual.and_then(|i| ler(&ouvidos[i], Some(&mut capa)).ok()).filter(|f| !f.titulo.is_empty()).map(|mut f| { f.fontes = ids.iter().map(|i| i.0.clone()).collect(); f.fontes.dedup(); f }); antes = qual.map(|i| ids[i].0.clone()).unwrap_or_default();
        let todas = ouvidos.iter().enumerate().filter_map(|(i, o)| if Some(i) == qual { nova.clone().map(|f| Faixa { capa: None, ..f }) } else { ler(o, None).ok().filter(|f| !f.titulo.is_empty()) }).collect(); if let Ok(mut t) = TODAS.lock() { *t = todas }
        let muda = { let mut e = ESTADO.lock().unwrap(); let muda = match (&*e, &nova) { (Some(a), Some(b)) => a.aparencia() != b.aparencia() || (a.agora() - b.agora()).abs() > 1.2, (None, None) => false, _ => true }; if muda { *e = nova } muda }; if muda { avisar(dono) }
        // a capa costuma chegar um instante depois do titulo
        let espera = if capa.1.is_none() && capa.2 < 6 && qual.is_some() { 500 } else { 3000 }; let mut p = match vem.recv_timeout(Duration::from_millis(espera)) { Ok(p) => p, Err(RecvTimeoutError::Timeout) => { if ouvidos.is_empty() { lista = true } continue } Err(_) => break };
        loop {
            let (quem, q) = match p { Pedido::Em(f, q) => (f, *q), q => (antes.clone(), q) }; p = q; let s = ouvidos.iter().find(|o| o.id == quem).map(|o| o.s.clone());
            match p { Pedido::Fim => break 'fora, Pedido::Ver => {} Pedido::Lista => lista = true, Pedido::Fonte(f) => fixa = Some(f),
                p => if let Some(s) = s { let _ = match p { Pedido::Tocar => s.TryTogglePlayPauseAsync(), Pedido::Proxima => s.TrySkipNextAsync(), Pedido::Anterior => s.TrySkipPreviousAsync(), Pedido::Ir(q) => s.TryChangePlaybackPositionAsync((q.max(0.) as f64 * 1e7) as i64), _ => unreachable!() }.and_then(|o| o.get()); } }
            // os avisos vem em rajada: junta todos em uma leitura so
            match vem.recv_timeout(Duration::from_millis(50)) { Ok(q) => p = q, Err(_) => break }
        }
    }
    let _ = g.RemoveSessionsChanged(t1); let _ = g.RemoveCurrentSessionChanged(t2); Ok(())
}

fn ler(o: &Ouvido, capa: Option<&mut (String, Option<Arc<Capa>>, u8)>) -> Result<Faixa> {
    let m = o.s.TryGetMediaPropertiesAsync()?.get()?; let (titulo, mut artista) = (crate::idioma::alheio(m.Title()?.to_string()), m.Artist()?.to_string()); if artista.is_empty() { artista = m.AlbumArtist().map(|a| a.to_string()).unwrap_or_default() } let artista = crate::idioma::alheio(artista);
    let i = o.s.GetPlaybackInfo()?; let c = i.Controls()?; let tocando = i.PlaybackStatus()? == Situacao::Playing; let t = o.s.GetTimelineProperties()?; let seg = |t: windows::Foundation::TimeSpan| (t.Duration as f64 / 1e7) as f32;
    let (ini, fim) = (seg(t.StartTime()?), seg(t.EndTime()?)); let dura = (fim - ini).max(0.); let mut onde = seg(t.Position()?) - ini;
    if tocando { let f = unsafe { GetSystemTimeAsFileTime() }; let agora = ((f.dwHighDateTime as i64) << 32) | f.dwLowDateTime as i64; let passou = (agora - t.LastUpdatedTime()?.UniversalTime) as f64 / 1e7; if passou > 0. && passou < dura as f64 { onde += passou as f32 } }
    let figura_da_capa = if let Some(capa) = capa {
    let chave = format!("{}|{titulo}|{artista}", o.id); if capa.0 != chave { *capa = (chave, None, 0) }
    if capa.1.is_none() && capa.2 < 6 { capa.2 += 1; capa.1 = m.Thumbnail().and_then(|r| r.OpenReadAsync()?.get()).and_then(|s| { let n = s.Size()?.min(12 << 20) as u32; let l = DataReader::CreateDataReader(&s)?; let n = l.LoadAsync(n)?.get()?; let mut b = vec![0u8; n as usize]; l.ReadBytes(&mut b)?; figura(&b) }).ok().map(Arc::new) } capa.1.clone()
    } else { None };
    Ok(Faixa { fonte: o.id.clone(), fontes: vec![], titulo, artista, tocando, capa: figura_da_capa, volta: c.IsPreviousEnabled().unwrap_or(false), pula: c.IsNextEnabled().unwrap_or(false), busca: dura > 0. && c.IsPlaybackPositionEnabled().unwrap_or(false), dura, onde, quando: Some(Instant::now()) })
}
/// Recorta o meio da imagem em um quadrado (videos mandam capas largas).
fn figura(b: &[u8]) -> Result<Capa> {
    let (px, w, a) = win::imagem_da_memoria(b, CAPA * 16. / 9.)?; let l = w.min(a); if l == 0 { return Err(E_FAIL.into()); } let (x0, y0) = ((w - l) / 2, (a - l) / 2); let mut q = Vec::with_capacity((l * l * 4) as usize);
    for y in 0..l { let i = (((y0 + y) * w + x0) * 4) as usize; q.extend_from_slice(&px[i..i + (l * 4) as usize]) } let cor = cor_media(&q); Ok(Capa { px: q, lado: l, cor })
}

/// Nome curto de quem toca, quando a barra nao conhece o programa.
pub fn nome_da_fonte(id: &str) -> String {
    let m = id.to_lowercase(); for (p, n) in [("spotify", "Spotify"), ("308046b0af4a39cb", "Firefox"), ("firefox", "Firefox"), ("msedge", "Edge"), ("chrome", "Chrome"), ("brave", "Brave"), ("opera", "Opera"), ("vivaldi", "Vivaldi"), ("zunemusic", "Media Player"), ("vlc", "VLC"), ("applemusic", "Apple Music"), ("deezer", "Deezer"), ("tidal", "TIDAL")] { if m.contains(p) { return n.into(); } }
    let s = id.rsplit(['\\', '!']).next().unwrap_or(id); s.strip_suffix(".exe").unwrap_or(s).to_string()
}

// ---------- altura do som ----------
/// Le a altura do som que sai do PC e separa as batidas do resto.
pub struct Medidor { som: Option<(IAudioMeterInformation, IAudioEndpointVolume)>, achado: Instant, teto: f32, media: f32, pub batida: f32, pub hist: Vec<f32>, /// Grave a agudo, de 0 a 1. So com `quer` ligado o som e escutado; sem isso, sai da altura.
    pub bandas: [f32; BANDAS], pub quer: bool, escuta: Option<Escuta>, tentou: Option<Instant> }
pub const BANDAS: usize = 24;
pub const COLUNAS: usize = 30;
impl Medidor {
    pub fn mudo() -> Medidor { Medidor { som: None, achado: Instant::now(), teto: 0.2, media: 0., batida: 0., hist: vec![0.; COLUNAS], bandas: [0.; BANDAS], quer: false, escuta: None, tentou: None } }
    pub fn novo() -> Medidor { Medidor { som: saida().ok(), achado: Instant::now(), teto: 0.2, media: 0., batida: 0., hist: vec![0.; COLUNAS], bandas: [0.; BANDAS], quer: false, escuta: None, tentou: None } }
    pub fn ler(&mut self, dt: f32) {
        // a saida de som pode trocar (fone, caixa): procura de novo de vez em quando
        if self.achado.elapsed().as_secs() >= 4 { self.som = saida().ok(); self.achado = Instant::now(); if self.escuta.as_ref().is_some_and(|e| e.id != id_da_saida()) { self.escuta = None } }
        let v = self.som.as_ref().and_then(|s| unsafe { s.0.GetPeakValue().ok() }).unwrap_or(0.); self.somar(v, dt);
        if !self.quer { self.escuta = None; return; } if self.escuta.is_none() && self.tentou.is_none_or(|t| t.elapsed().as_secs() >= 4) { self.tentou = Some(Instant::now()); self.escuta = Escuta::nova().ok() }
        // a altura diz se ha som; o grave diz a batida
        if let Some(e) = &mut self.escuta { if e.puxar() { let g = e.separar(&mut self.bandas, dt); self.batida = (self.batida.min(1.) * 0.35).max(g) } else { self.escuta = None } }
    }
    pub fn calar(&mut self, dt: f32) -> bool { self.somar(0., dt); self.batida > 0.01 || self.hist.iter().any(|h| *h > 0.) }
    fn somar(&mut self, v: f32, dt: f32) {
        let antes = self.teto; self.teto = (self.teto * (-dt * 0.12).exp()).max(v).max(0.02); self.media *= antes.min(self.teto) / self.teto; let n = (v / self.teto).clamp(0., 1.); self.media += (n - self.media) * (1. - (-dt * 3.).exp());
        let salto = ((n - self.media * 0.94) * 3.2).clamp(0., 1.) * if v > 0.004 { 1. } else { 0. }; self.batida = (self.batida * (-dt * 6.5).exp()).max(salto);
        self.hist.remove(0); self.hist.push(if v > 0.002 { n.powf(1.6) } else { 0. });
        // sem escutar o som, a altura de cada instante corre do meio para as pontas
        if self.escuta.is_none() || v <= 0. { for i in 0..BANDAS { self.bandas[i] = self.hist[COLUNAS - 1 - i] * (1. - 0.4 * i as f32 / BANDAS as f32) } }
    }
    /// Volume do PC, de 0 a 1.
    pub fn volume(&self, soma: f32) -> Option<f32> { let v = &self.som.as_ref()?.1; unsafe { let n = (v.GetMasterVolumeLevelScalar().ok()? + soma).clamp(0., 1.); v.SetMasterVolumeLevelScalar(n, std::ptr::null()).ok()?; if soma > 0. { let _ = v.SetMute(false, std::ptr::null()); } Some(n) } }
}
const N: usize = 2048;
/// Escuta o que sai para as caixas e separa em faixas. Guarda so os ultimos 43 milesimos de segundo.
struct Escuta { cliente: IAudioClient, leitor: IAudioCaptureClient, id: String, canais: usize, curto: bool, taxa: f32, anel: Vec<f32>, p: usize, veio: Instant, janela: Vec<f32>, giro: Vec<(f32, f32)>, teto: f32, media: f32, golpe: f32 }
fn aparelho() -> Result<IMMDevice> { unsafe { let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?; e.GetDefaultAudioEndpoint(eRender, eConsole) } }
fn id_de(d: &IMMDevice) -> String { unsafe { d.GetId().map(|p| { let s = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as *const _)); s }).unwrap_or_default() } }
fn id_da_saida() -> String { aparelho().map(|d| id_de(&d)).unwrap_or_default() }
impl Escuta {
    fn vazia(cliente: IAudioClient, leitor: IAudioCaptureClient, id: String, canais: usize, curto: bool, taxa: f32) -> Escuta { let (janela, giro) = contas(); Escuta { cliente, leitor, id, canais, curto, taxa, anel: vec![0.; N], p: 0, veio: Instant::now(), janela, giro, teto: 0.4, media: 0., golpe: 0. } }
    fn nova() -> Result<Escuta> { unsafe {
        let d = aparelho()?; let id = id_de(&d); let c: IAudioClient = d.Activate(CLSCTX_ALL, None)?; let f = c.GetMixFormat()?; let q = *f; let (canais, bits, taxa) = (q.nChannels as usize, q.wBitsPerSample, q.nSamplesPerSec as f32);
        let r = c.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 2_000_000, 0, f, None); CoTaskMemFree(Some(f as *const _)); r?; if canais == 0 || !matches!(bits, 16 | 32) { return Err(E_FAIL.into()); }
        let l: IAudioCaptureClient = c.GetService()?; c.Start()?; Ok(Escuta::vazia(c, l, id, canais, bits == 16, taxa))
    } }
    /// Le o que chegou desde a ultima vez. false = a saida mudou ou sumiu.
    fn puxar(&mut self) -> bool { unsafe { loop {
        match self.leitor.GetNextPacketSize() { Err(_) => return false, Ok(0) => break, _ => {} } let (mut b, mut n, mut f) = (std::ptr::null_mut(), 0u32, 0u32); if self.leitor.GetBuffer(&mut b, &mut n, &mut f, None, None).is_err() { return false; }
        let mudo = f & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || b.is_null(); for i in 0..n as usize { let mut v = 0.; if !mudo { for c in 0..self.canais { let k = i * self.canais + c; v += if self.curto { (b as *const i16).add(k).read_unaligned() as f32 / 32768. } else { (b as *const f32).add(k).read_unaligned() } } } self.anel[self.p] = v / self.canais as f32; self.p = (self.p + 1) % N }
        if self.leitor.ReleaseBuffer(n).is_err() { return false; } if n > 0 { self.veio = Instant::now() }
    } if self.veio.elapsed().as_millis() > 120 { self.anel.fill(0.) } true } }
    fn separar(&mut self, out: &mut [f32; BANDAS], dt: f32) -> f32 {
        let mut x: Vec<(f32, f32)> = (0..N).map(|i| (self.anel[(self.p + i) % N] * self.janela[i], 0.)).collect(); fourier(&mut x, &self.giro); let v = faixas(&x, self.taxa); let mx = v.iter().copied().fold(0., f32::max); self.teto = (self.teto - dt * 0.03).max(mx).max(0.3);
        for i in 0..BANDAS { out[i] = (v[i] / self.teto).clamp(0., 1.).powf(1.9) } let g = out[..4].iter().sum::<f32>() / 4.; let salto = ((g - self.media * 1.02) * 3.4).clamp(0., 1.); self.media += (g - self.media) * (1. - (-dt * 5.).exp()); self.golpe = (self.golpe * (-dt * 7.).exp()).max(salto); self.golpe
    }
}
impl Drop for Escuta { fn drop(&mut self) { unsafe { let _ = self.cliente.Stop(); } } }
fn contas() -> (Vec<f32>, Vec<(f32, f32)>) { let t = std::f32::consts::TAU; ((0..N).map(|i| 0.5 - 0.5 * (t * i as f32 / N as f32).cos()).collect(), (0..N / 2).map(|i| { let a = -t * i as f32 / N as f32; (a.cos(), a.sin()) }).collect()) }
/// Transformada de Fourier no proprio lugar (tamanho em potencia de 2).
fn fourier(x: &mut [(f32, f32)], giro: &[(f32, f32)]) {
    let n = x.len(); let bits = n.trailing_zeros(); for i in 0..n { let j = i.reverse_bits() >> (usize::BITS - bits); if j > i { x.swap(i, j) } }
    let mut l = 2; while l <= n { let (m, p) = (l / 2, n / l); for b in x.chunks_exact_mut(l) { let (e, d) = b.split_at_mut(m); for k in 0..m { let (c, s) = giro[k * p]; let (r, i) = (d[k].0 * c - d[k].1 * s, d[k].0 * s + d[k].1 * c); d[k] = (e[k].0 - r, e[k].1 - i); e[k] = (e[k].0 + r, e[k].1 + i) } } l *= 2 }
}
/// De 45 Hz a 13 kHz, com o mesmo salto de tom entre as faixas. O agudo tem menos energia nas musicas e ganha um reforco.
fn faixas(x: &[(f32, f32)], taxa: f32) -> [f32; BANDAS] {
    let hz = taxa / N as f32; let beira = |i: usize| 45. * (13000f32 / 45.).powf(i as f32 / BANDAS as f32); let mut o = [0.; BANDAS];
    for (i, v) in o.iter_mut().enumerate() { let a = ((beira(i) / hz) as usize).clamp(1, N / 2 - 2); let b = ((beira(i + 1) / hz).ceil() as usize).clamp(a + 1, N / 2 - 1); let m = x[a..b].iter().map(|c| c.0 * c.0 + c.1 * c.1).fold(0f32, f32::max).sqrt() * 4. / N as f32; let db = 20. * (m + 1e-7).log10() + 2.6 * (beira(i) / 45.).log2(); *v = ((db + 58.) / 58.).clamp(0., 1.2) } o
}
fn saida() -> Result<(IAudioMeterInformation, IAudioEndpointVolume)> { unsafe { let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?; let d = e.GetDefaultAudioEndpoint(eRender, eConsole)?; Ok((d.Activate(CLSCTX_ALL, None)?, d.Activate(CLSCTX_ALL, None)?)) } }

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn escolhe_quem_toca() {
        let v = |l: &[(&str, bool)]| l.iter().map(|(a, b)| (a.to_string(), *b)).collect::<Vec<_>>(); let a = v(&[("spotify", false), ("firefox", true)]);
        assert_eq!(escolher(&a, None, "spotify", "spotify"), Some(1)); assert_eq!(escolher(&a, Some("spotify"), "", "firefox"), Some(0)); assert_eq!(escolher(&[], None, "x", "y"), None);
        // nada toca: fica quem ja estava; dois tocam: nao troca sozinho
        assert_eq!(escolher(&v(&[("a", false), ("b", false)]), None, "b", "a"), Some(1)); assert_eq!(escolher(&v(&[("a", true), ("b", true)]), None, "b", "a"), Some(1));
    }
    #[test] fn batida_sobe_no_golpe_e_some_no_silencio() {
        let mut m = Medidor { som: None, achado: Instant::now(), teto: 0.2, media: 0., batida: 0., hist: vec![0.; COLUNAS], bandas: [0.; BANDAS], quer: false, escuta: None, tentou: None }; for _ in 0..90 { m.somar(0.2, 0.033) } let calmo = m.batida; m.somar(0.7, 0.033); assert!(m.batida > calmo + 0.3, "{calmo} {}", m.batida);
        for _ in 0..90 { m.somar(0., 0.033) } assert!(m.batida < 0.01 && m.hist.iter().all(|h| *h == 0.) && m.hist.len() == COLUNAS);
    }
    /// Um tom puro acende so a faixa dele.
    #[test] fn separa_grave_de_agudo() {
        let (janela, giro) = contas(); let tom = |hz: f32| { let mut x: Vec<(f32, f32)> = (0..N).map(|i| ((std::f32::consts::TAU * hz * i as f32 / 48000.).sin() * 0.5 * janela[i], 0.)).collect(); fourier(&mut x, &giro); let v = faixas(&x, 48000.); let m = (0..BANDAS).max_by(|a, b| v[*a].total_cmp(&v[*b])).unwrap(); (m, v) };
        let (g, vg) = tom(70.); let (m, _) = tom(1000.); let (a, va) = tom(9000.); assert!(g <= 3 && (11..=14).contains(&m) && a >= 21, "{g} {m} {a}"); assert!(vg[20] < 0.2 && va[2] < 0.2, "{vg:?} {va:?}"); let v = faixas(&vec![(0., 0.); N], 48000.); assert!(v.iter().all(|x| *x == 0.));
    }
    /// Escuta de verdade por alguns segundos, sem guardar nada.
    #[test] #[ignore] fn escuta_ao_vivo() { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } let mut m = Medidor::novo(); m.quer = true; let mut ms = 0.; for k in 0..90 { std::thread::sleep(Duration::from_millis(33)); let i = Instant::now(); m.ler(0.033); if k > 2 { ms += i.elapsed().as_secs_f32() * 1000. } if k % 15 == 14 { println!("bate {:.2} faixas {}", m.batida, m.bandas.iter().map(|b| char::from(b'0' + (b * 9.) as u8)).collect::<String>()) } } println!("escutando: {} ; {:.3} ms por leitura", m.escuta.is_some(), ms / 87.) }
    #[test] fn cada_som_no_seu_programa() {
        let sim = [("308046B0AF4A39CB", "C:\\Program Files\\Mozilla Firefox\\firefox.exe", ""), ("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "C:\\Program Files\\WindowsApps\\x\\Spotify.exe", ""), ("Spotify.exe", "D:\\a\\Spotify.exe", ""), ("Chrome", "C:\\x\\chrome.exe", ""), ("MSEdge", "C:\\x\\msedge.exe", ""), ("Loja!App", "", "loja!app")]; for (f, e, a) in sim { assert!(e_de(f, e, a), "{f} {e}") }
        for (f, e) in [("308046B0AF4A39CB", "C:\\x\\chrome.exe"), ("Spotify.exe", "C:\\x\\Discord.exe"), ("Chrome", ""), ("", "C:\\x\\chrome.exe")] { assert!(!e_de(f, e, ""), "{f} {e}") }
    }
    #[test] fn tempo_e_nomes() { assert_eq!((tempo(65.2), tempo(3723.), tempo(-1.)), ("1:05".into(), "1:02:03".into(), "0:00".into())); assert_eq!(nome_da_fonte("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), "Spotify"); assert_eq!(nome_da_fonte("C:\\x\\Foo.exe"), "Foo"); let mut f = Faixa::de_teste("a", "b", None); f.onde = 500.; assert_eq!(f.agora(), 215.) }
    /// So le o que toca neste PC, sem mandar nada: cargo test musica_ao_vivo -- --ignored --nocapture
    #[test] #[ignore] fn musica_ao_vivo() {
        ligar(true, HWND::default()); std::thread::sleep(Duration::from_millis(3200)); unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        match faixa() { Some(f) => println!("fonte {} de {:?}, titulo com {} letras, artista com {}, tocando {}, {} de {}, capa {:?}, volta {} pula {} busca {}", nome_da_fonte(&f.fonte), f.fontes, f.titulo.chars().count(), f.artista.chars().count(), f.tocando, tempo(f.agora()), tempo(f.dura), f.capa.as_ref().map(|c| (c.lado, c.cor)), f.volta, f.pula, f.busca), None => println!("nada tocando") }
        let mut m = Medidor::novo(); println!("medidor {}", m.som.is_some()); let i = Instant::now(); for _ in 0..30 { m.ler(0.033) } println!("ler o som: {:.3} ms", i.elapsed().as_secs_f32() * 1000. / 30.); for _ in 0..12 { std::thread::sleep(Duration::from_millis(33)); m.ler(0.033); print!("{:.2} ", m.batida) } println!(); ligar(false, HWND::default())
    }
}
