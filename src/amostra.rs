//! Pequenas cenas da janela Personalizar: mostram o que cada opcao faz. `k` vai de desligada (0) a ligada (1) e `s` sao os segundos de animacao.
use crate::{ajustes as a, desenho::{Pincel, Ret}, luz, tema::{AoAbrir, AoClicar, Chegada, Cor, CorLuz, Encaixe, Luz, Tema}};
use std::f32::consts::{PI, TAU};

/// Nome e explicacao de cada chave.
pub fn textos(id: usize) -> (&'static str, &'static str) {
    match id {
        a::SONS => ("Sons do Lumaero", "Toques curtos ao abrir, minimizar e trazer janelas."), a::LIGA7 => ("Escolher a cor do vidro", "Como no Windows 7: 16 cores prontas ou a sua."), a::VIDRO7 => ("Transparência", "Desligada, o vidro fica sólido."), a::VIVO => ("Vidro ao vivo (experimental)", "Copia as janelas de trás da barra. Pode piscar."),
        a::ESCONDE => ("Esconder a barra sozinha", "Ela desce quando o mouse sai e volta na borda de baixo da tela."), a::SO_TECLA => ("Mostrar só com a tecla Windows", "Um toque mostra a barra. Outro abre o menu Iniciar."), a::NO_DESKTOP => ("Manter a barra na área de trabalho", "Sem janela aberta naquela tela, ela não se esconde."), a::RENTE => ("Barra colada na borda de baixo", "Tira o vão entre a barra solta e o fim da tela."), a::BANDEJA => ("Mostrar todos os ícones perto do relógio", "Desligado, só os fixados aparecem. O resto fica na setinha."), a::AVISOS => ("Avisos nos ícones", "Número de mensagens e progresso de downloads."), a::MANDOS => ("Controles na miniatura", "Pausar, pular e adiantar a música ou o vídeo."), a::GRUPOS_MAC => ("Pastas prontas no menu do Mac", "Junta os programas por tipo. Não mexe na sua arrumação."), a::COM_WINDOWS => ("Abrir junto com o Windows", "O Lumaero já aparece quando você liga o PC."), a::ATUALIZA => ("Atualizar sozinho", "Procura no GitHub, confere o arquivo e troca."), a::LUZ_TUDO => ("Luz com qualquer som do PC", "Voz no Discord, vídeos e jogos também acendem."), 9 => ("Substituir a barra do Windows", "Desligado, as duas aparecem juntas."), 17 => ("Espiar a área de trabalho", "Pare o mouse no canto direito da barra."), 187 => ("Miniaturas no dock do Mac", "Mostra as janelas do app ao parar o mouse no ícone."),
        5 => ("Ícones crescem com o mouse", "O zoom acompanha o mouse, como no dock do Mac."), 6 => ("Ícones no centro", "Desligado, eles começam do lado do Iniciar."), 182 => ("Nome ao lado do ícone", "Aparece nos apps que estão abertos."),
        231 => ("Botão de pesquisar", "Uma lupa na barra, para achar apps e ajustes."), 282 => ("Botão de visão de tarefas", "Abre todas as janelas de uma vez."), 283 => ("Botão de notificações", "Um sininho que abre os avisos do Windows."),
        251 => ("Janelas aparecem com suavidade", "Usa a animação do Windows só com o Lumaero ligado."), 14 => ("Menu Iniciar do Lumaero", "Abre no botão e na tecla Windows."), 188 => ("Separar os programas em grupos", "Jogos, Internet, Criação, Sistema e outros."), 232 => ("Pesquisar ajustes do Windows", "A busca também acha as configurações."), 281 => ("Mostrar arquivos recentes", "Só no menu do Windows 11."),
        189 => ("Alt+Tab do Lumaero", "Desligado, volta o do Windows."),
        227 => ("Player na barra", "Aparece quando algo está tocando."), 228 => ("Player pequeno", "Só a capa e o botão de tocar."), 229 => ("Luz da música na barra", "Segue o grave, o médio e o agudo do que está tocando."),
        253 => ("Ilha no Mac e no Liquid Glass", "Música, volume e avisos no alto da tela."), 269 => ("Ilha também nos outros temas", "Vira uma linha fina se uma janela ocupar o topo."), 279 => ("Ilha com as cores do tema", "Desligado, ela fica preta."), 254 => ("Avisos na ilha", "Volume, bateria e apps que chamam."), 267 => ("Guardar arquivos na ilha", "Solte arquivos nela e pegue depois."), 266 => ("Ilha solta da borda", "Uma cápsula, como no iPhone."),
        233 => ("Player solto na tela", "Arraste para onde quiser."), 236 => ("Na frente das janelas", "Desligado, fica na área de trabalho."), 234 => ("Transparente sem o mouse", "Clareia quando o mouse sai de cima."), 235 => ("Prender no lugar", "Não sai do lugar ao arrastar."),
        72 => ("Botões e cor do tema nas janelas", "Muda fechar, maximizar e minimizar da janela em uso."), _ => ("", ""),
    }
}
/// O que precisa estar ligado para a opcao fazer efeito.
pub fn pede(id: usize) -> &'static str { match id { 228 => "Ligue o player na barra para usar.", 254 | 266 | 267 | 279 => "Ligue a ilha neste tema para usar.", 234..=236 => "Ligue o player solto para usar.", a::SO_TECLA => "Ligue esconder a barra e o menu do Lumaero para usar.", a::NO_DESKTOP => "Ligue esconder a barra sozinha para usar.", a::RENTE => "Só faz diferença nas barras soltas.", a::LUZ_TUDO => "Ligue a luz na barra para usar.", _ => "Ligue o menu do Lumaero para usar." } }

