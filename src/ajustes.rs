//! Janela so de personalizacao. Tudo o que muda aqui aparece na barra na hora.
use crate::{campo::Campo, flutuante::{self, Forma}, desenho::{Pincel, Ret}, estilo, guardadas::{self, Guardada}, icones::{self, Icone}, originais, tema::{Aero, AoAbrir, AoClicar, AoMinimizar, Chegada, Config, Formato, Cor, Encaixe, Estilo, Movimento, Tema}, plantas::MenuIni, titulos::{self, Botao}, vidro::Vidro, win};
use crate::{amostra::{self, Que}, tema::{CorLuz, Luz}};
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
const PAGINAS: [(&str, &str); 14] = [("Temas", "\u{E790}"), ("Vidro", "\u{EB42}"), ("Clicar e abrir", "\u{E7C9}"), ("Minimizar e voltar", "\u{E921}"), ("Ícone do Iniciar", "\u{E8B9}"), ("Barra", "\u{E90E}"), ("Menu Iniciar", "\u{E8FC}"), ("Alt+Tab", "\u{E7C4}"), ("Música", "\u{E8D6}"), ("Player solto", "\u{E93C}"), ("Ilha", "\u{E75A}"), ("Janelas (experimental)", "\u{E8A7}"), ("Minhas configurações", "\u{E74E}"), ("Sobre", "\u{E946}")];
/// Pagina das configuracoes guardadas e os numeros dela (usar, renomear, apagar e atualizar somam o numero da guardada).
pub const GUARDADAS: usize = 12;
pub const SOLTO: usize = 9;
pub const ILHA: usize = 10;
pub const PAGINA_ILHA: usize = 1541;
pub const PAGINA_SOLTO: usize = 1542;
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
    pub antes: bool, pub renomeia: Option<u32> }

#[derive(PartialEq, Debug)]
enum Tipo { Titulo, Texto, Opcao(bool), Tema(usize, bool), Icone(Icone, bool), Menu(MenuIni, bool), /// Ligada, e se faz efeito agora.
    Chave(bool, bool), Amostra(Que, bool), Barra(u8), /// Uma das cores prontas; regua colorida: cor de cada ponta e do meio.
    Vidro7(Cor, bool), Faixa(u8, Vec<Cor>), Nome, Guardada(usize, bool), /// Cartoes com uma amostra que se mexe quando o mouse chega.
    Move(Movimento, bool, bool), Mini(AoMinimizar, bool), Troca(Formato, bool), Solto(Forma, bool) }
#[derive(Debug)]
struct Peca { r: Ret, id: usize, texto: String, tipo: Tipo }

