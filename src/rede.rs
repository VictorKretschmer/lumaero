//! Baixar arquivos pela rede, so por HTTPS e so quando a pessoa pede ou quando procura versao nova. Nada deste PC e enviado.
use windows::{core::{w, HSTRING, PCWSTR}, Win32::Networking::WinHttp::*};

struct Alca(*mut core::ffi::c_void);
impl Alca { fn nova(p: *mut core::ffi::c_void, o: &str) -> Result<Alca, String> { if p.is_null() { Err(format!("{o}: {}", windows::core::Error::from_win32().message())) } else { Ok(Alca(p)) } } }
impl Drop for Alca { fn drop(&mut self) { unsafe { let _ = WinHttpCloseHandle(self.0); } } }

/// Servidor e caminho. So aceita https.
fn partes(url: &str) -> Option<(&str, &str)> { let r = url.strip_prefix("https://")?; let i = r.find('/')?; (i > 0).then(|| r.split_at(i)) }
/// O conteudo de um endereco, ate `teto` bytes. O erro diz em que passo parou.
pub fn baixar(url: &str, teto: usize) -> Result<Vec<u8>, String> {
    let (casa, caminho) = partes(url).ok_or("endereço inválido")?; let e = |o: &'static str| move |x: windows::core::Error| format!("{o}: {}", x.message());
    unsafe {
        let s = Alca::nova(WinHttpOpen(w!("Lumaero"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0), "abrir a rede")?; let _ = WinHttpSetTimeouts(s.0, 8000, 8000, 15000, 20000);
        let c = Alca::nova(WinHttpConnect(s.0, &HSTRING::from(casa), 443, 0), "conectar")?; let r = Alca::nova(WinHttpOpenRequest(c.0, w!("GET"), &HSTRING::from(caminho), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE), "pedir")?;
        WinHttpSendRequest(r.0, None, None, 0, 0, 0).map_err(e("enviar o pedido"))?; WinHttpReceiveResponse(r.0, std::ptr::null_mut()).map_err(e("esperar a resposta"))?;
        let (mut cod, mut n) = (0u32, 4u32); WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut cod as *mut _ as *mut _), &mut n, std::ptr::null_mut()).map_err(e("ler a resposta"))?; if cod != 200 { return Err(format!("o site respondeu {cod}")); }
        let mut v = vec![]; let mut b = vec![0u8; 64 * 1024];
        loop { let mut n = 0; WinHttpReadData(r.0, b.as_mut_ptr() as *mut _, b.len() as u32, &mut n).map_err(e("baixar"))?; if n == 0 { return Ok(v); } v.extend_from_slice(&b[..n as usize]); if v.len() > teto { return Err("o arquivo é maior que o esperado".into()); } }
    }
}
#[cfg(test)] #[test] fn so_https() { assert_eq!(partes("https://a.b/c/d?e"), Some(("a.b", "/c/d?e"))); assert!(partes("http://a.b/c").is_none() && partes("https:///c").is_none() && partes("https://a.b").is_none()) }