fn suave(k: f32) -> f32 { let k = k.clamp(0., 1.); k * k * (3. - 2. * k) }
fn v(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
fn b(a: f32) -> Cor { Cor::BRANCO.com(a) }
fn n(a: f32) -> Cor { Cor::PRETO.com(a) }
const CORES: [Cor; 5] = [Cor { r: 1., g: 0.72, b: 0.2, a: 1. }, Cor { r: 0.3, g: 0.72, b: 1., a: 1. }, Cor { r: 0.42, g: 0.85, b: 0.4, a: 1. }, Cor { r: 1., g: 0.42, b: 0.45, a: 1. }, Cor { r: 0.72, g: 0.5, b: 1., a: 1. }];

struct Mesa<'a> { p: &'a Pincel, t: &'a Tema, z: Ret }
impl Mesa<'_> {
    fn chao(&self) -> f32 { self.z.base() - 12. }
    fn barra(&self, r: Ret, raio: f32) { let (p, t) = (self.p, self.t); p.cheio(r, raio, t.vidro.com(0.8), t.vidro.com(0.92)); p.cheio(Ret { a: r.a * 0.45, ..r }, raio, b(0.4), b(0.1)); p.borda(r, raio, b(0.7), b(0.3), 0.8) }
    fn inteira(&self) { self.barra(Ret::novo(self.z.x, self.chao(), self.z.w, 12.), 0.); self.p.disco(self.z.x + 8., self.chao() + 6., 4., 4., self.t.orbe_claro, self.t.orbe_escuro) }
    fn app(&self, i: usize, cx: f32, cy: f32, s: f32) { let c = CORES[i % 5]; let r = Ret::novo(cx - s / 2., cy - s / 2., s, s); self.p.cheio(r, s * 0.24, c, Cor { r: c.r * 0.72, g: c.g * 0.72, b: c.b * 0.72, a: 1. }); self.p.cheio(Ret { a: s * 0.45, ..r }, s * 0.24, b(0.5), b(0.08)) }
    fn janela(&self, r: Ret, al: f32) { if al < 0.02 { return; } let p = self.p; p.cheio(r, 2., b(0.96 * al), Cor { r: 0.84, g: 0.9, b: 0.96, a: 0.96 * al }); p.cheio(Ret { a: 5., ..r }, 2., self.t.orbe_claro.com(al), self.t.orbe_escuro.com(al)); p.borda(r, 2., n(0.35 * al), n(0.35 * al), 0.8) }
    fn mouse(&self, x: f32, y: f32) { let q = [(0., 0.), (0., 10.), (2.4, 7.8), (4.2, 11.4), (5.8, 10.6), (4.1, 7.2), (7.2, 7.)]; let em = |e: f32, d: f32| q.map(|c| (x + c.0 * e - d, y + c.1 * e - d)); self.p.poligono(&em(1.18, 0.7), n(0.85), n(0.85)); self.p.poligono(&em(0.95, 0.), Cor::BRANCO, Cor::BRANCO) }
    fn botao(&self, s: &str, k: f32) { let c = self.chao() + 6.; if k > 0.02 { self.p.halo(self.z.x + 22., c, 12., 9., self.t.luz, 0.7 * k); self.p.simbolo_de(s, Ret::novo(self.z.x + 14., c - 6., 16., 12.), 9. * k.max(0.3), self.t.texto.com(k)) } for i in 0..3 { self.app(i, self.z.x + v(22., 38., k) + i as f32 * 13., c, 9.) } }
    fn pilula(&self, r: Ret, al: f32, cheia: f32) { let p = self.p; let raio = r.a / 2.; p.cheio(r, raio, n(0.8 * al), n(0.9 * al)); p.borda(r, raio, b(0.35 * al), b(0.2 * al), 0.8); let c = r.a - 4.; p.cheio(Ret::novo(r.x + 2., r.y + 2., c, c), 2.5, CORES[4].com(al), CORES[3].com(al)); if cheia > 0.3 && r.w > c + 14. { p.linha(r.x + c + 6., r.y + r.a * 0.36, r.dir() - 6., r.y + r.a * 0.36, b(0.9 * al), 1.6); p.linha(r.x + c + 6., r.y + r.a * 0.68, r.dir() - 14., r.y + r.a * 0.68, b(0.5 * al), 1.4) } }
    fn ilha(&self, w: f32, a: f32, solta: f32, claro: f32) { let (z, t) = (self.z, self.t); let r = Ret::novo(z.x + (z.w - w) / 2., z.y + 4. * solta - 6. * (1. - solta), w, a + 6. * (1. - solta)); self.p.cheio(r, 5.5, n(1.), n(1.)); if claro > 0. { self.p.cheio(r, 5.5, t.orbe_claro.com(claro), t.orbe_escuro.com(claro)); self.p.borda(r, 5.5, b(0.8 * claro), b(0.4 * claro), 1.) } }
}
/// Ceu ao fundo e a moldura da telinha.
pub fn tela(p: &Pincel, z: Ret, f: impl FnOnce()) { p.dentro(z, 4., || { p.cheio(z, 0., Cor { r: 0.4, g: 0.7, b: 0.93, a: 1. }, Cor { r: 0.4, g: 0.66, b: 0.42, a: 1. }); p.halo(z.x + z.w * 0.8, z.y + 4., 34., 22., Cor::BRANCO, 0.55); f() }); p.borda(z, 4., n(0.4), n(0.4), 1.) }