/// Monta uma pagina de cima para baixo. `larg` mede o texto.
fn pagina(n: usize, d: &Dados, larg: &dyn Fn(&str) -> f32) -> Vec<Peca> {
    let mut v: Vec<Peca> = vec![]; let mut y = TOPO + 14.; let util = W - X - 22.; let c = &d.cfg; let est = d.tema.estilo;
    fn texto(v: &mut Vec<Peca>, y: &mut f32, s: &str, tipo: Tipo) { let a = if tipo == Tipo::Titulo { 24. } else { 20. }; v.push(Peca { r: Ret::novo(X, *y, W - X - 22., a), id: 0, texto: s.into(), tipo }); *y += a + 4. }
    let opcoes = |v: &mut Vec<Peca>, y: &mut f32, l: Vec<(usize, String, bool)>| { let mut x = X; for (id, s, m) in l { let w = (larg(&s) + 26.).min(util); if x + w > X + util { x = X; *y += 34. } v.push(Peca { r: Ret::novo(x, *y, w, 28.), id, texto: s, tipo: Tipo::Opcao(m) }); x += w + 6. } *y += 44. };
    let grade = |v: &mut Vec<Peca>, y: &mut f32, col: usize, a: f32, l: Vec<(usize, String, Tipo)>| { let w = (util - (col as f32 - 1.) * 8.) / col as f32; let n = l.len(); for (i, (id, s, t)) in l.into_iter().enumerate() { v.push(Peca { r: Ret::novo(X + (i % col) as f32 * (w + 8.), *y + (i / col) as f32 * (a + 8.), w, a), id, texto: s, tipo: t }) } *y += n.div_ceil(col) as f32 * (a + 8.) + 8. };
    let chave = |v: &mut Vec<Peca>, y: &mut f32, id: usize, m: bool| { let vale = match id { 228 => c.player(est), 254 | 266 | 267 | 279 => c.com_ilha(est), 234..=236 => c.flutua, NO_DESKTOP => c.esconder, RENTE => est.redondo(), LUZ_TUDO => c.acende(est) != Luz::Nada, 188 | 232 | 281 => c.inicio, _ => true }; v.push(Peca { r: Ret::novo(X, *y, util, CARTAO), id, texto: amostra::textos(id).0.into(), tipo: Tipo::Chave(m, vale) }); *y += CARTAO + 7. };
    let amostras = |v: &mut Vec<Peca>, y: &mut f32, col: usize, l: Vec<(usize, String, Que, bool)>| grade(v, y, col, 100., l.into_iter().map(|(i, s, q, m)| (i, s, Tipo::Amostra(q, m))).collect());
    let regua = |v: &mut Vec<Peca>, y: &mut f32, id: usize, q: u8| { v.push(Peca { r: Ret::novo(X, *y, util, 34.), id, texto: format!("{q}%"), tipo: Tipo::Barra(q) }); *y += 46. };
    let minim = |base: usize, atual: Option<AoMinimizar>| AoMinimizar::TODOS.iter().enumerate().map(|(i, (a, s))| (base + i, s.to_string(), Tipo::Mini(a.no(est), atual == Some(*a)))).collect::<Vec<_>>();
    match n {
        0 => {
            // um grupo por estetica
            for (e, s) in Estilo::TODOS { let l: Vec<_> = d.temas.iter().enumerate().filter(|(_, t)| t.estilo == e).map(|(i, t)| (300 + i, t.nome.clone(), Tipo::Tema(i, t.nome == c.tema))).collect(); if !l.is_empty() { texto(&mut v, &mut y, s, Tipo::Titulo); if e == Estilo::Win7 { texto(&mut v, &mut y, "O Raiz, os do Mac e os do XP, 8, 10 e 11 trocam também medidas, efeitos, botão e menu. Ao sair deles, seus ajustes voltam.", Tipo::Texto) } grade(&mut v, &mut y, 2, 146., l) } }
            opcoes(&mut v, &mut y, vec![(16, "Mais temas na internet...".into(), false)])
        }
        1 if est.do7() && c.aero.get(&d.tema.nome).is_some_and(|q| q.ligada) => {
            let q = c.aero[&d.tema.nome]; let cheia = |a: Aero| a.cor().com(1.); chave(&mut v, &mut y, LIGA7, true);
            grade(&mut v, &mut y, 8, 84., Aero::CORES.iter().enumerate().map(|(i, (s, _))| { let a = Aero::pronta(i); (COR7 + i, s.to_string(), Tipo::Vidro7(a.cor(), Aero { vidro: true, ..q }.parece(&a))) }).collect());
            chave(&mut v, &mut y, VIDRO7, q.vidro); let mut faixa = |id: usize, s: &str, n: f32, l: Vec<Cor>| { v.push(Peca { r: Ret::novo(X + 10., y, 150., 32.), id: 0, texto: s.into(), tipo: Tipo::Texto }); let n = (n * 100.).round() as u8; v.push(Peca { r: Ret::novo(X + 160., y, util - 160., 32.), id, texto: format!("{n}%"), tipo: Tipo::Faixa(n, l) }); y += 36. };
            faixa(FORCA7, "Intensidade da cor", q.a, vec![cheia(q).com(0.12), cheia(q)]); faixa(MATIZ, "Matiz", q.h, (0..=6).map(|i| cheia(Aero { h: i as f32 / 6., s: 1., v: 1., ..q })).collect());
            faixa(SATURA, "Saturação", q.s, vec![cheia(Aero { s: 0., ..q }), cheia(Aero { s: 1., ..q })]); faixa(BRILHO, "Brilho", q.v, vec![Cor::PRETO, cheia(Aero { v: 1., ..q })]);
            y += 6.; texto(&mut v, &mut y, "Borrão", Tipo::Titulo); regua(&mut v, &mut y, BORRAO, c.borrao.unwrap_or(if est == Estilo::Win7 { 10 } else { (d.tema.borrao * 100.).round() as u8 })); opcoes(&mut v, &mut y, vec![(71, "Voltar ao vidro original".into(), false)])
        }
        1 => {
            if est.do7() { chave(&mut v, &mut y, LIGA7, false); y += 6. }
            texto(&mut v, &mut y, "Transparência", Tipo::Titulo); regua(&mut v, &mut y, TRANSPARENCIA, c.transparencia.unwrap_or(((1. - d.tema.vidro.a) * 100.).round() as u8)); texto(&mut v, &mut y, "Borrão", Tipo::Titulo); regua(&mut v, &mut y, BORRAO, c.borrao.unwrap_or((d.tema.borrao * 100.).round() as u8));
            texto(&mut v, &mut y, "0% de borrão deixa o fundo nítido. 100% deixa o fundo todo fosco.", Tipo::Texto); texto(&mut v, &mut y, "Vale para a barra, os menus, o Iniciar e esta janela, nas duas telas.", Tipo::Texto); y += 8.; opcoes(&mut v, &mut y, vec![(71, "Usar o vidro do tema".into(), c.borrao.is_none() && c.transparencia.is_none())]); y += 6.; chave(&mut v, &mut y, VIVO, c.vidro_vivo)
        }
        2 => { texto(&mut v, &mut y, "Passe o mouse em um cartão para ver a animação.", Tipo::Texto); texto(&mut v, &mut y, "Ao clicar em um ícone", Tipo::Titulo); amostras(&mut v, &mut y, 4, AoClicar::TODOS.iter().enumerate().map(|(i, (a, s))| (255 + i, s.to_string(), Que::Clica(a.no(est)), c.ao_clicar == *a)).collect()); texto(&mut v, &mut y, "O ícone, ao abrir um app", Tipo::Titulo); amostras(&mut v, &mut y, 4, AoAbrir::TODOS.iter().enumerate().map(|(i, (a, s))| (270 + i, s.split(':').next().unwrap_or(s).to_string(), Que::Abre(a.no(est)), c.ao_abrir == *a)).collect()) }
        3 => {
            texto(&mut v, &mut y, "Ao minimizar a janela", Tipo::Titulo); grade(&mut v, &mut y, 4, 92., minim(20, Some(c.ao_minimizar))); texto(&mut v, &mut y, "Ao trazer a janela de volta", Tipo::Titulo);
            opcoes(&mut v, &mut y, vec![(200, "Igual à de minimizar".to_string(), c.ao_mostrar.is_none())]); y -= 6.; grade(&mut v, &mut y, 4, 92., minim(284, c.ao_mostrar)); texto(&mut v, &mut y, "Ao abrir, fechar e maximizar", Tipo::Titulo); chave(&mut v, &mut y, 251, c.anima_janelas)
        }
        4 => {
            opcoes(&mut v, &mut y, vec![(3, "Escolher uma imagem minha...".into(), d.icone == Icone::Imagem), (4, "Combinar com o tema".into(), c.icone_inicio.is_none())]);
            for (orig, s) in [(true, "Originais"), (false, "Desenhados para o Lumaero")] {
                texto(&mut v, &mut y, s, Tipo::Titulo); if orig { texto(&mut v, &mut y, "Pertencem aos donos de cada marca e não vêm no programa: são baixados quando você escolhe.", Tipo::Texto) }
                let l = Icone::TODOS.iter().enumerate().filter(|(_, (k, _))| k.original() == orig).map(|(i, (k, s))| (icones::ID + i, s.to_string(), Tipo::Icone(*k, d.icone == *k))).collect(); grade(&mut v, &mut y, 5, 96., l); if orig { opcoes(&mut v, &mut y, vec![(icones::ID_TODOS, "Baixar todos de uma vez...".into(), false)]) }
            }
        }
        5 => {
            let lista = |v: &mut Vec<Peca>, y: &mut f32, nome: &str, l: Vec<(usize, bool)>| { texto(v, y, nome, Tipo::Titulo); for (id, m) in l { chave(v, y, id, m) } *y += 6. };
            lista(&mut v, &mut y, "Comportamento", vec![(ESCONDE, c.esconder), (NO_DESKTOP, c.fica_no_desktop), (RENTE, c.rente), (17, c.espiar), (187, c.previa_dock), (AVISOS, c.avisos), (9, c.substituir)]);
            lista(&mut v, &mut y, "Ícones", vec![(5, c.ampliar.unwrap_or(est.ampliar())), (6, c.centralizado.unwrap_or(est.centro())), (182, c.etiquetas), (BANDEJA, c.bandeja_toda)]);
            texto(&mut v, &mut y, "Tamanho do zoom ao passar o mouse", Tipo::Titulo); regua(&mut v, &mut y, ZOOM, c.zoom.min(100)); texto(&mut v, &mut y, "Distância da miniatura", Tipo::Titulo); opcoes(&mut v, &mut y, ["Perto da barra", "Média", "Afastada"].iter().enumerate().map(|(i, s)| (VAO + i, s.to_string(), c.vao as usize == i)).collect());
            lista(&mut v, &mut y, "Botões extras", vec![(231, c.botao_busca.unwrap_or(est.lupa())), (282, c.botao_tarefas.unwrap_or(est.liso())), (283, c.botao_avisos.unwrap_or(est.liso()))]);
            texto(&mut v, &mut y, "Altura", Tipo::Titulo); amostras(&mut v, &mut y, 3, ["Fina", "Média", "Grande"].iter().enumerate().map(|(i, s)| { let h = 32 + i as u32 * 8; (40 + i, s.to_string(), Que::Altura(h), c.altura == h) }).collect());
            texto(&mut v, &mut y, if est.redondo() { "Janelas maximizadas" } else { "Janelas maximizadas (nas barras arredondadas)" }, Tipo::Titulo); if c.esconder { texto(&mut v, &mut y, "Com a barra se escondendo sozinha, as janelas usam a tela inteira.", Tipo::Texto) } amostras(&mut v, &mut y, 3, Encaixe::TODOS.iter().enumerate().map(|(i, (e, s))| (64 + i, s.to_string(), Que::Encaixe(*e), c.encaixe == *e)).collect())
        }
        6 => { let l = MenuIni::TODOS.iter().enumerate().map(|(i, (k, s))| (100 + i, s.to_string(), Tipo::Menu(*k, c.menu_inicio == *k))).collect(); chave(&mut v, &mut y, 14, c.inicio); chave(&mut v, &mut y, 188, c.grupos); chave(&mut v, &mut y, GRUPOS_MAC, c.grupos_mac); chave(&mut v, &mut y, 232, c.busca_ajustes); chave(&mut v, &mut y, 281, c.recentes); y += 6.; texto(&mut v, &mut y, "Estilo", Tipo::Titulo); grade(&mut v, &mut y, 4, 112., l);
            let ids = [114, 115, 116, 117, 118, 119, 184, 185]; let mov = |sai: bool, atual: Option<Movimento>| Movimento::TODOS.iter().enumerate().map(|(i, (m, s))| (if sai { 191 + i } else { ids[i] }, s.to_string(), Tipo::Move(*m, sai, atual == Some(*m)))).collect::<Vec<_>>();
            texto(&mut v, &mut y, "Animação de entrada", Tipo::Titulo); opcoes(&mut v, &mut y, vec![(113, "A de cada menu".into(), c.menu_entra.is_none())]); y -= 6.; grade(&mut v, &mut y, 4, 92., mov(false, c.menu_entra));
            texto(&mut v, &mut y, "Animação de saída", Tipo::Titulo); opcoes(&mut v, &mut y, vec![(190, if c.menu_entra.is_some() { "Combinar com a entrada" } else { "A de cada menu" }.into(), c.menu_sai.is_none())]); y -= 6.; grade(&mut v, &mut y, 4, 92., mov(true, c.menu_sai)) }
        7 => {
            chave(&mut v, &mut y, 189, c.troca); y += 6.; texto(&mut v, &mut y, "Formato", Tipo::Titulo); grade(&mut v, &mut y, 3, 124., Formato::TODOS.iter().enumerate().map(|(i, (f, s))| (if i < 8 { 214 + i } else { 280 }, s.to_string(), Tipo::Troca(f.no(est), c.troca_formato == *f))).collect());
            texto(&mut v, &mut y, "Como aparece", Tipo::Titulo); amostras(&mut v, &mut y, 3, Chegada::TODOS.iter().enumerate().map(|(i, (a, s))| (222 + i, s.to_string(), Que::Chega(*a), c.troca_entra == *a)).collect());
            for s in ["Segure Alt e aperte Tab. Shift volta, as setas andam, Delete fecha a janela e Esc desiste.", "Também dá para usar a roda do mouse e clicar. As cores seguem o tema da barra."] { texto(&mut v, &mut y, s, Tipo::Texto) }
        }
        8 => {
            for (id, m) in [(227, c.player(est)), (228, c.musica_curta), (MANDOS, c.mandos), (229, c.acende(est) != Luz::Nada), (LUZ_TUDO, c.luz_tudo)] { chave(&mut v, &mut y, id, m) } y += 6.;
            let padrao = Config { pulso: true, luz: Luz::Original, ..c.clone() }.acende(est); texto(&mut v, &mut y, "Estilo da luz", Tipo::Titulo); amostras(&mut v, &mut y, 4, Luz::TODOS.iter().enumerate().map(|(i, (l, s))| (LUZ + i, s.to_string(), Que::Luz(if *l == Luz::Original { padrao } else { *l }), if c.pulso { c.luz == *l } else { *l == Luz::Nada })).collect());
            texto(&mut v, &mut y, "Cor da luz", Tipo::Titulo); opcoes(&mut v, &mut y, CorLuz::TODOS.iter().enumerate().map(|(i, (l, s))| (COR_LUZ + i, s.to_string(), c.luz_cor == *l)).collect()); texto(&mut v, &mut y, "Força da luz", Tipo::Titulo); regua(&mut v, &mut y, FORCA_LUZ, c.luz_forca.min(100));
            texto(&mut v, &mut y, "Como usar", Tipo::Titulo); for s in ["Funciona com Spotify, navegadores e outros programas que avisam o Windows.", "Clique na capa ou no nome para abrir o painel, com a capa grande e a linha do tempo.", "A roda do mouse em cima do player muda o volume. O botão direito mostra as opções.", "Se o espaço faltar, o player encolhe sozinho. No tema do Mac ele fica na ilha."] { texto(&mut v, &mut y, s, Tipo::Texto) } y += 6.;
            texto(&mut v, &mut y, "Privacidade", Tipo::Titulo); for s in ["O Lumaero lê do Windows o nome e a capa do que está tocando, sem usar a internet.", "Para a luz, ele escuta o som que sai do PC, só na memória. Nada é gravado ou enviado."] { texto(&mut v, &mut y, s, Tipo::Texto) }
        }
        SOLTO => {
            for (id, m) in [(233, c.flutua), (236, c.flutua_frente), (234, c.flutua_apaga), (235, c.flutua_preso)] { chave(&mut v, &mut y, id, m) } y += 6.; texto(&mut v, &mut y, "Formato", Tipo::Titulo);
            grade(&mut v, &mut y, 3, 146., Forma::TODOS.iter().enumerate().map(|(i, (f, s))| (240 + i, s.to_string(), Tipo::Solto(f.no(est), c.flutua_forma == *f))).collect()); texto(&mut v, &mut y, "Tamanho e lugar", Tipo::Titulo); opcoes(&mut v, &mut y, ["Pequeno", "Médio", "Grande"].iter().enumerate().map(|(i, s)| (237 + i, s.to_string(), c.flutua_tam as usize == i)).chain([(252, "Voltar ao canto da tela".to_string(), false)]).collect());
            texto(&mut v, &mut y, "Arraste o player para onde quiser. Ele some em tela cheia e quando nada está tocando.", Tipo::Texto)
        }
        ILHA => {
            for (id, m) in [(253, c.ilha), (269, c.ilha_sempre), (279, c.ilha_cores.unwrap_or(est != Estilo::Mac)), (254, c.ilha_avisos), (267, c.ilha_guarda), (266, c.ilha_solta)] { chave(&mut v, &mut y, id, m) } y += 6.;
            texto(&mut v, &mut y, "Passe o mouse na ilha para ver a música, o timer, o volume e o uso do PC.", Tipo::Texto)
        }
        GUARDADAS => {
            let nome = d.renomeia.and_then(|i| d.guardadas.iter().find(|g| g.id == i)); texto(&mut v, &mut y, &nome.map_or("Guardar a configuração de agora".to_string(), |g| format!("Novo nome para {}", g.nome)), Tipo::Titulo);
            v.push(Peca { r: Ret::novo(X, y, util - 128., 32.), id: NOME, texto: String::new(), tipo: Tipo::Nome }); v.push(Peca { r: Ret::novo(X + util - 120., y, 120., 32.), id: GUARDAR, texto: if nome.is_some() { "Renomear" } else { "Guardar" }.into(), tipo: Tipo::Opcao(false) }); y += 40.;
            if nome.is_some() { opcoes(&mut v, &mut y, vec![(DESISTIR, "Deixar como está".into(), false)]) } else { texto(&mut v, &mut y, "Guarda o tema, o vidro, os efeitos, a barra, os menus, o Alt+Tab, a música e o ícone do Iniciar.", Tipo::Texto) }
            opcoes(&mut v, &mut y, d.antes.then(|| (VOLTAR, "Voltar aos ajustes que eu não tinha guardado".to_string(), false)).into_iter().chain([(183, "Resetar tudo...".to_string(), false)]).collect());
            y += 4.; texto(&mut v, &mut y, "Guardadas", Tipo::Titulo); if d.guardadas.is_empty() { texto(&mut v, &mut y, "Nenhuma ainda. Deixe tudo do seu jeito, dê um nome e clique em Guardar.", Tipo::Texto) }
            let w = (util - 8.) / 2.; for (i, g) in d.guardadas.iter().enumerate() { let (x, y) = (X + (i % 2) as f32 * (w + 8.), y + (i / 2) as f32 * 194.); let id = g.id as usize; v.push(Peca { r: Ret::novo(x, y, w, 146.), id: USAR + id, texto: g.nome.clone(), tipo: Tipo::Guardada(i, g.atual) }); let q = (w - 12.) / 3.; for (k, (id, s)) in [(ATUALIZAR + id, "Atualizar"), (RENOMEAR + id, "Renomear"), (APAGAR + id, "Apagar")].into_iter().enumerate() { v.push(Peca { r: Ret::novo(x + k as f32 * (q + 6.), y + 152., q, 28.), id, texto: s.into(), tipo: Tipo::Opcao(false) }) } }
        }
        13 => {
            texto(&mut v, &mut y, concat!("Lumaero ", env!("CARGO_PKG_VERSION")), Tipo::Titulo); for s in ["Barra, menu Iniciar e efeitos no estilo Frutiger Aero, feitos em Rust.", "Ctrl+Alt+B desliga e liga o Lumaero a qualquer momento."] { texto(&mut v, &mut y, s, Tipo::Texto) } y += 6.;
            opcoes(&mut v, &mut y, vec![(186, "Página no GitHub...".into(), false), (16, "Repositório de temas...".into(), false)]);
            texto(&mut v, &mut y, "Início", Tipo::Titulo); chave(&mut v, &mut y, COM_WINDOWS, c.com_windows);
            texto(&mut v, &mut y, "Atualizações", Tipo::Titulo); texto(&mut v, &mut y, &crate::atualizar::frase(), Tipo::Texto); y += 4.; chave(&mut v, &mut y, ATUALIZA, c.atualiza); opcoes(&mut v, &mut y, vec![if matches!(crate::atualizar::estado(), crate::atualizar::Estado::Pronta(_)) { (ENTRAR, "Reiniciar agora na versão nova".into(), false) } else { (PROCURAR, "Procurar agora".into(), false) }, (REGISTRO, "Abrir o registro de erros".into(), false)]);
            texto(&mut v, &mut y, "Marcas", Tipo::Titulo); for s in ["Os ícones originais e os nomes dos sistemas pertencem aos seus donos.", "Os menus e as barras são recriações, sem código da Microsoft ou da Apple.", "O Lumaero não tem ligação com a Microsoft, a Apple nem com os outros donos."] { texto(&mut v, &mut y, s, Tipo::Texto) } y += 4.; opcoes(&mut v, &mut y, vec![(LICENCAS, "Licenças de terceiros".into(), false)]);
            texto(&mut v, &mut y, "Desligar", Tipo::Titulo); opcoes(&mut v, &mut y, vec![(7, "Desligar por enquanto".into(), false), (8, "Fechar o Lumaero".into(), false), (183, "Resetar tudo...".into(), false)])
        }
        _ => { chave(&mut v, &mut y, 72, c.titulos); for s in ["Só funciona em programas com a barra de título comum do Windows.", "Navegadores, Discord, Spotify e outros que desenham a própria", "barra ficam como estão."] { texto(&mut v, &mut y, s, Tipo::Texto) } }
    }
    v
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Alvo { Nada, Fechar, Baixar, Pagina(usize), Peca(usize) }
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
    nome: Campo }
