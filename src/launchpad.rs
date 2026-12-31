//! A arrumacao do Launchpad: a ordem dos programas, as pastas e os escondidos. Sem nada mexido, vale a arrumacao automatica.
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::PathBuf};

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub enum Item { App(String), Pasta { nome: String, apps: Vec<String> }, /// Fim de uma pagina: o que vem depois fica na proxima, mesmo com vaga nesta.
    Quebra }
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Mesa { pub itens: Vec<Item>, pub ocultos: Vec<String> }
/// Onde soltar: antes do item, ou em cima dele.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Solta { Antes(usize), Em(usize) }

/// Tudo o que a pessoa ja arrumou. `usa`: qual vale agora; None = a automatica (ou em grupos), sem apagar nenhuma.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Guardadas { pub usa: Option<usize>, pub mesas: Vec<Mesa> }
impl Guardadas {
    /// Ate a 0.9 o arquivo era uma mesa so.
    fn de_texto(s: &str) -> Option<Guardadas> { let v: serde_json::Value = serde_json::from_str(s).ok()?; if v.get("itens").is_some() { return Some(Guardadas { usa: Some(0), mesas: vec![serde_json::from_value(v).ok()?] }); } let mut g: Guardadas = serde_json::from_value(v).ok()?; g.usa = g.usa.filter(|i| *i < g.mesas.len()); Some(g) }
    /// Mexer na automatica comeca uma arrumacao nova; as outras ficam como estao.
    fn por(&mut self, m: &Mesa) { match self.usa { Some(i) => self.mesas[i] = m.clone(), None => { self.mesas.push(m.clone()); self.usa = Some(self.mesas.len() - 1) } } }
    fn apagar(&mut self) { if let Some(i) = self.usa.take() { self.mesas.remove(i); } }
    fn atual(&self) -> Option<Mesa> { self.mesas.get(self.usa?).cloned() }
}

fn arq() -> PathBuf { crate::tema::pasta().join("launchpad.json") }
pub fn guardadas() -> Guardadas {
    if cfg!(test) { return Guardadas::default(); } let Ok(s) = std::fs::read_to_string(arq()) else { return Guardadas::default() };
    // arquivo que nao da para ler vira copia, para a proxima gravacao nao apagar o que havia nele
    Guardadas::de_texto(&s).unwrap_or_else(|| { crate::diario::anotar("launchpad.json ilegivel: guardei uma copia"); let _ = std::fs::copy(arq(), arq().with_extension("ilegivel.json")); Guardadas::default() })
}
fn gravar(g: &Guardadas) { if cfg!(test) { return; } let r = serde_json::to_string_pretty(g).map_err(|e| e.to_string()).and_then(|s| { let t = arq().with_extension("novo"); std::fs::write(&t, s).and_then(|_| std::fs::rename(&t, arq())).map_err(|e| e.to_string()) }); if let Err(e) = r { crate::diario::anotar(&format!("nao consegui guardar o Launchpad: {e}")) } }
/// None = vale a arrumacao automatica.
pub fn ler() -> Option<Mesa> { guardadas().atual() }
pub fn usar(i: Option<usize>) { let mut g = guardadas(); g.usa = i.filter(|i| *i < g.mesas.len()); gravar(&g) }
pub fn apagar() { let mut g = guardadas(); g.apagar(); gravar(&g) }

