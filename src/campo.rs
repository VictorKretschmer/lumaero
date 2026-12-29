//! Texto de uma linha com cursor, selecao e desfazer, como nas caixas de busca do Windows. So contas, nenhum desenho.
const MAX: usize = 120;
#[derive(Default, Clone, Debug)]
pub struct Campo { pub texto: String, /// Em letras, nao em bytes. A selecao vai de `marca` ate `cur`.
    pub cur: usize, pub marca: usize, antes: Vec<(String, usize)>, depois: Vec<(String, usize)> }

fn tipo(c: char) -> u8 { if c.is_whitespace() { 0 } else if c.is_alphanumeric() || c == '_' { 1 } else { 2 } }
impl Campo {
    pub fn tam(&self) -> usize { self.texto.chars().count() }
    pub fn sel(&self) -> (usize, usize) { (self.cur.min(self.marca), self.cur.max(self.marca)) }
    pub fn trecho(&self, a: usize, b: usize) -> String { self.texto.chars().skip(a).take(b.saturating_sub(a)).collect() }
    pub fn marcado(&self) -> String { let (a, b) = self.sel(); self.trecho(a, b) }
    pub fn mover(&mut self, para: usize, marcando: bool) { self.cur = para.min(self.tam()); if !marcando { self.marca = self.cur } }
    pub fn tudo(&mut self) { self.marca = 0; self.cur = self.tam() }
    /// Troca as letras de `a` a `b` por `novo`.
    fn trocar(&mut self, a: usize, b: usize, novo: &str) -> bool {
        let novo: String = novo.chars().filter(|c| !c.is_control()).take(MAX.saturating_sub(self.tam() - (b - a))).collect(); if a == b && novo.is_empty() { return false; }
        self.antes.push((self.texto.clone(), self.cur)); if self.antes.len() > 60 { self.antes.remove(0); } self.depois.clear();
        self.texto = format!("{}{novo}{}", self.trecho(0, a), self.trecho(b, usize::MAX)); self.cur = a + novo.chars().count(); self.marca = self.cur; true
    }
    pub fn inserir(&mut self, s: &str) -> bool { let (a, b) = self.sel(); self.trocar(a, b, s) }
    /// Apaga a selecao ou, sem ela, uma letra (ou palavra) para tras ou para a frente.
    pub fn apagar(&mut self, frente: bool, palavra: bool) -> bool {
        let (mut a, mut b) = self.sel(); if a == b { if frente { b = if palavra { self.palavra(true) } else { (b + 1).min(self.tam()) } } else { a = if palavra { self.palavra(false) } else { a.saturating_sub(1) } } } self.trocar(a, b, "")
    }
    /// Onde comeca a palavra seguinte ou a anterior.
    pub fn palavra(&self, frente: bool) -> usize {
        let l: Vec<char> = self.texto.chars().collect(); let mut i = self.cur;
        if frente { if let Some(t) = l.get(i).map(|c| tipo(*c)) { while i < l.len() && tipo(l[i]) == t { i += 1 } } while i < l.len() && tipo(l[i]) == 0 { i += 1 } }
        else { while i > 0 && tipo(l[i - 1]) == 0 { i -= 1 } if i > 0 { let t = tipo(l[i - 1]); while i > 0 && tipo(l[i - 1]) == t { i -= 1 } } } i
    }
    /// Clique duplo: marca a palavra que esta em `i`.
    pub fn palavra_em(&mut self, i: usize) {
        let l: Vec<char> = self.texto.chars().collect(); if l.is_empty() { return; } let i = i.min(l.len() - 1); let t = tipo(l[i]); let (mut a, mut b) = (i, i + 1);
        while a > 0 && tipo(l[a - 1]) == t { a -= 1 } while b < l.len() && tipo(l[b]) == t { b += 1 } (self.marca, self.cur) = (a, b)
    }
    pub fn desfazer(&mut self) -> bool { let Some((t, c)) = self.antes.pop() else { return false }; self.depois.push((std::mem::replace(&mut self.texto, t), self.cur)); self.cur = c.min(self.tam()); self.marca = self.cur; true }
    pub fn refazer(&mut self) -> bool { let Some((t, c)) = self.depois.pop() else { return false }; self.antes.push((std::mem::replace(&mut self.texto, t), self.cur)); self.cur = c.min(self.tam()); self.marca = self.cur; true }
    pub fn limpar(&mut self) -> bool { self.tudo(); self.inserir("") }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn edita_como_o_windows() {
        let mut c = Campo::default(); assert!(c.inserir("olá  mundo-feliz")); assert_eq!(c.cur, 16); assert!(c.apagar(false, true)); assert_eq!(c.texto, "olá  mundo-"); c.mover(5, false); assert_eq!(c.palavra(false), 0); assert_eq!(c.palavra(true), 10);
        c.mover(10, true); assert_eq!(c.marcado(), "mundo"); assert!(c.inserir("você")); assert_eq!((c.texto.as_str(), c.cur), ("olá  você-", 9)); assert!(c.desfazer()); assert_eq!(c.texto, "olá  mundo-"); assert!(c.refazer()); assert_eq!(c.texto, "olá  você-"); assert!(!c.refazer());
        c.palavra_em(1); assert_eq!(c.marcado(), "olá"); assert!(c.apagar(true, false)); assert_eq!((c.texto.as_str(), c.cur), ("  você-", 0)); assert!(!c.apagar(false, false)); assert!(c.apagar(true, false)); c.tudo(); assert_eq!(c.marcado(), " você-"); assert!(c.inserir("a\r\nb\t")); assert_eq!(c.texto, "ab");
        assert!(c.limpar()); assert!(c.texto.is_empty() && !c.limpar()); assert!(c.inserir(&"x".repeat(500))); assert_eq!(c.tam(), MAX); assert!(!c.inserir("y")); c.tudo(); assert!(c.inserir("y")); assert_eq!(c.texto, "y");
    }
}
