//! Aparencia dos paineis (menus, Iniciar, personalizacao): cada estilo tem material, realce e letra proprios.
use crate::{desenho::{Pincel, Ret}, tema::{Cor, Estilo, Tema}, vidro::{Lente, Receita}};

const AZUL: Cor = Cor { r: 0.04, g: 0.42, b: 0.95, a: 1. };
fn cor(h: u32) -> Cor { let c = |d: u32| ((h >> d) & 255) as f32 / 255.; Cor { r: c(16), g: c(8), b: c(0), a: 1. } }
fn luz(c: Cor) -> f32 { c.r * 0.21 + c.g * 0.72 + c.b * 0.07 }

impl Tema {
    /// No 7 azul o miolo do menu e claro, como nas listas de atalhos do Windows 7.
    pub fn claro7(&self) -> bool { self.aero.map_or(self.estilo == Estilo::Win7 && luz(self.vidro) > 0.3, |a| a.claro) }
    /// A cor que o vidro do 7 tem sem ninguem mexer.
    pub fn cor7(&self) -> Cor { if self.claro7() { cor(0x74B8FC).com(107. / 255.) } else { self.vidro } }
    pub fn letra(&self) -> Cor { if matches!(self.estilo, Estilo::Xp | Estilo::Win8) { cor(0x1A1A1A) } else if self.claro7() { cor(0x10294A) } else { self.texto } }
    /// Letra de um item apontado: no Mac a faixa e azul viva e a letra fica branca.
    pub fn letra_em(&self, q: f32) -> Cor { let (a, b) = (self.letra(), if matches!(self.estilo, Estilo::Mac | Estilo::Xp) { Cor::BRANCO } else { self.letra() }); let f = |a: f32, b: f32| a + (b - a) * q; Cor { r: f(a.r, b.r), g: f(a.g, b.g), b: f(a.b, b.b), a: 1. } }
    pub fn raio_painel(&self) -> f32 { match self.estilo { Estilo::Metal | Estilo::Neon | Estilo::Win10 | Estilo::Novo10 | Estilo::Win8 | Estilo::Xp => 0., _ => 8. } }
    /// Vidro atras dos paineis: precisa de um pouco mais de corpo que a barra, para dar para ler.
    pub fn receita_painel(&self) -> Receita {
        let (a, b) = match self.estilo { Estilo::Win7 => (0.34, 0.6), Estilo::Vista => (0.62, 0.55), Estilo::Frutiger => (0.36, 0.6), Estilo::Liquid => (0.16, 0.45), Estilo::Mac => (0.6, 0.95), Estilo::Neon => (0.86, 0.5), Estilo::Metal => (0.7, 1.), Estilo::Novo7 => (0.42, 0.7), Estilo::Novo10 => (0.7, 0.7), Estilo::Novo11 => (0.76, 0.85), Estilo::Win10 => (0.84, 0.75), Estilo::Win11 => (0.86, 0.95), Estilo::Xp | Estilo::Win8 => (1., 0.) };
        Receita { cor: Cor { a: self.vidro.a.max(a * self.corpo.max(0.3)), ..self.vidro }, borrao: if self.borrao_seu { self.borrao } else { b }, lente: self.lente(true) }
    }
    pub fn receita(&self) -> Receita { Receita { cor: self.vidro, borrao: self.borrao, lente: self.lente(false) } }
    /// A conta do vidro de cada sistema. Os temas com vidro proprio (revitalizados, Neon, Metal) ficam com a mistura.
    fn lente(&self, painel: bool) -> Option<Lente> {
        let (e, v) = (self.estilo, self.vidro); let claro = self.texto.r < 0.5; if !matches!(e, Estilo::Win7 | Estilo::Vista | Estilo::Frutiger | Estilo::Liquid | Estilo::Mac | Estilo::Win10 | Estilo::Win11) { return None; }
        // no 7 a pessoa escolhe a cor, a intensidade e o borrao, mas a conta continua a do Aero
        if let Some(a) = self.aero { let l = if a.vidro { Lente::aero7(a.cor) } else { Lente::liso(a.cor) }; return Some(Lente { sigma: if self.borrao_seu { self.borrao * 30. } else { l.sigma }, ..l }); }
        if self.borrao_seu || self.corpo != 1. { return Some(Lente::vivo(self.borrao * 30., if e == Estilo::Mac { 1.8 } else { 1.15 }, v.com(if painel { v.a.max(0.3 * self.corpo) } else { v.a }))); }
        Some(match e {
            Estilo::Win7 => Lente::aero7(self.cor7()), Estilo::Vista => Lente::cor(3., v.com(if painel { 0.6 } else { v.a })),
            Estilo::Win10 => Lente::vivo(30., 1.25, v), Estilo::Win11 => match (painel, claro) { (false, true) => Lente::acrilico(cor(0xF3F3F3), 0., 0.9, 0.22), (false, false) => Lente::acrilico(cor(0x202020), 0.5, 0.96, 0.2), (true, true) => Lente::acrilico(cor(0xFCFCFC), 0., 0.85, 0.2), (true, false) => Lente::acrilico(cor(0x2C2C2C), 0.15, 0.96, 0.25) },
            Estilo::Mac => Lente::vivo(30., 1.8, v.com(if painel { v.a.max(0.6) } else { v.a })), Estilo::Liquid => Lente::vivo(if painel { 9. } else { 4. }, 1.5, v.com(if painel { v.a.max(0.1) } else { v.a })), _ => Lente::vivo(6., 1.3, v.com(if painel { v.a.max(0.2) } else { v.a })) })
    }
}

