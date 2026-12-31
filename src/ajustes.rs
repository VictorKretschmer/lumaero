//! Janela so de personalizacao. Tudo o que muda aqui aparece na barra na hora.
use crate::{campo::Campo, flutuante::{self, Forma}, desenho::{Pincel, Ret}, estilo, guardadas::{self, Guardada}, icones::{self, Icone}, originais, tema::{Aero, Cena, AoAbrir, AoClicar, AoMinimizar, Chegada, Config, Formato, Cor, Encaixe, Estilo, Movimento, Tema}, plantas::MenuIni, titulos::{self, Botao}, vidro::Vidro, win};
use crate::{amostra::{self, Que}, idioma::{self, Idioma}, tema::{CorLuz, Luz}};
use crate::modelo::{sistema, App, Modelo};
use std::{cell::RefCell, collections::HashMap, time::Instant};
use windows::{
    core::w,
    Win32::{Foundation::*, Graphics::{Direct2D::ID2D1Bitmap, Gdi::*}, System::LibraryLoader::GetModuleHandleW, UI::{Controls::WM_MOUSELEAVE, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}},
};

const W: f32 = 900.;
const A: f32 = 620.;
const TOPO: f32 = 38.;
const LADO: f32 = 200.;
const X: f32 = LADO + 16.;
const PAGINAS: [(&str, &str); 15] = [("Temas", "\u{E790}"), ("Vidro", "\u{EB42}"), ("Clicar e abrir", "\u{E7C9}"), ("Minimizar e voltar", "\u{E921}"), ("Ícone do Iniciar", "\u{E8B9}"), ("Barra", "\u{E90E}"), ("Menu Iniciar", "\u{E8FC}"), ("Alt+Tab", "\u{E7C4}"), ("Música e sons", "\u{E8D6}"), ("Player solto", "\u{E93C}"), ("Ilha", "\u{E75A}"), ("Janelas (experimental)", "\u{E8A7}"), ("Minhas configurações", "\u{E74E}"), ("Sobre", "\u{E946}"), ("Criar um tema", "\u{E771}")];
/// Ordem em que as paginas aparecem na lista.
const ORDEM: [usize; 15] = [0, 14, 1, 5, 4, 6, 7, 2, 3, 11, 8, 9, 10, 12, 13];
/// Um respiro na lista antes destas posicoes: visual, barra e menus, movimento, musica e o programa.
const GRUPOS: [usize; 4] = [3, 7, 10, 13];
/// Outras palavras que levam a cada pagina.
const PALAVRAS: [&str; 15] = ["cor cores aparencia visual skin escuro claro color appearance", "transparente opaco blur vidro glass aero", "efeito animacao clique effect", "efeito animacao genio janela effect", "logo botao maca apple bandeira imagem foto logo picture", "taskbar dock tamanho altura zoom ocultar sumir relogio bandeja lupa hide size", "start launchpad pastas programas apps busca folders", "trocar alternar janela switch", "spotify volume luz led barulho light sound", "widget flutuante mini floating", "dynamic island notch capsula timer", "titulo botoes fechar maximizar buttons", "perfil preset predefinicao backup salvar restaurar resetar padrao save reset", "lingua ingles english portugues atualizar versao desligar iniciar inicializar licenca language update start", "editor pintar proprio novo editor own"];
pub const CRIAR: usize = 14;
/// Primeira pagina das boas-vindas: a mesma janela, com cinco passos no lugar das paginas.
pub const SETUP: usize = 20;
const PASSOS: [(&str, &str); 5] = [("Boas-vindas", "\u{E76E}"), ("Tudo que ele muda", "\u{E8FD}"), ("Visual", "\u{E790}"), ("Do seu jeito", "\u{E713}"), ("Pronto", "\u{E73E}")];
const ULTIMO: usize = SETUP + 4;
/// Visuais oferecidos a quem chega, em tres colunas.
pub const PRIMEIROS: [(&str, [&str; 3]); 3] = [("Clássicos", ["Windows XP", "Windows 7 Raiz", "Windows 10"]), ("Revitalizados", [crate::tema::PADRAO, "Windows 10 Revitalizado", "Windows 11 Revitalizado Noite"]), ("Outros estilos", ["Mac Claro", "Liquid Glass", "Neon Roxo"])];
/// O que passa na tela da primeira pagina.
const DESFILE: [&str; 6] = [crate::tema::PADRAO, "Mac Claro", "Windows XP", "Windows 11 Revitalizado Noite", "Liquid Glass", "Neon Roxo"];
const VITRINE: [(&str, &str); 9] = [("Barra de tarefas", "Antigas, revitalizadas e novas"), ("Menu Iniciar", "Do Windows 95 ao do Mac"), ("Alt+Tab", "Roleta, leque, capas em 3D e mais"), ("Janelas animadas", "Ao abrir, minimizar e voltar"), ("Player de música", "Na barra ou solto na tela"), ("Luz da música", "A barra acende no ritmo do som"), ("Ilha", "Música, volume e avisos no topo"), ("Miniaturas", "Pause e pule a música por elas"), ("Seu próprio tema", "Crie, salve e mande a um amigo")];
const DICAS: [(&str, &str, &str); 4] = [("\u{E790}", "Botão direito na barra", "Abre o Personalizar, com todas as opções."), ("\u{E7E8}", "Ctrl+Alt+B", "Desliga e liga o Lumaero a qualquer momento."), ("\u{E8FC}", "Ícone do Iniciar", "Os originais só são baixados se você pedir."), ("\u{E74D}", "Quer remover?", "Use Aplicativos instalados, no Windows.")];
fn nome_da(n: usize) -> (&'static str, &'static str) { if n >= SETUP { PASSOS[(n - SETUP).min(4)] } else { PAGINAS[n.min(14)] } }
fn quantas(n: usize) -> usize { if n >= SETUP { PASSOS.len() } else { PAGINAS.len() } }
/// Lugar da pagina na lista, e a pagina de cada lugar.
fn pos(n: usize) -> usize { if n >= SETUP { n - SETUP } else { ORDEM.iter().position(|p| *p == n).unwrap_or(0) } }
fn da_pos(n: usize, i: usize) -> usize { if n >= SETUP { SETUP + i } else { ORDEM[i] } }
fn titulo_da(n: usize) -> &'static str { if n >= SETUP { "Bem-vindo ao Lumaero" } else { "Personalizar o Lumaero" } }
/// Sons, lingua, boas-vindas.
pub const SONS: usize = 1597;
pub const SONS_FORCA: usize = 1598;
pub const OUVIR: usize = 1599;
pub const IDIOMA: usize = 1600;
pub const IDIOMA_FIM: usize = 1602;
const VOLTA: usize = 1610;
const VAI: usize = 1611;
pub const SETUP_FIM: usize = 1612;
pub const SETUP_MAIS: usize = 1613;
pub const MOSTRAR_SETUP: usize = 1615;
/// Criador de temas.
pub const SALVA_TEMA: usize = 1620;
pub const EXPORTA: usize = 1621;
pub const IMPORTA: usize = 1622;
const PARTIR: usize = 1623;
const OBRA_ESTILO: usize = 1630;
const OBRA_PARTE: usize = 1650;
const OBRA_CENA: usize = 1660;
const OBRA_H: usize = 1670;
const OBRA_BRILHO: usize = 1674;
pub const APAGA_TEMA: usize = 1700;
const EDITA_TEMA: usize = 1800;
/// O icone do canto da barra de cima do Mac: um por numero, a imagem da pessoa e o do tema.
pub const CIMA: usize = 1900;
pub const CIMA_MEU: usize = 1950;
pub const CIMA_TEMA: usize = 1951;
pub const DESFAZER: usize = 1960;
/// Titulo de um resultado da busca: leva para a pagina dele.
const IR: usize = 1970;
const PARTES: [&str; 5] = ["Vidro", "Luz do mouse", "Iniciar, em cima", "Iniciar, embaixo", "Letras"];
const CENAS: [(Cena, &str); 4] = [(Cena::Nenhuma, "Nenhum"), (Cena::Bolhas, "Bolhas"), (Cena::Grama, "Grama"), (Cena::Aurora, "Aurora")];

/// O tema que a pessoa esta criando. `tons` guarda matiz e saturacao, que se perderiam numa cor cinza ou preta.
#[derive(Clone)]
pub struct Obra { pub tema: Tema, parte: usize, tons: [Aero; 5], /// Nome com que ja foi salvo.
    pub salvo: Option<String> }
impl Obra {
    fn nova(t: &Tema, nome: String, salvo: Option<String>) -> Obra { Obra { tons: [t.vidro, t.luz, t.orbe_claro, t.orbe_escuro, t.texto].map(Aero::de), tema: Tema { nome, fiel: false, aero: None, ..t.clone() }, parte: 0, salvo } }
    fn tom(&self) -> Aero { self.tons[self.parte] }
    fn mexer(&mut self, id: usize, v: f32) {
        let t = &mut self.tema; if id == OBRA_BRILHO { t.brilho = v; return; } if id == OBRA_H + 3 { t.vidro.a = v; return; } let q = &mut self.tons[self.parte]; match id - OBRA_H { 0 => q.h = v, 1 => q.s = v, _ => q.v = v }
        let c = q.cor(); let alvo = match self.parte { 0 => &mut t.vidro, 1 => &mut t.luz, 2 => &mut t.orbe_claro, 3 => &mut t.orbe_escuro, _ => &mut t.texto }; *alvo = c.com(alvo.a)
    }
}
/// Pagina das configuracoes guardadas e os numeros dela (usar, renomear, apagar e atualizar somam o numero da guardada).
pub const GUARDADAS: usize = 12;
pub const SOLTO: usize = 9;
pub const ILHA: usize = 10;
pub const PAGINA_ILHA: usize = 1541;
pub const PAGINA_SOLTO: usize = 1542;
pub const PAGINA_CRIAR: usize = 1543;
/// Cartao de uma chave: altura, cena e o espaco do texto.
const CARTAO: f32 = 60.;
const CENA: f32 = 104.;
pub const TEXTO: f32 = 400.;
pub const USAR: usize = 1000;
pub const RENOMEAR: usize = 1100;
pub const APAGAR: usize = 1200;
pub const ATUALIZAR: usize = 1300;
pub const GUARDAR: usize = 1400;
pub const VOLTAR: usize = 1401;
pub const DESISTIR: usize = 1402;
pub const PAGINA: usize = 1403;
const NOME: usize = 1404;
pub const BORRAO: usize = 1;
pub const TRANSPARENCIA: usize = 2;
/// Cor do vidro do 7: as 16 prontas, a transparencia e as reguas.
pub const COR7: usize = 1500;
pub const VIDRO7: usize = 1520;
pub const FORCA7: usize = 1521;
pub const MATIZ: usize = 1522;
pub const SATURA: usize = 1523;
pub const BRILHO: usize = 1524;
pub const LIGA7: usize = 1525;
pub const VIVO: usize = 1530;
/// Barra que se esconde; luz da musica: estilos, cores e forca.
pub const ESCONDE: usize = 1540;
pub const LUZ: usize = 1550;
pub const LUZ_FIM: usize = 1557;
pub const COR_LUZ: usize = 1560;
pub const COR_LUZ_FIM: usize = 1562;
pub const FORCA_LUZ: usize = 1570;
/// Barra: continuar na area de trabalho, rente a borda, forca do zoom, distancia da miniatura, todos os icones; luz com qualquer som.
pub const NO_DESKTOP: usize = 1580;
pub const SO_TECLA: usize = 1616;
pub const RENTE: usize = 1581;
pub const ZOOM: usize = 1582;
pub const VAO: usize = 1583;
pub const VAO_FIM: usize = 1585;
pub const BANDEJA: usize = 1586;
pub const LUZ_TUDO: usize = 1587;
/// Sobre: registro de erros, atualizar sozinho, procurar agora e reiniciar na versao nova.
pub const REGISTRO: usize = 1588;
pub const ATUALIZA: usize = 1589;
pub const PROCURAR: usize = 1590;
pub const ENTRAR: usize = 1591;
pub const LICENCAS: usize = 1592;
pub const COM_WINDOWS: usize = 1593;
pub const GRUPOS_MAC: usize = 1594;
pub const AVISOS: usize = 1595;
pub const MANDOS: usize = 1596;

/// O que a janela precisa saber para se desenhar.
#[derive(Clone)]
pub struct Dados { pub cfg: Config, pub tema: Tema, pub temas: Vec<Tema>, pub icone: Icone, pub guardadas: Vec<Guardada>, /// Ha ajustes soltos para trazer de volta; qual guardada esta mudando de nome.
    pub antes: bool, pub renomeia: Option<u32>, /// Tema sendo criado e os nomes dos temas da pessoa.
    pub obra: Option<Obra>, pub dela: Vec<String> }

#[derive(PartialEq, Debug)]
enum Tipo { Titulo, Texto, Opcao(bool), Tema(usize, bool), Icone(Icone, bool), Menu(MenuIni, bool), /// Ligada, e se faz efeito agora.
    Chave(bool, bool), Amostra(Que, bool), Barra(u8), /// Uma das cores prontas; regua colorida: cor de cada ponta e do meio.
    Vidro7(Cor, bool), Faixa(u8, Vec<Cor>), Nome, Obra, /// Boas-vindas: a cena de abertura, o titulo do passo, uma funcao em movimento e uma dica.
    Palco, Cabeca(&'static str), Vitrine(u8, &'static str), Dica(&'static str, &'static str), Guardada(usize, bool), /// Cartoes com uma amostra que se mexe quando o mouse chega.
    Move(Movimento, bool, bool), Mini(AoMinimizar, bool), Troca(Formato, bool), Solto(Forma, bool), /// O tema do criador com outro formato de barra.
    Feitio(Estilo, bool) }
#[derive(Debug)]
struct Peca { r: Ret, id: usize, texto: String, tipo: Tipo }