/// A cena de uma chave. false = nao ha cena para ela.
pub fn cena(p: &Pincel, id: usize, k: f32, s: f32, z: Ret, t: &Tema) -> bool {
    let k = suave(k); let mut tem = true; tela(p, z, || { let m = Mesa { p, t, z }; let c = m.chao() + 6.; let onda = |f: f32| 0.5 + 0.5 * (s * f).sin(); let apps = |x: f32| for i in 0..3 { m.app(i, x + i as f32 * 13., c, 9.) };
        match id {
            a::SONS => { m.inteira(); apps(z.x + 22.); let (x, y) = (z.x + z.w / 2. - 8., z.y + 21.); p.simbolo_de(if k > 0.5 { "\u{E995}" } else { "\u{E74F}" }, Ret::novo(x - 12., y - 12., 24., 24.), 19., n(0.55 + 0.3 * k)); for i in 0..3 { let q = (s * 0.9 + i as f32 / 3.).fract(); p.elipse(x, y, 13. + 20. * q, 11. + 14. * q, b(0.8 * k * (1. - q)), 1.4) } }
            a::LIGA7 => { let i = (s / 0.55) as usize % 5; let q = CORES[(i + 3) % 5]; m.inteira(); p.cheio(Ret::novo(z.x, m.chao(), z.w, 12.), 0., q.com(0.75 * k), q.com(0.9 * k)); for j in 0..5 { let r = Ret::novo(z.x + 12. + j as f32 * 17., z.y + 11., 13., 13.); let q = CORES[(j + 3) % 5]; p.cheio(r, 3., q.com(0.35 + 0.65 * k), q.com(0.35 + 0.65 * k)); if j == i { p.borda(Ret::novo(r.x - 1.5, r.y - 1.5, r.w + 3., r.a + 3.), 4., b(k), b(k), 1.6) } } apps(z.x + 22.) }
            a::VIDRO7 => { m.janela(Ret::novo(z.x + 34., z.y + 14., 44., 40.), 1.); let q = t.orbe_escuro; p.cheio(Ret::novo(z.x, m.chao(), z.w, 12.), 0., q.com(1. - 0.68 * k), q.com(1. - 0.6 * k)); p.linha(z.x, m.chao(), z.dir(), m.chao(), b(0.8), 1.); apps(z.x + 12.) }
            a::VIVO => { let x = z.x + 12. + 44. * onda(2.2); m.janela(Ret::novo(x, z.y + 12., 38., 40.), 1.); let q = t.vidro; p.cheio(Ret::novo(z.x, m.chao(), z.w, 12.), 0., q.com(0.95), q.com(0.95)); p.cheio(Ret::novo(x - 2., m.chao(), 42., 12.), 5., b(0.65 * k), b(0.5 * k)); p.linha(z.x, m.chao(), z.dir(), m.chao(), b(0.8), 1.) }
            a::SO_TECLA => { let c1 = s % 3.4; let ap = |a: f32| if (a..a + 0.22).contains(&c1) { 1. } else { 0. }; let sobe = suave((c1 - 0.45) / 0.3) - suave((c1 - 2.9) / 0.3); let menu = suave((c1 - 1.5) / 0.3) - suave((c1 - 2.6) / 0.25); let y = 16. * (1. - k * sobe.max(0.)); if k * menu > 0.02 { let h = 24. * menu.max(0.); let r = Ret::novo(z.x + 18., m.chao() - 5. - h, 34., h); p.cheio(r, 2.5, t.vidro.com(0.95), t.orbe_escuro.com(0.9)); p.borda(r, 2.5, b(0.8), b(0.4), 1.) } m.barra(Ret::novo(z.x + 18., m.chao() - 2. + y, z.w - 36., 12.), 4.); for i in 0..4 { m.app(i, z.x + 32. + i as f32 * 13.5, c - 2. + y, 9.) } let q = (ap(0.3) + ap(1.35)) * k; let r = Ret::novo(z.dir() - 36., z.y + 6. + 2. * q, 28., 17.); p.cheio(Ret { y: z.y + 9., ..r }, 3.5, n(0.45), n(0.45)); p.cheio(r, 3.5, b(1.), Cor { r: 0.8, g: 0.85, b: 0.9, a: 1. }); p.borda(r, 3.5, n(0.4), n(0.4), 0.8); p.texto("Win", r, 9.5, true, true, n(0.75)) }
            a::NO_DESKTOP => { m.barra(Ret::novo(z.x + 18., m.chao() - 2. + 16. * (1. - k), z.w - 36., 12.), 4.); for i in 0..4 { m.app(i, z.x + 32. + i as f32 * 13.5, c - 2. + 16. * (1. - k), 9.) } }
            a::COM_WINDOWS => { m.inteira(); let (x, y) = (z.x + z.w / 2., z.y + 17.); p.disco(x, y, 11., 11., t.orbe_claro.com(0.35 + 0.65 * k), t.orbe_escuro.com(0.35 + 0.65 * k)); p.simbolo_de("\u{E7E8}", Ret::novo(x - 10., y - 10., 20., 20.), 12., b(0.4 + 0.6 * k)) }
            a::ATUALIZA => { m.inteira(); let (x, y) = (z.x + z.w / 2., z.y + 17.); p.disco(x, y, 11., 11., t.orbe_claro.com(0.35 + 0.65 * k), t.orbe_escuro.com(0.35 + 0.65 * k)); p.girado(s * 1.6 * k, x, y, || p.simbolo_de("\u{E72C}", Ret::novo(x - 10., y - 10., 20., 20.), 12., b(0.4 + 0.6 * k))) }
            a::RENTE => { let y = m.chao() - 4. + 5. * k; m.barra(Ret::novo(z.x + 14., y, z.w - 28., 12.), 4.); for i in 0..4 { m.app(i, z.x + 30. + i as f32 * 13.5, y + 6., 9.) } }
            a::BANDEJA => { m.barra(Ret::novo(z.x, m.chao(), z.w, 14.), 0.); for i in 0..5 { let f = if i >= 3 { 1. } else { k }; if f > 0.05 { m.app(i, z.dir() - 62. + i as f32 * 12., c, 8. * f) } } }
            a::AVISOS => { m.barra(Ret::novo(z.x + 14., m.chao() - 4., z.w - 28., 14.), 4.); for i in 0..4 { m.app(i, z.x + 30. + i as f32 * 15., c - 2., 11.) } let (x, y) = (z.x + 35.5, c - 8.); let r = 4.2 * k; if r > 0.3 { let v = Cor { r: 0.93, g: 0.2, b: 0.18, a: 1. }; p.disco_em(x, y, r, r, v, v); p.texto("3", Ret::novo(x - 5., y - 5., 10., 10.), 6.5, true, true, b(k)) } let w = 11.; p.cheio(Ret::novo(z.x + 54.5, c + 1.5, w, 2.), 1., n(0.4 * k), n(0.4 * k)); let g = Cor { r: 0.3, g: 0.85, b: 0.35, a: k }; p.cheio(Ret::novo(z.x + 54.5, c + 1.5, w * (0.3 + 0.7 * onda(0.8)), 2.), 1., g, g) }
            a::MANDOS => { let j = Ret::novo(z.x + 24., z.y + 5., z.w - 48., z.a - 12.); p.cheio(j, 3., n(0.5), n(0.62)); for (i, q) in ["\u{E892}", "\u{E769}", "\u{E893}"].iter().enumerate() { p.simbolo_de(q, Ret::novo(j.x + j.w / 2. - 21. + i as f32 * 14., j.base() - 13., 14., 12.), 7., b(0.35 + 0.65 * k)) } let u = Ret::novo(j.x + 6., j.base() - 18., j.w - 12., 2.); p.cheio(u, 1., b(0.3), b(0.3)); p.cheio(Ret { w: u.w * (0.25 + 0.6 * k * onda(0.6)), ..u }, 1., t.luz, t.luz) }
            a::LUZ_TUDO => { luzinha(p, t, z, Luz::Aurora, s, k); for i in 0..4 { m.app(i, z.x + 32. + i as f32 * 13.5, z.base() - 9., 9.) } }
            a::ESCONDE => { let q = suave((s % 2.6 - 0.5) / 0.35) - suave((s % 2.6 - 1.7) / 0.3); let desce = k * q.max(0.); let y = 16. * desce; m.janela(Ret::novo(z.x + 14., z.y + 7., z.w - 28., v(26., 38., desce)), 1.); m.barra(Ret::novo(z.x + 18., m.chao() - 2. + y, z.w - 36., 12.), 4.); for i in 0..4 { m.app(i, z.x + 32. + i as f32 * 13.5, c - 2. + y, 9.) } m.mouse(z.x + 62., v(c - 4., z.y + 14., desce)) }
            9 => { p.cheio(Ret::novo(z.x, m.chao(), z.w, 12.), 0., Cor { r: 0.13, g: 0.14, b: 0.16, a: 1. }, Cor { r: 0.13, g: 0.14, b: 0.16, a: 1. }); for i in 0..4 { let q = b(0.75); p.cheio(Ret::novo(z.x + 30. + i as f32 * 12., c - 3.5, 7., 7.), 1., q, q) } p.posto(0., 13. * (1. - k), 1., 0., 0., || { m.inteira(); apps(z.x + 22.) }) }
            17 => { for (i, (x, y)) in [(12., 7.), (42., 13.)].into_iter().enumerate() { let r = Ret::novo(z.x + x, z.y + y, 42., 20.); m.janela(r, 1. - k); p.borda(r, 2., b(0.8 * k), b(0.8 * k), 1.); let _ = i; } m.inteira(); apps(z.x + 22.); p.cheio(Ret::novo(z.dir() - 5., m.chao(), 5., 12.), 0., b(0.3 + 0.5 * k), b(0.3 + 0.5 * k)); m.mouse(v(z.x + 70., z.dir() - 8., k), c - 3.) }
            251 => { let q = 0.8 + 0.2 * k; m.janela(Ret::novo(z.x + z.w / 2. - 30. * q, z.y + 23. - 17. * q, 60. * q, 34. * q), k.max(0.12)); }
            187 => { m.barra(Ret::novo(z.x + 22., m.chao() - 2., z.w - 44., 12.), 4.); for i in 0..4 { m.app(i, z.x + 34. + i as f32 * 12., c - 2., 9.) } p.posto(0., 5. * (1. - k), 1., 0., 0., || m.janela(Ret::novo(z.x + 28., z.y + 5., 36., 23.), k)); m.mouse(z.x + 45., c - 3.) }
            5 => { m.barra(Ret::novo(z.x + 12., m.chao() - 2., z.w - 24., 12.), 4.); let x = z.x + 22. + 60. * onda(2.2); for i in 0..5 { let cx = z.x + 24. + i as f32 * 14.; let g = 9. * (1. + 0.95 * k * (-((cx - x) / 15.).powi(2)).exp()); m.app(i, cx, c + 3. - g / 2., g) } m.mouse(x, c - 6.) }
            6 => { m.inteira(); apps(v(z.x + 22., z.x + z.w / 2. - 13., k)) }
            182 => { m.inteira(); let mut x = z.x + 16.; for i in 0..2 { let w = v(13., 38., k); p.cheio(Ret::novo(x, m.chao() + 1.5, w - 2., 9.), 2., b(0.35), b(0.12)); m.app(i, x + 6., c, 8.); if k > 0.3 { p.linha(x + 13., c, x + w - 6., c, t.texto.com(k), 1.8) } x += w } }
            231 => { m.inteira(); m.botao("\u{E721}", k) } 282 => { m.inteira(); m.botao("\u{E7C4}", k) }
            283 => { m.inteira(); apps(z.x + 22.); p.halo(z.dir() - 11., c, 11., 9., t.luz, 0.7 * k); p.simbolo_de("\u{EA8F}", Ret::novo(z.dir() - 19., c - 6., 16., 12.), 9., t.texto.com(k)); for i in 0..2 { p.linha(z.dir() - v(16., 36., k), c - 2. + i as f32 * 4., z.dir() - v(6., 24., k), c - 2. + i as f32 * 4., t.texto.com(0.8), 1.2) } }
            14 => { m.inteira(); let h = 28. * k; if h > 1. { m.barra(Ret::novo(z.x + 3., m.chao() - h, 46., h), 3.); if k > 0.8 { for i in 0..6 { m.app(i, z.x + 12. + (i % 3) as f32 * 14., z.y + 14. + (i / 3) as f32 * 13., 8.5) } } } m.mouse(z.x + 9., c - 1.) }
            188 | a::GRUPOS_MAC => for i in 0..12usize { let (cl, ln) = (i % 6, i / 6); let (x0, y0) = (z.x + 12. + cl as f32 * 16., z.y + 15. + ln as f32 * 17.); let g = i % 3; let (x1, y1) = (z.x + 18. + g as f32 * 34. + (i / 3 % 2) as f32 * 9., z.y + 19.5 + (i / 6) as f32 * 9.); if i < 3 && k > 0.02 { p.cheio(Ret::novo(z.x + 9.5 + g as f32 * 34., z.y + 11., 26., 26.), 5., b(0.6 * k), b(0.35 * k)) } m.app(g + 1, v(x0, x1, k), v(y0, y1, k), v(10., 7., k)) },
            232 => { let r = Ret::novo(z.x + 10., z.y + 6., z.w - 20., 11.); p.cheio(r, 3., b(0.95), b(0.95)); p.simbolo_de("\u{E721}", Ret::novo(r.x + 1., r.y, 11., 11.), 7., n(0.7)); p.linha(r.x + 15., r.y + 5.5, r.x + 15. + 26. * (s * 0.9).fract().max(0.4), r.y + 5.5, n(0.6), 1.4); m.app(1, r.x + 7., r.y + 19., 8.); p.linha(r.x + 16., r.y + 19., r.x + 56., r.y + 19., b(0.95), 1.6); if k > 0.02 { p.simbolo_de("\u{E713}", Ret::novo(r.x + 1., r.y + 25., 12., 12.), 9., b(k)); p.linha(r.x + 16., r.y + 31., r.x + 16. + 50. * k, r.y + 31., b(k), 1.6) } }
            281 => { m.barra(Ret::novo(z.x + 18., z.y + 4., z.w - 36., z.a - 8.), 4.); for i in 0..4 { m.app(i, z.x + 31. + i as f32 * 14., z.y + 14., 9.) } for i in 0..2 { let y = z.y + 27. + i as f32 * 9.; let q = (k * 1.6 - i as f32 * 0.5).clamp(0., 1.); p.cheio(Ret::novo(z.x + 27., y - 3., 5., 6.5), 1., b(q), b(q)); p.linha(z.x + 37., y, z.x + 37. + 36. * q, y, t.texto.com(q), 1.5) } }
            189 => { for i in [2usize, 0, 1] { let g = i as f32 - 1.; let frente = i == 1; let (w, h) = if frente { (42., 27.) } else { (30., 19.) }; let al = if frente { 1. } else { k }; let r = Ret::novo(z.x + z.w / 2. + g * 29. * k - w / 2., z.y + z.a / 2. - h / 2., w, h); m.janela(r, al); if frente { p.borda(Ret::novo(r.x - 2., r.y - 2., r.w + 4., r.a + 4.), 4., t.luz.com(k), t.luz.com(k), 1.6) } } }
            227 => { m.inteira(); apps(z.x + 22.); m.pilula(Ret::novo(z.dir() - 46. * k - 2., m.chao() + 1., 44. * k + 0.1, 10.), k, k) }
            228 => { m.inteira(); apps(z.x + 22.); let w = v(44., 20., k); m.pilula(Ret::novo(z.dir() - w - 3., m.chao() + 1., w, 10.), 1., 1. - k); if k > 0.5 { p.poligono(&[(z.dir() - 11., c - 2.5), (z.dir() - 11., c + 2.5), (z.dir() - 7., c)], Cor::BRANCO, Cor::BRANCO) } }
            229 => { luzinha(p, t, z, Luz::Aurora, s, k); apps(z.x + 30.) }
            253 | 269 => { m.janela(Ret::novo(z.x + 16., z.y + 16., z.w - 32., 40.), if id == 269 { 1. } else { 0. }); if k > 0.02 { let w = v(10., v(38., 62., onda(2.)), k); m.ilha(w, 10. * k, if id == 253 { 0. } else { 0.4 }, 0.); if w > 30. { for i in 0..4 { let h = 2. + 3. * (s * 7. + i as f32 * 1.7).sin().abs(); let x = z.x + z.w / 2. + w / 2. - 15. + i as f32 * 2.7; p.linha(x, z.y + 5. - h / 2., x, z.y + 5. + h / 2., CORES[2], 1.4) } } } }
            279 => { m.ilha(52., 14., 0.6, k); p.linha(z.x + z.w / 2. - 14., z.y + 10., z.x + z.w / 2. + 14., z.y + 10., b(0.9), 1.6) }
            254 => { let w = v(30., 74., k); m.ilha(w, 12., 0.3, 0.); if k > 0.4 { let x = z.x + z.w / 2.; p.simbolo_de("\u{E767}", Ret::novo(x - 34., z.y + 1., 12., 12.), 8., b(k)); p.linha(x - 18., z.y + 7., x + 28., z.y + 7., b(0.3 * k), 2.6); p.linha(x - 18., z.y + 7., x - 18. + 46. * v(0.25, 0.9, onda(1.8)), z.y + 7., b(k), 2.6) } }
            267 => { let q = suave((s % 2.6 - 0.9) / 0.6); m.ilha(v(34., 60., k), v(10., 17., k), 0.2, 0.); let (x, y) = (z.x + z.w / 2., v(z.y + 36., z.y + 9., q * k)); p.cheio(Ret::novo(x - 5., y - 6., 10., 12.), 1.5, b(1.), Cor { r: 0.8, g: 0.88, b: 1., a: 1. }); p.linha(x - 2.5, y - 1., x + 2.5, y - 1., n(0.5), 1.); m.mouse(x + 2., y + 1.) }
            266 => { m.ilha(50., 12., k, 0.); p.linha(z.x + z.w / 2. - 12., z.y + 6. + 4. * k, z.x + z.w / 2. + 12., z.y + 6. + 4. * k, b(0.8), 1.5) }
            233 => { m.inteira(); m.pilula(Ret::novo(z.x + 24. + 3. * (s * 1.7).sin(), z.y + v(20., 9., k), 58., 18.), k, 1.) }
            236 => { let r = Ret::novo(z.x + 10., z.y + 8., 54., 34.); let q = Ret::novo(z.x + 38., z.y + 17., 56., 18.); if k < 0.5 { m.pilula(q, 1., 1.); m.janela(r, 1.) } else { m.janela(r, 1.); m.pilula(q, 1., 1.) } }
            234 => { let fora = suave((s % 2.6 - 0.8) / 0.4) - suave((s % 2.6 - 2.) / 0.3); m.pilula(Ret::novo(z.x + 18., z.y + 13., 62., 20.), 1. - 0.7 * k * fora.max(0.), 1.); m.mouse(v(z.x + 50., z.dir() - 14., fora.max(0.)), v(z.y + 24., z.y + 34., fora.max(0.))) }
            235 => { let x = 22. * (s * 2.2).sin(); m.pilula(Ret::novo(z.x + 26. + x * (1. - k), z.y + 14., 52., 18.), 1., 1.); if k > 0.3 { p.simbolo_de("\u{E718}", Ret::novo(z.x + 70., z.y + 5., 14., 14.), 10., b(k)) } m.mouse(z.x + 56. + x, z.y + 22.) }
            72 => { let r = Ret::novo(z.x + 12., z.y + 8., z.w - 24., 50.); let cz = Cor { r: 0.93, g: 0.94, b: 0.95, a: 1. }; p.cheio(r, 3., cz, cz); p.cheio(Ret { a: 11., ..r }, 3., t.orbe_claro.com(k), t.orbe_escuro.com(k)); for (i, q) in [Cor { r: 0.9, g: 0.25, b: 0.2, a: k }, t.vidro.com(k), t.vidro.com(k)].into_iter().enumerate() { let o = Ret::novo(r.dir() - 13. - i as f32 * 11., r.y + 2., 9., 7.); p.cheio(o, 2., q, q); p.borda(o, 2., v_cor(n(0.35), b(0.9), k), v_cor(n(0.35), b(0.6), k), 0.8) } }
            _ => tem = false,
        }
    }); tem
}
fn v_cor(a: Cor, c: Cor, k: f32) -> Cor { Cor { r: v(a.r, c.r, k), g: v(a.g, c.g, k), b: v(a.b, c.b, k), a: v(a.a, c.a, k) } }