/// Material do painel inteiro.
pub fn fundo(p: &Pincel, w: f32, h: f32, t: &Tema) {
    let k = t.corpo.max(0.35); let (b, n) = (|a: f32| Cor::BRANCO.com(a), |a: f32| Cor::PRETO.com(a)); let tudo = Ret::novo(0., 0., w, h); let topo = (h * 0.5).min(56.); let raio = t.raio_painel(); let borda = Ret::novo(0.5, 0.5, w - 1., h - 1.);
    match t.estilo {
        Estilo::Win7 => {
            // moldura de vidro com miolo claro (azul) ou escuro
            p.cheio(tudo, 0., b(0.26), b(0.06)); p.borda(borda, raio, n(0.6), n(0.6), 1.); p.borda(Ret::novo(1.5, 1.5, w - 3., h - 3.), raio - 1., b(0.75), b(0.4), 1.); let m = Ret::novo(4., 4., w - 8., h - 8.);
            if t.claro7() { p.cheio(m, 4., cor(0xF7FBFF).com(0.9 * k), cor(0xDCEAF8).com(0.84 * k)) } else { p.cheio(m, 4., cor(0x2A3440).com(0.82 * k), cor(0x10161E).com(0.86 * k)) } p.borda(m, 4., n(0.35), n(0.35), 1.)
        }
        Estilo::Novo7 => {
            // vidro profundo, clarao curvo em cima e luz azul nascendo embaixo
            p.cheio(tudo, 0., cor(0x0E3A66).com(0.3 * k), cor(0x06182E).com(0.6 * k)); p.halo(w * 0.5, -40., w * 0.8, 120., Cor::BRANCO, 0.5); p.halo(w * 0.75, h, w * 0.7, 110., t.luz, 0.4); p.dentro(tudo, raio, || for (x, l, a) in [(0.2, 70., 0.05), (0.3, 18., 0.06), (0.74, 110., 0.04)] { p.linha(w * x + 60., 0., w * x - 60., h, b(a), l) });
            p.borda(borda, raio, n(0.45), n(0.55), 1.); p.borda(Ret::novo(1.5, 1.5, w - 3., h - 3.), raio - 1., b(0.9), b(0.25), 1.2)
        }
        Estilo::Vista => { p.cheio(tudo, 0., n(0.45 * k), n(0.75 * k)); p.cheio(Ret::novo(0., 0., w, topo), 0., b(0.42), b(0.1)); p.halo(w / 2., h, w * 0.7, 60., t.luz, 0.4); p.borda(borda, raio, n(0.9), n(0.9), 1.); p.borda(Ret::novo(1.5, 1.5, w - 3., h - 3.), raio - 1., b(0.4), b(0.14), 1.) }
        Estilo::Frutiger => {
            let c = t.orbe_escuro; p.cheio(tudo, 0., c.com(0.42 * k), c.com(0.72 * k)); p.halo(w * 0.8, h, w * 0.7, 80., t.luz, 0.5); p.cheio(Ret::novo(3., 3., w - 6., topo * 0.8), 7., b(0.62), b(0.06));
            for (x, y, r) in [(w - 24., h - 20., 9.), (w - 44., h - 12., 5.), (w - 14., h - 40., 4.)] { p.halo(x, y, r, r, Cor::BRANCO, 0.16); p.elipse(x, y, r, r, b(0.3), 0.8) } p.borda(borda, raio, b(0.95), b(0.45), 1.4)
        }
        Estilo::Liquid => {
            let e = if t.texto.r < 0.5 { b(0.3 * k) } else { n(0.3 * k) }; p.cheio(tudo, 0., e, e); p.cheio(Ret::novo(0., 0., w, topo), 0., b(0.2), b(0.)); for i in 0..5 { let c = b(0.15 - i as f32 * 0.028); p.borda(borda, raio, c, c, 2. + i as f32 * 3.) }
            let (c1, c2) = (Cor { r: 0.35, g: 0.92, b: 1., a: 0.5 }, Cor { r: 1., g: 0.47, b: 0.82, a: 0.42 }); p.borda(Ret { x: borda.x - 0.8, ..borda }, raio, c1, c1, 1.6); p.borda(Ret { x: borda.x + 0.8, ..borda }, raio, c2, c2, 1.6); p.borda(borda, raio, b(0.95), b(0.5), 1.2)
        }
        Estilo::Mac => { let c = if t.texto.r < 0.5 { cor(0xF2F2F4).com(0.3 * k) } else { cor(0x26262A).com(0.25 * k) }; p.cheio(tudo, 0., c, c); p.borda(borda, raio, n(0.35), n(0.35), 1.); p.borda(Ret::novo(1.5, 1.5, w - 3., h - 3.), raio - 1., b(0.3), b(0.12), 1.) }
        Estilo::Neon => { p.cheio(tudo, 0., n(0.55 * k), n(0.72 * k)); for (y, a) in [(0., 0.55), (h, 0.4)] { p.halo(w / 2., y, w * 0.6, 26., t.luz, a) } p.borda(borda, 0., t.luz, t.luz.com(0.7), 1.2); p.borda(Ret::novo(2.5, 2.5, w - 5., h - 5.), 0., t.luz.com(0.25), t.luz.com(0.12), 3.) }
        Estilo::Metal => { let c = |v: f32| Cor { r: v, g: v * 1.01, b: v * 1.03, a: 0.95 * k }; p.cheio(tudo, 0., c(0.94), c(0.72)); for i in 0..(h / 3.) as i32 { p.linha(0., i as f32 * 3., w, i as f32 * 3., b(if i % 2 == 0 { 0.16 } else { 0.05 }), 1.) } p.borda(borda, 0., n(0.6), n(0.6), 1.); p.borda(Ret::novo(1.5, 1.5, w - 3., h - 3.), 0., b(0.9), b(0.5), 1.) }
        Estilo::Win10 => { let claro = t.texto.r < 0.5; let c = cor(if claro { 0xF0F0F2 } else { 0x1F1F23 }).com(0.2 * k); let l = if claro { t.texto.com(0.18) } else { b(0.2) }; p.cheio(tudo, 0., c, c); p.borda(borda, 0., l, l, 1.) }
        Estilo::Win11 => { let claro = t.texto.r < 0.5; let c = if claro { cor(0xF6F8FC) } else { cor(0x24262C) }.com(0.12 * k); p.cheio(tudo, 0., c, c); p.borda(borda, raio, if claro { n(0.16) } else { n(0.5) }, if claro { n(0.2) } else { n(0.55) }, 1.); p.borda(Ret::novo(1.5, 1.5, w - 3., h - 3.), raio - 1., b(if claro { 0.8 } else { 0.1 }), b(if claro { 0.4 } else { 0.05 }), 1.) }
        // XP: o creme das janelas com a moldura azul. 8: branco liso
        Estilo::Xp => { p.cheio(tudo, 0., cor(0xFFFFFF), cor(0xECE9D8)); p.borda(borda, 0., cor(0x0A3FB5), cor(0x0A3FB5), 1.); p.borda(Ret::novo(1.5, 1.5, w - 3., h - 3.), 0., cor(0x5B93F2), cor(0x2A62D8), 1.) }
        Estilo::Win8 => { let c = cor(0xF7F7F7).com(0.98); p.cheio(tudo, 0., c, c); let l = cor(0x9A9A9A); p.borda(borda, 0., l, l, 1.) }
        // o acrilico escuro do 10 com a luz azul entrando por um canto
        Estilo::Novo10 => { let c = cor(0x14181F).com(0.62 * k); p.cheio(tudo, 0., c, cor(0x0B1017).com(0.72 * k)); p.halo(0., h, w * 0.7, h * 0.6, t.luz, 0.16); p.cheio(Ret::novo(0., 0., w, topo), 0., b(0.07), b(0.)); p.borda(borda, 0., b(0.3), b(0.14), 1.) }
        // o mica do 11 com um clarao suave embaixo
        Estilo::Novo11 => { let claro = t.texto.r < 0.5; let c = cor(if claro { 0xF3F8FE } else { 0x1C222D }).com(0.6 * k); p.cheio(tudo, 0., c, c); p.halo(w / 2., h * 1.04, w * 0.7, h * 0.4, t.luz, if claro { 0.22 } else { 0.18 }); p.cheio(Ret::novo(0., 0., w, topo), 0., b(if claro { 0.5 } else { 0.08 }), b(0.)); p.borda(borda, raio, if claro { n(0.14) } else { n(0.5) }, if claro { n(0.2) } else { n(0.55) }, 1.); p.borda(Ret::novo(1.5, 1.5, w - 3., h - 3.), raio - 1., b(if claro { 0.95 } else { 0.2 }), b(if claro { 0.5 } else { 0.08 }), 1.) }
    }
}

