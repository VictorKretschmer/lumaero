//! O volume de cada programa que esta fazendo som, como no misturador do Windows. So le a altura; nada e gravado.
use crate::musica::nome_da_fonte;
use windows::{core::Interface, Win32::{Foundation::CloseHandle, Media::Audio::{Endpoints::IAudioMeterInformation, *}, System::{Com::*, Threading::*}}};

/// Cabem na ilha.
pub const CABEM: usize = 3;
#[derive(Clone, PartialEq, Debug)]
pub struct Canal { pub nome: String, pub volume: f32, pub mudo: bool }
struct Fonte { nome: String, v: Vec<ISimpleAudioVolume>, m: Vec<IAudioMeterInformation>, calado: u32 }
#[derive(Default)]
pub struct Mesa { l: Vec<Fonte> }

fn exe(pid: u32) -> String { unsafe { let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() }; let mut b = [0u16; 1024]; let mut n = 1024; let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(b.as_mut_ptr()), &mut n).is_ok(); let _ = CloseHandle(p); if ok { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() } } }
/// "discord" vira "Discord"; os conhecidos ja tem nome certo.
fn nome(exe: &str) -> String { let s = nome_da_fonte(exe); let mut c = s.chars(); c.next().map_or(String::new(), |p| p.to_uppercase().chain(c).collect()) }

impl Mesa {
    /// Procura os programas com som aberto em todas as saidas: o Discord pode usar um fone diferente do resto.
    pub fn procurar(&mut self) {
        let antes: Vec<(String, u32)> = self.l.drain(..).map(|f| (f.nome, f.calado)).collect(); let _ = self.somar();
        for f in &mut self.l { f.calado = antes.iter().find(|a| a.0 == f.nome).map_or(99, |a| a.1) } self.medir()
    }
    fn somar(&mut self) -> windows::core::Result<()> { unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?; let ds = e.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for i in 0..ds.GetCount()? { let Ok(g) = ds.Item(i).and_then(|d| d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)) else { continue }; let Ok(s) = g.GetSessionEnumerator() else { continue };
            for k in 0..s.GetCount().unwrap_or(0) {
                let Ok(c) = s.GetSession(k).and_then(|c| c.cast::<IAudioSessionControl2>()) else { continue }; if c.IsSystemSoundsSession() == windows::Win32::Foundation::S_OK || c.GetState().is_ok_and(|s| s == AudioSessionStateExpired) { continue; }
                let pid = c.GetProcessId().unwrap_or(0); if pid == 0 || pid == std::process::id() { continue; } let n = nome(&exe(pid)); if n.is_empty() { continue; } let (Ok(v), Ok(m)) = (c.cast(), c.cast()) else { continue };
                if let Some(f) = self.l.iter_mut().find(|f| f.nome == n) { f.v.push(v); f.m.push(m) } else { self.l.push(Fonte { nome: n, v: vec![v], m: vec![m], calado: 99 }) }
            } } Ok(())
    } }
    /// De meio em meio segundo: quem fez som ha pouco continua na lista por uns segundos.
    pub fn medir(&mut self) { for f in &mut self.l { let a = f.m.iter().filter_map(|m| unsafe { m.GetPeakValue().ok() }).fold(0f32, f32::max); f.calado = if a > 0.001 { 0 } else { f.calado.saturating_add(1) } } }
    /// Quem aparece: Spotify e Discord sempre que abertos com som, e os outros so enquanto tocam.
    pub fn canais(&self) -> Vec<Canal> {
        let fixo = |n: &str| ["Spotify", "Discord"].iter().position(|f| *f == n); let mut v: Vec<&Fonte> = self.l.iter().filter(|f| fixo(&f.nome).is_some() || f.calado < 20).collect(); v.sort_by_key(|f| (f.calado >= 20, fixo(&f.nome).unwrap_or(9), f.nome.clone()));
        v.into_iter().take(CABEM).map(|f| unsafe { Canal { nome: f.nome.clone(), volume: f.v.iter().filter_map(|v| v.GetMasterVolume().ok()).fold(0f32, f32::max), mudo: f.v.iter().all(|v| v.GetMute().is_ok_and(|m| m.as_bool())) } }).collect()
    }
    pub fn por(&self, nome: &str, n: f32) { if let Some(f) = self.l.iter().find(|f| f.nome == nome) { for v in &f.v { unsafe { let _ = v.SetMasterVolume(n.clamp(0., 1.), std::ptr::null()); if n > 0. { let _ = v.SetMute(false, std::ptr::null()); } } } } }
    pub fn calar(&self, nome: &str) { if let Some(f) = self.l.iter().find(|f| f.nome == nome) { let sim = !f.v.iter().all(|v| unsafe { v.GetMute() }.is_ok_and(|m| m.as_bool())); for v in &f.v { unsafe { let _ = v.SetMute(sim, std::ptr::null()); } } } }
}
/// Altura do som que sai do PC agora, sem escutar o conteudo.
#[derive(Default)]
pub struct Ouvido { m: Option<IAudioMeterInformation>, n: u32 }
impl Ouvido { pub fn altura(&mut self) -> f32 { if self.n % 8 == 0 { self.m = unsafe { CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL).and_then(|e| e.GetDefaultAudioEndpoint(eRender, eConsole)).and_then(|d| d.Activate(CLSCTX_ALL, None)).ok() } } self.n = self.n.wrapping_add(1); self.m.as_ref().and_then(|m| unsafe { m.GetPeakValue().ok() }).unwrap_or(0.) } }

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn nomes_de_gente() { assert_eq!(nome("C:\\x\\Discord.exe"), "Discord"); assert_eq!(nome("C:\\x\\foobar.exe"), "Foobar"); assert_eq!(nome(""), "") }
    /// So le, nao muda nada: cargo test canais_ao_vivo -- --ignored --nocapture
    #[test] #[ignore] fn canais_ao_vivo() { unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let mut m = Mesa::default(); m.procurar(); println!("todos {:?}\nna ilha {:?}\naltura {}", m.l.iter().map(|f| (f.nome.as_str(), f.v.len(), f.calado)).collect::<Vec<_>>(), m.canais(), Ouvido::default().altura()) }
}