/// Monta uma pagina de cima para baixo. `larg` mede o texto.
fn pagina(n: usize, d: &Dados, larg: &dyn Fn(&str) -> f32) -> Vec<Peca> {
    let mut v: Vec<Peca> = vec![]; let mut y = TOPO + 14.; let bx = if n >= SETUP { 28. } else { X }; let util = if n >= SETUP { W - 56. } else { W - bx - 22. }; let c = &d.cfg; let est = d.tema.estilo;
    let texto = |v: &mut Vec<Peca>, y: &mut f32, s: &str, tipo: Tipo| { let a = if tipo == Tipo::Titulo { 24. } else { 20. }; v.push(Peca { r: Ret::novo(bx, *y, util, a), id: 0, texto: s.into(), tipo }); *y += a + 4. };
    let opcoes = |v: &mut Vec<Peca>, y: &mut f32, l: Vec<(usize, String, bool)>| { let mut x = bx; for (id, s, m) in l { let w = (larg(&s) + 36.).min(util); if x + w > bx + util { x = bx; *y += 40. } v.push(Peca { r: Ret::novo(x, *y, w, 34.), id, texto: s, tipo: Tipo::Opcao(m) }); x += w + 8. } *y += 48. };
    let grade = |v: &mut Vec<Peca>, y: &mut f32, col: usize, a: f32, l: Vec<(usize, String, Tipo)>| { let w = (util - (col as f32 - 1.) * 8.) / col as f32; let n = l.len(); for (i, (id, s, t)) in l.into_iter().enumerate() { v.push(Peca { r: Ret::novo(bx + (i % col) as f32 * (w + 8.), *y + (i / col) as f32 * (a + 8.), w, a), id, texto: s, tipo: t }) } *y += n.div_ceil(col) as f32 * (a + 8.) + 8. };
    let chave = |v: &mut Vec<Peca>, y: &mut f32, id: usize, m: bool| { let vale = match id { 228 => c.player(est), 254 | 266 | 267 | 279 => c.com_ilha(est), 234..=236 => c.flutua, NO_DESKTOP => c.esconder, SO_TECLA => c.esconder && c.inicio, RENTE => est.redondo(), LUZ_TUDO => c.acende(est) != Luz::Nada, 188 | 232 | 281 => c.inicio, _ => true }; v.push(Peca { r: Ret::novo(bx, *y, util, CARTAO), id, texto: amostra::textos(id).0.into(), tipo: Tipo::Chave(m, vale) }); *y += CARTAO + 7. };
    let amostras = |v: &mut Vec<Peca>, y: &mut f32, col: usize, l: Vec<(usize, String, Que, bool)>| grade(v, y, col, 100., l.into_iter().map(|(i, s, q, m)| (i, s, Tipo::Amostra(q, m))).collect());
    let regua = |v: &mut Vec<Peca>, y: &mut f32, id: usize, q: u8| { v.push(Peca { r: Ret::novo(bx, *y, util, 34.), id, texto: format!("{q}%"), tipo: Tipo::Barra(q) }); *y += 46. };
    let minim = |base: usize, atual: Option<AoMinimizar>| AoMinimizar::TODOS.iter().enumerate().map(|(i, (a, s))| (base + i, s.to_string(), Tipo::Mini(a.no(est), atual == Some(*a)))).collect::<Vec<_>>();
    // reguas coloridas, com o nome ao lado
    let faixa = |v: &mut Vec<Peca>, y: &mut f32, id: usize, s: &str, n: f32, l: Vec<Cor>| { v.push(Peca { r: Ret::novo(bx + 10., *y, 150., 32.), id: 0, texto: s.into(), tipo: Tipo::Texto }); let n = (n * 100.).round() as u8; v.push(Peca { r: Ret::novo(bx + 160., *y, util - 160., 32.), id, texto: format!("{n}%"), tipo: Tipo::Faixa(n, l) }); *y += 36. };
    let cabeca = |v: &mut Vec<Peca>, y: &mut f32, s: &str, q: &'static str| { v.push(Peca { r: Ret::novo(bx, *y - 4., util, 56.), id: 0, texto: s.into(), tipo: Tipo::Cabeca(q) }); *y += 60. };
    // botoes do rodape das boas-vindas
    let rodape = |v: &mut Vec<Peca>, l: Vec<(usize, &str, bool)>| { let mut x = bx + util; for (id, s, m) in l { let w = larg(s) + 34.; x -= w; v.push(Peca { r: Ret::novo(x, A - 42., w, 28.), id, texto: s.into(), tipo: Tipo::Opcao(m) }); x -= 8. } };
    match n {
        SETUP => {
            v.push(Peca { r: Ret::novo(1., TOPO, W - 2., A - TOPO - 56.), id: 0, texto: String::new(), tipo: Tipo::Palco });
            let mut x = 170.; for (i, (k, s)) in Idioma::TODOS.iter().enumerate() { let w = larg(s) + 26.; v.push(Peca { r: Ret::novo(x, A - 42., w, 28.), id: IDIOMA + i, texto: s.to_string(), tipo: Tipo::Opcao(c.idioma == *k) }); x += w + 6. }
            rodape(&mut v, vec![(VAI, "Começar", true), (SETUP_FIM, "Pular", false)])
        }
        21 => {
            cabeca(&mut v, &mut y, "Tudo que ele muda", "O Windows inteiro, peça por peça. Use tudo ou só o que gostar.");
            grade(&mut v, &mut y, 3, 145., VITRINE.iter().enumerate().map(|(i, (s, q))| (0, s.to_string(), Tipo::Vitrine(i as u8, q))).collect());
            rodape(&mut v, vec![(VAI, "Continuar", true), (VOLTA, "Voltar", false)])
        }
        22 => {
            cabeca(&mut v, &mut y, "Escolha um visual", "Clique e ele aparece na sua barra na hora. São 24 temas, e você pode criar o seu.");
            let w = (util - 24.) / 3.; for (k, (s, l)) in PRIMEIROS.iter().enumerate() { let x = bx + k as f32 * (w + 12.); v.push(Peca { r: Ret::novo(x, y, w, 24.), id: 0, texto: s.to_string(), tipo: Tipo::Titulo }); for (j, q) in l.iter().enumerate() { if let Some(i) = d.temas.iter().position(|t| t.nome == *q) { v.push(Peca { r: Ret::novo(x, y + 30. + j as f32 * 143., w, 136.), id: 300 + i, texto: q.to_string(), tipo: Tipo::Tema(i, *q == c.tema) }) } } }
            rodape(&mut v, vec![(VAI, "Continuar", true), (VOLTA, "Voltar", false)])
        }
        23 => {
            cabeca(&mut v, &mut y, "Do seu jeito", "Ligue só o que você quiser. Tudo pode ser mudado depois."); for (id, m) in [(9, c.substituir), (14, c.inicio), (189, c.troca), (COM_WINDOWS, c.com_windows), (ATUALIZA, c.atualiza), (ESCONDE, c.esconder), (SONS, c.sons)] { chave(&mut v, &mut y, id, m); y -= 3. }
            rodape(&mut v, vec![(VAI, "Continuar", true), (VOLTA, "Voltar", false)])
        }
        ULTIMO => {
            cabeca(&mut v, &mut y, "Tudo pronto!", "Seu Windows já está de cara nova."); if let Some(i) = d.temas.iter().position(|t| t.nome == c.tema) { grade(&mut v, &mut y, 1, 296., vec![(0, d.temas[i].nome.clone(), Tipo::Tema(i, false))]) }
            grade(&mut v, &mut y, 2, 58., DICAS.iter().map(|(ic, s, q)| (0, s.to_string(), Tipo::Dica(ic, q))).collect());
            rodape(&mut v, vec![(SETUP_FIM, "Começar a usar", true), (SETUP_MAIS, "Personalizar mais", false), (VOLTA, "Voltar", false)])
        }
        CRIAR => {
            let Some(o) = &d.obra else { return v }; let t = &o.tema; let q = o.tom(); let cheia = |a: Aero| a.cor().com(1.);
            v.push(Peca { r: Ret::novo(bx, y, util, 150.), id: 0, texto: String::new(), tipo: Tipo::Obra }); y += 160.; v.push(Peca { r: Ret::novo(bx, y, util - 148., 32.), id: NOME, texto: String::new(), tipo: Tipo::Nome }); v.push(Peca { r: Ret::novo(bx + util - 140., y, 140., 32.), id: SALVA_TEMA, texto: "Salvar e usar".into(), tipo: Tipo::Opcao(true) }); y += 44.;
            texto(&mut v, &mut y, "O que pintar", Tipo::Titulo); amostras(&mut v, &mut y, 5, PARTES.iter().enumerate().map(|(i, s)| (OBRA_PARTE + i, s.to_string(), Que::Parte(i as u8), o.parte == i)).collect());
            faixa(&mut v, &mut y, OBRA_H, "Matiz", q.h, (0..=6).map(|i| cheia(Aero { h: i as f32 / 6., s: 1., v: 1., ..q })).collect()); faixa(&mut v, &mut y, OBRA_H + 1, "Saturação", q.s, vec![cheia(Aero { s: 0., ..q }), cheia(Aero { s: 1., ..q })]); faixa(&mut v, &mut y, OBRA_H + 2, "Brilho", q.v, vec![Cor::PRETO, cheia(Aero { v: 1., ..q })]);
            if o.parte == 0 { faixa(&mut v, &mut y, OBRA_H + 3, "Força da cor", t.vidro.a, vec![cheia(q).com(0.05), cheia(q)]); faixa(&mut v, &mut y, OBRA_BRILHO, "Reflexo", t.brilho, vec![Cor::BRANCO.com(0.05), Cor::BRANCO]) } y += 8.;
            texto(&mut v, &mut y, "Formato da barra", Tipo::Titulo); grade(&mut v, &mut y, 4, 104., Estilo::TODOS.iter().enumerate().map(|(i, (e, s))| (OBRA_ESTILO + i, s.to_string(), Tipo::Feitio(*e, t.estilo == *e))).collect());
            texto(&mut v, &mut y, "Enfeite que se mexe", Tipo::Titulo); amostras(&mut v, &mut y, 4, CENAS.iter().enumerate().map(|(i, (e, s))| (OBRA_CENA + i, s.to_string(), Que::Enfeite(*e), t.cena == *e)).collect());
            texto(&mut v, &mut y, "Compartilhar", Tipo::Titulo); texto(&mut v, &mut y, "O tema vira um arquivo pequeno. Quem receber abre ele por aqui.", Tipo::Texto); opcoes(&mut v, &mut y, vec![(EXPORTA, "Salvar em um arquivo...".into(), false), (IMPORTA, "Abrir um tema que recebi...".into(), false), (PARTIR, "Recomeçar pelo tema em uso".into(), false)]);
            if !d.dela.is_empty() { texto(&mut v, &mut y, "Meus temas", Tipo::Titulo); for (i, s) in d.dela.iter().enumerate().take(99) { v.push(Peca { r: Ret::novo(bx, y, util - 128., 28.), id: EDITA_TEMA + i, texto: s.clone(), tipo: Tipo::Opcao(*s == c.tema) }); v.push(Peca { r: Ret::novo(bx + util - 120., y, 120., 28.), id: APAGA_TEMA + i, texto: "Apagar".into(), tipo: Tipo::Opcao(false) }); y += 34. } }
        }
        0 => {
            // um grupo por estetica
            for (e, s) in Estilo::TODOS { let l: Vec<_> = d.temas.iter().enumerate().filter(|(_, t)| t.estilo == e).map(|(i, t)| (300 + i, t.nome.clone(), Tipo::Tema(i, t.nome == c.tema))).collect(); if !l.is_empty() { texto(&mut v, &mut y, s, Tipo::Titulo); if e == Estilo::Win7 { texto(&mut v, &mut y, "Os temas originais mudam também o menu, os efeitos e as medidas. Ao sair deles, seus ajustes voltam.", Tipo::Texto) } grade(&mut v, &mut y, 2, 146., l) } }
            opcoes(&mut v, &mut y, vec![(PAGINA_CRIAR, "Criar um tema...".into(), false), (IMPORTA, "Abrir um tema que recebi...".into(), false), (16, "Mais temas na internet...".into(), false)])
        }
        1 if est.do7() && c.aero.get(&d.tema.nome).is_some_and(|q| q.ligada) => {
            let q = c.aero[&d.tema.nome]; let cheia = |a: Aero| a.cor().com(1.); chave(&mut v, &mut y, LIGA7, true);
            grade(&mut v, &mut y, 8, 84., Aero::CORES.iter().enumerate().map(|(i, (s, _))| { let a = Aero::pronta(i); (COR7 + i, s.to_string(), Tipo::Vidro7(a.cor(), Aero { vidro: true, ..q }.parece(&a))) }).collect());
            chave(&mut v, &mut y, VIDRO7, q.vidro); let mut faixa = |id: usize, s: &str, n: f32, l: Vec<Cor>| { v.push(Peca { r: Ret::novo(bx + 10., y, 150., 32.), id: 0, texto: s.into(), tipo: Tipo::Texto }); let n = (n * 100.).round() as u8; v.push(Peca { r: Ret::novo(bx + 160., y, util - 160., 32.), id, texto: format!("{n}%"), tipo: Tipo::Faixa(n, l) }); y += 36. };
            faixa(FORCA7, "Intensidade da cor", q.a, vec![cheia(q).com(0.12), cheia(q)]); faixa(MATIZ, "Matiz", q.h, (0..=6).map(|i| cheia(Aero { h: i as f32 / 6., s: 1., v: 1., ..q })).collect());
            faixa(SATURA, "Saturação", q.s, vec![cheia(Aero { s: 0., ..q }), cheia(Aero { s: 1., ..q })]); faixa(BRILHO, "Brilho", q.v, vec![Cor::PRETO, cheia(Aero { v: 1., ..q })]);
            y += 6.; texto(&mut v, &mut y, "Borrão", Tipo::Titulo); regua(&mut v, &mut y, BORRAO, c.borrao.unwrap_or(if est == Estilo::Win7 { 10 } else { (d.tema.borrao * 100.).round() as u8 })); opcoes(&mut v, &mut y, vec![(71, "Voltar ao vidro original".into(), false)])
        }
        1 => {
            if est.do7() { chave(&mut v, &mut y, LIGA7, false); y += 6. }
            texto(&mut v, &mut y, "Vale para a barra, os menus, o Iniciar e esta janela, em todas as telas.", Tipo::Texto); texto(&mut v, &mut y, "Transparência", Tipo::Titulo); regua(&mut v, &mut y, TRANSPARENCIA, c.transparencia.unwrap_or(((1. - d.tema.vidro.a) * 100.).round() as u8)); texto(&mut v, &mut y, "Borrão", Tipo::Titulo); texto(&mut v, &mut y, "0% deixa o fundo nítido. 100% deixa ele todo fosco.", Tipo::Texto); regua(&mut v, &mut y, BORRAO, c.borrao.unwrap_or((d.tema.borrao * 100.).round() as u8));
            opcoes(&mut v, &mut y, vec![(71, "Usar o vidro do tema".into(), c.borrao.is_none() && c.transparencia.is_none())]); y += 6.; chave(&mut v, &mut y, VIVO, c.vidro_vivo)
        }
        2 => { texto(&mut v, &mut y, "Passe o mouse em um cartão para ver a animação.", Tipo::Texto); texto(&mut v, &mut y, "Ao clicar em um ícone", Tipo::Titulo); amostras(&mut v, &mut y, 4, AoClicar::TODOS.iter().enumerate().map(|(i, (a, s))| (255 + i, s.to_string(), Que::Clica(a.no(est)), c.ao_clicar == *a)).collect()); texto(&mut v, &mut y, "O ícone, ao abrir um app", Tipo::Titulo); amostras(&mut v, &mut y, 4, AoAbrir::TODOS.iter().enumerate().map(|(i, (a, s))| (270 + i, s.split(':').next().unwrap_or(s).to_string(), Que::Abre(a.no(est)), c.ao_abrir == *a)).collect()) }
        3 => {
            texto(&mut v, &mut y, "Passe o mouse em um cartão para ver a animação.", Tipo::Texto); texto(&mut v, &mut y, "Ao minimizar a janela", Tipo::Titulo); grade(&mut v, &mut y, 4, 92., minim(20, Some(c.ao_minimizar))); texto(&mut v, &mut y, "Ao trazer a janela de volta", Tipo::Titulo);
            opcoes(&mut v, &mut y, vec![(200, "Igual à de minimizar".to_string(), c.ao_mostrar.is_none())]); y -= 6.; grade(&mut v, &mut y, 4, 92., minim(284, c.ao_mostrar)); texto(&mut v, &mut y, "Ao abrir, fechar e maximizar", Tipo::Titulo); chave(&mut v, &mut y, 251, c.anima_janelas)
        }
        4 => {
            if est == Estilo::Mac {
                texto(&mut v, &mut y, "Na barra de cima", Tipo::Titulo); opcoes(&mut v, &mut y, vec![(CIMA_MEU, "Escolher uma imagem minha...".into(), c.icone_topo == Some(Icone::Imagem)), (CIMA_TEMA, "Combinar com o tema".into(), c.icone_topo.is_none())]);
                let l = Icone::TODOS.iter().enumerate().map(|(i, (k, s))| (CIMA + i, s.to_string(), Tipo::Icone(*k, c.icone_topo == Some(*k)))).collect(); grade(&mut v, &mut y, 5, 96., l); texto(&mut v, &mut y, "No botão do menu Iniciar", Tipo::Titulo)
            }
            opcoes(&mut v, &mut y, vec![(3, "Escolher uma imagem minha...".into(), d.icone == Icone::Imagem), (4, "Combinar com o tema".into(), c.icone_inicio.is_none())]);
            for (orig, s) in [(true, "Originais"), (false, "Desenhados para o Lumaero")] {
                texto(&mut v, &mut y, s, Tipo::Titulo); if orig { texto(&mut v, &mut y, "Pertencem aos donos de cada marca e não vêm no programa: são baixados quando você escolhe.", Tipo::Texto) }
                let l = Icone::TODOS.iter().enumerate().filter(|(_, (k, _))| k.original() == orig).map(|(i, (k, s))| (icones::ID + i, s.to_string(), Tipo::Icone(*k, d.icone == *k))).collect(); grade(&mut v, &mut y, 5, 96., l); if orig { opcoes(&mut v, &mut y, vec![(icones::ID_TODOS, "Baixar todos de uma vez...".into(), false)]) }
            }
        }
        5 => {
            texto(&mut v, &mut y, "Como a barra se comporta, o que aparece nela e o tamanho das coisas.", Tipo::Texto);
            let lista = |v: &mut Vec<Peca>, y: &mut f32, nome: &str, l: Vec<(usize, bool)>| { texto(v, y, nome, Tipo::Titulo); for (id, m) in l { chave(v, y, id, m) } *y += 6. };
            lista(&mut v, &mut y, "Comportamento", vec![(ESCONDE, c.esconder), (SO_TECLA, c.so_tecla), (NO_DESKTOP, c.fica_no_desktop), (RENTE, c.rente), (17, c.espiar), (187, c.previa_dock), (AVISOS, c.avisos), (9, c.substituir)]);
            lista(&mut v, &mut y, "Ícones", vec![(5, c.ampliar.unwrap_or(est.ampliar())), (6, c.centralizado.unwrap_or(est.centro())), (182, c.etiquetas), (BANDEJA, c.bandeja_toda)]);
            texto(&mut v, &mut y, "Tamanho do zoom ao passar o mouse", Tipo::Titulo); regua(&mut v, &mut y, ZOOM, c.zoom.min(100)); texto(&mut v, &mut y, "Distância da miniatura", Tipo::Titulo); amostras(&mut v, &mut y, 3, ["Perto da barra", "Média", "Afastada"].iter().enumerate().map(|(i, s)| (VAO + i, s.to_string(), Que::Vao(i as u8), c.vao as usize == i)).collect());
            lista(&mut v, &mut y, "Botões extras", vec![(231, c.botao_busca.unwrap_or(est.lupa())), (282, c.botao_tarefas.unwrap_or(est.liso())), (283, c.botao_avisos.unwrap_or(est.liso()))]);
            texto(&mut v, &mut y, "Altura", Tipo::Titulo); amostras(&mut v, &mut y, 3, ["Fina", "Média", "Grande"].iter().enumerate().map(|(i, s)| { let h = 32 + i as u32 * 8; (40 + i, s.to_string(), Que::Altura(h), c.altura == h) }).collect());
            texto(&mut v, &mut y, if est.redondo() { "Janelas maximizadas" } else { "Janelas maximizadas (nas barras arredondadas)" }, Tipo::Titulo); if c.esconder { texto(&mut v, &mut y, "Com a barra se escondendo sozinha, as janelas usam a tela inteira.", Tipo::Texto) } amostras(&mut v, &mut y, 3, Encaixe::TODOS.iter().enumerate().map(|(i, (e, s))| (64 + i, s.to_string(), Que::Encaixe(*e), c.encaixe == *e)).collect())
        }
        6 => { texto(&mut v, &mut y, "O menu que abre no botão Iniciar e na tecla Windows.", Tipo::Texto); let l = MenuIni::TODOS.iter().enumerate().map(|(i, (k, s))| (100 + i, s.to_string(), Tipo::Menu(*k, c.menu_inicio == *k))).collect(); chave(&mut v, &mut y, 14, c.inicio); chave(&mut v, &mut y, 188, c.grupos); chave(&mut v, &mut y, GRUPOS_MAC, c.grupos_mac); chave(&mut v, &mut y, 232, c.busca_ajustes); chave(&mut v, &mut y, 281, c.recentes); y += 6.; texto(&mut v, &mut y, "Estilo", Tipo::Titulo); grade(&mut v, &mut y, 4, 112., l);
            let ids = [114, 115, 116, 117, 118, 119, 184, 185]; let mov = |sai: bool, atual: Option<Movimento>| Movimento::TODOS.iter().enumerate().map(|(i, (m, s))| (if sai { 191 + i } else { ids[i] }, s.to_string(), Tipo::Move(*m, sai, atual == Some(*m)))).collect::<Vec<_>>();
            texto(&mut v, &mut y, "Animação de entrada", Tipo::Titulo); opcoes(&mut v, &mut y, vec![(113, "A de cada menu".into(), c.menu_entra.is_none())]); y -= 6.; grade(&mut v, &mut y, 4, 92., mov(false, c.menu_entra));
            texto(&mut v, &mut y, "Animação de saída", Tipo::Titulo); opcoes(&mut v, &mut y, vec![(190, if c.menu_entra.is_some() { "Combinar com a entrada" } else { "A de cada menu" }.into(), c.menu_sai.is_none())]); y -= 6.; grade(&mut v, &mut y, 4, 92., mov(true, c.menu_sai)) }
        7 => {
            texto(&mut v, &mut y, "Como as janelas aparecem quando você segura Alt e aperta Tab.", Tipo::Texto); chave(&mut v, &mut y, 189, c.troca); y += 6.; texto(&mut v, &mut y, "Formato", Tipo::Titulo); grade(&mut v, &mut y, 3, 124., Formato::TODOS.iter().enumerate().map(|(i, (f, s))| (if i < 8 { 214 + i } else { 280 }, s.to_string(), Tipo::Troca(f.no(est), c.troca_formato == *f))).collect());
            texto(&mut v, &mut y, "Como aparece", Tipo::Titulo); amostras(&mut v, &mut y, 3, Chegada::TODOS.iter().enumerate().map(|(i, (a, s))| (222 + i, s.to_string(), Que::Chega(*a), c.troca_entra == *a)).collect());
            for s in ["Segure Alt e aperte Tab. Shift volta, as setas andam, Delete fecha a janela e Esc desiste.", "Também dá para usar a roda do mouse e clicar. As cores seguem o tema da barra."] { texto(&mut v, &mut y, s, Tipo::Texto) }
        }
        8 => {
            texto(&mut v, &mut y, "O player, a luz que segue a música e os sons do Lumaero.", Tipo::Texto);
            for (id, m) in [(227, c.player(est)), (228, c.musica_curta), (MANDOS, c.mandos), (229, c.acende(est) != Luz::Nada), (LUZ_TUDO, c.luz_tudo)] { chave(&mut v, &mut y, id, m) } y += 6.;
            let padrao = Config { pulso: true, luz: Luz::Original, ..c.clone() }.acende(est); texto(&mut v, &mut y, "Estilo da luz", Tipo::Titulo); amostras(&mut v, &mut y, 4, Luz::TODOS.iter().enumerate().map(|(i, (l, s))| (LUZ + i, s.to_string(), Que::Luz(if *l == Luz::Original { padrao } else { *l }), if c.pulso { c.luz == *l } else { *l == Luz::Nada })).collect());
            texto(&mut v, &mut y, "Cor da luz", Tipo::Titulo); amostras(&mut v, &mut y, 3, CorLuz::TODOS.iter().enumerate().map(|(i, (l, s))| (COR_LUZ + i, s.to_string(), Que::CorLuz(*l), c.luz_cor == *l)).collect()); texto(&mut v, &mut y, "Força da luz", Tipo::Titulo); regua(&mut v, &mut y, FORCA_LUZ, c.luz_forca.min(100));
            texto(&mut v, &mut y, "Sons do Lumaero", Tipo::Titulo); chave(&mut v, &mut y, SONS, c.sons); regua(&mut v, &mut y, SONS_FORCA, c.sons_forca.min(100)); opcoes(&mut v, &mut y, vec![(OUVIR, "Ouvir uma amostra".into(), false)]); texto(&mut v, &mut y, "Como usar o player", Tipo::Titulo); for s in ["Funciona com Spotify, navegadores e outros programas que avisam o Windows.", "Clique na capa ou no nome para abrir o painel, com a capa grande e a linha do tempo.", "A roda do mouse em cima do player muda o volume. O botão direito mostra as opções.", "Se o espaço faltar, o player encolhe sozinho. No tema do Mac ele fica na ilha."] { texto(&mut v, &mut y, s, Tipo::Texto) } y += 6.;
            texto(&mut v, &mut y, "Privacidade", Tipo::Titulo); for s in ["O Lumaero lê do Windows o nome e a capa do que está tocando, sem usar a internet.", "Para a luz, ele escuta o som que sai do PC, só na memória. Nada é gravado ou enviado."] { texto(&mut v, &mut y, s, Tipo::Texto) }
        }
        SOLTO => {
            texto(&mut v, &mut y, "Um player só para a sua área de trabalho, no formato que você quiser.", Tipo::Texto);
            for (id, m) in [(233, c.flutua), (236, c.flutua_frente), (234, c.flutua_apaga), (235, c.flutua_preso)] { chave(&mut v, &mut y, id, m) } y += 6.; texto(&mut v, &mut y, "Formato", Tipo::Titulo);
            grade(&mut v, &mut y, 3, 146., Forma::TODOS.iter().enumerate().map(|(i, (f, s))| (240 + i, s.to_string(), Tipo::Solto(f.no(est), c.flutua_forma == *f))).collect()); texto(&mut v, &mut y, "Tamanho e lugar", Tipo::Titulo); amostras(&mut v, &mut y, 3, ["Pequeno", "Médio", "Grande"].iter().enumerate().map(|(i, s)| (237 + i, s.to_string(), Que::Tamanho(i as u8), c.flutua_tam as usize == i)).collect()); opcoes(&mut v, &mut y, vec![(252, "Voltar ao canto da tela".to_string(), false)]);
            texto(&mut v, &mut y, "Arraste o player para onde quiser. Ele some em tela cheia e quando nada está tocando.", Tipo::Texto)
        }
        ILHA => {
            texto(&mut v, &mut y, "A cápsula no alto da tela, com música, volume e avisos.", Tipo::Texto);
            for (id, m) in [(253, c.ilha), (269, c.ilha_sempre), (279, c.ilha_cores.unwrap_or(est != Estilo::Mac)), (254, c.ilha_avisos), (267, c.ilha_guarda), (266, c.ilha_solta)] { chave(&mut v, &mut y, id, m) } y += 6.;
            texto(&mut v, &mut y, "Passe o mouse na ilha para ver a música, o timer, o volume e o uso do PC.", Tipo::Texto)
        }
        GUARDADAS => {
            let nome = d.renomeia.and_then(|i| d.guardadas.iter().find(|g| g.id == i)); texto(&mut v, &mut y, &nome.map_or("Guardar a configuração de agora".to_string(), |g| idioma::f("Novo nome para {}", &[&g.nome])), Tipo::Titulo);
            v.push(Peca { r: Ret::novo(bx, y, util - 128., 32.), id: NOME, texto: String::new(), tipo: Tipo::Nome }); v.push(Peca { r: Ret::novo(bx + util - 120., y, 120., 32.), id: GUARDAR, texto: if nome.is_some() { "Renomear" } else { "Guardar" }.into(), tipo: Tipo::Opcao(false) }); y += 40.;
            if nome.is_some() { opcoes(&mut v, &mut y, vec![(DESISTIR, "Deixar como está".into(), false)]) } else { texto(&mut v, &mut y, "Guarda o tema, o vidro, os efeitos, a barra, os menus, o Alt+Tab, a música e o ícone do Iniciar.", Tipo::Texto) }
            if d.antes { opcoes(&mut v, &mut y, d.antes.then(|| (VOLTAR, "Voltar aos ajustes que eu não tinha guardado".to_string(), false)).into_iter().collect()) }
            y += 4.; texto(&mut v, &mut y, "Guardadas", Tipo::Titulo); if d.guardadas.is_empty() { texto(&mut v, &mut y, "Nenhuma ainda. Deixe tudo do seu jeito, dê um nome e clique em Guardar.", Tipo::Texto) }
            let w = (util - 8.) / 2.; for (i, g) in d.guardadas.iter().enumerate() { let (x, y) = (bx + (i % 2) as f32 * (w + 8.), y + (i / 2) as f32 * 194.); let id = g.id as usize; v.push(Peca { r: Ret::novo(x, y, w, 146.), id: USAR + id, texto: g.nome.clone(), tipo: Tipo::Guardada(i, g.atual) }); let q = (w - 12.) / 3.; for (k, (id, s)) in [(ATUALIZAR + id, "Atualizar"), (RENOMEAR + id, "Renomear"), (APAGAR + id, "Apagar")].into_iter().enumerate() { v.push(Peca { r: Ret::novo(x + k as f32 * (q + 6.), y + 152., q, 28.), id, texto: s.into(), tipo: Tipo::Opcao(false) }) } }
        }
        13 => {
            texto(&mut v, &mut y, concat!("Lumaero v", env!("CARGO_PKG_VERSION")), Tipo::Titulo); for s in ["Personaliza o Windows inteiro: barra, menu Iniciar, janelas e música.", "Ctrl+Alt+B desliga e liga o Lumaero a qualquer momento."] { texto(&mut v, &mut y, s, Tipo::Texto) } y += 6.;
            opcoes(&mut v, &mut y, vec![(186, "Página no GitHub...".into(), false), (16, "Repositório de temas...".into(), false)]);
            texto(&mut v, &mut y, "Idioma", Tipo::Titulo); opcoes(&mut v, &mut y, Idioma::TODOS.iter().enumerate().map(|(i, (k, s))| (IDIOMA + i, s.to_string(), c.idioma == *k)).collect()); texto(&mut v, &mut y, "Início", Tipo::Titulo); chave(&mut v, &mut y, COM_WINDOWS, c.com_windows); opcoes(&mut v, &mut y, vec![(MOSTRAR_SETUP, "Ver as boas-vindas de novo".into(), false)]);
            texto(&mut v, &mut y, "Atualizações", Tipo::Titulo); texto(&mut v, &mut y, &crate::atualizar::frase(), Tipo::Texto); y += 4.; chave(&mut v, &mut y, ATUALIZA, c.atualiza); opcoes(&mut v, &mut y, vec![if matches!(crate::atualizar::estado(), crate::atualizar::Estado::Pronta(_)) { (ENTRAR, "Reiniciar agora na versão nova".into(), false) } else { (PROCURAR, "Procurar agora".into(), false) }, (REGISTRO, "Abrir o registro de erros".into(), false)]);
            texto(&mut v, &mut y, "Marcas", Tipo::Titulo); for s in ["Os ícones originais e os nomes dos sistemas pertencem aos seus donos.", "Os menus e as barras são recriações, sem código da Microsoft ou da Apple.", "O Lumaero não tem ligação com a Microsoft, a Apple nem com os outros donos."] { texto(&mut v, &mut y, s, Tipo::Texto) } y += 4.; opcoes(&mut v, &mut y, vec![(LICENCAS, "Licenças de terceiros".into(), false)]);
            texto(&mut v, &mut y, "Desligar", Tipo::Titulo); opcoes(&mut v, &mut y, vec![(7, "Desligar por enquanto".into(), false), (8, "Fechar o Lumaero".into(), false), (183, "Resetar tudo...".into(), false)])
        }
        _ => { chave(&mut v, &mut y, 72, c.titulos); for s in ["Só funciona em programas com a barra de título comum do Windows.", "Navegadores, Discord, Spotify e outros que desenham a própria barra ficam como estão."] { texto(&mut v, &mut y, s, Tipo::Texto) } }
    }
    v
}