/// Faixa atras do item apontado. `q` 0 a 1; `x` e onde esta o mouse.
pub fn realce(p: &Pincel, r: Ret, q: f32, x: f32, t: &Tema) {
    if q < 0.01 { return; } let b = |a: f32| Cor::BRANCO.com(a * q); let n = |a: f32| Cor::PRETO.com(a * q);
    match t.estilo {
        Estilo::Win7 if t.claro7() => { p.cheio(r, 3., cor(0xDCEBFC).com(0.95 * q), cor(0xC1DBFC).com(0.95 * q)); p.dentro(r, 3., || p.halo(x, r.base(), 80., 22., Cor::BRANCO, 0.8 * q)); p.borda(r, 3., cor(0x7DA2CE).com(q), cor(0x7DA2CE).com(q), 1.); p.borda(Ret::novo(r.x + 1., r.y + 1., r.w - 2., r.a - 2.), 2., b(0.7), b(0.5), 1.) }
        Estilo::Win7 | Estilo::Vista => { p.cheio(Ret { a: r.a * 0.48, ..r }, 3., b(0.34), b(0.16)); p.cheio(Ret { y: r.y + r.a * 0.48, a: r.a * 0.52, ..r }, 3., n(0.12), t.luz.com(0.25 * q)); p.dentro(r, 3., || p.halo(x, r.base(), 90., 24., t.luz, 0.8 * q)); p.borda(r, 3., b(0.55), b(0.3), 1.) }
        Estilo::Frutiger => { let raio = (r.a / 2.).min(9.); p.cheio(r, raio, t.orbe_claro.com(0.85 * q), t.orbe_escuro.com(0.9 * q)); p.dentro(r, raio, || p.halo(x, r.base(), 80., 22., t.orbe_claro, 0.9 * q)); p.cheio(Ret::novo(r.x + 3., r.y + 1., r.w - 6., r.a * 0.45), raio - 2., b(0.7), b(0.12)); p.borda(r, raio, b(0.95), b(0.5), 1.) }
        Estilo::Novo7 => { let raio = (r.a / 2.).min(7.); p.cheio(r, raio, b(0.4), t.luz.com(0.24 * q)); p.dentro(r, raio, || { p.halo(x, r.base(), 100., 28., t.luz, 0.85 * q); p.halo(x, r.base(), 44., 13., Cor::BRANCO, 0.6 * q) }); p.borda(r, raio, b(0.85), b(0.3), 1.) }
        Estilo::Liquid => { let raio = (r.a / 2.).min(10.); p.cheio(r, raio, b(0.36), b(0.1)); p.dentro(r, raio, || { p.halo(x, r.y, 70., 18., Cor::BRANCO, 0.7 * q); p.halo(x, r.base(), 60., 14., t.luz, 0.5 * q) }); p.borda(r, raio, b(0.95), b(0.35), 1.2) }
        Estilo::Mac => p.cheio(r, 5., AZUL.com(0.95 * q), AZUL.com(q)),
        Estilo::Neon => { p.cheio(r, 0., t.luz.com(0.3 * q), t.luz.com(0.12 * q)); p.linha(r.x + 1., r.y, r.x + 1., r.base(), t.luz.com(q), 2.5); p.halo(x, r.y + r.a / 2., 80., 20., t.luz, 0.5 * q) }
        Estilo::Metal => { p.cheio(r, 3., cor(0xFFFFFF).com(0.9 * q), cor(0xB9C6D6).com(0.9 * q)); p.dentro(r, 3., || p.halo(x, r.base(), 70., 18., t.luz, 0.5 * q)); p.borda(r, 3., n(0.4), n(0.3), 1.) }
        Estilo::Xp => { let c = cor(0x316AC6).com(q); p.cheio(r, 0., c, c) }
        Estilo::Win8 => { let c = cor(0xCBE8F6).com(q); p.cheio(r, 0., c, c); let l = cor(0x26A0DA).com(q); p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 0., l, l, 1.) }
        Estilo::Win10 => { let c = t.texto.com(0.13 * q); p.cheio(r, 0., c, c); beiras(p, r, x, 70., Cor::BRANCO.com(0.55 * q)) }
        Estilo::Win11 => { let c = if t.texto.r < 0.5 { n(0.06) } else { b(0.09) }; p.cheio(r, 4., c, c) }
        Estilo::Novo10 => { p.cheio(r, 0., b(0.14), b(0.08)); p.dentro(r, 0., || p.halo(x, r.y + r.a / 2., 110., 46., t.luz, 0.3 * q)); beiras(p, r, x, 90., Cor::BRANCO.com(0.7 * q)) }
        Estilo::Novo11 => { let raio = (r.a / 2.).min(5.); let c = t.texto.com(0.08 * q); p.cheio(r, raio, c, c); p.dentro(r, raio, || p.halo(x, r.base(), 90., 24., t.luz, 0.4 * q)); p.borda(r, raio, b(0.4), b(0.12), 1.) }
    }
}
/// Bordas que so aparecem perto do mouse (a luz do Fluent, no Windows 10).
pub fn beiras(p: &Pincel, r: Ret, x: f32, longe: f32, c: Cor) {
    let y = r.y + r.a / 2.; for z in [Ret { a: 1., ..r }, Ret { y: r.base() - 1., a: 1., ..r }, Ret { w: 1., ..r }, Ret { x: r.dir() - 1., w: 1., ..r }] { p.dentro(z, 0., || p.halo(x, y, longe, longe, Cor { a: 1., ..c }, c.a)) }
}
