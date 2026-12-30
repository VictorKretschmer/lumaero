//! A arrumacao do Launchpad: a ordem dos programas, as pastas e os escondidos. Sem nada mexido, vale a arrumacao automatica.
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::PathBuf};

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub enum Item { App(String), Pasta { nome: String, apps: Vec<String> } }
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Mesa { pub itens: Vec<Item>, pub ocultos: Vec<String> }
/// Onde soltar: antes do item, ou em cima dele.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Solta { Antes(usize), Em(usize) }

fn arq() -> PathBuf { crate::tema::pasta().join("launchpad.json") }
/// None = a pessoa ainda nao mexeu.
pub fn ler() -> Option<Mesa> { if cfg!(test) { return None; } serde_json::from_str(&std::fs::read_to_string(arq()).ok()?).ok() }
pub fn esquecer() { if !cfg!(test) { let _ = std::fs::remove_file(arq()); } }

impl Mesa {
    pub fn salvar(&self) { if cfg!(test) { return; } let r = serde_json::to_string_pretty(self).map_err(|e| e.to_string()).and_then(|s| std::fs::write(arq(), s).map_err(|e| e.to_string())); if let Err(e) = r { crate::diario::anotar(&format!("nao consegui guardar o Launchpad: {e}")) } }
    /// Programas instalados depois entram no fim.
    pub fn completar(&mut self, ids: &[String]) { let tem: HashSet<&String> = self.itens.iter().flat_map(|i| match i { Item::App(a) => std::slice::from_ref(a), Item::Pasta { apps, .. } => &apps[..] }).chain(&self.ocultos).collect(); let novos: Vec<Item> = ids.iter().filter(|i| !tem.contains(i)).map(|i| Item::App(i.clone())).collect(); self.itens.extend(novos) }
    /// Tira de onde estiver. Pasta vazia some, e a que fica com um so vira ele. Devolve o item que sumiu da mesa, se algum.
    fn tirar(&mut self, id: &str) -> Option<usize> {
        self.ocultos.retain(|a| a != id); let i = self.itens.iter().position(|x| match x { Item::App(a) => a == id, Item::Pasta { apps, .. } => apps.iter().any(|a| a == id) })?;
        let fica = match &mut self.itens[i] { Item::App(_) => None, Item::Pasta { apps, .. } => { apps.retain(|a| a != id); match apps.len() { 0 => None, 1 => Some(Some(Item::App(apps[0].clone()))), _ => Some(None) } } };
        match fica { None => { self.itens.remove(i); Some(i) } Some(Some(a)) => { self.itens[i] = a; None } Some(None) => None }
    }
    /// Leva um programa para outro lugar da mesa.
    pub fn levar(&mut self, id: &str, para: Solta) {
        let (n, em) = match para { Solta::Antes(n) => (n, false), Solta::Em(n) => (n, true) }; if em && matches!(self.itens.get(n), Some(Item::App(a)) if a == id) { return; } if em && matches!(self.itens.get(n), Some(Item::Pasta { apps, .. }) if apps.iter().any(|a| a == id)) { return; }
        let saiu = self.tirar(id); let n = if saiu.is_some_and(|i| i < n) { n - 1 } else { n };
        if !em { return self.itens.insert(n.min(self.itens.len()), Item::App(id.into())); }
        match self.itens.get_mut(n) { Some(Item::Pasta { apps, .. }) => apps.push(id.into()), Some(x) => { let Item::App(outro) = x.clone() else { return }; *x = Item::Pasta { nome: "Nova pasta".into(), apps: vec![outro, id.into()] } } None => self.itens.push(Item::App(id.into())) }
    }
    /// Uma pasta muda de lugar inteira; em cima de um programa, fica ao lado dele.
    pub fn levar_item(&mut self, de: usize, para: Solta) { if de >= self.itens.len() { return; } let n = match para { Solta::Antes(n) | Solta::Em(n) => n }; let x = self.itens.remove(de); let n = if n > de { n - 1 } else { n }; self.itens.insert(n.min(self.itens.len()), x) }
    /// Muda a ordem dentro da pasta.
    pub fn na_pasta(&mut self, pasta: usize, id: &str, n: usize) { if let Some(Item::Pasta { apps, .. }) = self.itens.get_mut(pasta) { if let Some(i) = apps.iter().position(|a| a == id) { let a = apps.remove(i); apps.insert((if n > i { n - 1 } else { n }).min(apps.len()), a) } } }
    pub fn esconder(&mut self, id: &str) { self.tirar(id); self.ocultos.push(id.into()) }
    pub fn mostrar(&mut self, id: &str) { self.ocultos.retain(|a| a != id); self.itens.push(Item::App(id.into())) }
    pub fn nova_pasta(&mut self, id: &str) -> usize { let n = self.itens.iter().position(|x| matches!(x, Item::App(a) if a == id)).unwrap_or(self.itens.len()); self.tirar(id); let n = n.min(self.itens.len()); self.itens.insert(n, Item::Pasta { nome: "Nova pasta".into(), apps: vec![id.into()] }); n }
    pub fn renomear(&mut self, n: usize, s: &str) { let s = s.trim(); if let (Some(Item::Pasta { nome, .. }), false) = (self.itens.get_mut(n), s.is_empty()) { *nome = s.chars().take(40).collect() } }
    pub fn desfazer(&mut self, n: usize) { if let Some(Item::Pasta { apps, .. }) = self.itens.get(n).cloned() { self.itens.splice(n..=n, apps.into_iter().map(Item::App)); } }
    pub fn nome(&self, n: usize) -> &str { match self.itens.get(n) { Some(Item::Pasta { nome, .. }) => nome, _ => "" } }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn m(l: &str) -> Mesa { Mesa { itens: l.split(' ').map(|p| if let Some((n, a)) = p.split_once(':') { Item::Pasta { nome: n.into(), apps: a.split(',').map(String::from).collect() } } else { Item::App(p.into()) }).collect(), ocultos: vec![] } }
    fn s(m: &Mesa) -> String { m.itens.iter().map(|i| match i { Item::App(a) => a.clone(), Item::Pasta { nome, apps } => format!("{nome}:{}", apps.join(",")) }).collect::<Vec<_>>().join(" ") }
    #[test] fn arrasta_e_faz_pasta() {
        let mut x = m("a b c d"); x.levar("a", Solta::Antes(3)); assert_eq!(s(&x), "b c a d"); x.levar("d", Solta::Antes(0)); assert_eq!(s(&x), "d b c a"); x.levar("a", Solta::Em(1)); assert_eq!(s(&x), "d Nova pasta:b,a c"); x.renomear(1, "  P "); x.levar("d", Solta::Em(1)); assert_eq!(s(&x), "P:b,a,d c"); x.levar("d", Solta::Em(0)); assert_eq!(s(&x), "P:b,a,d c"); x.levar("c", Solta::Em(1)); assert_eq!(s(&x), "P:b,a,d c");
        x.na_pasta(0, "d", 0); assert_eq!(s(&x), "P:d,b,a c"); x.levar("b", Solta::Antes(1)); assert_eq!(s(&x), "P:d,a b c"); x.levar("a", Solta::Antes(9)); assert_eq!(s(&x), "d b c a"); x.levar_item(0, Solta::Em(2)); assert_eq!(s(&x), "b d c a")
    }
    #[test] fn esconde_mostra_e_completa() {
        let mut x = m("P:a,b c"); x.esconder("c"); x.completar(&["a", "b", "c", "n"].map(String::from)); assert_eq!(s(&x), "P:a,b n"); x.mostrar("c"); assert_eq!((s(&x).as_str(), x.ocultos.len()), ("P:a,b n c", 0)); x.desfazer(0); assert_eq!(s(&x), "a b n c"); let n = x.nova_pasta("b"); assert_eq!((n, s(&x).as_str(), x.nome(1)), (1, "a Nova pasta:b n c", "Nova pasta")); x.esconder("b"); assert_eq!(s(&x), "a n c"); let j = serde_json::to_string(&x).unwrap(); assert_eq!(serde_json::from_str::<Mesa>(&j).unwrap(), x)
    }
}