/// A luz de verdade em uma barra pequena no pe da telinha.
fn luzinha(p: &Pincel, t: &Tema, z: Ret, l: Luz, s: f32, k: f32) { luzinha_de(p, t, z, l, s, k, CorLuz::Capa) }
fn luzinha_de(p: &Pincel, t: &Tema, z: Ret, l: Luz, s: f32, k: f32, cor: CorLuz) {
    let a = 20f32.min(z.a * 0.5); let r = Ret::novo(z.x, z.base() - a, z.w, a); p.cheio(r, 0., n(0.35), n(0.5)); p.cheio(r, 0., t.vidro.com(0.45), t.vidro.com(0.35)); p.linha(r.x, r.y, r.dir(), r.y, b(0.7), 1.); if l == Luz::Nada || k < 0.02 { return; }
    let e = 2.; let (w, h) = ((r.w * e) as usize, (r.a * e) as usize); let mut px = vec![0u8; w * h * 4]; let apps: Vec<f32> = (0..5).map(|i| (30. + i as f32 * 13.) * e).collect();
    luz::pintar(&mut px, w, h, &[luz::Chao { x0: 0., x1: w as f32, alt: h as f32 }], 0., &apps, 1., &luz::Quadro { luz: l, som: &luz::Som::exemplo(s + 0.12), forca: 85, cores: luz::cores(cor, Some(CORES[4]), t) }, (0, w)); if let Some(i) = p.bitmap(&px, w as u32, h as u32) { p.imagem(&i, r, k) }
}