/// As opcoes de todas as paginas que falam do que foi digitado, prontas para usar ali mesmo.
fn achados(q: &str, d: &Dados, larg: &dyn Fn(&str) -> f32) -> Vec<Peca> {
    // palavra curta: primeiro a exata, para "som" nao trazer "some"
    if q.split_whitespace().any(|p| p.chars().count() <= 3) { let v = achados_de(q, d, larg, true); if v.iter().any(|p| p.id != 0) { return v; } } achados_de(q, d, larg, false)
}
fn achados_de(q: &str, d: &Dados, larg: &dyn Fn(&str) -> f32, exata: bool) -> Vec<Peca> {
    let q = crate::inicio::simples(q); let quer: Vec<&str> = q.split_whitespace().collect(); let tem = |s: &str| { let s = crate::inicio::simples(&format!("{s} {}", idioma::t(s))); quer.iter().all(|p| s.split(|c: char| !c.is_alphanumeric()).any(|w| w == *p || w.strip_suffix('s') == Some(p) || (!exata || p.len() > 3) && w.starts_with(p))) }; let util = W - X - 22.; let mut v: Vec<Peca> = vec![]; let mut y = TOPO + 14.;
    for n in ORDEM {
        let mut l = vec![]; let (mut titulo, mut do_titulo, mut dito) = (String::new(), 0, String::new()); if n != CRIAR && n != GUARDADAS { for p in pagina(n, d, larg) { if p.tipo == Tipo::Titulo { titulo = p.texto; do_titulo = 0; continue; } if p.id == 0 || matches!(p.tipo, Tipo::Nome | Tipo::Obra) { continue; }
            let regua = matches!(p.tipo, Tipo::Barra(_) | Tipo::Faixa(..)); let diz = amostra::textos(p.id); let da_chave = if matches!(p.tipo, Tipo::Chave(..)) { diz.1 } else { "" }; let secao = tem(&titulo) || tem(PAGINAS[n].0) && matches!(p.tipo, Tipo::Chave(..)); let ela = !regua && (tem(&p.texto) || tem(&format!("{} {} {da_chave} {}", p.texto, idioma::t(&p.texto), idioma::t(da_chave)))); if secao { do_titulo += 1 }
            if (ela || secao && do_titulo <= 8) && l.len() < 12 { if !titulo.is_empty() && titulo != dito { dito = titulo.clone(); l.push(Peca { r: Ret::novo(X, 0., util, 20.), id: 0, texto: titulo.clone(), tipo: Tipo::Texto }) } l.push(p) } } }
        let nome = PAGINAS[n].0; if l.is_empty() && !tem(nome) && !tem(PALAVRAS[n]) { continue; }
        v.push(Peca { r: Ret::novo(X, y, util, 26.), id: IR + n, texto: nome.into(), tipo: Tipo::Titulo }); y += 32.; let (mut x, mut alta) = (X, 0f32);
        for mut p in l { if x > X && (x + p.r.w > X + util + 0.5 || p.r.a != alta) { x = X; y += alta + if alta == 20. { 4. } else { 8. }; alta = 0.; } p.r = Ret { x, y, ..p.r }; x += p.r.w + 8.; alta = alta.max(p.r.a); v.push(p) } if alta > 0. { y += alta + 14. }
    }
    if v.is_empty() { for s in ["Não achei nada com esse nome.", "Tente outra palavra, como borrão, dock ou música."] { v.push(Peca { r: Ret::novo(X, y, util, 20.), id: 0, texto: s.into(), tipo: Tipo::Texto }); y += 24. } } v
}
/// O que precisa ser ligado antes para a opcao `id` valer.
fn pais(id: usize, c: &Config, e: Estilo) -> Vec<usize> {
    match id { 228 => vec![227], 254 | 266 | 267 | 279 => vec![if e.capsula() { 253 } else { 269 }], 234..=236 => vec![233], NO_DESKTOP => vec![ESCONDE], SO_TECLA => [(c.esconder, ESCONDE), (c.inicio, 14)].iter().filter(|q| !q.0).map(|q| q.1).collect(), LUZ_TUDO => vec![229], 188 | 232 | 281 => vec![14], _ => vec![] }
}
/// Este cartao e o escolhido entre os vizinhos?
fn escolhido(t: &Tipo) -> bool { matches!(t, Tipo::Tema(_, true) | Tipo::Icone(_, true) | Tipo::Menu(_, true) | Tipo::Amostra(_, true) | Tipo::Guardada(_, true) | Tipo::Move(_, _, true) | Tipo::Mini(_, true) | Tipo::Troca(_, true) | Tipo::Solto(_, true) | Tipo::Feitio(_, true)) }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Alvo { Nada, Fechar, Baixar, Busca, Desfazer, Pagina(usize), Peca(usize) }
struct Janela { /// Imagem solida do que se ve, no lugar da transparencia, enquanto a janela e animada ou esta minimizada.
    firme: Option<win::Superficie>,  hwnd: HWND, vidro: Vidro, pincel: Pincel, d: Dados, e: f32, n: usize, pecas: Vec<Peca>, icones: Vec<ID2D1Bitmap>, sobre: Alvo, calor: f32, desde: Instant, luz: f32, puxa: Option<usize>, segura: Alvo, tic: bool, mexeu: bool,
    /// Rolagem (agora e destino), quando a pagina virou, altura da marca da pagina e quantos originais ja existem.
    rol: f32, rol_fim: f32, virou: Option<Instant>, selo: f32, prontos: usize,
    /// A pagina em movimento, com as pecas que ja foram desenhadas nela.
    rolo: RefCell<Option<(windows::Win32::Graphics::Direct2D::ID2D1BitmapRenderTarget, Vec<bool>)>>,
    /// Retratos dos temas, feitos pela propria barra quando aparecem; valem enquanto os ajustes nao mudam.
    /// A chave que acabou de mudar, para o botao deslizar.
    virada: Option<(usize, Instant)>,
    fotos: RefCell<(Option<Modelo>, HashMap<usize, (String, ID2D1Bitmap)>)>,
    /// Nome que esta sendo digitado para guardar.
    nome: Campo, /// O que se procura, e se e la que se digita.
    busca: Campo, foco: bool, /// Como estava antes de cada mudanca; a proxima mudanca e a propria volta; a regua sendo puxada ja contou?
    antes: Vec<Config>, voltando: bool, arrasto: Option<bool>, /// Quando a janela abriu, e o ultimo quadro das boas-vindas.
    nasceu: Instant, quadro: u32, /// Fundo pronto da abertura: (lingua e tamanho, imagem).
    cenario: RefCell<Option<((String, i32), ID2D1Bitmap)>> }
thread_local! { static J: RefCell<Option<Janela>> = const { RefCell::new(None) }; }
fn com<R>(f: impl FnOnce(&mut Janela) -> R) -> Option<R> { J.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.as_mut().map(f))) }
pub fn fechar() { let j = J.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.take())); if let Some(j) = j { let h = j.hwnd; unsafe { let _ = DestroyWindow(h); } } }


pub fn abrir(d: Dados, n: usize, area: RECT, e: f32) {
    if let Some(h) = com(|j| { j.virar(n); j.trocar(d.clone()); j.hwnd }) { win::ativar(h); return; }
    let e = e.min((area.bottom - area.top) as f32 / (A + 20.)).max(0.6); let (w, a) = ((W * e) as i32, (A * e) as i32); let (x, y) = ((area.left + area.right - w) / 2, (area.top + area.bottom - a) / 2);
    unsafe {
        let redondo = d.tema.raio_painel() > 0.; let Ok(vidro) = Vidro::novo(None, false, redondo, d.tema.receita_painel()) else { return }; let Ok(m) = GetModuleHandleW(None) else { return };
        let Ok(hw) = CreateWindowExW(WS_EX_APPWINDOW, w!("LumaeroAjustes"), &windows::core::HSTRING::from(idioma::t(titulo_da(n))), WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX, x, y, w, a, Some(vidro.hwnd), None, Some(m.into()), None) else { return }; let Ok(pincel) = Pincel::novo(w, a, e) else { let _ = DestroyWindow(hw); return };
        win::cantos(hw, redondo); win::transparente(hw); vidro.mover(RECT { left: x, top: y, right: x + w, bottom: y + a });
        let mut j = Janela { hwnd: hw, vidro, pincel, d: d.clone(), e, n, pecas: vec![], icones: vec![], sobre: Alvo::Nada, calor: 0., desde: Instant::now(), luz: 0., puxa: None, segura: Alvo::Nada, tic: false, mexeu: false, rol: 0., rol_fim: 0., virou: None, selo: aba(pos(n)).y, prontos: 0, virada: None, fotos: Default::default(), nome: Campo::default(), firme: None, rolo: Default::default(), nasceu: Instant::now(), quadro: 0, cenario: Default::default(), busca: Campo::default(), foco: false, antes: vec![], voltando: false, arrasto: None }; j.trocar(d); j.preparar(); j.ao_escolhido(); J.set(Some(j)); let _ = ShowWindow(hw, SW_SHOW); let _ = SetForegroundWindow(hw);
    }
}
/// Fica solida para a animacao: as tiras se sobrepoem um pouco, e numa janela transparente isso vira listra. false = nao deu, melhor nem animar.
pub fn firmar(h: HWND) -> bool {
    if unsafe { IsIconic(h) }.as_bool() { return com(|j| j.firme.is_some()) == Some(true); }
    let deu = com(|j| unsafe {
        if j.firme.is_some() { return true; } let (w, a) = (j.pincel.sup.w, j.pincel.sup.a); let Ok(mut s) = win::Superficie::nova(w, a) else { return false }; let mut r = RECT::default(); let _ = GetWindowRect(h, &mut r); let t = win::monitor_de(&r).0;
        // na frente de todas, a tela ja tem a imagem certa, com o vidro; senao, uma cor parecida com a dele
        let livre = GetForegroundWindow() == h && r.left >= t.left && r.top >= t.top && r.right <= t.right && r.bottom <= t.bottom; if livre { let d = GetDC(None); let _ = BitBlt(s.dc, 0, 0, w, a, Some(d), r.left, r.top, SRCCOPY); ReleaseDC(None, d); s.pixels_mut().iter_mut().skip(3).step_by(4).for_each(|a| *a = 255) }
        else { j.pintar(None); let c = j.d.tema.receita_painel(); let c = c.lente.map_or(c.cor, |l| l.mistura()); let f = [c.b, c.g, c.r].map(|v| (v * c.a + 0.5 * (1. - c.a)) * 255.); for (o, q) in s.pixels_mut().chunks_exact_mut(4).zip(j.pincel.sup.pixels().chunks_exact(4)) { for k in 0..3 { o[k] = (q[k] as f32 + f[k] * (1. - q[3] as f32 / 255.)).min(255.) as u8 } o[3] = 255 } }
        j.firme = Some(s); true
    }) == Some(true); if deu { repintar(h) } deu
}
/// Acabou a animacao: volta ao vidro, a nao ser que tenha ficado minimizada.
pub fn soltar(h: HWND) { if !unsafe { IsIconic(h) }.as_bool() && com(|j| j.firme.take().is_some()) == Some(true) { repintar(h) } }
fn repintar(h: HWND) { unsafe { let _ = InvalidateRect(Some(h), None, false); let _ = UpdateWindow(h); } }
/// A configuracao mudou (aqui ou no menu).
pub fn atualizar(d: Dados) { com(|j| j.trocar(d)); }
/// O nome digitado e, se for o caso, qual guardada vai recebe-lo.
pub fn nome() -> (String, Option<u32>) { com(|j| (j.nome.texto.trim().to_string(), j.d.renomeia)).unwrap_or_default() }
/// O tema do criador, com o nome digitado, e o nome com que ja foi salvo.
pub fn obra() -> Option<(Tema, Option<String>)> { com(|j| { let n = j.nome.texto.trim().to_string(); j.d.obra.as_ref().map(|o| (Tema { nome: n, ..o.tema.clone() }, o.salvo.clone())) }).flatten() }
pub fn obra_salva(t: &Tema) { com(|j| if let Some(o) = &mut j.d.obra { o.tema.nome = t.nome.clone(); o.salvo = Some(t.nome.clone()) }); }
/// Os ajustes de antes da ultima mudanca feita com esta janela aberta.
pub fn desfeita() -> Option<Config> { com(|j| { let c = j.antes.pop(); j.voltando = c.is_some(); j.arrasto = None; c }).flatten() }
/// Os passos das boas-vindas estao na tela?
pub fn em_setup() -> bool { com(|j| j.n >= SETUP).unwrap_or(false) }
/// Comeca (ou, com None, termina) de mudar o nome de uma guardada.
pub fn renomear(g: Option<&Guardada>) { com(|j| { j.nome = Campo::default(); if let Some(g) = g { j.nome.inserir(&g.nome); j.nome.tudo(); j.rol_fim = 0.; j.tique() } j.d.renomeia = g.map(|g| g.id); j.arrumar() }); }