thread_local! { static J: RefCell<Option<Janela>> = const { RefCell::new(None) }; }
fn com<R>(f: impl FnOnce(&mut Janela) -> R) -> Option<R> { J.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.as_mut().map(f))) }
pub fn fechar() { let j = J.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.take())); if let Some(j) = j { let h = j.hwnd; unsafe { let _ = DestroyWindow(h); } } }


pub fn abrir(d: Dados, n: usize, area: RECT, e: f32) {
    if let Some(h) = com(|j| { j.virar(n); j.trocar(d.clone()); j.hwnd }) { win::ativar(h); return; }
    let e = e.min((area.bottom - area.top) as f32 / (A + 20.)).max(0.6); let (w, a) = ((W * e) as i32, (A * e) as i32); let (x, y) = ((area.left + area.right - w) / 2, (area.top + area.bottom - a) / 2);
    unsafe {
        let redondo = d.tema.raio_painel() > 0.; let Ok(vidro) = Vidro::novo(None, false, redondo, d.tema.receita_painel()) else { return }; let Ok(m) = GetModuleHandleW(None) else { return };
        let Ok(hw) = CreateWindowExW(WS_EX_APPWINDOW, w!("LumaeroAjustes"), w!("Personalizar o Lumaero"), WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX, x, y, w, a, Some(vidro.hwnd), None, Some(m.into()), None) else { return }; let Ok(pincel) = Pincel::novo(w, a, e) else { let _ = DestroyWindow(hw); return };
        win::cantos(hw, redondo); win::transparente(hw); vidro.mover(RECT { left: x, top: y, right: x + w, bottom: y + a });
        let mut j = Janela { hwnd: hw, vidro, pincel, d: d.clone(), e, n, pecas: vec![], icones: vec![], sobre: Alvo::Nada, calor: 0., desde: Instant::now(), luz: 0., puxa: None, segura: Alvo::Nada, tic: false, mexeu: false, rol: 0., rol_fim: 0., virou: None, selo: aba(n).y, prontos: 0, virada: None, fotos: Default::default(), nome: Campo::default(), firme: None, rolo: Default::default() }; j.trocar(d); J.set(Some(j)); let _ = ShowWindow(hw, SW_SHOW); let _ = SetForegroundWindow(hw);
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
/// Comeca (ou, com None, termina) de mudar o nome de uma guardada.
pub fn renomear(g: Option<&Guardada>) { com(|j| { j.nome = Campo::default(); if let Some(g) = g { j.nome.inserir(&g.nome); j.nome.tudo(); j.rol_fim = 0.; j.tique() } j.d.renomeia = g.map(|g| g.id); j.arrumar() }); }

impl Janela {
    fn trocar(&mut self, mut d: Dados) {
        d.renomeia = self.d.renomeia.filter(|i| d.guardadas.iter().any(|g| g.id == *i));
        let prontos = Icone::TODOS.iter().filter(|(i, _)| i.original() && originais::tem(*i)).count(); let mudou = prontos != self.prontos; self.prontos = prontos;
        if mudou || self.icones.is_empty() || self.d.icone != d.icone || self.d.tema.nome != d.tema.nome { let t = (64. * self.e) as i32; self.icones = Icone::TODOS.iter().filter_map(|(i, _)| self.pincel.bitmap(&icones::pixels(*i, t, &d.tema), t as u32, t as u32)).collect() }
        let redondo = d.tema.raio_painel() > 0.; self.vidro.ajustar(d.tema.receita_painel(), redondo); win::cantos(self.hwnd, redondo); self.d = d; let antes = std::mem::take(&mut self.pecas); self.arrumar();
        let muda = self.pecas.iter().find(|p| matches!(p.tipo, Tipo::Chave(m, _) if antes.iter().any(|a| a.id == p.id && matches!(a.tipo, Tipo::Chave(o, _) if o != m)))).map(|p| p.id); if let Some(i) = muda { self.virada = Some((i, Instant::now())); if self.hwnd_vivo() { self.tique() } }
    }
    fn arrumar(&mut self) { *self.rolo.borrow_mut() = None; self.pecas = pagina(self.n, &self.d, &|s| self.pincel.largura(s)); self.rol_fim = self.rol_fim.clamp(0., self.sobra()); self.rol = self.rol.clamp(0., self.sobra()); if !matches!(self.sobre, Alvo::Peca(i) if i < self.pecas.len()) { self.sobre = Alvo::Nada } self.redesenhar() }
    /// A barra de verdade do tema `n`, com os ajustes que ela teria ao ser escolhida.
    fn foto(&self, n: usize, r: Ret) { self.retrato(n, &format!("{} {}", self.prontos, serde_json::to_string(&Config { tema: String::new(), ..self.d.cfg.clone() }).unwrap_or_default()), &self.d.temas[n], &self.d.cfg, None, r) }
    /// A barra de uma guardada, igual a como ela vai ficar.
    fn foto_guardada(&self, n: usize, r: Ret) {
        let Some(g) = self.d.guardadas.get(n) else { return }; let Some(t) = self.d.temas.iter().find(|t| t.nome == g.cfg.tema) else { return self.pincel.texto("Este tema não está mais instalado", r, 12., false, true, self.d.tema.letra()) };
        let data = g.imagem.as_ref().and_then(|i| std::fs::metadata(i).ok()?.modified().ok()); self.retrato(USAR + g.id as usize, &format!("{} {data:?} {}", self.prontos, serde_json::to_string(&g.cfg).unwrap_or_default()), t, &g.cfg, Some(g.imagem.as_deref()), r)
    }
    fn retrato(&self, n: usize, chave: &str, t: &Tema, c: &Config, exato: Option<Option<&std::path::Path>>, r: Ret) {
        let mut g = self.fotos.borrow_mut(); let (m, fotos) = &mut *g;
        let m = m.get_or_insert_with(|| { let ex = format!("{}\\explorer.exe", std::env::var("WINDIR").unwrap_or_default()); let mut m = Modelo::com_apps([ex, sistema("notepad.exe"), sistema("mspaint.exe"), sistema("taskmgr.exe")].iter().enumerate().map(|(i, x)| { let mut a = App::de_programa(["Explorador", "Bloco de Notas", "Paint", "Tarefas"][i], x); a.id = i.to_string(); if i < 2 { a.janelas = vec![i as isize + 1] } a }).collect()); m.ativa = 1; m });
        if fotos.get(&n).is_none_or(|f| f.0 != chave) { let (w, a) = ((r.w * self.e).round() as i32, (r.a * self.e).round() as i32); if let Some(b) = crate::barra::retrato(t, c, m, w, a, w as f32 / 540., &crate::agora(), &crate::agora_mac(), exato).and_then(|px| self.pincel.bitmap(&px, w as u32, a as u32)) { fotos.insert(n, (chave.into(), b)); } }
        if let Some((_, b)) = fotos.get(&n) { self.pincel.dentro(r, 4., || self.pincel.imagem(b, r, 1.)) }
    }
    /// O player flutuante de verdade, parado, do tamanho que couber.
    fn solto(&self, d: Forma, r: Ret) {
        let k = 5000 + Forma::TODOS.iter().position(|f| f.0 == d).unwrap_or(0); let t = &self.d.tema; let (w, a) = d.tam(); let z = (r.w / w).min(r.a / a); let mut g = self.fotos.borrow_mut(); let fotos = &mut g.1;
        if fotos.get(&k).is_none_or(|f| f.0 != t.nome) { let (f, som) = flutuante::amostra(); if let Some(b) = flutuante::retrato(d, &f, &som, t, z * self.e).and_then(|(px, w, a)| self.pincel.bitmap(&px, w as u32, a as u32)) { fotos.insert(k, (t.nome.clone(), b)); } }
        if let Some((_, b)) = fotos.get(&k) { let (w, a) = (w * z, a * z); self.pincel.imagem(b, Ret::novo(r.x + (r.w - w) / 2., r.y + (r.a - a) / 2., w, a), 1.) }
    }
    /// Escreve no nome, ate o limite de letras.
    fn digitar(&mut self, s: &str) { let (a, b) = self.nome.sel(); let cabe = guardadas::LETRAS.saturating_sub(self.nome.tam() - (b - a)); let s: String = s.chars().filter(|c| !c.is_control()).take(cabe).collect(); if !s.is_empty() { self.nome.inserir(&s); } self.redesenhar() }
    /// Teclas da caixa do nome. None = a tecla nao e dela.
    fn tecla_no_nome(&mut self, k: VIRTUAL_KEY, ctrl: bool, shift: bool) -> Option<Feito> {
        let hw = self.hwnd; let c = &mut self.nome; match k {
            VK_RETURN => return Some(Feito::Aplicar(GUARDAR)), VK_ESCAPE if self.d.renomeia.is_some() => return Some(Feito::Aplicar(DESISTIR)),
            VK_BACK => { c.apagar(false, ctrl); } VK_DELETE => { c.apagar(true, ctrl); } VK_HOME => c.mover(0, shift), VK_END => c.mover(usize::MAX, shift),
            VK_LEFT | VK_RIGHT => { let f = k == VK_RIGHT; let (a, b) = c.sel(); let p = if ctrl { c.palavra(f) } else if !shift && a != b { if f { b } else { a } } else if f { c.cur + 1 } else { c.cur.saturating_sub(1) }; c.mover(p, shift) }
            VK_A if ctrl => c.tudo(), VK_Z if ctrl => { c.desfazer(); } VK_Y if ctrl => { c.refazer(); } VK_C | VK_X if ctrl => { let t = c.marcado(); if !t.is_empty() && crate::inicio::copiar(hw, &t) && k == VK_X { c.inserir(""); } } VK_V if ctrl => { let t = crate::inicio::colado(hw); self.digitar(&t) } _ => return None,
        } self.redesenhar(); Some(Feito::Nada)
    }
    fn letra_em(&self, r: Ret, x: f32) -> usize { let x = x - r.x - 12.; let mut antes = 0.; for i in 1..=self.nome.tam() { let w = self.pincel.largura_de(&self.nome.trecho(0, i), 13.5); if x < (antes + w) / 2. { return i - 1; } antes = w } self.nome.tam() }
    /// Quanto da pagina nao cabe na janela.
    fn sobra(&self) -> f32 { (self.pecas.iter().map(|p| p.r.base()).fold(0., f32::max) + 14. - A).max(0.) }
    fn virar(&mut self, n: usize) { if n != self.n { self.n = n; (self.rol, self.rol_fim) = (0., 0.); self.virou = Some(Instant::now()); self.sobre = Alvo::Nada; self.arrumar(); self.tique() } }
    fn onde(&self, p: &Peca) -> Ret { Ret { y: p.r.y - self.rol, ..p.r } }
    fn redesenhar(&self) { unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); } }
    /// So o pedaco de um item precisa mudar quando o mouse passa.
    fn sujar(&self, a: Alvo) { let r = match a { Alvo::Nada => return, Alvo::Fechar => fecha(), Alvo::Baixar => baixa(), Alvo::Pagina(i) => aba(i), Alvo::Peca(i) => match self.pecas.get(i) { Some(p) => self.onde(p), None => return } }; let (e, m) = (self.e, 3.); let r = RECT { left: ((r.x - m) * e) as i32, top: ((r.y - m).max(0.) * e) as i32, right: ((r.dir() + m) * e) as i32, bottom: ((r.base() + m) * e) as i32 }; unsafe { let _ = InvalidateRect(Some(self.hwnd), Some(&r), false); } }
    fn tique(&mut self) { if !self.tic { self.tic = true; { win::relogio(self.hwnd, 1, 15); } } }
    fn alvo(&self, x: f32, y: f32) -> Alvo {
        if fecha().tem(x, y) { return Alvo::Fechar; } if baixa().tem(x, y) { return Alvo::Baixar; } if let Some(i) = (0..PAGINAS.len()).find(|i| aba(*i).tem(x, y)) { return Alvo::Pagina(i); } if y < TOPO { return Alvo::Nada; } self.pecas.iter().position(|p| p.id != 0 && self.onde(p).tem(x, y)).map_or(Alvo::Nada, Alvo::Peca)
    }
    fn quente(&self, a: Alvo) -> f32 { if self.sobre == a { self.calor } else { 0. } }
    fn valor(&self, i: usize, x: f32) -> u8 { let t = trilho(self.pecas[i].r); (((x - t.x) / t.w).clamp(0., 1.) * 100.).round() as u8 }
    fn pintar(&self, area: Option<RECT>) {
        let e = self.e; let v = area.map_or(Ret::novo(0., 0., W, A), |r| Ret::novo(r.left as f32 / e, r.top as f32 / e, (r.right - r.left) as f32 / e, (r.bottom - r.top) as f32 / e)); let fora = |r: Ret| r.x > v.dir() + 4. || r.dir() + 4. < v.x || r.y > v.base() + 4. || r.base() + 4. < v.y;
        let (p, t) = (&self.pincel, &self.d.tema); let letra = t.letra(); let b = |a: f32| Cor::BRANCO.com(a); p.comecar_area(v); estilo::fundo(p, W, A, t);
        p.rotulo("Personalizar o Lumaero", Ret::novo(16., 4., 300., TOPO - 6.), letra); titulos::botao(p, Botao::Minimizar, baixa(), self.quente(Alvo::Baixar), self.segura == Alvo::Baixar, false, t); titulos::botao(p, Botao::Fechar, fecha(), self.quente(Alvo::Fechar), self.segura == Alvo::Fechar, false, t); p.linha(LADO, TOPO + 8., LADO, A - 14., letra.com(0.18), 1.);
        let marca = Ret { y: self.selo, ..aba(0) }; if !fora(marca) { estilo::realce(p, marca, 1., marca.x + marca.w / 2., t) }
        for (i, (s, ic)) in PAGINAS.iter().enumerate() { let r = aba(i); if fora(r) { continue; } let q = if self.n == i { 0. } else { (if t.estilo == Estilo::Mac { 0.18 } else { 0.55 }) * self.quente(Alvo::Pagina(i)) }; estilo::realce(p, r, q, self.luz, t); let c = t.letra_em(if self.n == i { (1. - (self.selo - r.y).abs() / 38.).max(0.) } else { q }); p.simbolo(ic, Ret::novo(r.x + 6., r.y, 22., r.a), c); p.rotulo(s, Ret::novo(r.x + 34., r.y, r.w - 38., r.a), c) }
        let k = self.virou.map_or(1., |v| (v.elapsed().as_secs_f32() / VIRA).min(1.)); let entra = 1. - (1. - k).powi(3); let corpo = Ret::novo(LADO + 1., TOPO, W - LADO - 3., A - TOPO - 3.);
        let desenha = |i: usize, x: &Peca, r: Ret, q: f32| {
            let fraco = if t.estilo == Estilo::Mac { 0.18 } else { 0.5 }; let moldura = |m: bool| { p.cheio(r, 5., letra.com(0.05), letra.com(0.1)); estilo::realce(p, r, if m { 1. } else { fraco * q }, if m { r.x + r.w / 2. } else { self.luz }, t); if !m { p.borda(r, 5., letra.com(0.22), letra.com(0.22), 1.) } t.letra_em(if m { 1. } else { 0. }) };
            match &x.tipo {
                Tipo::Titulo => { p.texto(&x.texto, r, 14.5, true, false, letra); let l = p.largura(&x.texto) * 1.3 + 14.; p.linha(r.x + l, r.y + r.a / 2. + 1., r.dir(), r.y + r.a / 2. + 1., letra.com(0.16), 1.) } Tipo::Texto => p.rotulo(&x.texto, r, letra.com(0.78)),
                Tipo::Opcao(m) => { let c = moldura(*m); p.rotulo(&x.texto, Ret::novo(r.x + 13., r.y, r.w - 14., r.a), c) }
                Tipo::Tema(n, m) => {
                    let c = moldura(*m); let v = Ret::novo(r.x + 8., r.y + 8., r.w - 16., r.a - 36.); self.foto(*n, v); p.borda(v, 4., letra.com(0.35), letra.com(0.35), 1.);
                    p.rotulo(&x.texto, Ret::novo(r.x + 9., r.base() - 24., r.w - 14., 20.), c)
                }
                Tipo::Guardada(n, m) => {
                    let c = moldura(*m); let v = Ret::novo(r.x + 8., r.y + 8., r.w - 16., r.a - 36.); self.foto_guardada(*n, v); p.borda(v, 4., letra.com(0.35), letra.com(0.35), 1.);
                    p.rotulo(&x.texto, Ret::novo(r.x + 9., r.base() - 24., r.w - 80., 20.), c); if *m { let w = p.largura("em uso"); p.rotulo("em uso", Ret::novo(r.dir() - w - 12., r.base() - 24., w + 4., 20.), c) }
                }
                Tipo::Nome => {
                    let claro = letra.r > 0.5; let f = if claro { Cor::PRETO.com(0.35) } else { b(0.75) }; p.cheio(r, 5., f, f); p.borda(r, 5., letra.com(0.5), letra.com(0.35), 1.); let z = Ret::novo(r.x + 12., r.y, r.w - 20., r.a); let em = |n: usize| if n == 0 { 0. } else { p.largura_de(&self.nome.trecho(0, n), 13.5) }; let (s0, s1) = self.nome.sel();
                    if s0 != s1 { let k = t.orbe_claro.com(0.6); p.cheio(Ret::novo(z.x + em(s0), r.y + 6., em(s1) - em(s0), r.a - 12.), 0., k, k) }
                    if self.nome.texto.is_empty() { p.texto("Nome, como Jogo ou Trabalho", z, 13.5, false, false, letra.com(0.55)) } else { p.texto(&self.nome.texto, z, 13.5, false, false, letra) } let cx = z.x + em(self.nome.cur) + 0.5; p.linha(cx, r.y + 7., cx, r.base() - 7., letra, 1.2)
                }
                Tipo::Icone(_, m) => { let c = moldura(*m); if let Some(b) = self.icones.get(x.id - icones::ID) { p.imagem(b, Ret::novo(r.x + r.w / 2. - 28., r.y + 7., 56., 56.), 1.) } let w = p.largura(&x.texto); p.rotulo(&x.texto, Ret::novo(r.x + (r.w - w) / 2., r.base() - 26., w + 4., 20.), c) }
                Tipo::Menu(k, m) => { let c = moldura(*m); crate::inicio::miniatura(p, Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.), *k, t); p.texto(&x.texto, Ret::novo(r.x + 4., r.base() - 24., r.w - 8., 20.), 11.5, false, true, c) }
                Tipo::Move(k, sai, m) => { let c = moldura(*m); self.tela(Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.), |z| { let (al, dy, ab) = crate::inicio::amostra(*k, self.vai(i, *sai), *sai); let h = z.a * 0.66 * ab; let f = Ret::novo(z.x + 5., z.base() - 8. - h + dy * 0.35, 40., h); if al > 0.02 && h > 1. { p.cheio(f, 2.5, t.vidro.com(0.9 * al), t.orbe_escuro.com(0.9 * al)); p.borda(f, 2.5, b(0.9 * al), b(0.5 * al), 1.) } }); p.texto(&x.texto, Ret::novo(r.x + 3., r.base() - 24., r.w - 6., 20.), 11., false, true, c) }
                Tipo::Solto(k, m) => { let c = moldura(*m); let z = Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.); p.cheio(z, 4., Cor { r: 0.36, g: 0.66, b: 0.92, a: 1. }, Cor { r: 0.52, g: 0.76, b: 0.6, a: 1. }); self.solto(*k, Ret::novo(z.x + 6., z.y + 4., z.w - 12., z.a - 8.)); p.borda(z, 4., Cor::PRETO.com(0.35), Cor::PRETO.com(0.35), 1.); p.texto(&x.texto, Ret::novo(r.x + 3., r.base() - 24., r.w - 6., 20.), 11.5, false, true, c) }
                Tipo::Troca(k, m) => { let c = moldura(*m); let gira = if self.sobre == Alvo::Peca(i) && self.hwnd_vivo() { let s = self.desde.elapsed().as_secs_f32() / 0.9; s.floor() + { let q = (s.fract() / 0.45).min(1.); q * q * (3. - 2. * q) } } else { 0. }; self.tela(Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.), |z| crate::troca::miniatura(p, z, *k, gira, t)); p.texto(&x.texto, Ret::novo(r.x + 3., r.base() - 24., r.w - 6., 20.), 11.5, false, true, c) }
                Tipo::Mini(k, m) => { let c = moldura(*m); self.tela(Ret::novo(r.x + 7., r.y + 7., r.w - 14., r.a - 33.), |z| for (f, al) in encolhe(*k, self.vai(i, true), z) { p.cheio(f, 2., b(0.95 * al), Cor { r: 0.82, g: 0.9, b: 0.97, a: 0.95 * al }); p.cheio(Ret { a: f.a.min(5.), ..f }, 2., t.orbe_claro.com(al), t.orbe_escuro.com(al)) }); p.texto(&x.texto, Ret::novo(r.x + 3., r.base() - 24., r.w - 6., 20.), 11., false, true, c) }
                Tipo::Chave(m, vale) => {
                    let mac = t.estilo == Estilo::Mac; let (bola, k, s) = self.chave(i, x.id, *m); p.cheio(r, 7., letra.com(0.05), letra.com(0.09)); if q > 0.01 { p.cheio(r, 7., letra.com(0.07 * q), letra.com(0.05 * q)); p.dentro(r, 7., || p.halo(self.luz, r.base(), 120., 26., t.luz, 0.35 * q)) }
                    let aceso = if mac { Cor { r: 0.2, g: 0.78, b: 0.35, a: 1. } } else { t.orbe_claro.com(1.) }; let c = Cor { a: v_a(letra.a * 0.2, 0.85, bola), ..if bola > 0.5 { aceso } else { letra } }; p.borda(r, 7., c, c, 1. + 0.4 * bola);
                    p.camada(r, if *vale { 1. } else { 0.5 }, || {
                        amostra::cena(p, x.id, k, s, Ret::novo(r.x + 6., r.y + 6., CENA, CARTAO - 12.), t); let tx = r.x + CENA + 20.; p.rotulo(&x.texto, Ret::novo(tx, r.y + 7., TEXTO, 24.), letra); p.texto(if *vale { amostra::textos(x.id).1 } else { amostra::pede(x.id) }, Ret::novo(tx, r.y + 30., TEXTO, 20.), 12., false, false, letra.com(0.75));
                        let z = Ret::novo(r.dir() - 58., r.y + (r.a - 24.) / 2., 46., 24.); let s = if *m { "Ligado" } else { "Desligado" }; let w = p.largura_de(s, 12.); p.texto(s, Ret::novo(z.x - w - 9., z.y, w + 4., 24.), 12., *m, false, letra.com(if *m { 0.95 } else { 0.6 }));
                        p.cheio(z, 12., letra.com(0.25), letra.com(0.15)); if bola > 0. { let (c1, c2) = if mac { (aceso, aceso) } else { (t.orbe_claro, t.orbe_escuro) }; p.cheio(z, 12., c1.com(bola), c2.com(bola)) } p.cheio(Ret::novo(z.x + 4., z.y + 2., z.w - 8., 9.), 4.5, b(0.5), b(0.05)); p.borda(z, 12., letra.com(0.45), letra.com(0.45), 1.);
                        let cx = z.x + 12. + (z.w - 24.) * bola; let g = 9.5 + if self.segura == Alvo::Peca(i) { 1.2 } else { 0.8 * q }; p.bola(cx, z.y + 12., g, g, 2., b(1.), Cor { r: 0.8, g: 0.85, b: 0.9, a: 1. }); p.elipse(cx, z.y + 12., g, g, Cor::PRETO.com(0.35), 1.)
                    })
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
    fn anima(&self) -> bool { matches!(self.sobre, Alvo::Peca(i) if matches!(self.pecas.get(i).map(|p| &p.tipo), Some(Tipo::Move(..) | Tipo::Mini(..) | Tipo::Troca(..) | Tipo::Chave(..) | Tipo::Amostra(..)))) || self.virada.is_some() }
    /// Posicao do botao da chave, a cena (0 desligada, 1 ligada) e os segundos dela. Com o mouse em cima, a cena compara os dois estados; logo apos um clique, fica no novo.
    fn chave(&self, i: usize, id: usize, m: bool) -> (f32, f32, f32) {
        let real = if m { 1. } else { 0. }; let virou = self.virada.filter(|v| v.0 == id).map(|v| v.1.elapsed().as_secs_f32()); let bola = virou.map_or(real, |q| { let k = 1. - (1. - (q / 0.2).min(1.)).powi(3); if m { k } else { 1. - k } });
        if self.sobre != Alvo::Peca(i) || !self.hwnd_vivo() { return (bola, bola, 1.1); } let s = self.desde.elapsed().as_secs_f32(); if virou.is_some() { return (bola, bola, s); } let c = s % 3.2; (bola, ((c - 0.5) / 0.3).clamp(0., 1.) - ((c - 2.9) / 0.3).clamp(0., 1.), (c - 0.5).max(0.))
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
fn aba(i: usize) -> Ret { Ret::novo(10., TOPO + 12. + i as f32 * 38., LADO - 20., 34.) }
fn trilho(r: Ret) -> Ret { Ret::novo(r.x + 12., r.y + r.a / 2. - 4., r.w - 84., 8.) }

enum Feito { Nada, Fechar, Baixar, Aplicar(usize), Vidro(usize, u8, bool) }
pub unsafe extern "system" fn procedimento(hw: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let (px, py) = ((l.0 & 0xffff) as i16 as f32, (l.0 >> 16 & 0xffff) as i16 as f32); let xy = |j: &Janela| (px / j.e, py / j.e);
    let f = match m {
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => { if com(|j| { let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(hw, &mut ps); if j.firme.is_none() { j.pintar(Some(ps.rcPaint)) } let p = j.firme.as_ref().unwrap_or(&j.pincel.sup); let _ = BitBlt(dc, 0, 0, p.w, p.a, Some(p.dc), 0, 0, SRCCOPY); let _ = EndPaint(hw, &ps); }).is_none() { return DefWindowProcW(hw, m, wp, l); } None }
        WM_MOVE | WM_SIZE => { com(|j| { if IsIconic(hw).as_bool() { return j.vidro.esconder(); } let mut r = RECT::default(); let _ = GetWindowRect(hw, &mut r); j.vidro.mover(r) }); crate::vidro::nossa_mexeu(hw); if m == WM_SIZE && !crate::efeito::animando(hw.0 as isize) { soltar(hw) } None }
        // o topo arrasta a janela
        WM_NCHITTEST => { let mut r = RECT::default(); let _ = GetWindowRect(hw, &mut r); let topo = com(|j| { let (x, y) = ((px - r.left as f32) / j.e, (py - r.top as f32) / j.e); y < TOPO && !fecha().tem(x, y) && !baixa().tem(x, y) }); return LRESULT(if topo == Some(true) { HTCAPTION } else { HTCLIENT } as isize); }
        WM_SETCURSOR if l.0 as u32 & 0xffff == HTCLIENT => {
            let mut q = POINT::default(); let _ = GetCursorPos(&mut q); let _ = ScreenToClient(hw, &mut q);
            let c = com(|j| match j.puxa.map_or_else(|| j.alvo(q.x as f32 / j.e, q.y as f32 / j.e), Alvo::Peca) { Alvo::Nada => IDC_ARROW, Alvo::Peca(i) if matches!(j.pecas[i].tipo, Tipo::Barra(_) | Tipo::Faixa(..)) => IDC_SIZEWE, Alvo::Peca(i) if j.pecas[i].tipo == Tipo::Nome => IDC_IBEAM, _ => IDC_HAND }).unwrap_or(IDC_ARROW); win::ponteiro(c); return LRESULT(1);
        }
        WM_MOUSEWHEEL => { com(|j| { let d = (wp.0 >> 16) as i16 as f32 / 120. * 76.; j.rol_fim = (j.rol_fim - d).clamp(0., j.sobra()); j.tique() }); None }
        WM_TIMER => { com(|j| {
            let k = (j.desde.elapsed().as_secs_f32() / 0.14).min(1.); j.calor = k; j.sujar(j.sobre); if let Some((id, q)) = j.virada { if let Some(i) = j.pecas.iter().position(|p| p.id == id) { j.sujar(Alvo::Peca(i)) } if q.elapsed().as_secs_f32() > 1.4 { j.virada = None; j.desde = Instant::now() } }
            let (a, b) = (aba(j.n).y, j.rol_fim); let anda = j.rol != b || j.selo != a || j.virou.is_some(); j.rol += (b - j.rol) * 0.28; if (b - j.rol).abs() < 0.4 { j.rol = b } j.selo += (a - j.selo) * 0.3; if (a - j.selo).abs() < 0.4 { j.selo = a } if j.virou.is_some_and(|v| v.elapsed().as_secs_f32() > VIRA) { j.virou = None } if anda { j.redesenhar() }
            if !anda && !j.anima() && k >= 1. && !std::mem::take(&mut j.mexeu) { win::parar(hw, 1); j.tic = false } }); None }
        WM_MOUSEMOVE => com(|j| {
            let (x, y) = xy(j); j.luz = x; if let Some(i) = j.puxa { return Feito::Vidro(j.pecas[i].id, j.valor(i, x), false); }
            let a = j.alvo(x, y); j.mexeu = true; if a != Alvo::Nada { j.tique() } if a != j.sobre { j.sujar(j.sobre); j.sobre = a; j.calor = 0.; j.desde = Instant::now(); let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 }); } Feito::Nada
        }),
        WM_MOUSELEAVE => { com(|j| { let a = std::mem::replace(&mut j.sobre, Alvo::Nada); j.sujar(a) }); None }
        WM_LBUTTONDOWN => com(|j| { let (x, y) = xy(j); let a = j.alvo(x, y); j.segura = a; if let Alvo::Peca(i) = a { if matches!(j.pecas[i].tipo, Tipo::Barra(_) | Tipo::Faixa(..)) { j.puxa = Some(i); SetCapture(hw); return Feito::Vidro(j.pecas[i].id, j.valor(i, x), false); } if j.pecas[i].tipo == Tipo::Nome { let n = j.letra_em(j.onde(&j.pecas[i]), x); j.nome.mover(n, GetKeyState(VK_SHIFT.0 as i32) < 0) } } j.redesenhar(); Feito::Nada }),
        WM_LBUTTONUP => com(|j| {
            let (x, y) = xy(j); if let Some(i) = j.puxa.take() { let _ = ReleaseCapture(); return Feito::Vidro(j.pecas[i].id, j.valor(i, x), true); } let a = j.alvo(x, y); if a != std::mem::replace(&mut j.segura, Alvo::Nada) { return Feito::Nada; }
            match a { Alvo::Nada => Feito::Nada, Alvo::Fechar => Feito::Fechar, Alvo::Baixar => Feito::Baixar, Alvo::Pagina(n) => { j.virar(n); Feito::Nada } Alvo::Peca(i) if j.pecas[i].tipo == Tipo::Nome => Feito::Nada, Alvo::Peca(i) => Feito::Aplicar(j.pecas[i].id) }
        }),
        WM_CAPTURECHANGED => { com(|j| j.puxa = None); None }
        WM_CHAR => com(|j| { if j.n == GUARDADAS { if let Some(c) = char::from_u32(wp.0 as u32) { j.digitar(c.encode_utf8(&mut [0; 4])) } } Feito::Nada }),
        WM_KEYDOWN if com(|j| j.n) == Some(GUARDADAS) && { let (ctrl, shift) = (GetKeyState(VK_CONTROL.0 as i32) < 0, GetKeyState(VK_SHIFT.0 as i32) < 0); let r = com(|j| j.tecla_no_nome(VIRTUAL_KEY(wp.0 as u16), ctrl, shift)).flatten(); let foi = r.is_some(); if let Some(Feito::Aplicar(id)) = r { crate::aplicar(id, hw) } foi } => None,
        WM_KEYDOWN => match VIRTUAL_KEY(wp.0 as u16) { k @ (VK_DOWN | VK_UP) => com(|j| { let n = (j.n + if k == VK_DOWN { 1 } else { PAGINAS.len() - 1 }) % PAGINAS.len(); j.virar(n); Feito::Nada }), _ => None },
        WM_CLOSE => Some(Feito::Fechar),
        _ => return DefWindowProcW(hw, m, wp, l),
    };
    match f { Some(Feito::Fechar) => fechar(), Some(Feito::Baixar) => crate::baixar(hw), Some(Feito::Aplicar(id)) => crate::aplicar(id, hw), Some(Feito::Vidro(id, v, fim)) => crate::ajustar_vidro(id, v, fim), _ => {} } LRESULT(0)
}