/// Escolhas que aparecem em cartoes com amostra.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Que { Clica(AoClicar), Abre(AoAbrir), Altura(u32), Encaixe(Encaixe), Chega(Chegada), Luz(Luz), /// O que o criador pinta, o enfeite da barra, a distancia da miniatura, a cor da luz e o tamanho do player.
    Parte(u8), Enfeite(crate::tema::Cena), Vao(u8), CorLuz(CorLuz), Tamanho(u8) }
/// `vivo` = o mouse esta em cima e `s` corre; parada, mostra um instante que explica bem.
pub fn escolha(p: &Pincel, q: Que, vivo: bool, s: f32, z: Ret, t: &Tema) {
    tela(p, z, || { let m = Mesa { p, t, z }; let cx = z.x + z.w / 2.; match q {
        Que::Clica(tipo) => {
            let c = if vivo { s % 1.5 } else { 0.42 }; let k = suave((c - 0.2) / 0.1) - suave((c - 0.36) / 0.12); let solto = (c > 0.36).then_some(c - 0.36); let y = z.base() - 22.; let r = Ret::novo(cx - 27., y - 17., 54., 36.);
            m.barra(Ret::novo(z.x, y - 18., z.w, 40.), 0.); p.cheio(r, 4., b(0.35), b(0.12)); p.borda(r, 4., b(0.7), b(0.35), 1.); if let Some(q) = solto { crate::barra::efeito(p, tipo, cx, y, q, t.luz) } crate::barra::toque(p, cx + 6., tipo, r, 4., solto, k.max(0.), t.luz, t); m.app(1, cx, y, 24. * crate::barra::escala_toque(tipo, solto, k.max(0.))); if vivo { m.mouse(cx + 5., y + 2.) }
        }
        Que::Abre(tipo) => {
            let c = if vivo { s % 1.9 - 0.2 } else { 0.2 }; let c = c.max(0.); let y = z.base() - 11.; m.barra(Ret::novo(z.x, y - 11., z.w, 22.), 0.); let anda = c > 0. && c < 1.3; let (mut dy, mut g, mut gira) = (0., 1., 0.);
            if anda { match tipo { AoAbrir::Mac => { let u = (c / 0.65).fract(); dy = 20. * 4. * u * (1. - u) } AoAbrir::Win11 if c < 0.4 => g = 1. - 0.28 * (PI * c / 0.4).sin(), AoAbrir::Tudo | AoAbrir::Pulo => dy = (c * PI / 0.4).sin().abs() * 18. * (1. - c / 1.2).max(0.), AoAbrir::Giro => gira = TAU * suave(c / 0.7), _ => {} } if matches!(tipo, AoAbrir::Tudo | AoAbrir::Zoom) { g = 1. + 0.45 * (PI * (c / 0.6).min(1.)).sin() }
                if tipo == AoAbrir::Win7 { let q = 1. - c / 1.3; p.dentro(Ret::novo(cx - 24., y - 10., 48., 20.), 3., || { p.cheio(Ret::novo(cx - 24., y - 10., 48., 20.), 3., b(0.4 * q), b(0.15 * q)); p.halo(cx - 24. + 60. * (c / 0.9).min(1.), y + 8., 26., 20., t.luz, q) }) } }
            p.girado(gira, cx, y - dy, || m.app(2, cx, y - dy, 16. * g)); let q = suave((c - 0.9) / 0.35); if vivo && q > 0. { let (w, h) = (z.w * 0.5 * q, z.a * 0.45 * q); m.janela(Ret::novo(cx - w / 2., z.y + 4. + z.a * 0.45 - h, w, h), q) }
        }
        Que::Altura(h) => { let h = h as f32 * 0.5; let r = Ret::novo(z.x, z.base() - h, z.w, h); m.janela(Ret::novo(z.x + 26., z.y + 8., z.w - 52., r.y - z.y - 14.), 1.); m.barra(r, 0.); p.disco(z.x + h * 0.6, r.y + h / 2., h * 0.38, h * 0.38, t.orbe_claro, t.orbe_escuro); for i in 0..4 { m.app(i, z.x + h * 1.6 + i as f32 * h * 0.95, r.y + h / 2., h * 0.62 * if vivo && i == (s / 0.4) as usize % 4 { 1.15 } else { 1. }) } }
        Que::Encaixe(e) => {
            // vai e volta entre a janela solta e a maximizada
            let k = if vivo { let c = s % 2.4; suave((c - 0.3) / 0.35) - suave((c - 1.9) / 0.35) } else { 1. }; let (h, f) = (12., 4.); let e = if e == Encaixe::Cheia { Encaixe::Folga } else { e }; let (lado, fim) = match e { Encaixe::Moldura => (f, z.base() - h - 2. * f), Encaixe::Colada => (0., z.base() - h - f), Encaixe::Baixo => (0., z.base()), _ => (0., z.base() - h - 2. * f) };
            let topo = if e == Encaixe::Moldura { f } else { 0. }; let r = Ret::novo(v(z.x + 30., z.x + lado, k), v(z.y + 10., z.y + topo, k), v(z.w - 60., z.w - 2. * lado, k), v(24., fim - z.y - topo, k)); m.janela(r, 1.); m.barra(Ret::novo(z.x + f, z.base() - h - f, z.w - 2. * f, h), 5.); for i in 0..4 { m.app(i, z.x + 16. + i as f32 * 12., z.base() - h / 2. - f, 8.) }
        }
        Que::Chega(e) => {
            let c = if vivo { ((s % 1.6 - 0.15) / 0.45).clamp(0., 1.) } else { 0.62 }; let q = suave(c); let y = z.y + z.a / 2.; for i in [0usize, 2, 1] { let g = i as f32 - 1.; let (w, h) = if i == 1 { (40., 27.) } else { (28., 19.) }; let x = cx + g * 30.; let ret = |x: f32, y: f32, k: f32| Ret::novo(x - w * k / 2., y - h * k / 2., w * k, h * k);
                match e { Chegada::Crescer => m.janela(ret(cx + g * 30. * q, y, 0.3 + 0.7 * q), q), Chegada::Voar => m.janela(ret(v([z.x + 14., z.dir() - 20., z.dir() - 16.][i], x, q), v([z.y + 12., z.y + 14., z.base() - 10.][i], y, q), v(1.5, 1., q)), 1.), Chegada::Girar => p.girado((1. - q) * 1.4, cx, y, || m.janela(ret(cx + g * 30. * q, y, 0.4 + 0.6 * q), q)), Chegada::Surgir => m.janela(ret(x, y, 1.), q), Chegada::Nada => m.janela(ret(x, y, 1.), if c > 0. { 1. } else { 0. }) } }
        }
        Que::Parte(q) => {
            // a barra apagada, com so a parte escolhida acesa
            let y = z.base() - 21.; let r = Ret::novo(z.x, y - 13., z.w, 26.); m.barra(r, 0.); let pisca = if vivo { 0.75 + 0.25 * (s * 5.).sin() } else { 1. }; let o = z.x + 17.; let apagado = |a: Cor| Cor { r: 0.62, g: 0.66, b: 0.7, a: a.a }; let (c1, c2) = (if q == 2 { t.orbe_claro.com(1.) } else { apagado(t.orbe_claro) }, if q == 3 { t.orbe_escuro.com(1.) } else { apagado(t.orbe_escuro).com(0.8) }); p.disco(o, y, 10., 10., c1, c2); p.elipse(o, y, 10., 10., b(0.7), 1.);
            for i in 0..2 { let g = Ret::novo(z.x + 34. + i as f32 * 16., y - 6., 12., 12.); p.cheio(g, 3., b(0.75), b(0.45)) } p.texto("12:00", Ret::novo(z.dir() - 32., y - 8., 30., 16.), if q == 4 { 11.5 } else { 9.5 }, q == 4, true, if q == 4 { t.texto.com(1.) } else { t.texto.com(0.45) });
            let aro = |r: Ret| { p.borda(r, 4., n(0.55 * pisca), n(0.55 * pisca), 3.); p.borda(r, 4., b(pisca), b(pisca), 1.6) };
            match q { 0 => aro(Ret::novo(r.x + 2., r.y + 1., r.w - 4., r.a - 3.)), 1 => { p.halo(z.x + 40., y + 9., 20., 16., t.luz, pisca); m.mouse(z.x + 40., y - 2.) } 2 => aro(Ret::novo(o - 12., y - 12., 24., 12.)), 3 => aro(Ret::novo(o - 12., y, 24., 12.)), _ => aro(Ret::novo(z.dir() - 33., y - 9., 32., 18.)) }
        }
        Que::Enfeite(e) => {
            let r = Ret::novo(z.x, z.base() - 30., z.w, 30.); m.barra(r, 0.); let s = if vivo { s } else { 0.8 }; p.dentro(r, 0., || match e {
                crate::tema::Cena::Nenhuma => {} crate::tema::Cena::Bolhas => for i in 0..7 { let f = i as f32; let k = (s * (0.22 + 0.05 * (f * 1.7).sin()) + f * 0.31).fract(); let (x, d) = (r.x + r.w * (f * 0.618).fract() + 3. * (s * 1.4 + f).sin(), 2.5 + (f * 1.3) % 3.5); let y = r.base() - k * (r.a + 6.); p.bola(x, y, d, d, 0., b(0.4), b(0.1)); p.elipse(x, y, d, d, b(0.85), 0.9) },
                crate::tema::Cena::Grama => for i in 0..(r.w / 3.) as usize { let x = r.x + i as f32 * 3. + 1.; let h = 8. + 5. * (i as f32 * 2.3).sin().abs(); let d = 2.5 * (s * 1.6 + x * 0.06).sin(); p.poligono(&[(x - 1.4, r.base()), (x + d, r.base() - h), (x + 1.4, r.base())], Cor { r: 0.6, g: 0.92, b: 0.3, a: 1. }, Cor { r: 0.12, g: 0.5, b: 0.14, a: 1. }) },
                crate::tema::Cena::Aurora => for (i, c) in [CORES[2], CORES[1], CORES[4]].into_iter().enumerate() { let f = i as f32; p.halo(r.x + r.w * (0.2 + 0.3 * f + 0.12 * (s * 0.8 + f * 2.).sin()), r.base() - 8., r.w * 0.3, 18., c, 0.75) },
            })
        }
        Que::Vao(q) => { let y = z.base() - 10.; m.barra(Ret::novo(z.x, y - 10., z.w, 20.), 0.); for i in 0..4 { m.app(i, cx - 30. + i as f32 * 20., y, 13.) } let k = if vivo { suave((s % 2. - 0.1) / 0.25) } else { 1. }; let d = [2., 7., 13.][q.min(2) as usize]; let r = Ret::novo(cx - 32., y - 10. - d - 28., 44., 28.); m.janela(r, k); if vivo { m.mouse(cx - 11., y) } }
        Que::CorLuz(c) => { luzinha_de(p, t, z, Luz::Barras, if vivo { s } else { 0.05 }, 1., c); for i in 0..5 { m.app(i, z.x + 30. + i as f32 * 13., z.base() - 10., 9.) } }
        Que::Tamanho(q) => { m.inteira(); let g = [0.7, 1., 1.35][q.min(2) as usize] * if vivo { 1. + 0.04 * (s * 4.).sin() } else { 1. }; let (w, h) = (62. * g, 22. * g); m.pilula(Ret::novo(cx - w / 2., z.y + (z.a - 12. - h) / 2., w, h), 1., 1.) }
        Que::Luz(l) => { luzinha(p, t, z, l, if vivo { s } else { 0.05 }, 1.); for i in 0..5 { m.app(i, z.x + 30. + i as f32 * 13., z.base() - 10., 9.) } }
    } })
}