impl Janela {
    fn trocar(&mut self, mut d: Dados) {
        let igual = |a: &Config, b: &Config| serde_json::to_string(a).ok() == serde_json::to_string(b).ok(); if !std::mem::take(&mut self.voltando) && self.arrasto != Some(true) && self.hwnd_vivo() && !self.pecas.is_empty() && !igual(&self.d.cfg, &d.cfg) { self.antes.push(self.d.cfg.clone()); if self.antes.len() > 30 { self.antes.remove(0); } if let Some(a) = &mut self.arrasto { *a = true } }
        d.renomeia = self.d.renomeia.filter(|i| d.guardadas.iter().any(|g| g.id == *i)); if d.obra.is_none() { d.obra = self.d.obra.take() }
        let prontos = Icone::TODOS.iter().filter(|(i, _)| i.original() && originais::tem(*i)).count(); let mudou = prontos != self.prontos; self.prontos = prontos;
        if mudou || self.icones.is_empty() || self.d.icone != d.icone || self.d.tema.nome != d.tema.nome { let t = (64. * self.e) as i32; self.icones = Icone::TODOS.iter().filter_map(|(i, _)| self.pincel.bitmap(&icones::pixels(*i, t, &d.tema), t as u32, t as u32)).collect() }
        let redondo = d.tema.raio_painel() > 0.; self.vidro.ajustar(d.tema.receita_painel(), redondo); win::cantos(self.hwnd, redondo); self.d = d; let antes = std::mem::take(&mut self.pecas); self.arrumar();
        let muda = self.pecas.iter().find(|p| matches!(p.tipo, Tipo::Chave(m, _) if antes.iter().any(|a| a.id == p.id && matches!(a.tipo, Tipo::Chave(o, _) if o != m)))).map(|p| p.id); if let Some(i) = muda { self.virada = Some((i, Instant::now())); if self.hwnd_vivo() { self.tique() } }
    }
    fn arrumar(&mut self) { *self.rolo.borrow_mut() = None; self.pecas = if self.busca.texto.trim().is_empty() { pagina(self.n, &self.d, &|s| self.pincel.largura(s)) } else { achados(&self.busca.texto, &self.d, &|s| self.pincel.largura(s)) }; self.rol_fim = self.rol_fim.clamp(0., self.sobra()); self.rol = self.rol.clamp(0., self.sobra()); if !matches!(self.sobre, Alvo::Peca(i) if i < self.pecas.len()) { self.sobre = Alvo::Nada } self.redesenhar() }
    /// A barra de verdade do tema `n`, com os ajustes que ela teria ao ser escolhida.
    fn foto_em(&self, base: usize, n: usize, r: Ret) { self.retrato(base + n, &format!("{} {}", self.prontos, serde_json::to_string(&Config { tema: String::new(), ..self.d.cfg.clone() }).unwrap_or_default()), &self.d.temas[n], &self.d.cfg, None, r) }
    /// A barra de uma guardada, igual a como ela vai ficar.
    fn foto_guardada(&self, n: usize, r: Ret) {
        let Some(g) = self.d.guardadas.get(n) else { return }; let Some(t) = self.d.temas.iter().find(|t| t.nome == g.cfg.tema) else { return self.pincel.texto("Este tema não está mais instalado", r, 12., false, true, self.d.tema.letra()) };
        let data = g.imagem.as_ref().and_then(|i| std::fs::metadata(i).ok()?.modified().ok()); self.retrato(USAR + g.id as usize, &format!("{} {data:?} {}", self.prontos, serde_json::to_string(&g.cfg).unwrap_or_default()), t, &g.cfg, Some(g.imagem.as_deref()), r)
    }
    fn retrato(&self, n: usize, chave: &str, t: &Tema, c: &Config, exato: Option<Option<&std::path::Path>>, r: Ret) { self.retrato_de(n, chave, t, c, exato, r, 540.) }
    /// `cabe` = largura, em pontos, que a telinha mostra.
    #[allow(clippy::too_many_arguments)] fn retrato_de(&self, n: usize, chave: &str, t: &Tema, c: &Config, exato: Option<Option<&std::path::Path>>, r: Ret, cabe: f32) {
        let mut g = self.fotos.borrow_mut(); let (m, fotos) = &mut *g;
        let m = m.get_or_insert_with(|| { let ex = format!("{}\\explorer.exe", std::env::var("WINDIR").unwrap_or_default()); let mut m = Modelo::com_apps([ex, sistema("notepad.exe"), sistema("mspaint.exe"), sistema("taskmgr.exe")].iter().enumerate().map(|(i, x)| { let mut a = App::de_programa(["Explorador", "Bloco de Notas", "Paint", "Tarefas"][i], x); a.id = i.to_string(); if i < 2 { a.janelas = vec![i as isize + 1] } a }).collect()); m.ativa = 1; m });
        if fotos.get(&n).is_none_or(|f| f.0 != chave) { let (w, a) = ((r.w * self.e).round() as i32, (r.a * self.e).round() as i32); if let Some(b) = crate::barra::retrato(t, c, m, w, a, w as f32 / cabe, &crate::agora(), &crate::agora_mac(), exato).and_then(|px| self.pincel.bitmap(&px, w as u32, a as u32)) { fotos.insert(n, (chave.into(), b)); } }
        if let Some((_, b)) = fotos.get(&n) { self.pincel.dentro(r, 4., || self.pincel.imagem(b, r, 1.)) }
    }
    /// O player flutuante de verdade, parado, do tamanho que couber.
    fn solto(&self, d: Forma, r: Ret) {
        let k = 5000 + Forma::TODOS.iter().position(|f| f.0 == d).unwrap_or(0); let t = &self.d.tema; let (w, a) = d.tam(); let z = (r.w / w).min(r.a / a); let mut g = self.fotos.borrow_mut(); let fotos = &mut g.1;
        if fotos.get(&k).is_none_or(|f| f.0 != t.nome) { let (f, som) = flutuante::amostra(); if let Some(b) = flutuante::retrato(d, &f, &som, t, z * self.e).and_then(|(px, w, a)| self.pincel.bitmap(&px, w as u32, a as u32)) { fotos.insert(k, (t.nome.clone(), b)); } }
        if let Some((_, b)) = fotos.get(&k) { let (w, a) = (w * z, a * z); self.pincel.imagem(b, Ret::novo(r.x + (r.w - w) / 2., r.y + (r.a - a) / 2., w, a), 1.) }
    }
    /// Escreve no nome, ate o limite de letras.
    fn digitar(&mut self, s: &str) { if self.foco { let s: String = s.chars().filter(|c| !c.is_control()).take(40usize.saturating_sub(self.busca.tam())).collect(); if !s.is_empty() { self.busca.inserir(&s); self.buscou() } return; } let (a, b) = self.nome.sel(); let cabe = guardadas::LETRAS.saturating_sub(self.nome.tam() - (b - a)); let s: String = s.chars().filter(|c| !c.is_control()).take(cabe).collect(); if !s.is_empty() { self.nome.inserir(&s); } self.redesenhar() }
    fn buscou(&mut self) { (self.rol, self.rol_fim) = (0., 0.); self.sobre = Alvo::Nada; self.arrumar(); self.tique() }
    fn largar_busca(&mut self) { self.foco = false; self.busca = Campo::default(); self.buscou() }
    /// Teclas da caixa do nome. None = a tecla nao e dela.
    fn tecla_no_nome(&mut self, k: VIRTUAL_KEY, ctrl: bool, shift: bool) -> Option<Feito> {
        let hw = self.hwnd; let foco = self.foco; if foco { match k { VK_ESCAPE => { self.largar_busca(); return Some(Feito::Nada); } VK_RETURN => { if let Some(i) = self.pecas.iter().map(|p| p.id).find(|i| (IR..IR + 15).contains(i)) { self.daqui(i); } return Some(Feito::Nada); } _ => {} } } let c = if foco { &mut self.busca } else { &mut self.nome }; match k {
            VK_RETURN => return Some(Feito::Aplicar(if self.n == CRIAR { SALVA_TEMA } else { GUARDAR })), VK_ESCAPE if self.d.renomeia.is_some() => return Some(Feito::Aplicar(DESISTIR)),
            VK_BACK => { c.apagar(false, ctrl); } VK_DELETE => { c.apagar(true, ctrl); } VK_HOME => c.mover(0, shift), VK_END => c.mover(usize::MAX, shift),
            VK_LEFT | VK_RIGHT => { let f = k == VK_RIGHT; let (a, b) = c.sel(); let p = if ctrl { c.palavra(f) } else if !shift && a != b { if f { b } else { a } } else if f { c.cur + 1 } else { c.cur.saturating_sub(1) }; c.mover(p, shift) }
            VK_A if ctrl => c.tudo(), VK_Z if ctrl => { c.desfazer(); } VK_Y if ctrl => { c.refazer(); } VK_C | VK_X if ctrl => { let t = c.marcado(); if !t.is_empty() && crate::inicio::copiar(hw, &t) && k == VK_X { c.inserir(""); } } VK_V if ctrl => { let t = crate::inicio::colado(hw); self.digitar(&t) } _ => return None,
        } if foco { self.buscou() } self.redesenhar(); Some(Feito::Nada)
    }
    fn letra_em(&self, r: Ret, x: f32) -> usize { let x = x - r.x - 12.; let mut antes = 0.; for i in 1..=self.nome.tam() { let w = self.pincel.largura_de(&self.nome.trecho(0, i), 13.5); if x < (antes + w) / 2. { return i - 1; } antes = w } self.nome.tam() }
    /// Quanto da pagina nao cabe na janela.
    fn sobra(&self) -> f32 { (self.pecas.iter().map(|p| p.r.base()).fold(0., f32::max) + 14. - A).max(0.) }
    fn virar(&mut self, n: usize) { if self.foco || !self.busca.texto.is_empty() { self.largar_busca() } if n != self.n { self.n = n; (self.rol, self.rol_fim) = (0., 0.); self.virou = Some(Instant::now()); self.sobre = Alvo::Nada; self.preparar(); self.arrumar(); self.ao_escolhido(); self.tique(); unsafe { let _ = SetWindowTextW(self.hwnd, &windows::core::HSTRING::from(idioma::t(titulo_da(n)))); } } }
    /// A pagina de temas ja abre mostrando o que esta em uso.
    fn ao_escolhido(&mut self) { if self.n == 0 { if let Some(r) = self.pecas.iter().find(|p| matches!(p.tipo, Tipo::Tema(_, true))).map(|p| p.r).filter(|r| r.base() > A - 10.) { self.rol = (r.y - TOPO - 50.).clamp(0., self.sobra()); self.rol_fim = self.rol } } }
    /// O criador comeca pelo tema em uso; a caixa do nome serve a ele e as guardadas.
    fn preparar(&mut self) { self.nome = Campo::default(); if self.n != CRIAR { return; } if self.d.obra.is_none() { self.partir() } if let Some(o) = &self.d.obra { let n = o.tema.nome.clone(); self.nome.inserir(&n); } self.arrumar() }
    fn partir(&mut self) { let d = &self.d; let t = d.temas.iter().find(|t| t.nome == d.cfg.tema).unwrap_or(&d.tema); let nome = (1..).map(|i| if i == 1 { idioma::t("Meu tema").to_string() } else { format!("{} {i}", idioma::t("Meu tema")) }).find(|n| !d.temas.iter().any(|t| t.nome == *n)).unwrap_or_default(); self.d.obra = Some(Obra::nova(t, nome, None)) }
    /// O que se resolve aqui dentro, sem mexer na barra. false = quem resolve e o programa.
    fn daqui(&mut self, id: usize) -> bool {
        match id {
            VOLTA => self.virar(self.n.saturating_sub(1).max(SETUP)), VAI => self.virar((self.n + 1).min(ULTIMO)), IR..=1984 => self.virar(id - IR), PAGINA_CRIAR => self.virar(CRIAR), PARTIR => { self.d.obra = None; self.preparar() }
            EDITA_TEMA..=1899 => { let Some(t) = self.d.dela.get(id - EDITA_TEMA).and_then(|n| self.d.temas.iter().find(|t| t.nome == *n)) else { return true }; self.d.obra = Some(Obra::nova(t, t.nome.clone(), Some(t.nome.clone()))); self.rol_fim = 0.; self.preparar(); self.tique() }
            OBRA_ESTILO..=1663 => { let nome = self.nome.texto.trim().to_string(); if let Some(o) = &mut self.d.obra { o.tema.nome = nome; if id >= OBRA_CENA { o.tema.cena = CENAS[(id - OBRA_CENA).min(3)].0 } else if id >= OBRA_PARTE { o.parte = (id - OBRA_PARTE).min(4) } else { o.tema.estilo = Estilo::TODOS[(id - OBRA_ESTILO).min(13)].0; o.tema.borrao = o.tema.estilo.borrao() } } self.arrumar() }
            _ => return false,
        } true
    }
    fn regular(&mut self, i: usize, x: f32, fim: bool) -> Feito { let (id, v) = (self.pecas[i].id, self.valor(i, x)); if !(OBRA_H..=OBRA_BRILHO).contains(&id) { return Feito::Vidro(id, v, fim); } if let Some(o) = &mut self.d.obra { o.mexer(id, v as f32 / 100.) } self.arrumar(); Feito::Nada }
    fn onde(&self, p: &Peca) -> Ret { Ret { y: p.r.y - self.rol, ..p.r } }
    fn redesenhar(&self) { unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); } }
    /// So o pedaco de um item precisa mudar quando o mouse passa.
    fn sujar(&self, a: Alvo) { let r = match a { Alvo::Nada => return, Alvo::Fechar => fecha(), Alvo::Baixar => baixa(), Alvo::Busca => lupa(), Alvo::Desfazer => desfaz(), Alvo::Pagina(i) => aba_de(self.n, i), Alvo::Peca(i) => match self.pecas.get(i) { Some(p) => self.onde(p), None => return } }; let (e, m) = (self.e, 3.); let r = RECT { left: ((r.x - m) * e) as i32, top: ((r.y - m).max(0.) * e) as i32, right: ((r.dir() + m) * e) as i32, bottom: ((r.base() + m) * e) as i32 }; unsafe { let _ = InvalidateRect(Some(self.hwnd), Some(&r), false); } }
    fn tique(&mut self) { if !self.tic { self.tic = true; { win::relogio(self.hwnd, 1, 15); } } }
    fn alvo(&self, x: f32, y: f32) -> Alvo {
        if fecha().tem(x, y) { return Alvo::Fechar; } if baixa().tem(x, y) { return Alvo::Baixar; } if self.n < SETUP && lupa().tem(x, y) { return Alvo::Busca; } if self.pode_voltar() && desfaz().tem(x, y) { return Alvo::Desfazer; } if let Some(i) = (0..quantas(self.n)).find(|i| aba_de(self.n, *i).tem(x, y)) { return Alvo::Pagina(i); } if y < TOPO { return Alvo::Nada; } self.pecas.iter().position(|p| p.id != 0 && self.onde(p).tem(x, y)).map_or(Alvo::Nada, Alvo::Peca)
    }
    fn pode_voltar(&self) -> bool { self.n < SETUP && !self.antes.is_empty() }
    fn quente(&self, a: Alvo) -> f32 { if self.sobre == a { self.calor } else { 0. } }
    fn valor(&self, i: usize, x: f32) -> u8 { let t = trilho(self.pecas[i].r); (((x - t.x) / t.w).clamp(0., 1.) * 100.).round() as u8 }
    fn pintar(&self, area: Option<RECT>) {
        let e = self.e; let v = area.map_or(Ret::novo(0., 0., W, A), |r| Ret::novo(r.left as f32 / e, r.top as f32 / e, (r.right - r.left) as f32 / e, (r.bottom - r.top) as f32 / e)); let fora = |r: Ret| r.x > v.dir() + 4. || r.dir() + 4. < v.x || r.y > v.base() + 4. || r.base() + 4. < v.y;
        let (p, t) = (&self.pincel, &self.d.tema); let letra = t.letra(); let b = |a: f32| Cor::BRANCO.com(a); p.comecar_area(v); estilo::fundo(p, W, A, t);
        p.rotulo(titulo_da(self.n), Ret::novo(16., 4., 300., TOPO - 6.), letra); titulos::botao(p, Botao::Minimizar, baixa(), self.quente(Alvo::Baixar), self.segura == Alvo::Baixar, false, t); titulos::botao(p, Botao::Fechar, fecha(), self.quente(Alvo::Fechar), self.segura == Alvo::Fechar, false, t); let setup = self.n >= SETUP; if setup {
            for i in 0..quantas(self.n) { let r = aba_de(self.n, i); let q = self.quente(Alvo::Pagina(i)); let eu = da_pos(self.n, i) == self.n; let w = if eu { 18. } else { 8. + 2. * q }; let c = letra.com(if eu { 0.95 } else { 0.35 + 0.4 * q }); p.cheio(Ret::novo(r.x + (r.w - w) / 2., r.y + r.a / 2. - 4., w, 8.), 4., c, c) }
        } else {
        p.linha(LADO, TOPO + 8., LADO, A - 14., letra.com(0.18), 1.); for g in GRUPOS { let y = aba(g).y - 5.; p.linha(20., y, LADO - 20., y, letra.com(0.16), 1.) }
        let z = lupa(); if !fora(z) {
            let q = self.quente(Alvo::Busca); let f = if letra.r > 0.5 { Cor::PRETO.com(0.28) } else { b(0.6) }; p.cheio(z, 6., f, f); let c = if self.foco { t.orbe_claro.com(1.) } else { letra.com(0.3 + 0.2 * q) }; p.borda(z, 6., c, c, if self.foco { 1.6 } else { 1. }); p.simbolo_de("\u{E721}", Ret::novo(z.x + 4., z.y, 24., z.a), 13., letra.com(0.8));
            let v = Ret::novo(z.x + 30., z.y, z.w - 56., z.a); let em = |n: usize| if n == 0 { 0. } else { p.largura_de(&self.busca.trecho(0, n), 13.) }; let anda = (em(self.busca.cur) - v.w).max(0.); p.dentro(v, 0., || { let (s0, s1) = self.busca.sel(); if self.foco && s0 != s1 { let k = t.orbe_claro.com(0.55); p.cheio(Ret::novo(v.x + em(s0) - anda, z.y + 6., em(s1) - em(s0), z.a - 12.), 0., k, k) }
                if self.busca.texto.is_empty() { p.texto("Pesquisar uma opção", v, 12.5, false, false, letra.com(0.6)) } else { p.texto(&self.busca.texto, Ret { x: v.x - anda, w: 900., ..v }, 13., false, false, letra) } if self.foco { let cx = (v.x + em(self.busca.cur) - anda + 0.5).min(v.dir() - 1.); p.linha(cx, z.y + 7., cx, z.base() - 7., letra, 1.2) } });
            if !self.busca.texto.is_empty() { p.simbolo_de("\u{E711}", Ret::novo(z.dir() - 26., z.y, 24., z.a), 10., letra.com(0.85)) }
        }
        if self.pode_voltar() { let z = desfaz(); if !fora(z) { let q = self.quente(Alvo::Desfazer); p.cheio(z, 5., letra.com(0.08 + 0.1 * q), letra.com(0.12 + 0.1 * q)); p.borda(z, 5., letra.com(0.3), letra.com(0.3), 1.); p.simbolo_de("\u{E7A7}", Ret::novo(z.x + 5., z.y, 22., z.a), 12., letra); p.texto("Desfazer", Ret::novo(z.x + 30., z.y, z.w - 32., z.a), 12., false, false, letra) } }
        let marca = Ret { y: self.selo, ..aba(0) }; if !fora(marca) { estilo::realce(p, marca, 1., marca.x + marca.w / 2., t) }
        for i in 0..quantas(self.n) { let n = da_pos(self.n, i); let (s, ic) = nome_da(n); let r = aba(i); if fora(r) { continue; } let q = if self.n == n { 0. } else { (if t.estilo == Estilo::Mac { 0.18 } else { 0.55 }) * self.quente(Alvo::Pagina(i)) }; estilo::realce(p, r, q, self.luz, t); let c = t.letra_em(if self.n == n { (1. - (self.selo - r.y).abs() / 38.).max(0.) } else { q }); p.simbolo(ic, Ret::novo(r.x + 6., r.y, 22., r.a), c); p.rotulo(s, Ret::novo(r.x + 34., r.y, r.w - 38., r.a), c) } }
        let k = self.virou.map_or(1., |v| (v.elapsed().as_secs_f32() / VIRA).min(1.)); let entra = 1. - (1. - k).powi(3); let corpo = if setup { Ret::novo(1., TOPO, W - 2., A - TOPO - 3.) } else { Ret::novo(LADO + 1., TOPO, W - LADO - 3., A - TOPO - 3.) };
        let desenha = |i: usize, x: &Peca, r: Ret, q: f32| {
            let fraco = if t.estilo == Estilo::Mac { 0.18 } else { 0.5 }; let moldura = |m: bool| { p.cheio(r, 5., letra.com(0.05), letra.com(0.1)); estilo::realce(p, r, if m { 1. } else { fraco * q }, if m { r.x + r.w / 2. } else { self.luz }, t); if !m { p.borda(r, 5., letra.com(0.22), letra.com(0.22), 1.) } t.letra_em(if m { 1. } else { 0. }) };
            match &x.tipo {
                Tipo::Titulo => { p.texto(&x.texto, r, 14.5, true, false, letra); let l = p.largura(&x.texto) * 1.3 + 14.; p.linha(r.x + l, r.y + r.a / 2. + 1., r.dir(), r.y + r.a / 2. + 1., letra.com(0.16 + 0.3 * q), 1.); if x.id != 0 { let w = p.largura("Abrir a página") + 30.; let z = Ret::novo(r.dir() - w, r.y + 1., w, r.a - 2.); p.cheio(z, 5., letra.com(0.1 + 0.12 * q), letra.com(0.14 + 0.12 * q)); p.texto("Abrir a página", Ret::novo(z.x + 9., z.y, w - 12., z.a), 11.5, false, false, letra); p.simbolo_de("\u{E76C}", Ret::novo(z.dir() - 21., z.y, 18., z.a), 9., letra) } } Tipo::Texto => p.rotulo(&x.texto, r, letra.com(0.78)),
                Tipo::Opcao(m) => { let c = moldura(*m); let w = p.largura(&x.texto); let x0 = if self.d.dela.contains(&x.texto) { 13. } else { ((r.w - w) / 2.).max(10.) }; p.rotulo(&x.texto, Ret::novo(r.x + x0, r.y, r.w - x0, r.a), c) }
                Tipo::Tema(n, m) => {
                    let c = moldura(*m); let v = Ret::novo(r.x + 8., r.y + 8., r.w - 16., r.a - 36.); self.foto_em(if setup { 7000 + 100 * (self.n - SETUP) } else { 0 }, *n, v); p.borda(v, 4., letra.com(0.35), letra.com(0.35), 1.);
                    p.rotulo(&x.texto, Ret::novo(r.x + 9., r.base() - 24., r.w - 14., 20.), c)
                }
                Tipo::Guardada(n, m) => {
                    let c = moldura(*m); let v = Ret::novo(r.x + 8., r.y + 8., r.w - 16., r.a - 36.); self.foto_guardada(*n, v); p.borda(v, 4., letra.com(0.35), letra.com(0.35), 1.);
                    p.rotulo(&x.texto, Ret::novo(r.x + 9., r.base() - 24., r.w - 80., 20.), c); if *m { let w = p.largura("em uso"); p.rotulo("em uso", Ret::novo(r.dir() - w - 12., r.base() - 24., w + 4., 20.), c) }
                }
                Tipo::Nome => {
                    let claro = letra.r > 0.5; let f = if claro { Cor::PRETO.com(0.35) } else { b(0.75) }; p.cheio(r, 5., f, f); p.borda(r, 5., letra.com(0.5), letra.com(0.35), 1.); let z = Ret::novo(r.x + 12., r.y, r.w - 20., r.a); let em = |n: usize| if n == 0 { 0. } else { p.largura_de(&self.nome.trecho(0, n), 13.5) }; let (s0, s1) = self.nome.sel();
                    if s0 != s1 { let k = t.orbe_claro.com(0.6); p.cheio(Ret::novo(z.x + em(s0), r.y + 6., em(s1) - em(s0), r.a - 12.), 0., k, k) }
                    if self.nome.texto.is_empty() { p.texto(if self.n == CRIAR { "Nome do tema" } else { "Nome, como Jogo ou Trabalho" }, z, 13.5, false, false, letra.com(0.55)) } else { p.texto(&self.nome.texto, z, 13.5, false, false, letra) } let cx = z.x + em(self.nome.cur) + 0.5; p.linha(cx, r.y + 7., cx, r.base() - 7., letra, 1.2)
                }
                Tipo::Obra => { if let Some(o) = &self.d.obra { let c = Config { borrao: None, transparencia: None, icone_inicio: None, tema: String::new(), ..self.d.cfg.clone() }; self.retrato(6000, &o.tema.escrito(), &o.tema, &c, None, r) } p.borda(r, 4., letra.com(0.35), letra.com(0.35), 1.) }
                Tipo::Palco => self.palco(r),
                Tipo::Cabeca(q) => { p.texto(&x.texto, Ret::novo(r.x, r.y, r.w, 32.), 24., true, false, letra); p.texto(q, Ret::novo(r.x + 1., r.y + 31., r.w, 20.), 13.5, false, false, letra.com(0.75)) }
                Tipo::Vitrine(k, q) => { p.cheio(r, 8., letra.com(0.07), letra.com(0.12)); p.borda(r, 8., letra.com(0.28), letra.com(0.16), 1.); let z = Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 53.); self.vitrine(*k, z); p.borda(z, 4., letra.com(0.3), letra.com(0.3), 1.); p.texto(&x.texto, Ret::novo(r.x + 11., r.base() - 44., r.w - 18., 20.), 13.5, true, false, letra); p.texto(q, Ret::novo(r.x + 11., r.base() - 25., r.w - 18., 18.), 11.5, false, false, letra.com(0.75)) }
                Tipo::Dica(ic, q) => { p.cheio(r, 8., letra.com(0.07), letra.com(0.12)); p.borda(r, 8., letra.com(0.28), letra.com(0.16), 1.); p.simbolo_de(ic, Ret::novo(r.x + 10., r.y, 40., r.a), 21., letra); p.texto(&x.texto, Ret::novo(r.x + 60., r.y + 9., r.w - 66., 20.), 13.5, true, false, letra); p.texto(q, Ret::novo(r.x + 60., r.y + 29., r.w - 66., 18.), 11.5, false, false, letra.com(0.75)) }
                Tipo::Icone(q, m) => { let c = moldura(*m); if let Some(b) = Icone::TODOS.iter().position(|i| i.0 == *q).and_then(|i| self.icones.get(i)) { p.imagem(b, Ret::novo(r.x + r.w / 2. - 28., r.y + 7., 56., 56.), 1.) } let w = p.largura(&x.texto); p.rotulo(&x.texto, Ret::novo(r.x + (r.w - w) / 2., r.base() - 26., w + 4., 20.), c) }
                Tipo::Menu(k, m) => { let c = moldura(*m); crate::inicio::miniatura(p, Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.), *k, t); p.texto(&x.texto, Ret::novo(r.x + 4., r.base() - 24., r.w - 8., 20.), 11.5, false, true, c) }
                Tipo::Move(k, sai, m) => { let c = moldura(*m); self.tela(Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.), |z| { let (al, dy, ab) = crate::inicio::amostra(*k, self.vai(i, *sai), *sai); let h = z.a * 0.66 * ab; let f = Ret::novo(z.x + 5., z.base() - 8. - h + dy * 0.35, 40., h); if al > 0.02 && h > 1. { p.cheio(f, 2.5, t.vidro.com(0.9 * al), t.orbe_escuro.com(0.9 * al)); p.borda(f, 2.5, b(0.9 * al), b(0.5 * al), 1.) } }); p.texto(&x.texto, Ret::novo(r.x + 3., r.base() - 24., r.w - 6., 20.), 11., false, true, c) }
                Tipo::Solto(k, m) => { let c = moldura(*m); let z = Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.); p.cheio(z, 4., Cor { r: 0.36, g: 0.66, b: 0.92, a: 1. }, Cor { r: 0.52, g: 0.76, b: 0.6, a: 1. }); self.solto(*k, Ret::novo(z.x + 6., z.y + 4., z.w - 12., z.a - 8.)); p.borda(z, 4., Cor::PRETO.com(0.35), Cor::PRETO.com(0.35), 1.); p.texto(&x.texto, Ret::novo(r.x + 3., r.base() - 24., r.w - 6., 20.), 11.5, false, true, c) }
                Tipo::Troca(k, m) => { let c = moldura(*m); let gira = if self.sobre == Alvo::Peca(i) && self.hwnd_vivo() { let s = self.desde.elapsed().as_secs_f32() / 0.9; s.floor() + { let q = (s.fract() / 0.45).min(1.); q * q * (3. - 2. * q) } } else { 0. }; self.tela(Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.), |z| crate::troca::miniatura(p, z, *k, gira, t)); p.texto(&x.texto, Ret::novo(r.x + 3., r.base() - 24., r.w - 6., 20.), 11.5, false, true, c) }
                Tipo::Mini(k, m) => { let c = moldura(*m); self.tela(Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.), |z| { let vivo = self.sobre == Alvo::Peca(i) && self.hwnd_vivo(); let l = if vivo { encolhe(*k, self.vai(i, true), z) } else { encolhe(*k, 0., z).into_iter().map(|(f, _)| (f, 0.3)).chain(encolhe(*k, 0.5, z)).collect() }; for (f, al) in l { p.cheio(f, 2., b(0.95 * al), Cor { r: 0.82, g: 0.9, b: 0.97, a: 0.95 * al }); p.cheio(Ret { a: f.a.min(5.), ..f }, 2., t.orbe_claro.com(al), t.orbe_escuro.com(al)) } }); p.texto(&x.texto, Ret::novo(r.x + 3., r.base() - 24., r.w - 6., 20.), 11., false, true, c) }
                Tipo::Chave(m, vale) => {
                    let mac = t.estilo == Estilo::Mac; let (bola, k, s) = self.chave(i, x.id, *m); p.cheio(r, 7., letra.com(0.05), letra.com(0.09)); if q > 0.01 { p.cheio(r, 7., letra.com(0.07 * q), letra.com(0.05 * q)); p.dentro(r, 7., || p.halo(self.luz, r.base(), 120., 26., t.luz, 0.35 * q)) }
                    let aceso = if mac { Cor { r: 0.2, g: 0.78, b: 0.35, a: 1. } } else { t.orbe_claro.com(1.) }; let c = Cor { a: v_a(letra.a * 0.2, 0.85, bola), ..if bola > 0.5 { aceso } else { letra } }; let c = if *vale { c } else { letra.com(0.16) }; p.borda(r, 7., c, c, if *vale { 1. + 0.4 * bola } else { 1. });
                    p.camada(r, if *vale { 1. } else { 0.5 }, || {
                        amostra::cena(p, x.id, k, s, Ret::novo(r.x + 6., r.y + 6., CENA, CARTAO - 12.), t); let tx = r.x + CENA + 20.; p.rotulo(&x.texto, Ret::novo(tx, r.y + 7., TEXTO, 24.), letra); p.texto(if *vale { amostra::textos(x.id).1 } else { amostra::pede(x.id) }, Ret::novo(tx, r.y + 30., TEXTO, 20.), 12., false, false, letra.com(0.75));
                        let z = Ret::novo(r.dir() - 58., r.y + (r.a - 24.) / 2., 46., 24.); let s = if !*vale { if x.id == RENTE { "" } else { "Clique para ligar" } } else if *m { "Ligado" } else { "Desligado" }; let w = p.largura_de(s, 12.); p.texto(s, Ret::novo(z.x - w - 9., z.y, w + 4., 24.), 12., *m && *vale, false, letra.com(if *m { 0.95 } else { 0.6 }));
                        p.cheio(z, 12., letra.com(0.25), letra.com(0.15)); if bola > 0. { let (c1, c2) = if mac { (aceso, aceso) } else { (t.orbe_claro, t.orbe_escuro) }; p.cheio(z, 12., c1.com(bola), c2.com(bola)) } p.cheio(Ret::novo(z.x + 4., z.y + 2., z.w - 8., 9.), 4.5, b(0.5), b(0.05)); p.borda(z, 12., letra.com(0.45), letra.com(0.45), 1.);
                        let cx = z.x + 12. + (z.w - 24.) * bola; let g = 9.5 + if self.segura == Alvo::Peca(i) { 1.2 } else { 0.8 * q }; p.bola(cx, z.y + 12., g, g, 2., b(1.), Cor { r: 0.8, g: 0.85, b: 0.9, a: 1. }); p.elipse(cx, z.y + 12., g, g, Cor::PRETO.com(0.35), 1.)
                    })
                }
                Tipo::Feitio(e, m) => {
                    let c = moldura(*m); let z = Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.); let k = 6100 + x.id - OBRA_ESTILO;
                    if let Some(o) = &self.d.obra {
                        // enquanto uma cor e arrastada, os cartoes esperam: refazer todos a cada passo pesaria
                        let velha = self.puxa.and_then(|_| self.fotos.borrow().1.get(&k).map(|f| f.0.clone())); let q = Tema { estilo: *e, borrao: e.borrao(), nome: String::new(), ..o.tema.clone() }; let c = Config { borrao: None, transparencia: None, icone_inicio: None, tema: String::new(), ..self.d.cfg.clone() }; self.retrato_de(k, &velha.unwrap_or_else(|| q.escrito()), &q, &c, None, z, 420.)
                    } p.borda(z, 4., letra.com(0.35), letra.com(0.35), 1.); p.texto(&x.texto, Ret::novo(r.x + 3., r.base() - 24., r.w - 6., 20.), 11., false, true, c)
                }
                Tipo::Amostra(k, m) => { let c = moldura(*m); let vivo = self.sobre == Alvo::Peca(i) && self.hwnd_vivo(); amostra::escolha(p, *k, vivo, self.desde.elapsed().as_secs_f32(), Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.), t); p.texto(&x.texto, Ret::novo(r.x + 3., r.base() - 24., r.w - 6., 20.), 11.5, false, true, c) }
                Tipo::Vidro7(k, m) => {
                    if *m || q > 0.01 { estilo::realce(p, r, if *m { 1. } else { fraco * q }, r.x + r.w / 2., t) } let z = Ret::novo(r.x + (r.w - 50.) / 2., r.y + 7., 50., 48.); let f = |c: f32| c * k.a + (1. - k.a); let c = Cor { r: f(k.r), g: f(k.g), b: f(k.b), a: 1. };
                    p.cheio(z, 5., c, c); p.dentro(z, 5., || { p.cheio(Ret { a: z.a * 0.5, ..z }, 0., b(0.55), b(0.18)); p.halo(z.x + z.w * 0.7, z.base(), z.w * 0.7, z.a * 0.55, Cor::BRANCO, 0.45) }); p.borda(z, 5., Cor::PRETO.com(0.45), Cor::PRETO.com(0.45), 1.); p.borda(Ret::novo(z.x + 1., z.y + 1., z.w - 2., z.a - 2.), 4., b(0.85), b(0.45), 1.);
                    p.texto(&x.texto, Ret::novo(r.x - 3., r.base() - 25., r.w + 6., 18.), 11.5, false, true, t.letra_em(if *m { 1. } else { 0. }))
                }
                Tipo::Faixa(v, l) => {
                    let k = trilho(r); let cx = k.x + k.w * *v as f32 / 100.; let w = k.w / (l.len() - 1) as f32; p.dentro(k, 4., || for (i, c) in l.windows(2).enumerate() { p.deitado(Ret::novo(k.x + i as f32 * w, k.y, w + 0.5, k.a), c[0], c[1]) }); p.borda(k, 4., letra.com(0.45), letra.com(0.45), 1.);
                    let z = Ret::novo(cx - 5.5, k.y - 6., 11., 20.); p.halo(cx, k.y + 4., 20., 20., t.luz, 0.7 * q); p.cheio(z, 3., b(1.), Cor { r: 0.8, g: 0.86, b: 0.93, a: 1. }); p.borda(z, 3., Cor::PRETO.com(0.5), Cor::PRETO.com(0.5), 1.); p.rotulo(&x.texto, Ret::novo(k.dir() + 18., r.y, 50., r.a), letra)
                }
                Tipo::Barra(v) => { let k = trilho(r); let cx = k.x + k.w * *v as f32 / 100.; p.cheio(k, 4., letra.com(0.3), letra.com(0.15)); p.cheio(Ret { w: (cx - k.x).max(1.), ..k }, 4., t.orbe_claro.com(1.), t.orbe_escuro.com(1.)); p.borda(k, 4., letra.com(0.4), letra.com(0.4), 1.); p.halo(cx, k.y + 4., 20., 20., t.luz, 0.7 * q); p.bola(cx, k.y + 4., 10., 10., 3., b(1.), Cor { r: 0.75, g: 0.83, b: 0.92, a: 1. }); p.elipse(cx, k.y + 4., 10., 10., Cor::PRETO.com(0.4), 1.); p.rotulo(&x.texto, Ret::novo(k.dir() + 18., r.y, 50., r.a), letra) }
            }
        };
        let desenha = |i: usize, x: &Peca, r: Ret, q: f32| {
            desenha(i, x, r, q); if escolhido(&x.tipo) {
                let mac = t.estilo == Estilo::Mac; let (c1, c2) = if mac { (Cor { r: 0.04, g: 0.48, b: 1., a: 1. }, Cor { r: 0.04, g: 0.42, b: 0.88, a: 1. }) } else { (t.orbe_claro.com(1.), t.orbe_escuro.com(1.)) }; p.borda(Ret::novo(r.x + 0.5, r.y + 0.5, r.w - 1., r.a - 1.), 5., c1, c1, 2.); let (cx, cy) = (r.dir() - 13., r.y + 13.);
                p.disco(cx, cy, 10.5, 10.5, Cor::PRETO.com(0.25), Cor::PRETO.com(0.25)); p.disco(cx, cy, 9.5, 9.5, b(1.), b(1.)); p.disco(cx, cy, 8., 8., c1, c2); for (a, d) in [((-3.6, 0.2), (-1., 2.9)), ((-1., 2.9), (3.8, -2.7))] { p.linha(cx + a.0, cy + a.1, cx + d.0, cy + d.1, Cor::PRETO.com(0.45), 3.2) } for (a, d) in [((-3.6, 0.2), (-1., 2.9)), ((-1., 2.9), (3.8, -2.7))] { p.linha(cx + a.0, cy + a.1, cx + d.0, cy + d.1, b(1.), 2.) }
            }
        };
        let some = |r: Ret| r.base() < TOPO || r.y > A; let anda = (entra < 1. || self.rol != self.rol_fim) && self.virada.is_none() && self.puxa.is_none(); let perto = |v: f32| (v * e).round() / e; let empurra = 26. * (1. - entra);
        // rolando ou virando a pagina, as pecas vem prontas de uma folha comprida, que ganha cada uma na primeira vez que aparece; a do mouse e feita na hora
        let folha = if anda { self.enrolar(some, &desenha) } else { *self.rolo.borrow_mut() = None; None };
        p.dentro(corpo, 0., || p.camada(corpo, entra, || if let Some((b, alta)) = &folha {
            let topo = A.min(alta - self.rol); p.carimbo(b, Ret::novo(0., perto(self.rol), W, topo), Ret::novo(perto(empurra), 0., W, topo), 1.); if let Alvo::Peca(i) = self.sobre { if let Some(x) = self.pecas.get(i) { let r = self.onde(x); if !some(r) { desenha(i, x, Ret { x: r.x + perto(empurra), y: x.r.y - perto(self.rol), ..r }, self.quente(self.sobre)) } } }
        } else { for (i, x) in self.pecas.iter().enumerate() { let r = self.onde(x); if fora(r) || some(r) { continue; } desenha(i, x, Ret { x: r.x + empurra, ..r }, self.quente(Alvo::Peca(i))) } }));
        let s = self.sobra(); if s > 0. { let h = A - TOPO - 16.; let l = h * h / (h + s); p.cheio(Ret::novo(W - 11., TOPO + 6. + (h - l) * self.rol / s, 5., l), 2.5, letra.com(0.4), letra.com(0.3)) }
        p.terminar_area();
    }
    /// A folha da pagina, com o que ja apareceu, e a altura dela.
    fn enrolar(&self, some: impl Fn(Ret) -> bool, desenha: &impl Fn(usize, &Peca, Ret, f32)) -> Option<(ID2D1Bitmap, f32)> {
        let p = &self.pincel; let alta = A + self.sobra(); let mut g = self.rolo.borrow_mut(); let mao = if let Alvo::Peca(i) = self.sobre { i } else { usize::MAX };
        if g.as_ref().is_some_and(|g| g.1.len() != self.pecas.len() || g.1.get(mao) == Some(&true)) { *g = None } if g.is_none() { *g = Some((p.rolo(W, alta)?, vec![false; self.pecas.len()])) }
        let (c, tem) = g.as_mut()?; p.no_rolo(c, || for (i, x) in self.pecas.iter().enumerate() { if !tem[i] && i != mao && !some(self.onde(x)) { tem[i] = true; desenha(i, x, x.r, 0.) } }).map(|b| (b, alta))
    }
    /// Andamento da amostra: repete enquanto o mouse esta em cima; parada, mostra a janela inteira.
    fn vai(&self, i: usize, sai: bool) -> f32 { if self.sobre != Alvo::Peca(i) || !self.hwnd_vivo() { return if sai { 0. } else { 1. }; } let q = (self.desde.elapsed().as_secs_f32() % 1.5 - 0.15).max(0.) / 0.6; q.min(1.) }
    fn hwnd_vivo(&self) -> bool { !self.hwnd.is_invalid() }
    fn anima(&self) -> bool { matches!(self.sobre, Alvo::Peca(i) if matches!(self.pecas.get(i).map(|p| &p.tipo), Some(Tipo::Move(..) | Tipo::Mini(..) | Tipo::Troca(..) | Tipo::Chave(..) | Tipo::Amostra(..)))) || self.virada.is_some() || self.festa() }
    /// Posicao do botao da chave, a cena (0 desligada, 1 ligada) e os segundos dela. Com o mouse em cima, a cena compara os dois estados; logo apos um clique, fica no novo.
    fn chave(&self, i: usize, id: usize, m: bool) -> (f32, f32, f32) {
        let real = if m { 1. } else { 0. }; let virou = self.virada.filter(|v| v.0 == id).map(|v| v.1.elapsed().as_secs_f32()); let bola = virou.map_or(real, |q| { let k = 1. - (1. - (q / 0.2).min(1.)).powi(3); if m { k } else { 1. - k } });
        if self.sobre != Alvo::Peca(i) || !self.hwnd_vivo() { return (bola, bola, 1.1); } let s = self.desde.elapsed().as_secs_f32(); if virou.is_some() { return (bola, bola, s); } let c = s % 3.2; (bola, ((c - 0.5) / 0.3).clamp(0., 1.) - ((c - 2.9) / 0.3).clamp(0., 1.), (c - 0.5).max(0.))
    }
    /// Segundos desde que as boas-vindas abriram; nas imagens de teste, um instante parado.
    fn hora(&self) -> f32 { if self.hwnd_vivo() { self.nasceu.elapsed().as_secs_f32() } else { 4.4 } }
    /// As boas-vindas se mexem sozinhas, mas so enquanto a pessoa esta nelas.
    fn festa(&self) -> bool { (SETUP..=SETUP + 1).contains(&self.n) && self.hwnd_vivo() && self.firme.is_none() && unsafe { !IsIconic(self.hwnd).as_bool() && (GetForegroundWindow() == self.hwnd || self.nasceu.elapsed().as_secs() < 30) } }
    /// Abertura: ceu com bolhas e uma tela por onde os temas passam.
    fn palco(&self, r: Ret) {
        let (p, s) = (&self.pincel, self.hora()); let b = |a: f32| Cor::BRANCO.com(a); let c = |h: u32| { let f = |d: u32| ((h >> d) & 255) as f32 / 255.; Cor { r: f(16), g: f(8), b: f(0), a: 1. } };
        // o que nao se mexe e desenhado uma vez so
        let fixo = |r: Ret| {
        p.dentro(r, 0., || {
            p.cheio(r, 0., c(0x0B4FA8), c(0x3FC3E8)); for (i, (x, y, l, al)) in [(0.08, 1.02, 330., 0.5), (0.72, 0.4, 380., 0.34), (0.98, 1., 260., 0.4), (0.3, -0.05, 300., 0.2)].into_iter().enumerate() { p.halo(r.x + r.w * x, r.y + r.a * y, l, l * 0.62, if i == 0 { c(0x8CF0B0) } else { Cor::BRANCO }, al) }
        });
        let escreve = |t: &str, z: Ret, tam: f32, forte: bool, a: f32| { p.texto(t, Ret { y: z.y + 1.5, ..z }, tam, forte, false, Cor { r: 0., g: 0.14, b: 0.34, a: 0.5 * a }); p.texto(t, z, tam, forte, false, b(a)) };
        let q = &Tema { orbe_claro: c(0x9EED59), orbe_escuro: c(0x0F7329), luz: Cor::BRANCO, ..self.d.tema.clone() }; p.halo(66., r.y + 72., 70., 70., Cor::BRANCO, 0.35); p.orbe(66., r.y + 72., 76., q); escreve("Lumaero", Ret::novo(118., r.y + 48., 260., 46.), 34., true, 1.);
        escreve("Seu Windows inteiro,", Ret::novo(28., r.y + 142., 370., 40.), 29., true, 1.); escreve("do jeito que você quiser.", Ret::novo(28., r.y + 180., 370., 40.), 29., true, 1.);
        escreve("Barras de todas as épocas, versões revitalizadas", Ret::novo(29., r.y + 236., 370., 22.), 14.5, false, 0.95); escreve("e estilos novos que só existem aqui.", Ret::novo(29., r.y + 258., 370., 22.), 14.5, false, 0.95);
        let (mut x, mut y) = (28., r.y + 306.); for (ic, t) in [("\u{E790}", "24 temas"), ("\u{E8FC}", "Menu Iniciar"), ("\u{E7C4}", "Alt+Tab"), ("\u{E7C9}", "Animações"), ("\u{E8D6}", "Música"), ("\u{E75A}", "Ilha"), ("\u{E771}", "Crie o seu")] { let w = p.largura_de(t, 13.) + 46.; if x + w > 392. { x = 28.; y += 42. } let z = Ret::novo(x, y, w, 33.); p.cheio(z, 16.5, b(0.34), b(0.12)); p.borda(z, 16.5, b(0.75), b(0.3), 1.); p.simbolo_de(ic, Ret::novo(x + 8., y, 26., 33.), 14., b(1.)); p.texto(t, Ret::novo(x + 36., y, w - 38., 33.), 13., false, false, b(1.)); x += w + 8. }
        };
        let ch = (idioma::t("Animações").to_string(), (r.w * self.e) as i32); if self.cenario.borrow().as_ref().is_none_or(|f| f.0 != ch) { *self.cenario.borrow_mut() = p.rolo(W, A).and_then(|c| p.no_rolo(&c, || fixo(Ret { x: 1., y: TOPO, ..r }))).map(|b| (ch, b)) }
        match &*self.cenario.borrow() { Some((_, f)) => p.carimbo(f, Ret::novo(1., TOPO, r.w, r.a), r, 1.), None => fixo(r) }
        p.dentro(r, 0., || {
            for i in 0..13 { let f = i as f32; let d = 5. + (f * 7.3) % 15.; let k = ((s * (0.022 + 0.011 * (f * 1.7).sin().abs())) + f * 0.137) % 1.; let (cx, cy) = (r.x + r.w * ((f * 0.0831 + 0.04) % 1.) + 9. * (s * 0.8 + f).sin(), r.base() + d - (r.a + 2. * d) * k); let v = if cx < 405. { 0.22 } else { 1. }; p.bola(cx, cy, d, d, 0., b(0.28 * v), b(0.05 * v)); p.elipse(cx, cy, d, d, b(0.55 * v), 1.); p.disco(cx - d * 0.35, cy - d * 0.4, d * 0.22, d * 0.16, b(0.95 * v), b(0.6 * v)) }
        });
        // a tela: moldura, imagem do tema e pe
        let z = Ret::novo(424., r.y + 78., 444., 262.); let (cx, base) = (z.x + z.w / 2., z.base() + 10.); p.halo(cx, base + 52., 210., 22., Cor::PRETO, 0.3); p.poligono(&[(cx - 34., base), (cx + 34., base), (cx + 46., base + 40.), (cx - 46., base + 40.)], c(0xC9D6E2), c(0x7C8FA3)); p.cheio(Ret::novo(cx - 82., base + 38., 164., 9.), 4.5, c(0xF2F7FB), c(0x93A5B8));
        let m = Ret::novo(z.x - 10., z.y - 10., z.w + 20., z.a + 20.); p.cheio(m, 12., c(0x3A4653), c(0x0C1117)); p.borda(m, 12., b(0.75), b(0.2), 1.2);
        let l: Vec<usize> = DESFILE.iter().filter_map(|n| self.d.temas.iter().position(|t| t.nome == *n)).collect(); if l.is_empty() { return; } let k = (s / 3.2) as usize; let e = ((s % 3.2 - 2.5) / 0.7).clamp(0., 1.); let e = e * e * (3. - 2. * e); let (a, d) = (l[k % l.len()], l[(k + 1) % l.len()]);
        p.dentro(z, 4., || { self.foto_em(7000, a, Ret { x: z.x - z.w * e, ..z }); if e > 0. { self.foto_em(7000, d, Ret { x: z.x + z.w * (1. - e), ..z }) } p.poligono(&[(z.x, z.y), (z.x + z.w * 0.52, z.y), (z.x + z.w * 0.3, z.base()), (z.x, z.base())], b(0.16), b(0.02)) }); p.borda(z, 4., Cor::PRETO.com(0.6), Cor::PRETO.com(0.6), 1.);
        let n = &self.d.temas[if e > 0.5 { d } else { a }].nome; let w = p.largura_de(n, 13.) + 32.; let t = Ret::novo(cx - w / 2., base + 60., w, 27.); p.cheio(t, 13.5, b(0.4), b(0.16)); p.borda(t, 13.5, b(0.8), b(0.35), 1.); p.texto(n, t, 13., false, true, b(1.))
    }
    /// Cada funcao em movimento, com os desenhos de verdade.
    fn vitrine(&self, k: u8, z: Ret) {
        let (p, t, s) = (&self.pincel, &self.d.tema, self.hora()); let vez = |n: usize, cada: f32| (s / cada + k as f32 * 0.31) as usize % n; let anda = (s + k as f32 * 0.37) % 2.4;
        // as cenas foram feitas para cartoes menores: aqui elas crescem inteiras
        let grande = |f: &dyn Fn(Ret)| { let (g, cx, cy) = (1.55, z.x + z.w / 2., z.y + z.a / 2.); let m = Ret::novo(cx - z.w / g / 2., cy - z.a / g / 2., z.w / g, z.a / g); p.dentro(z, 4., || p.posto(0., 0., g, cx, cy, || f(m))) };
        match k {
            0 => { let l: Vec<usize> = ["Windows XP", crate::tema::PADRAO, "Mac Claro", "Neon Roxo", "Windows 10"].iter().filter_map(|n| self.d.temas.iter().position(|t| t.nome == *n)).collect(); if !l.is_empty() { let i = l[vez(l.len(), 2.)]; let c = serde_json::to_string(&self.d.cfg.altura).unwrap_or_default(); self.retrato_de(7100 + i, &c, &self.d.temas[i], &self.d.cfg, None, z, 520.) } }
            1 => { p.cheio(z, 4., Cor { r: 0.4, g: 0.7, b: 0.93, a: 1. }, Cor { r: 0.3, g: 0.6, b: 0.36, a: 1. }); crate::inicio::miniatura(p, z, [MenuIni::Win7, MenuIni::Launchpad, MenuIni::Win11, MenuIni::Metro, MenuIni::Xp, MenuIni::Bolhas][vez(6, 2.)], t) }
            2 => { let q = s / 1.1; let q = q.floor() + { let q = (q.fract() / 0.45).min(1.); q * q * (3. - 2. * q) }; self.tela(z, |z| crate::troca::miniatura(p, z, [Formato::Cartoes, Formato::Roleta, Formato::Leque, Formato::Capas][vez(4, 4.4)], q, t)) }
            3 => { let q = if anda < 1.2 { (anda - 0.3) / 0.7 } else { 1. - (anda - 1.4) / 0.7 }.clamp(0., 1.); self.tela(z, |z| for (f, al) in encolhe([AoMinimizar::Genio, AoMinimizar::Elastico, AoMinimizar::Tiras, AoMinimizar::Win11][vez(4, 2.4)], q, z) { p.cheio(f, 2., Cor::BRANCO.com(0.95 * al), Cor { r: 0.82, g: 0.9, b: 0.97, a: 0.95 * al }); p.cheio(Ret { a: f.a.min(6.), ..f }, 2., t.orbe_claro.com(al), t.orbe_escuro.com(al)) }) }
            4 => { p.cheio(z, 4., Cor { r: 0.36, g: 0.66, b: 0.92, a: 1. }, Cor { r: 0.52, g: 0.76, b: 0.6, a: 1. }); self.solto([Forma::Vinil, Forma::Fita, Forma::Vidro, Forma::Bolso, Forma::Cd][vez(5, 2.2)], Ret::novo(z.x + 8., z.y + 5., z.w - 16., z.a - 10.)) }
            5 => { let l: Vec<Luz> = Luz::TODOS.iter().map(|l| l.0).filter(|l| !matches!(l, Luz::Nada | Luz::Original)).collect(); grande(&|z| amostra::escolha(p, Que::Luz(l[vez(l.len(), 2.4)]), true, s, z, t)) }
            6 => { let c = s % 3.6; let q = ((c - 0.6) / 0.4).clamp(0., 1.) - ((c - 3.) / 0.4).clamp(0., 1.); grande(&|z| { amostra::cena(p, 254, q, c, z, t); }) } 7 => grande(&|z| { amostra::cena(p, MANDOS, 1., s % 3.2, z, t); }),
            _ => grande(&|z| amostra::escolha(p, Que::Enfeite([Cena::Bolhas, Cena::Grama, Cena::Aurora][vez(3, 2.4)]), true, s, z, t)),
        }
    }
    /// Uma tela pequena com ceu e barra.
    fn tela(&self, z: Ret, f: impl FnOnce(Ret)) { let (p, t) = (&self.pincel, &self.d.tema); p.dentro(z, 4., || { p.cheio(z, 4., Cor { r: 0.4, g: 0.7, b: 0.93, a: 1. }, Cor { r: 0.36, g: 0.62, b: 0.36, a: 1. }); f(z); let c = Ret::novo(z.x, z.base() - 7., z.w, 7.); p.cheio(c, 0., t.vidro.com(0.75), t.vidro.com(0.9)); p.disco(c.x + 6., c.y + 3.5, 2.5, 2.5, t.orbe_claro, t.orbe_escuro) }); p.borda(z, 4., Cor::PRETO.com(0.35), Cor::PRETO.com(0.35), 1.) }
}
const VIRA: f32 = 0.24;
fn v_a(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
/// Esboco de cada jeito de minimizar: os pedacos da janelinha e a transparencia deles.
fn encolhe(k: AoMinimizar, q: f32, z: Ret) -> Vec<(Ret, f32)> {
    let (w, h) = (z.w * 0.46, z.a * 0.58); let (cx, cy) = (z.x + z.w * 0.5, z.y + z.a * 0.42); let (fx, fy) = (z.x + z.w * 0.3, z.base() - 4.); let e = q * q * (3. - 2. * q); let v = |a: f32, b: f32, k: f32| a + (b - a) * k; let no = |x: f32, y: f32, l: f32, a: f32, al: f32| vec![(Ret::novo(x - l / 2., y - a / 2., l.max(0.5), a.max(0.5)), al.clamp(0., 1.))];
    if q <= 0. { return no(cx, cy, w, h, 1.); }
    match k {
        AoMinimizar::Nada => no(cx, v(cy, fy, e), w * (1. - 0.6 * e), h * (1. - 0.6 * e), 1. - e), AoMinimizar::Win7 => no(cx, cy + 14. * e, w * (1. - 0.3 * e), h * (1. - 0.3 * e), 1. - e),
        AoMinimizar::Elastico => { let s = (1. + 0.35 * (q * 7.).sin() * (1. - q)) * (1. - e); no(v(cx, fx, e), v(cy, fy, e), w * s, h * (2. * (1. - e) - s).max(0.), 1.) }
        AoMinimizar::Arco => no(v(cx, fx, e), v(cy, fy, e) - 14. * (e * std::f32::consts::PI).sin(), w * (1. - e), h * (1. - e), 1.),
        AoMinimizar::Tv => { let (a, b) = ((q * 2.).min(1.), (q * 2. - 1.).max(0.)); no(cx, cy, w * (1. - b), v(h, 1.5, a), 1.) }
        AoMinimizar::Queda => no(cx, cy + z.a * 1.2 * q * q, w, h, 1.), AoMinimizar::Dissolver => no(cx, cy, w, h, 1. - q),
        AoMinimizar::Persiana => (0..5).map(|i| (Ret::novo(cx - w / 2., cy - h / 2. + h * i as f32 / 5., w, (h / 5. * (1. - e)).max(0.3)), 1. - e * 0.3)).collect(),
        AoMinimizar::Tiras => (0..5).map(|i| { let k = ((q * 1.6 - i as f32 * 0.15) / 1.).clamp(0., 1.); (Ret::novo(cx - w / 2. + w * i as f32 / 5., cy - h / 2. + z.a * k * k, w / 5., h), 1.) }).collect(),
        // sugada: as fatias de baixo chegam antes
        AoMinimizar::Genio | AoMinimizar::Liquido => (0..10).map(|i| { let u = i as f32 / 9.; let k = (q * 1.7 - (1. - u) * 0.7).clamp(0., 1.); let k = k * k * (3. - 2. * k); let y = v(cy - h / 2. + h * u, fy, k); (Ret::novo(v(cx, fx, k) - w * (1. - k) / 2., y - h / 20., (w * (1. - k)).max(1.), h / 9.), 1.) }).collect(),
        AoMinimizar::Xp => no(v(cx, fx, q), v(cy - h * 0.42, fy, q), w * (1. - 0.75 * q), h * 0.16, 1.),
        _ => no(v(cx, fx, e), v(cy, fy, e), w * (1. - e), h * (1. - e), 1. - e * 0.4),
    }
}
fn fecha() -> Ret { Ret::novo(W - 54., 3., 47., 20.) }
fn baixa() -> Ret { Ret::novo(W - 84., 3., 29., 20.) }
fn aba(i: usize) -> Ret { Ret::novo(10., TOPO + 44. + i as f32 * 32. + GRUPOS.iter().filter(|g| i >= **g).count() as f32 * 9., LADO - 20., 30.) }
fn lupa() -> Ret { Ret::novo(10., TOPO + 6., LADO - 20., 30.) }
fn desfaz() -> Ret { Ret::novo(W - 188., 5., 94., 24.) }
/// Lugar de cada pagina na janela: lista ao lado ou, nas boas-vindas, pontos no rodape.
fn aba_de(n: usize, i: usize) -> Ret { if n >= SETUP { Ret::novo(26. + i as f32 * 24., A - 40., 24., 24.) } else { aba(i) } }
fn trilho(r: Ret) -> Ret { Ret::novo(r.x + 12., r.y + r.a / 2. - 4., r.w - 84., 8.) }

enum Feito { Nada, Fechar, Baixar, Aplicar(usize), /// Uma opcao e o que ela precisava ter ligado.
    Varios(Vec<usize>), Vidro(usize, u8, bool) }
pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (px, py) = ((l.0 & 0xffff) as i16 as f32, (l.0 >> 16 & 0xffff) as i16 as f32); let xy = |j: &Janela| (px / j.e, py / j.e);
    let f = match m {
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => { if com(|j| { let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(hw, &mut ps); if j.firme.is_none() { j.pintar(Some(ps.rcPaint)) } let p = j.firme.as_ref().unwrap_or(&j.pincel.sup); let _ = BitBlt(dc, 0, 0, p.w, p.a, Some(p.dc), 0, 0, SRCCOPY); let _ = EndPaint(hw, &ps); }).is_none() { return DefWindowProcW(hw, m, wp, l); } None }
        WM_MOVE | WM_SIZE => { com(|j| { if IsIconic(hw).as_bool() { return j.vidro.esconder(); } let mut r = RECT::default(); let _ = GetWindowRect(hw, &mut r); j.vidro.mover(r) }); crate::vidro::nossa_mexeu(hw); if m == WM_SIZE && !crate::efeito::animando(hw.0 as isize) { soltar(hw) } None }
        // o topo arrasta a janela
        WM_NCHITTEST => { let mut r = RECT::default(); let _ = GetWindowRect(hw, &mut r); let topo = com(|j| { let (x, y) = ((px - r.left as f32) / j.e, (py - r.top as f32) / j.e); y < TOPO && !fecha().tem(x, y) && !baixa().tem(x, y) && !(j.pode_voltar() && desfaz().tem(x, y)) }); return LRESULT(if topo == Some(true) { HTCAPTION } else { HTCLIENT } as isize); }
        WM_SETCURSOR if l.0 as u32 & 0xffff == HTCLIENT => {
            let mut q = POINT::default(); let _ = GetCursorPos(&mut q); let _ = ScreenToClient(hw, &mut q);
            let c = com(|j| match j.puxa.map_or_else(|| j.alvo(q.x as f32 / j.e, q.y as f32 / j.e), Alvo::Peca) { Alvo::Nada => IDC_ARROW, Alvo::Busca => IDC_IBEAM, Alvo::Peca(i) if matches!(j.pecas[i].tipo, Tipo::Barra(_) | Tipo::Faixa(..)) => IDC_SIZEWE, Alvo::Peca(i) if j.pecas[i].tipo == Tipo::Nome => IDC_IBEAM, _ => IDC_HAND }).unwrap_or(IDC_ARROW); win::ponteiro(c); return LRESULT(1);
        }
        WM_MOUSEWHEEL => { com(|j| { let d = (wp.0 >> 16) as i16 as f32 / 120. * 76.; j.rol_fim = (j.rol_fim - d).clamp(0., j.sobra()); j.tique() }); None }
        WM_TIMER => { com(|j| {
            let k = (j.desde.elapsed().as_secs_f32() / 0.14).min(1.); j.calor = k; j.sujar(j.sobre); j.quadro = j.quadro.wrapping_add(1); if j.quadro % 3 == 0 && j.festa() { for i in 0..j.pecas.len() { if matches!(j.pecas[i].tipo, Tipo::Palco | Tipo::Vitrine(..)) { j.sujar(Alvo::Peca(i)) } } } if let Some((id, q)) = j.virada { if let Some(i) = j.pecas.iter().position(|p| p.id == id) { j.sujar(Alvo::Peca(i)) } if q.elapsed().as_secs_f32() > 1.4 { j.virada = None; j.desde = Instant::now() } }
            let (a, b) = (aba_de(j.n, pos(j.n)).y, j.rol_fim); let anda = j.rol != b || j.selo != a || j.virou.is_some(); j.rol += (b - j.rol) * 0.28; if (b - j.rol).abs() < 0.4 { j.rol = b } j.selo += (a - j.selo) * 0.3; if (a - j.selo).abs() < 0.4 { j.selo = a } if j.virou.is_some_and(|v| v.elapsed().as_secs_f32() > VIRA) { j.virou = None } if anda { j.redesenhar() }
            if !anda && !j.anima() && k >= 1. && !std::mem::take(&mut j.mexeu) { win::parar(hw, 1); j.tic = false } }); None }
        WM_MOUSEMOVE => com(|j| {
            let (x, y) = xy(j); j.luz = x; if let Some(i) = j.puxa { return j.regular(i, x, false); }
            let a = j.alvo(x, y); j.mexeu = true; if a != Alvo::Nada { j.tique() } if a != j.sobre { j.sujar(j.sobre); j.sobre = a; j.calor = 0.; j.desde = Instant::now(); let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 }); } Feito::Nada
        }),
        WM_ACTIVATE => { com(|j| if j.festa() || j.n == SETUP { j.tique() }); return DefWindowProcW(hw, m, wp, l); }
        WM_MOUSELEAVE => { com(|j| { let a = std::mem::replace(&mut j.sobre, Alvo::Nada); j.sujar(a) }); None }
        WM_LBUTTONDOWN => com(|j| { let (x, y) = xy(j); let a = j.alvo(x, y); j.segura = a; j.arrasto = None; if a == Alvo::Busca { j.foco = true; if x > lupa().dir() - 26. && !j.busca.texto.is_empty() { j.largar_busca() } } if let Alvo::Peca(i) = a { if matches!(j.pecas[i].tipo, Tipo::Barra(_) | Tipo::Faixa(..)) { j.puxa = Some(i); j.arrasto = Some(false); SetCapture(hw); return j.regular(i, x, false); } if j.pecas[i].tipo == Tipo::Nome { j.foco = false; let n = j.letra_em(j.onde(&j.pecas[i]), x); j.nome.mover(n, GetKeyState(VK_SHIFT.0 as i32) < 0) } } j.redesenhar(); Feito::Nada }),
        WM_LBUTTONUP => com(|j| {
            let (x, y) = xy(j); if let Some(i) = j.puxa.take() { let _ = ReleaseCapture(); return j.regular(i, x, true); } let a = j.alvo(x, y); if a != std::mem::replace(&mut j.segura, Alvo::Nada) { return Feito::Nada; }
            match a { Alvo::Nada | Alvo::Busca => Feito::Nada, Alvo::Desfazer => Feito::Aplicar(DESFAZER), Alvo::Fechar => Feito::Fechar, Alvo::Baixar => Feito::Baixar, Alvo::Pagina(i) => { j.virar(da_pos(j.n, i)); Feito::Nada } Alvo::Peca(i) if j.pecas[i].tipo == Tipo::Nome => Feito::Nada, Alvo::Peca(i) => { let id = j.pecas[i].id; if j.daqui(id) { return Feito::Nada; } if let Tipo::Chave(m, false) = j.pecas[i].tipo { let mut l = pais(id, &j.d.cfg, j.d.tema.estilo); if l.is_empty() { return Feito::Aplicar(id); } if !m { l.push(id) } return Feito::Varios(l); } Feito::Aplicar(id) } }
        }),
        WM_CAPTURECHANGED => { com(|j| j.puxa = None); None }
        WM_CHAR => com(|j| { if j.n < SETUP { let livre = j.n != GUARDADAS && j.n != CRIAR; if livre && !j.foco && char::from_u32(wp.0 as u32).is_some_and(|c| !c.is_control() && c != ' ') { j.foco = true } if !livre || j.foco { if let Some(c) = char::from_u32(wp.0 as u32) { j.digitar(c.encode_utf8(&mut [0; 4])) } } } Feito::Nada }),
        WM_KEYDOWN if com(|j| j.foco || matches!(j.n, GUARDADAS | CRIAR)) == Some(true) && { let (ctrl, shift) = (GetKeyState(VK_CONTROL.0 as i32) < 0, GetKeyState(VK_SHIFT.0 as i32) < 0); let r = com(|j| j.tecla_no_nome(VIRTUAL_KEY(wp.0 as u16), ctrl, shift)).flatten(); let foi = r.is_some(); if let Some(Feito::Aplicar(id)) = r { crate::aplicar(id, hw) } foi } => None,
        WM_KEYDOWN => match VIRTUAL_KEY(wp.0 as u16) { VK_F if GetKeyState(VK_CONTROL.0 as i32) < 0 => com(|j| { if j.n < SETUP { j.foco = true; j.busca.tudo(); j.redesenhar() } Feito::Nada }), VK_Z if GetKeyState(VK_CONTROL.0 as i32) < 0 && com(|j| j.pode_voltar()) == Some(true) => Some(Feito::Aplicar(DESFAZER)), k @ (VK_DOWN | VK_UP) => com(|j| { let q = quantas(j.n); let i = (pos(j.n) + if k == VK_DOWN { 1 } else { q - 1 }) % q; j.virar(da_pos(j.n, i)); Feito::Nada }), VK_RETURN => com(|j| if j.n < SETUP { Feito::Nada } else if j.n == ULTIMO { Feito::Aplicar(SETUP_FIM) } else { j.virar(j.n + 1); Feito::Nada }), _ => None },
        WM_CLOSE => Some(Feito::Fechar),
        _ => return DefWindowProcW(hw, m, wp, l),
    };
    match f { Some(Feito::Fechar) => fechar(), Some(Feito::Baixar) => crate::baixar(hw), Some(Feito::Aplicar(id)) => { crate::aplicar(id, hw); /* estas trocam tambem arquivos, que o desfazer nao traz de volta */ if matches!(id, 3 | 4 | 183 | CIMA_MEU | CIMA_TEMA | VOLTAR | 1001..=1099) { com(|j| { j.antes.clear(); j.redesenhar() }); } } Some(Feito::Varios(l)) => for id in l { crate::aplicar(id, hw) }, Some(Feito::Vidro(id, v, fim)) => crate::ajustar_vidro(id, v, fim), _ => {} } LRESULT(0)
}

