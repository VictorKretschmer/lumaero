//! Poe no programa o icone, a versao e o manifesto (que diz ao Windows 10/11 que o programa e feito para ele; sem isso ele avisa que talvez nao tenha rodado direito), sem precisar do windres: monta o objeto COFF com a secao .rsrc aqui mesmo.
use std::{env, fs, path::Path};
fn u16s(s: &str) -> Vec<u8> { s.encode_utf16().chain([0]).flat_map(|c| c.to_le_bytes()).collect() }
fn alinha(v: &mut Vec<u8>) { while v.len() % 4 != 0 { v.push(0) } }
/// Um bloco do VERSIONINFO: tamanho, tamanho do valor, tipo, nome, valor e filhos.
fn bloco(nome: &str, valor: &[u8], n: usize, texto: bool, filhos: &[Vec<u8>]) -> Vec<u8> { let mut v = vec![0, 0]; v.extend((n as u16).to_le_bytes()); v.extend((texto as u16).to_le_bytes()); v.extend(u16s(nome)); alinha(&mut v); v.extend(valor); for f in filhos { alinha(&mut v); v.extend(f) } let l = v.len() as u16; v[..2].copy_from_slice(&l.to_le_bytes()); v }
fn versao(v: &str) -> Vec<u8> {
    let p: Vec<u32> = v.split('.').map(|x| x.parse().unwrap_or(0)).collect(); let (ms, ls) = (p[0] << 16 | p[1], p[2] << 16); let mut f = vec![]; for x in [0xFEEF04BDu32, 0x10000, ms, ls, ms, ls, 0x3F, 0, 0x40004, 1, 0, 0, 0] { f.extend(x.to_le_bytes()) }
    let s = |n: &str, t: &str| bloco(n, &u16s(t), t.encode_utf16().count() + 1, true, &[]); let l = [s("CompanyName", "Lumaero"), s("FileDescription", "Lumaero"), s("FileVersion", v), s("InternalName", "lumaero"), s("OriginalFilename", "lumaero.exe"), s("ProductName", "Lumaero"), s("ProductVersion", v)];
    bloco("VS_VERSION_INFO", &f, f.len(), false, &[bloco("StringFileInfo", &[], 0, true, &[bloco("041604B0", &[], 0, true, &l)]), bloco("VarFileInfo", &[], 0, true, &[bloco("Translation", &[0x16, 4, 0xB0, 4], 4, false, &[])])])
}
fn main() {
    println!("cargo:rerun-if-changed=recursos/lumaero.ico"); println!("cargo:rerun-if-changed=recursos/lumaero.manifest"); println!("cargo:rerun-if-changed=build.rs"); if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") || env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("x86_64") { return; }
    let ico = fs::read("recursos/lumaero.ico").expect("recursos/lumaero.ico"); let n = u16::from_le_bytes([ico[4], ico[5]]) as usize; let mut grupo = ico[..6].to_vec(); let mut res: Vec<(u32, u32, Vec<u8>)> = vec![];
    for i in 0..n { let e = &ico[6 + i * 16..][..16]; let q = |o: usize| u32::from_le_bytes([e[o], e[o + 1], e[o + 2], e[o + 3]]) as usize; grupo.extend(&e[..12]); grupo.extend((i as u16 + 1).to_le_bytes()); res.push((3, i as u32 + 1, ico[q(12)..q(12) + q(8)].to_vec())) }
    res.push((14, 1, grupo)); res.push((16, 1, versao(&env::var("CARGO_PKG_VERSION").unwrap()))); res.push((24, 1, fs::read("recursos/lumaero.manifest").expect("recursos/lumaero.manifest")));
    // tres niveis: tipo, nome e idioma
    let mut tipos: Vec<u32> = res.iter().map(|r| r.0).collect(); tipos.dedup(); let dir = |k: usize| 16 + 8 * k; let t1 = dir(tipos.len()); let t2: usize = tipos.iter().map(|t| dir(res.iter().filter(|r| r.0 == *t).count())).sum(); let folhas = t1 + t2; let dados = folhas + res.len() * dir(1); let corpo = dados + res.len() * 16;
    let mut s: Vec<u8> = vec![]; let cab = |s: &mut Vec<u8>, n: usize| { s.extend([0u8; 12]); s.extend([0, 0]); s.extend((n as u16).to_le_bytes()) }; let par = |s: &mut Vec<u8>, a: u32, b: u32| { s.extend(a.to_le_bytes()); s.extend(b.to_le_bytes()) }; const SUB: u32 = 0x8000_0000;
    cab(&mut s, tipos.len()); let mut o = t1; for t in &tipos { par(&mut s, *t, o as u32 | SUB); o += dir(res.iter().filter(|r| r.0 == *t).count()) }
    let mut k = 0; for t in &tipos { let l: Vec<_> = res.iter().filter(|r| r.0 == *t).collect(); cab(&mut s, l.len()); for r in l { par(&mut s, r.1, (folhas + k * dir(1)) as u32 | SUB); k += 1 } }
    for i in 0..res.len() { cab(&mut s, 1); par(&mut s, 0x416, (dados + i * 16) as u32) }
    let mut o = corpo; let mut rel = vec![]; for r in &res { rel.push(s.len() as u32); par(&mut s, o as u32, r.2.len() as u32); par(&mut s, 0, 0); o = (o + r.2.len()).next_multiple_of(4) } for r in &res { s.extend(&r.2); alinha(&mut s) }
    // cabecalho, uma secao, realocacoes para os enderecos dos dados e um simbolo
    let (ps, pr) = (60u32, 60 + s.len() as u32); let sim = pr + rel.len() as u32 * 10; let mut c: Vec<u8> = vec![0x64, 0x86, 1, 0, 0, 0, 0, 0]; c.extend(sim.to_le_bytes()); c.extend(1u32.to_le_bytes()); c.extend([0, 0, 4, 0]);
    c.extend(b".rsrc\0\0\0"); c.extend([0; 8]); for x in [s.len() as u32, ps, pr, 0] { c.extend(x.to_le_bytes()) } c.extend((rel.len() as u16).to_le_bytes()); c.extend([0, 0]); c.extend(0x4030_0040u32.to_le_bytes()); c.extend(&s); for r in rel { c.extend(r.to_le_bytes()); c.extend(0u32.to_le_bytes()); c.extend(3u16.to_le_bytes()) }
    c.extend(b".rsrc\0\0\0"); c.extend(0u32.to_le_bytes()); c.extend(1u16.to_le_bytes()); c.extend(0u16.to_le_bytes()); c.extend([3, 0]); c.extend(4u32.to_le_bytes());
    let a = Path::new(&env::var("OUT_DIR").unwrap()).join("recursos.o"); fs::write(&a, c).unwrap(); println!("cargo:rustc-link-arg-bins={}", a.display());
    // um objeto vazio no lugar do manifesto que o MinGW juntaria ao nosso
    let mut z = vec![0u8; 20]; z[..2].copy_from_slice(&[0x64, 0x86]); fs::write(a.with_file_name("default-manifest.o"), z).unwrap(); println!("cargo:rustc-link-arg-bins=-B{}", a.parent().unwrap().display());
}