#[cfg(test)]
mod testes {
    use super::*;
    /// Toda chave de toda pagina tem nome, explicacao e cena, e os textos cabem no cartao.
    #[test] fn cada_chave_se_explica() {
        let p = Pincel::novo(200, 100, 1.).unwrap(); let t = &Tema::todos()[0]; let ids = [a::SONS, a::LIGA7, a::VIDRO7, a::VIVO, a::ESCONDE, a::SO_TECLA, a::NO_DESKTOP, a::RENTE, a::BANDEJA, a::LUZ_TUDO, a::ATUALIZA, a::COM_WINDOWS, a::GRUPOS_MAC, a::AVISOS, a::MANDOS, 5, 6, 9, 14, 17, 72, 182, 187, 188, 189, 227, 228, 229, 231, 232, 233, 234, 235, 236, 251, 253, 254, 266, 267, 269, 279, 281, 282, 283];
        for en in [false, true] { let confere = || for id in ids { let (s, d) = textos(id); assert!(p.largura_de(d, 12.) < a::TEXTO && p.largura_de(pede(id), 12.) < a::TEXTO && p.largura(s) < a::TEXTO, "nao cabe {id}") }; if en { crate::idioma::testes::em_ingles(confere) } else { confere() } }
        for id in ids { let (s, d) = textos(id); assert!(!s.is_empty() && !d.is_empty(), "{id}"); for d in [d, pede(id)] { assert!(p.largura_de(d, 12.) < a::TEXTO, "{id} {d}") } assert!(p.largura(s) < a::TEXTO, "{id} {s}"); p.comecar(); for k in [0., 0.5, 1.] { assert!(cena(&p, id, k, 1.3, Ret::novo(4., 4., 104., 48.), t), "sem cena {id}") } p.terminar() }
    }
}