impl Mesa {
pub fn salvar(&self) { if cfg!(test) { return; } let mut g = guardadas(); g.por(self); gravar(&g) }
    /// Programas instalados depois entram no fim.
    pub fn completar(&mut self, ids: &[String]) { let tem: HashSet<&String> = self.itens.iter().flat_map(|i| match i { Item::App(a) => std::slice::from_ref(a), Item::Pasta { apps, .. } => &apps[..], Item::Quebra => &[] }).chain(&self.ocultos).collect(); let novos: Vec<Item> = ids.iter().filter(|i| !tem.contains(i)).map(|i| Item::App(i.clone())).collect(); self.itens.extend(novos) }
    /// Tira de onde estiver. Pasta vazia some, e a que fica com um so vira ele. Devolve o item que sumiu da mesa, se algum.
    fn tirar(&mut self, id: &str) -> Option<usize> {
        self.ocultos.retain(|a| a != id); let i = self.itens.iter().position(|x| match x { Item::App(a) => a == id, Item::Pasta { apps, .. } => apps.iter().any(|a| a == id), Item::Quebra => false })?;
        let fica = match &mut self.itens[i] { Item::App(_) | Item::Quebra => None, Item::Pasta { apps, .. } => { apps.retain(|a| a != id); match apps.len() { 0 => None, 1 => Some(Some(Item::App(apps[0].clone()))), _ => Some(None) } } };
        match fica { None => { self.itens.remove(i); Some(i) } Some(Some(a)) => { self.itens[i] = a; None } Some(None) => None }
    }
    /// Leva um programa para outro lugar da mesa.
    pub fn levar(&mut self, id: &str, para: Solta) {
        let (n, em) = match para { Solta::Antes(n) => (n, false), Solta::Em(n) => (n, true) }; if em && matches!(self.itens.get(n), Some(Item::App(a)) if a == id) { return; } if em && matches!(self.itens.get(n), Some(Item::Pasta { apps, .. }) if apps.iter().any(|a| a == id)) { return; }
        let saiu = self.tirar(id); let n = if saiu.is_some_and(|i| i < n) { n - 1 } else { n };
        if !em { return self.itens.insert(n.min(self.itens.len()), Item::App(id.into())); }
        match self.itens.get_mut(n) { Some(Item::Pasta { apps, .. }) => apps.push(id.into()), Some(x) => { let Item::App(outro) = x.clone() else { return }; *x = Item::Pasta { nome: "Nova pasta".into(), apps: vec![outro, id.into()] } } None => self.itens.push(Item::App(id.into())) }
    }
    fn paginas(&self) -> Vec<Vec<Item>> { let mut v = vec![vec![]]; for x in &self.itens { if *x == Item::Quebra { v.push(vec![]) } else { v.last_mut().unwrap().push(x.clone()) } } v }
    fn juntar(&mut self, v: Vec<Vec<Item>>) { self.itens.clear(); for p in v.into_iter().filter(|p| !p.is_empty()) { if !self.itens.is_empty() { self.itens.push(Item::Quebra) } self.itens.extend(p) } }
    /// Pagina com mais do que cabe na tela vira duas. `ve`: ocupa lugar (esta instalado).
    pub fn repartir(&mut self, por: usize, ve: impl Fn(&Item) -> bool) {
        let mut v: Vec<Vec<Item>> = vec![]; for p in self.paginas() { let mut n = 0; v.push(vec![]); for x in p { if ve(&x) { if n == por { v.push(vec![]); n = 0 } n += 1 } v.last_mut().unwrap().push(x) } } self.juntar(v)
    }
    /// Pagina que passou do limite manda so o que sobra para a proxima com vaga: as outras nao se mexem.
    pub fn acertar(&mut self, por: usize, ve: impl Fn(&Item) -> bool) {
        let mut v = self.paginas(); let mut i = 0; while i < v.len() { let conta = |p: &Vec<Item>| p.iter().filter(|x| ve(x)).count(); let mut sobra = vec![]; while conta(&v[i]) > por { sobra.insert(0, v[i].pop().unwrap()) }
            let mut j = i + 1; for x in sobra { while j < v.len() && conta(&v[j]) >= por { j += 1 } if j == v.len() { v.push(vec![]) } v[j].push(x) } i += 1 } self.juntar(v)
    }
    /// A ordem nova, pagina por pagina, pelos numeros dos itens. O que nao esta instalado vai para o fim.
    pub fn por_paginas(&mut self, l: &[Vec<usize>]) { let mut v: Vec<Vec<Item>> = l.iter().map(|p| p.iter().filter_map(|i| self.itens.get(*i).cloned()).collect()).collect(); let resto = self.itens.iter().enumerate().filter(|(i, x)| **x != Item::Quebra && !l.iter().any(|p| p.contains(i))).map(|(_, x)| x.clone()); v.push(vec![]); let n = v.len() - if v.len() > 1 { 2 } else { 1 }; v[n].extend(resto); self.juntar(v) }
    /// Muda a ordem dentro da pasta.
    pub fn na_pasta(&mut self, pasta: usize, id: &str, n: usize) { if let Some(Item::Pasta { apps, .. }) = self.itens.get_mut(pasta) { if let Some(i) = apps.iter().position(|a| a == id) { let a = apps.remove(i); apps.insert((if n > i { n - 1 } else { n }).min(apps.len()), a) } } }
    pub fn esconder(&mut self, id: &str) { self.tirar(id); self.ocultos.push(id.into()) }
    pub fn mostrar(&mut self, id: &str) { self.ocultos.retain(|a| a != id); self.itens.push(Item::App(id.into())) }
    pub fn nova_pasta(&mut self, id: &str) -> usize { let n = self.itens.iter().position(|x| matches!(x, Item::App(a) if a == id)).unwrap_or(self.itens.len()); self.tirar(id); let n = n.min(self.itens.len()); self.itens.insert(n, Item::Pasta { nome: "Nova pasta".into(), apps: vec![id.into()] }); n }
    /// Da nome a pasta nova onde este app caiu.
    pub fn batizar(&mut self, id: &str, s: String) { if let Some(Item::Pasta { nome, .. }) = self.itens.iter_mut().find(|x| matches!(x, Item::Pasta { nome, apps } if nome == "Nova pasta" && apps.iter().any(|a| a == id))) { *nome = s } }
    pub fn renomear(&mut self, n: usize, s: &str) { let s = s.trim(); if let (Some(Item::Pasta { nome, .. }), false) = (self.itens.get_mut(n), s.is_empty()) { *nome = s.chars().take(40).collect() } }
    pub fn desfazer(&mut self, n: usize) { if let Some(Item::Pasta { apps, .. }) = self.itens.get(n).cloned() { self.itens.splice(n..=n, apps.into_iter().map(Item::App)); } }
    pub fn nome(&self, n: usize) -> &str { match self.itens.get(n) { Some(Item::Pasta { nome, .. }) => nome, _ => "" } }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn m(l: &str) -> Mesa { Mesa { itens: l.split(' ').map(|p| if let Some((n, a)) = p.split_once(':') { Item::Pasta { nome: n.into(), apps: a.split(',').map(String::from).collect() } } else if p == "|" { Item::Quebra } else { Item::App(p.into()) }).collect(), ocultos: vec![] } }
    fn s(m: &Mesa) -> String { m.itens.iter().map(|i| match i { Item::App(a) => a.clone(), Item::Pasta { nome, apps } => format!("{nome}:{}", apps.join(",")), Item::Quebra => "|".into() }).collect::<Vec<_>>().join(" ") }
    #[test] fn arrasta_e_faz_pasta() {
        let mut x = m("a b c d"); x.levar("a", Solta::Antes(3)); assert_eq!(s(&x), "b c a d"); x.levar("d", Solta::Antes(0)); assert_eq!(s(&x), "d b c a"); x.levar("a", Solta::Em(1)); assert_eq!(s(&x), "d Nova pasta:b,a c"); x.renomear(1, "  P "); x.levar("d", Solta::Em(1)); assert_eq!(s(&x), "P:b,a,d c"); x.levar("d", Solta::Em(0)); assert_eq!(s(&x), "P:b,a,d c"); x.levar("c", Solta::Em(1)); assert_eq!(s(&x), "P:b,a,d c");
        x.na_pasta(0, "d", 0); assert_eq!(s(&x), "P:d,b,a c"); x.levar("b", Solta::Antes(1)); assert_eq!(s(&x), "P:d,a b c"); x.levar("a", Solta::Antes(9)); assert_eq!(s(&x), "d b c a")
    }
    #[test] fn arrumacoes_nao_se_perdem() {
        let mut g = Guardadas::de_texto(r#"{"itens":[{"App":"a"},{"Pasta":{"nome":"Jogos","apps":["b","c"]}}],"ocultos":["z"]}"#).unwrap(); let minha = g.atual().unwrap(); assert_eq!((s(&minha).as_str(), minha.ocultos.len(), g.usa), ("a Jogos:b,c", 1, Some(0)));
        g.usa = None; assert!(g.atual().is_none()); g.por(&m("x y")); assert_eq!((g.usa, g.mesas.len()), (Some(1), 2)); g.por(&m("y x")); assert_eq!(g.mesas.len(), 2); g.usa = Some(0); assert_eq!(g.atual().unwrap(), minha);
        let j = serde_json::to_string(&g).unwrap(); assert_eq!(Guardadas::de_texto(&j).unwrap(), g); g.apagar(); assert_eq!((g.usa, s(&g.mesas[0])), (None, "y x".to_string())); assert_eq!(Guardadas::de_texto(r#"{"usa":7,"mesas":[]}"#).unwrap().usa, None); assert!(Guardadas::de_texto("{lixo").is_none())
    }
    #[test] fn paginas_nao_se_misturam() {
        let ve = |x: &Item| *x != Item::App("fora".into()); let mut x = m("a b c d e"); x.repartir(2, ve); assert_eq!(s(&x), "a b | c d | e"); x.repartir(2, ve); assert_eq!(s(&x), "a b | c d | e"); x.esconder("a"); x.acertar(2, ve); assert_eq!(s(&x), "b | c d | e");
        x.levar("e", Solta::Antes(2)); x.acertar(2, ve); assert_eq!(s(&x), "b | e c | d"); x.esconder("b"); x.acertar(2, ve); assert_eq!(s(&x), "e c | d"); x.completar(&["e", "c", "d", "n", "o"].map(String::from)); x.repartir(2, ve); assert_eq!(s(&x), "e c | d n | o");
        let mut x = m("a b | c fora d | e"); x.repartir(2, ve); assert_eq!(s(&x), "a b | c fora d | e"); x.por_paginas(&[vec![0], vec![3, 5, 1], vec![7]]); assert_eq!(s(&x), "a | c d b | e fora"); let j = serde_json::to_string(&x).unwrap(); assert_eq!(serde_json::from_str::<Mesa>(&j).unwrap(), x)
    }
    #[test] fn esconde_mostra_e_completa() {
        let mut x = m("P:a,b c"); x.esconder("c"); x.completar(&["a", "b", "c", "n"].map(String::from)); assert_eq!(s(&x), "P:a,b n"); x.mostrar("c"); assert_eq!((s(&x).as_str(), x.ocultos.len()), ("P:a,b n c", 0)); x.desfazer(0); assert_eq!(s(&x), "a b n c"); let n = x.nova_pasta("b"); assert_eq!((n, s(&x).as_str(), x.nome(1)), (1, "a Nova pasta:b n c", "Nova pasta")); x.esconder("b"); assert_eq!(s(&x), "a n c"); let j = serde_json::to_string(&x).unwrap(); assert_eq!(serde_json::from_str::<Mesa>(&j).unwrap(), x)
    }
}