#[cfg(test)]
mod testes {
    use super::*;
    pub fn dados(t: usize) -> Dados { let temas = Tema::todos(); Dados { cfg: Config { tema: temas[t].nome.clone(), ..Default::default() }, tema: temas[t].clone(), temas, icone: Icone::Folha, guardadas: vec![], antes: false, renomeia: None, obra: None, dela: vec![] } }
    fn exemplos() -> Vec<Guardada> { let ts = Tema::todos(); ["Mac Escuro", "Aurora", "Neon Roxo"].iter().enumerate().map(|(i, n)| { let t = ts.iter().find(|t| t.nome.contains(n)).unwrap_or(&ts[i]); let mut cfg = Config::default(); cfg.trocar_tema(t); if i == 1 { cfg.altura = 48; cfg.botao_busca = Some(true) } Guardada { id: i as u32 + 1, nome: ["Trabalho", "Jogo e live", "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW"][i].into(), cfg, imagem: None, atual: i == 1 } }).collect() }
    /// A caixa do nome se comporta como as do Windows e respeita o limite.
    #[test] fn nome_de_guardada() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let mut d = dados(0); d.guardadas = exemplos(); let pincel = Pincel::novo(W as i32, A as i32, 1.).unwrap(); let mut j = Janela { hwnd: HWND::default(), vidro: Vidro::vazio(), pecas: vec![], pincel, d, e: 1., n: GUARDADAS, icones: vec![], sobre: Alvo::Nada, calor: 0., desde: Instant::now(), luz: 0., puxa: None, segura: Alvo::Nada, tic: true, mexeu: false, rol: 0., rol_fim: 0., virou: None, selo: 0., prontos: 0, virada: None, fotos: Default::default(), nome: Campo::default(), firme: None, rolo: Default::default(), nasceu: Instant::now(), quadro: 0, cenario: Default::default(), busca: Campo::default(), foco: false, antes: vec![], voltando: false, arrasto: None }; j.arrumar();
        j.digitar("Jogo\r\n novo"); assert_eq!(j.nome.texto, "Jogo novo"); assert!(matches!(j.tecla_no_nome(VK_BACK, true, false), Some(Feito::Nada))); assert_eq!(j.nome.texto, "Jogo "); j.tecla_no_nome(VK_A, true, false); j.digitar(&"x".repeat(80)); assert_eq!(j.nome.tam(), guardadas::LETRAS); j.digitar("y"); assert_eq!(j.nome.tam(), guardadas::LETRAS);
        assert!(matches!(j.tecla_no_nome(VK_RETURN, false, false), Some(Feito::Aplicar(GUARDAR)))); assert!(j.tecla_no_nome(VK_ESCAPE, false, false).is_none()); assert!(j.tecla_no_nome(VK_DOWN, false, false).is_none()); j.d.renomeia = Some(1); assert!(matches!(j.tecla_no_nome(VK_ESCAPE, false, false), Some(Feito::Aplicar(DESISTIR))));
        let r = j.pecas.iter().find(|p| p.tipo == Tipo::Nome).unwrap().r; assert_eq!((j.letra_em(r, 0.), j.letra_em(r, 5000.)), (0, guardadas::LETRAS)); let mut d = dados(0); d.guardadas = exemplos(); j.trocar(d); assert_eq!(j.d.renomeia, Some(1)); j.trocar(dados(0)); assert_eq!(j.d.renomeia, None)
    }
    /// A janela de verdade no segundo monitor: aparece no vidro da barra, conta como programa, minimiza e volta.
    #[test] #[ignore] fn como_programa() { unsafe {
        use crate::composto::prova::{bombear, cria, foto}; let _ = windows::Win32::System::Ole::OleInitialize(None); unsafe extern "system" fn dv(h: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(h, m, a, l) }
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(dv), lpszClassName: w!("LumaeroVidro"), ..Default::default() }); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedimento), lpszClassName: w!("LumaeroAjustes"), ..Default::default() }); let fundo = cria(WINDOW_EX_STYLE(0), 1920, 195, 1366, 700, 1);
        let ts = Tema::todos(); for (k, n) in ["Windows 7 Raiz", "Windows 7 Revitalizado"].iter().enumerate() {
            let i = ts.iter().position(|t| t.nome == *n).unwrap(); abrir(dados(i), 1, RECT { left: 1920, top: 195, right: 3286, bottom: 900 }, 0.8); let h = com(|j| j.hwnd).unwrap(); let _ = SetWindowPos(h, Some(HWND_TOPMOST), 2200, 420, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE); let v = Vidro::novo(None, true, false, ts[i].receita()).unwrap(); v.mover(RECT { left: 1920, top: 800, right: 3286, bottom: 840 }); bombear(500);
            foto(1920, 380, 1366, 520, &format!("prog{k}a")); for p in 0..30 { let _ = SetWindowPos(h, None, 2200 + p * 8, 420 + p * 3, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); bombear(12) } foto(1920, 380, 1366, 520, &format!("prog{k}b")); let j = h.0 as isize; assert!(win::janelas().contains(&j) && !win::nossa(h));
            win::minimizar(h); bombear(300); let vidro = com(|j| j.vidro.hwnd).unwrap(); assert!(IsIconic(h).as_bool() && !IsWindowVisible(vidro).as_bool() && win::janelas().contains(&j)); foto(1920, 380, 1366, 520, &format!("prog{k}c")); win::ativar(h); bombear(300); let mut r = RECT::default(); let _ = GetWindowRect(h, &mut r); assert!(!IsIconic(h).as_bool() && IsWindowVisible(vidro).as_bool() && r.left == 2432, "{r:?}"); foto(1920, 380, 1366, 520, &format!("prog{k}d"));
            let _ = PostMessageW(Some(h), WM_KEYDOWN, WPARAM(VK_ESCAPE.0 as usize), LPARAM(0)); bombear(100); assert!(IsWindow(Some(h)).as_bool()); win::fechar(h); bombear(150); assert!(!IsWindow(Some(h)).as_bool()); drop(v)
        } let _ = DestroyWindow(fundo);
    } }
    /// As boas-vindas de verdade no segundo monitor: mexem-se sozinhas, e quanto pesam.
    #[test] #[ignore] fn boas_vindas_ao_vivo() { unsafe {
        use crate::composto::prova::{bombear, foto}; let _ = windows::Win32::System::Ole::OleInitialize(None); unsafe extern "system" fn dv(h: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(h, m, a, l) } RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(dv), lpszClassName: w!("LumaeroVidro"), ..Default::default() }); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedimento), lpszClassName: w!("LumaeroAjustes"), ..Default::default() }); abrir(dados(0), SETUP, RECT { left: 1920, top: 195, right: 3286, bottom: 963 }, 1.); com(|j| { let _ = SetWindowPos(j.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }); let gasto = || { let mut t = [FILETIME::default(); 4]; let [a, b, c, d] = &mut t; let _ = windows::Win32::System::Threading::GetProcessTimes(windows::Win32::System::Threading::GetCurrentProcess(), a, b, c, d); (c.dwLowDateTime as u64 + d.dwLowDateTime as u64 + ((c.dwHighDateTime as u64 + d.dwHighDateTime as u64) << 32)) as f32 / 1e7 };
        for n in SETUP..SETUP + 2 { com(|j| j.virar(n)); bombear(3000); let (a, q) = (gasto(), com(|j| j.quadro).unwrap()); foto(2100, 260, 1000, 640, &format!("bv{n}a")); bombear(4000); println!("{n}: {:.0}% de um nucleo, {} passos", (gasto() - a) * 25., com(|j| j.quadro).unwrap().wrapping_sub(q)); foto(2100, 260, 1000, 640, &format!("bv{n}b")) } fechar()
    } }
    /// Nada sai da janela nem fica em cima de outra coisa, em nenhuma pagina.
    #[test] fn paginas_cabem() {
        let p = Pincel::novo(8, 8, 1.).unwrap(); let mut d = dados(0); d.guardadas = exemplos(); d.antes = true;
        let mar = Tema { nome: "Mar".into(), ..d.temas[8].clone() }; d.obra = Some(Obra::nova(&mar, "Mar".into(), None)); d.dela = vec!["Mar".into(), "W".repeat(32)]; let conta = |d: &Dados| for n in (0..PAGINAS.len()).chain(SETUP..SETUP + 5) { let v = pagina(n, d, &|s| p.largura(s)); for (i, a) in v.iter().enumerate() { assert!(a.r.x >= if n >= SETUP { 28. } else { X } && a.r.dir() <= W - 8. && a.r.y >= TOPO || a.tipo == Tipo::Palco, "{n} {a:?}"); if let Tipo::Vitrine(_, q) | Tipo::Dica(_, q) = &a.tipo { let m = if matches!(a.tipo, Tipo::Dica(..)) { 66. } else { 18. }; assert!(p.largura_de(q, 11.5) <= a.r.w - m && p.largura_de(&a.texto, 13.5) * 1.08 <= a.r.w - m, "nao cabe: {}", idioma::t(q)) } if let Tipo::Cabeca(q) = &a.tipo { assert!(p.largura_de(q, 13.5) <= a.r.w) } for b in &v[i + 1..] { assert!(a.r.x >= b.r.dir() || b.r.x >= a.r.dir() || a.r.y >= b.r.base() || b.r.y >= a.r.base(), "{n} {a:?} {b:?}") } } if n >= SETUP { assert!(v.iter().all(|p| p.r.base() <= A - 8.), "as boas-vindas nao rolam: {n}") } for a in &v { if a.tipo == Tipo::Texto { assert!(p.largura(&a.texto) <= a.r.w + 1., "{n} nao cabe: {}", idioma::t(&a.texto)) } } }; conta(&d); idioma::testes::em_ingles(|| conta(&d))
    }
    /// Desenha paginas, menus e botoes sobre um fundo inventado: SAIDA=pasta cargo test retratos -- --ignored
    /// Nenhuma funcao pode sumir quando a janela muda de cara.
    #[test] fn toda_opcao_continua_na_janela() {
        let mut d = dados(0); d.guardadas = exemplos(); d.antes = true; d.obra = Some(Obra::nova(&d.tema, "x".into(), None)); d.dela = vec!["x".into()]; let mut ids: Vec<usize> = (0..PAGINAS.len()).chain(SETUP..SETUP + 5).flat_map(|n| pagina(n, &d, &|s| s.len() as f32 * 7.)).map(|p| p.id).collect(); let sete = d.temas.iter().position(|t| t.estilo.do7()).unwrap(); let mut e = dados(sete); ids.extend(pagina(1, &e, &|_| 50.).iter().map(|p| p.id)); e.cfg.aero.insert(e.tema.nome.clone(), Aero::pronta(3)); ids.extend(pagina(1, &e, &|_| 50.).iter().map(|p| p.id));
        let quer = [1, 2, 3, 4, 5, 6, 7, 8, 9, 14, 16, 17, 71, 72, 113, 182, 183, 186, 187, 188, 189, 190, 200, 227, 228, 229, 231, 232, 251, 252, 253, 254, 266, 267, 269, 279, 280, 281, 282, 283, LIGA7, VIDRO7, FORCA7, MATIZ, SATURA, BRILHO, VIVO, ESCONDE, SO_TECLA, NO_DESKTOP, RENTE, ZOOM, VAO, VAO + 1, VAO_FIM, BANDEJA, LUZ_TUDO, REGISTRO, ATUALIZA, PROCURAR, LICENCAS, COM_WINDOWS, GRUPOS_MAC, AVISOS, MANDOS, FORCA_LUZ, GUARDAR, VOLTAR, SONS, SONS_FORCA, OUVIR, IDIOMA, IDIOMA + 1, IDIOMA_FIM, VOLTA, VAI, SETUP_FIM, SETUP_MAIS, MOSTRAR_SETUP, SALVA_TEMA, EXPORTA, IMPORTA, PARTIR, PAGINA_CRIAR, OBRA_H, OBRA_H + 1, OBRA_H + 2, OBRA_H + 3, OBRA_BRILHO, APAGA_TEMA, EDITA_TEMA].into_iter().chain(OBRA_ESTILO..OBRA_ESTILO + 14).chain(OBRA_PARTE..OBRA_PARTE + 5).chain(OBRA_CENA..OBRA_CENA + 4).chain(20..20 + AoMinimizar::TODOS.len()).chain(284..284 + AoMinimizar::TODOS.len()).chain(40..=42).chain(64..=68).chain(100..100 + MenuIni::TODOS.len()).chain(114..=119).chain(184..=185).chain(191..=198).chain(214..=226).chain(233..240 + Forma::TODOS.len()).chain(255..=265).chain(270..=278).chain(LUZ..=LUZ_FIM).chain(COR_LUZ..=COR_LUZ_FIM).chain(COR7..COR7 + 16);
        for i in quer { assert!(ids.contains(&i), "sumiu a opcao {i}") }
    }
    /// A busca acha pelo nome, pela explicacao, sem acento e em ingles; os resultados cabem e continuam funcionando.
    #[test] fn busca_acha_opcoes() {
        let p = Pincel::novo(8, 8, 1.).unwrap(); let d = dados(0); let ids = |q: &str| { let v = achados(q, &d, &|s| p.largura(s)); for (i, a) in v.iter().enumerate() { assert!(a.r.x >= X && a.r.dir() <= W - 8., "{q} {a:?}"); for b in &v[i + 1..] { assert!(a.r.x >= b.r.dir() || b.r.x >= a.r.dir() || a.r.y >= b.r.base() || b.r.y >= a.r.base(), "{q}: {a:?} {b:?}") } } v.iter().map(|p| p.id).collect::<Vec<_>>() };
        for (q, id) in [("esconder", ESCONDE), ("ESCONDER sozinha", ESCONDE), ("borrao", BORRAO), ("música", 227), ("musica", 227), ("hide", IR + 5), ("dock", IR + 5), ("ingles", IR + 13), ("mac claro", 300 + d.temas.iter().position(|t| t.nome == "Mac Claro").unwrap()), ("lupa", IR + 5), ("volta", 200), ("preset", IR + GUARDADAS), ("criar", IR + CRIAR), ("esc", ESCONDE), ("som", LUZ_TUDO)] { assert!(ids(q).contains(&id), "{q}: {:?}", ids(q)) } assert!(!ids("som").contains(&(IR + 3))); assert!(ids("xyzxyz").iter().all(|i| *i == 0));
        let mut g = GRUPOS.to_vec(); g.dedup(); assert_eq!(g.len(), 4); assert!(aba(14).base() < A - 4. && lupa().base() < aba(0).y)
    }
    /// A janela de verdade no segundo monitor: digitar procura, o resultado vale, mudar oferece desfazer, Esc limpa, clicar na pagina sai da busca. SAIDA=pasta
    #[test] #[ignore] fn busca_ao_vivo() { unsafe {
        use crate::composto::prova::{bombear, cria, foto}; let _ = windows::Win32::System::Ole::OleInitialize(None); crate::classe(w!("LumaeroVidro"), Some(crate::proc_vidro)); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedimento), lpszClassName: w!("LumaeroAjustes"), ..Default::default() }); let fundo = cria(WINDOW_EX_STYLE(0), 1920, 195, 1366, 700, 1);
        let mut d = dados(0); abrir(d.clone(), 5, RECT { left: 1920, top: 195, right: 3286, bottom: 900 }, 1.); let h = com(|j| j.hwnd).unwrap(); bombear(300); let tecla = |c: char| { SendMessageW(h, WM_CHAR, Some(WPARAM(c as usize)), Some(LPARAM(0))); }; for c in "borrao".chars() { tecla(c) } bombear(500); assert!(com(|j| j.foco && j.busca.texto == "borrao" && j.pecas.iter().any(|p| p.id == BORRAO)).unwrap()); foto(2140, 220, 940, 660, "vivo0");
        assert!(com(|j| !j.pode_voltar()).unwrap()); d.cfg.borrao = Some(20); atualizar(d.clone()); d.cfg.borrao = Some(21); atualizar(d.clone()); bombear(200); foto(2140, 220, 940, 660, "vivo1"); assert_eq!(com(|j| j.antes.len()), Some(2)); let volta = desfeita().unwrap(); assert_eq!(volta.borrao, Some(20)); d.cfg = volta; atualizar(d.clone()); assert_eq!(com(|j| j.antes.len()), Some(1));
        // uma arrastada inteira conta como uma mudanca so
        com(|j| j.arrasto = Some(false)); for b in 30..40 { d.cfg.borrao = Some(b); atualizar(d.clone()) } assert_eq!(com(|j| j.antes.len()), Some(2)); com(|j| j.arrasto = None); assert_eq!(desfeita().unwrap().borrao, Some(20));
        SendMessageW(h, WM_KEYDOWN, Some(WPARAM(VK_ESCAPE.0 as usize)), Some(LPARAM(0))); assert!(com(|j| !j.foco && j.busca.texto.is_empty() && j.n == 5).unwrap()); for c in "som".chars() { tecla(c) } com(|j| j.virar(7)); assert!(com(|j| j.n == 7 && j.busca.texto.is_empty()).unwrap()); let ini = Instant::now(); for _ in 0..5 { com(|j| { j.foco = true; j.busca = Campo::default(); j.digitar("a"); j.pintar(None) }); } println!("busca grande: {:.1} ms", ini.elapsed().as_secs_f32() * 200.); fechar(); let _ = DestroyWindow(fundo);
    } }
    /// Clicar numa opcao apagada liga tambem o que ela precisa.
    #[test] fn opcao_apagada_liga_o_que_falta() {
        let c = Config { esconder: false, inicio: false, ..Default::default() }; assert_eq!(pais(SO_TECLA, &c, Estilo::Win7), [ESCONDE, 14]); assert_eq!(pais(SO_TECLA, &Config { esconder: true, ..c.clone() }, Estilo::Win7), [14]); assert_eq!((pais(254, &c, Estilo::Mac), pais(254, &c, Estilo::Win7), pais(RENTE, &c, Estilo::Win7)), (vec![253], vec![269], vec![]));
        for i in 0..Tema::todos().len() { let d = dados(i); for n in 0..PAGINAS.len() { if n == CRIAR { continue; } for p in pagina(n, &d, &|s| s.len() as f32 * 7.) { if matches!(p.tipo, Tipo::Chave(_, false)) { assert!(p.id == RENTE || !pais(p.id, &d.cfg, d.tema.estilo).is_empty(), "{}", p.texto) } } } }
    }
    /// O canto da barra de cima tem icone proprio, so nos temas do Mac, separado do botao Iniciar.
    #[test] fn icone_de_cima_so_no_mac() {
        for i in 0..Tema::todos().len() { let d = dados(i); let ids: Vec<usize> = pagina(4, &d, &|s| s.len() as f32 * 7.).iter().map(|p| p.id).collect(); let mac = d.tema.estilo == Estilo::Mac; for q in [CIMA, CIMA + Icone::TODOS.len() - 1, CIMA_MEU, CIMA_TEMA] { assert_eq!(ids.contains(&q), mac, "{} {q}", d.tema.nome) } assert!(ids.contains(&3) && ids.contains(&icones::ID)) }
        let mut c = Config { icone_topo: Some(Icone::Gota), icone_inicio: Some(Icone::Folha), ..Default::default() }; assert_eq!((c.icone_de_cima(false), c.icone(false, Estilo::Mac)), (Icone::Gota, Icone::Folha)); c.icone_topo = Some(Icone::Imagem); assert_eq!((c.icone_de_cima(true), c.icone_de_cima(false)), (Icone::Imagem, crate::maca())); c.icone_topo = Some(Icone::Gota);
        // sair do Mac e voltar nao perde a escolha
        let ts = Tema::todos(); let (mac, outro) = (ts.iter().find(|t| t.estilo == Estilo::Mac).unwrap(), ts.iter().find(|t| !t.medido()).unwrap()); c.trocar_tema(mac); c.icone_topo = Some(Icone::Launchpad); c.trocar_tema(outro); c.trocar_tema(mac); assert_eq!(c.icone_topo, Some(Icone::Launchpad))
    }
    /// Mexer numa cor muda so aquela parte, e uma cor sem saturacao nao esquece o matiz.
    #[test] fn criador_pinta_uma_parte_por_vez() {
        let t = Tema::todos().remove(8); let mut o = Obra::nova(&t, "Novo".into(), None); o.parte = 1; o.mexer(OBRA_H, 0.5); let h = o.tom().h; o.mexer(OBRA_H + 1, 0.); o.mexer(OBRA_H + 1, 1.); assert_eq!(o.tom().h, h); assert_eq!((o.tema.vidro, o.tema.texto, o.tema.luz.a), (t.vidro, t.texto, t.luz.a)); assert_ne!(o.tema.luz, t.luz); o.parte = 0; o.mexer(OBRA_H + 3, 0.7); assert_eq!(o.tema.vidro.a, 0.7); assert!(Tema::ler(&o.tema.escrito()).is_some());
        for (i, p) in ORDEM.iter().enumerate() { assert_eq!((pos(*p), da_pos(0, i)), (i, *p)) } let ts = Tema::todos(); for p in PRIMEIROS.iter().flat_map(|p| p.1).chain(DESFILE) { assert!(ts.iter().any(|t| t.nome == p), "{p}") }
    }
    #[test] fn cor_do_vidro_so_nos_temas_do_7() {
        for i in 0..Tema::todos().len() {
            let mut d = dados(i); let sete = d.tema.estilo.do7(); let tem = |d: &Dados, id: usize| pagina(1, d, &|s| s.len() as f32 * 7.).iter().any(|p| p.id == id); assert_eq!(tem(&d, LIGA7), sete, "{}", d.tema.nome); assert!(!tem(&d, MATIZ) && tem(&d, TRANSPARENCIA));
            d.cfg.aero.insert(d.tema.nome.clone(), Aero::pronta(3)); assert_eq!(tem(&d, MATIZ), sete); assert_eq!(tem(&d, COR7 + 15), sete);
        }
    }
    #[test] #[ignore] fn retratos() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let pasta = std::env::var("SAIDA").unwrap(); let (w, a) = (W as usize, A as usize); let col = if std::env::var("DOCS").is_ok() { 2 } else { 3 };
        let casos: Vec<(usize, usize)> = [(0, 0), (8, 0), (0, 1), (2, 2), (3, 3), (6, 4), (8, 5), (10, 6), (11, 3), (1, 4), (0, 6), (4, 7), (9, 13), (5, 8), (8, 9), (0, 10), (8, 10), (4, 11), (0, 8), (8, GUARDADAS), (11, GUARDADAS), (2, 8), (15, 0), (15, 8), (16, 5), (17, 3), (18, 7), (19, 6), (20, 2)].into(); let cor7 = std::env::var("COR7").is_ok(); let novos = std::env::var("NOVOS").is_ok(); if std::env::var("INGLES").is_ok() { idioma::usar(Idioma::En) } let docs = std::env::var("DOCS").is_ok(); let casos = if docs { let ts = Tema::todos(); let i = |n: &str| ts.iter().position(|t| t.nome == n).unwrap(); let (r, m, c, x) = (i(crate::tema::PADRAO), i("Mac Claro"), i("Windows 11 Revitalizado"), i("Neon Roxo")); vec![(r, SETUP), (r, SETUP + 1), (m, SETUP + 2), (x, ULTIMO), (c, 5), (r, 8), (r, CRIAR), (m, 7)] } else if std::env::var("ROL").is_ok() { vec![(1, CRIAR), (11, CRIAR), (1, 5), (1, 8), (1, SOLTO), (11, 5)] } else if novos { vec![(1, 20), (1, 21), (1, 22), (1, 23), (1, 24), (11, 21), (11, 22), (20, 24), (12, 20)] } else if cor7 { let ts = Tema::todos(); let i = |n: &str| ts.iter().position(|t| t.nome == n).unwrap(); let r = i("Windows 7 Raiz"); let v = ts.iter().position(|t| t.estilo == Estilo::Novo7).unwrap(); let e = ts.iter().position(|t| t.estilo == Estilo::Win7 && !t.claro7()).unwrap(); vec![(r, 1), (r, 1), (r, 1), (v, 1), (v, 1), (e, 1)] } else { casos }; let mut out = vec![0u8; w * col * a * casos.len().div_ceil(col) * 4]; let total = w * col;
        for (k, (t, n)) in casos.iter().enumerate() {
            let mut d = dados(*t); if cor7 && k != 0 && k != 3 { d.cfg.aero.insert(d.tema.nome.clone(), Aero { vidro: k != 2, ..Aero::pronta([0, 0, 7, 0, 3, 10][k]) }); d.tema = d.tema.ajustado(&d.cfg) } if *n == CRIAR { d.obra = Some(Obra::nova(&d.tema, "Meu tema".into(), None)); d.dela = vec!["Mar da Ana".into()] } if *n == GUARDADAS { d.guardadas = exemplos(); d.antes = k % 2 == 0 } let pincel = Pincel::novo(w as i32, a as i32, 1.).unwrap(); let icones = Icone::TODOS.iter().filter_map(|(i, _)| pincel.bitmap(&icones::pixels(*i, 64, &d.tema), 64, 64)).collect(); let r = d.tema.receita_painel();
            let j = Janela { hwnd: HWND::default(), vidro: Vidro::vazio(), pecas: pagina(*n, &d, &|s| pincel.largura(s)), pincel, d, e: 1., n: *n, icones, sobre: Alvo::Peca(2), calor: 1., desde: Instant::now(), luz: 400., puxa: None, segura: Alvo::Nada, tic: false, mexeu: false, rol: 0., rol_fim: 0., virou: None, selo: aba(pos(*n)).y, prontos: 0, virada: None, fotos: Default::default(), nome: Campo::default(), firme: None, rolo: Default::default(), nasceu: Instant::now(), quadro: 0, cenario: Default::default(), busca: Campo::default(), foco: false, antes: vec![], voltando: false, arrasto: None }; let mut j = j; if let Ok(q) = std::env::var("BUSCA") { j.antes.push(j.d.cfg.clone()); if k != 1 { j.foco = true; j.digitar(q.split(',').nth(k % q.split(',').count()).unwrap()) } } if docs { j.sobre = Alvo::Nada; j.fotos.borrow_mut().0 = Some({ let mut m = crate::inventado(); m.apps.truncate(5); m }) } if k == 1 && !docs { j.rol = j.sobra() } if let Ok(r) = std::env::var("ROL") { j.rol = j.sobra() * r.parse::<f32>().unwrap() } let mede = |a: Option<RECT>| { let i = Instant::now(); for _ in 0..20 { j.pintar(a) } i.elapsed().as_secs_f32() * 50. }; let cheio = mede(None); let antes = j.pincel.sup.pixels().to_vec(); let z = j.pecas[2.min(j.pecas.len() - 1)].r; let parte = mede(Some(RECT { left: z.x as i32 - 2, top: z.y as i32 - 2, right: z.dir() as i32 + 2, bottom: z.base() as i32 + 2 })); let pior = antes.iter().zip(j.pincel.sup.pixels()).map(|(a, b)| a.abs_diff(*b)).max().unwrap(); let onde = antes.iter().zip(j.pincel.sup.pixels()).position(|(a, b)| a.abs_diff(*b) >= 12).map(|p| (p / 4 % w, p / 4 / w)); println!("{k}: inteira {cheio:.2} ms, um pedaco {parte:.2} ms, diferenca {pior} em {onde:?}, pedaco {z:?}, rolagem {}", j.rol); assert!(pior < 12); let px = j.pincel.sup.pixels();
            for y in 0..a { for x in 0..w { let s = &px[(y * w + x) * 4..][..4]; let o = (((k / col) * a + y) * total + (k % col) * w + x) * 4; let (fx, fy) = (x as f32 / w as f32, y as f32 / a as f32); let ceu = [235. - 120. * fy, 190. - 20. * fy, 90. + 60. * fx]; for (c, q) in [r.cor.b, r.cor.g, r.cor.r].iter().enumerate() { let f = ceu[c] * (1. - r.cor.a) + q * 255. * r.cor.a; out[o + c] = (s[c] as f32 + f * (1. - s[3] as f32 / 255.)).min(255.) as u8 } out[o + 3] = 255 } }
        }
        win::salvar_png(std::path::Path::new(&format!("{pasta}/{}.png", if docs { "docs" } else if novos { "novos" } else if cor7 { "cor7" } else { "ajustes" })), &out, total as u32, (out.len() / 4 / total) as u32).unwrap();
    }
    /// Rolando, a folha pronta mostra a mesma pagina que o desenho comum; e quanto custa cada quadro.
    #[test] fn rolar_usa_a_mesma_pagina() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } for (t, n) in [(12, 0), (0, 0), (8, 5)] {
            let d = dados(t); let pincel = Pincel::novo(W as i32, A as i32, 1.).unwrap(); let r = pagina(n, &d, &|s| pincel.largura(s)); let mut j = Janela { hwnd: HWND::default(), vidro: Vidro::vazio(), pecas: r, pincel, d, e: 1., n, icones: vec![], sobre: Alvo::Peca(3), calor: 1., desde: Instant::now(), luz: 400., puxa: None, segura: Alvo::Nada, tic: false, mexeu: false, rol: 0., rol_fim: 0., virou: None, selo: aba(n).y, prontos: 0, virada: None, fotos: Default::default(), nome: Campo::default(), firme: None, rolo: Default::default(), nasceu: Instant::now(), quadro: 0, cenario: Default::default(), busca: Campo::default(), foco: false, antes: vec![], voltando: false, arrasto: None };
            let fim = j.sobra().floor(); let mut ms = [0f32; 2]; for y in [0., (fim * 0.4).floor(), fim] {
                j.rol = y; j.rol_fim = y; j.pintar(None); let i = Instant::now(); for _ in 0..4 { j.pintar(None) } ms[0] += i.elapsed().as_secs_f32() * 250.; let a = j.pincel.sup.pixels().to_vec(); j.rol_fim = y + 1.; j.pintar(None); assert!(j.rolo.borrow().is_some()); let i = Instant::now(); for _ in 0..4 { j.pintar(None) } ms[1] += i.elapsed().as_secs_f32() * 250.;
                let pior = a.iter().zip(j.pincel.sup.pixels()).map(|(a, b)| a.abs_diff(*b)).max().unwrap(); let n8 = a.iter().zip(j.pincel.sup.pixels()).filter(|(a, b)| a.abs_diff(**b) > 8).count(); println!("tema {t} pagina {n} em {y}: maior diferenca {pior}, acima de 8: {n8}"); assert!(n8 < 4000, "{t} {n} {y}: {pior} {n8}")
            } println!("quadro inteiro {:.1} ms, com a folha {:.1} ms", ms[0] / 3., ms[1] / 3.)
        }
    }
    /// Todas as previas de tema lado a lado, do tamanho que aparecem na janela.
    #[test] #[ignore] fn todas_as_previas() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let (w, a) = (312usize, 112usize); let ts = Tema::todos(); let col = 4; let lin = ts.len().div_ceil(col); let mut out = vec![0u8; w * col * a * lin * 4];
        let ex = format!("{}\\explorer.exe", std::env::var("WINDIR").unwrap()); let mut m = Modelo::com_apps([ex, sistema("notepad.exe"), sistema("mspaint.exe"), sistema("taskmgr.exe")].iter().enumerate().map(|(i, x)| { let mut a = App::de_programa(["Explorador", "Bloco de Notas", "Paint", "Tarefas"][i], x); a.id = i.to_string(); if i < 2 { a.janelas = vec![i as isize + 1] } a }).collect()); m.ativa = 1;
        for (k, t) in ts.iter().enumerate() { let px = crate::barra::retrato(t, &Config::default(), &m, w as i32, a as i32, w as f32 / 540., &crate::agora(), &crate::agora_mac(), None).unwrap(); for y in 0..a { let o = ((k / col * a + y) * w * col + k % col * w) * 4; out[o..o + w * 4].copy_from_slice(&px[y * w * 4..][..w * 4]) } }
        win::salvar_png(std::path::Path::new(&format!("{}/previas.png", std::env::var("SAIDA").unwrap())), &out, (w * col) as u32, (a * lin) as u32).unwrap();
    }
    /// Vai e volta com a animacao do Mac no segundo monitor, com o fundo listrado: a janela nao pode ficar transparente no caminho.
    #[test] #[ignore] fn sugada() { unsafe {
        use crate::{composto::prova::{bombear, cria, foto}, efeito, tema::AoMinimizar}; let _ = windows::Win32::System::Ole::OleInitialize(None); unsafe extern "system" fn dv(h: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(h, m, a, l) }
        let inst = GetModuleHandleW(None).unwrap(); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(dv), lpszClassName: w!("LumaeroVidro"), hInstance: inst.into(), ..Default::default() }); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedimento), lpszClassName: w!("LumaeroAjustes"), hInstance: inst.into(), ..Default::default() }); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(efeito::procedimento), lpszClassName: w!("LumaeroEfeito"), hInstance: inst.into(), ..Default::default() });
        let fundo = cria(WINDOW_EX_STYLE(0), 1920, 195, 1366, 700, 1); let ts = Tema::todos(); let mon = RECT { left: 1920, top: 195, right: 3286, bottom: 963 };
        for (k, n) in ["Windows 7 Raiz", "Mac Claro", "Mac Escuro"].iter().enumerate() {
            let i = ts.iter().position(|t| t.nome == *n).unwrap(); abrir(dados(i), 1, RECT { left: 1920, top: 195, right: 3286, bottom: 900 }, 0.8); let h = com(|j| j.hwnd).unwrap(); let v = com(|j| j.vidro.hwnd).unwrap(); for x in [v, h] { let _ = SetWindowPos(x, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } bombear(400);
            efeito::DESTINO.set(Some(efeito::Destino { barra: 0, icone: RECT { left: 2600, top: 900, right: 2640, bottom: 940 }, monitor: mon, tipo: AoMinimizar::Genio, volta: AoMinimizar::Genio })); let j = h.0 as isize; foto(1920, 195, 1366, 768, &format!("suga{k}a"));
            efeito::minimizar(j); bombear(230); assert!(efeito::animando(j)); foto(1920, 195, 1366, 768, &format!("suga{k}b")); bombear(700); assert!(IsIconic(h).as_bool() && !efeito::animando(j) && com(|j| j.firme.is_some()) == Some(true));
            efeito::ativar(j); bombear(230); foto(1920, 195, 1366, 768, &format!("suga{k}c")); bombear(1100); assert!(!IsIconic(h).as_bool() && !efeito::animando(j) && com(|j| j.firme.is_none()) == Some(true)); foto(1920, 195, 1366, 768, &format!("suga{k}d")); win::fechar(h); bombear(150)
        } let _ = DestroyWindow(fundo);
    } }
}