#[cfg(test)]
mod testes {
    use super::*;
    pub fn dados(t: usize) -> Dados { let temas = Tema::todos(); Dados { cfg: Config { tema: temas[t].nome.clone(), ..Default::default() }, tema: temas[t].clone(), temas, icone: Icone::Folha, guardadas: vec![], antes: false, renomeia: None } }
    fn exemplos() -> Vec<Guardada> { let ts = Tema::todos(); ["Mac Escuro", "Aurora", "Neon Roxo"].iter().enumerate().map(|(i, n)| { let t = ts.iter().find(|t| t.nome.contains(n)).unwrap_or(&ts[i]); let mut cfg = Config::default(); cfg.trocar_tema(t); if i == 1 { cfg.altura = 48; cfg.botao_busca = Some(true) } Guardada { id: i as u32 + 1, nome: ["Trabalho", "Jogo e live", "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW"][i].into(), cfg, imagem: None, atual: i == 1 } }).collect() }
    /// A caixa do nome se comporta como as do Windows e respeita o limite.
    #[test] fn nome_de_guardada() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let mut d = dados(0); d.guardadas = exemplos(); let pincel = Pincel::novo(W as i32, A as i32, 1.).unwrap(); let mut j = Janela { hwnd: HWND::default(), vidro: Vidro::vazio(), pecas: vec![], pincel, d, e: 1., n: GUARDADAS, icones: vec![], sobre: Alvo::Nada, calor: 0., desde: Instant::now(), luz: 0., puxa: None, segura: Alvo::Nada, tic: true, mexeu: false, rol: 0., rol_fim: 0., virou: None, selo: 0., prontos: 0, virada: None, fotos: Default::default(), nome: Campo::default(), firme: None, rolo: Default::default() }; j.arrumar();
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
    /// Nada sai da janela nem fica em cima de outra coisa, em nenhuma pagina.
    #[test] fn paginas_cabem() {
        let p = Pincel::novo(8, 8, 1.).unwrap(); let mut d = dados(0); d.guardadas = exemplos(); d.antes = true;
        for n in 0..PAGINAS.len() { let v = pagina(n, &d, &|s| p.largura(s)); for (i, a) in v.iter().enumerate() { assert!(a.r.x >= X && a.r.dir() <= W - 8. && a.r.y >= TOPO , "{n} {a:?}"); for b in &v[i + 1..] { assert!(a.r.x >= b.r.dir() || b.r.x >= a.r.dir() || a.r.y >= b.r.base() || b.r.y >= a.r.base(), "{n} {a:?} {b:?}") } } }
    }
    /// Desenha paginas, menus e botoes sobre um fundo inventado: SAIDA=pasta cargo test retratos -- --ignored
    /// Nenhuma funcao pode sumir quando a janela muda de cara.
    #[test] fn toda_opcao_continua_na_janela() {
        let mut d = dados(0); d.guardadas = exemplos(); d.antes = true; let mut ids: Vec<usize> = (0..PAGINAS.len()).flat_map(|n| pagina(n, &d, &|s| s.len() as f32 * 7.)).map(|p| p.id).collect(); let sete = d.temas.iter().position(|t| t.estilo.do7()).unwrap(); let mut e = dados(sete); ids.extend(pagina(1, &e, &|_| 50.).iter().map(|p| p.id)); e.cfg.aero.insert(e.tema.nome.clone(), Aero::pronta(3)); ids.extend(pagina(1, &e, &|_| 50.).iter().map(|p| p.id));
        let quer = [1, 2, 3, 4, 5, 6, 7, 8, 9, 14, 16, 17, 71, 72, 113, 182, 183, 186, 187, 188, 189, 190, 200, 227, 228, 229, 231, 232, 251, 252, 253, 254, 266, 267, 269, 279, 280, 281, 282, 283, LIGA7, VIDRO7, FORCA7, MATIZ, SATURA, BRILHO, VIVO, ESCONDE, NO_DESKTOP, RENTE, ZOOM, VAO, VAO + 1, VAO_FIM, BANDEJA, LUZ_TUDO, REGISTRO, ATUALIZA, PROCURAR, LICENCAS, COM_WINDOWS, GRUPOS_MAC, AVISOS, MANDOS, FORCA_LUZ, GUARDAR, VOLTAR].into_iter().chain(20..20 + AoMinimizar::TODOS.len()).chain(284..284 + AoMinimizar::TODOS.len()).chain(40..=42).chain(64..=68).chain(100..100 + MenuIni::TODOS.len()).chain(114..=119).chain(184..=185).chain(191..=198).chain(214..=226).chain(233..240 + Forma::TODOS.len()).chain(255..=265).chain(270..=278).chain(LUZ..=LUZ_FIM).chain(COR_LUZ..=COR_LUZ_FIM).chain(COR7..COR7 + 16);
        for i in quer { assert!(ids.contains(&i), "sumiu a opcao {i}") }
    }
    #[test] fn cor_do_vidro_so_nos_temas_do_7() {
        for i in 0..Tema::todos().len() {
            let mut d = dados(i); let sete = d.tema.estilo.do7(); let tem = |d: &Dados, id: usize| pagina(1, d, &|s| s.len() as f32 * 7.).iter().any(|p| p.id == id); assert_eq!(tem(&d, LIGA7), sete, "{}", d.tema.nome); assert!(!tem(&d, MATIZ) && tem(&d, TRANSPARENCIA));
            d.cfg.aero.insert(d.tema.nome.clone(), Aero::pronta(3)); assert_eq!(tem(&d, MATIZ), sete); assert_eq!(tem(&d, COR7 + 15), sete);
        }
    }
    #[test] #[ignore] fn retratos() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } let pasta = std::env::var("SAIDA").unwrap(); let (w, a) = (W as usize, A as usize); let col = 3;
        let casos: Vec<(usize, usize)> = [(0, 0), (8, 0), (0, 1), (2, 2), (3, 3), (6, 4), (8, 5), (10, 6), (11, 3), (1, 4), (0, 6), (4, 7), (9, 13), (5, 8), (8, 9), (0, 10), (8, 10), (4, 11), (0, 8), (8, GUARDADAS), (11, GUARDADAS), (2, 8), (15, 0), (15, 8), (16, 5), (17, 3), (18, 7), (19, 6), (20, 2)].into(); let cor7 = std::env::var("COR7").is_ok(); let casos = if cor7 { let ts = Tema::todos(); let i = |n: &str| ts.iter().position(|t| t.nome == n).unwrap(); let r = i("Windows 7 Raiz"); let v = ts.iter().position(|t| t.estilo == Estilo::Novo7).unwrap(); let e = ts.iter().position(|t| t.estilo == Estilo::Win7 && !t.claro7()).unwrap(); vec![(r, 1), (r, 1), (r, 1), (v, 1), (v, 1), (e, 1)] } else { casos }; let mut out = vec![0u8; w * col * a * casos.len().div_ceil(col) * 4]; let total = w * col;
        for (k, (t, n)) in casos.iter().enumerate() {
            let mut d = dados(*t); if cor7 && k != 0 && k != 3 { d.cfg.aero.insert(d.tema.nome.clone(), Aero { vidro: k != 2, ..Aero::pronta([0, 0, 7, 0, 3, 10][k]) }); d.tema = d.tema.ajustado(&d.cfg) } if *n == GUARDADAS { d.guardadas = exemplos(); d.antes = k % 2 == 0 } let pincel = Pincel::novo(w as i32, a as i32, 1.).unwrap(); let icones = Icone::TODOS.iter().filter_map(|(i, _)| pincel.bitmap(&icones::pixels(*i, 64, &d.tema), 64, 64)).collect(); let r = d.tema.receita_painel();
            let j = Janela { hwnd: HWND::default(), vidro: Vidro::vazio(), pecas: pagina(*n, &d, &|s| pincel.largura(s)), pincel, d, e: 1., n: *n, icones, sobre: Alvo::Peca(2), calor: 1., desde: Instant::now(), luz: 400., puxa: None, segura: Alvo::Nada, tic: false, mexeu: false, rol: 0., rol_fim: 0., virou: None, selo: aba(*n).y, prontos: 0, virada: None, fotos: Default::default(), nome: Campo::default(), firme: None, rolo: Default::default() }; let mut j = j; if k == 1 { j.rol = j.sobra() } let mede = |a: Option<RECT>| { let i = Instant::now(); for _ in 0..20 { j.pintar(a) } i.elapsed().as_secs_f32() * 50. }; let cheio = mede(None); let antes = j.pincel.sup.pixels().to_vec(); let z = j.pecas[2].r; let parte = mede(Some(RECT { left: z.x as i32 - 2, top: z.y as i32 - 2, right: z.dir() as i32 + 2, bottom: z.base() as i32 + 2 })); let pior = antes.iter().zip(j.pincel.sup.pixels()).map(|(a, b)| a.abs_diff(*b)).max().unwrap(); let onde = antes.iter().zip(j.pincel.sup.pixels()).position(|(a, b)| a.abs_diff(*b) >= 12).map(|p| (p / 4 % w, p / 4 / w)); println!("{k}: inteira {cheio:.2} ms, um pedaco {parte:.2} ms, diferenca {pior} em {onde:?}, pedaco {z:?}, rolagem {}", j.rol); assert!(pior < 12); let px = j.pincel.sup.pixels();
            for y in 0..a { for x in 0..w { let s = &px[(y * w + x) * 4..][..4]; let o = (((k / col) * a + y) * total + (k % col) * w + x) * 4; let (fx, fy) = (x as f32 / w as f32, y as f32 / a as f32); let ceu = [235. - 120. * fy, 190. - 20. * fy, 90. + 60. * fx]; for (c, q) in [r.cor.b, r.cor.g, r.cor.r].iter().enumerate() { let f = ceu[c] * (1. - r.cor.a) + q * 255. * r.cor.a; out[o + c] = (s[c] as f32 + f * (1. - s[3] as f32 / 255.)).min(255.) as u8 } out[o + 3] = 255 } }
        }
        win::salvar_png(std::path::Path::new(&format!("{pasta}/{}.png", if cor7 { "cor7" } else { "ajustes" })), &out, total as u32, (out.len() / 4 / total) as u32).unwrap();
    }
    /// Rolando, a folha pronta mostra a mesma pagina que o desenho comum; e quanto custa cada quadro.
    #[test] fn rolar_usa_a_mesma_pagina() {
        unsafe { let _ = windows::Win32::System::Ole::OleInitialize(None); } for (t, n) in [(12, 0), (0, 0), (8, 5)] {
            let d = dados(t); let pincel = Pincel::novo(W as i32, A as i32, 1.).unwrap(); let r = pagina(n, &d, &|s| pincel.largura(s)); let mut j = Janela { hwnd: HWND::default(), vidro: Vidro::vazio(), pecas: r, pincel, d, e: 1., n, icones: vec![], sobre: Alvo::Peca(3), calor: 1., desde: Instant::now(), luz: 400., puxa: None, segura: Alvo::Nada, tic: false, mexeu: false, rol: 0., rol_fim: 0., virou: None, selo: aba(n).y, prontos: 0, virada: None, fotos: Default::default(), nome: Campo::default(), firme: None, rolo: Default::default() };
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
