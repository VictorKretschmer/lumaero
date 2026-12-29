# Lumaero

Barra de tarefas e menu Iniciar no estilo **Frutiger Aero** para Windows 11, feitos em Rust. Vidro, luz que segue o mouse e temas de verdade: cada estilo muda o formato da barra, não só a cor.

![Os temas do Lumaero](docs/temas.png)

> Versão 0.6, ainda em testes. Se o programa fechar ou travar e cair, a barra do Windows volta sozinha.

## O que já faz

- **8 estilos e 15 temas:** Windows 7, Windows 7 Revitalizado, Vista, Frutiger Aero, Liquid Glass, Mac, Neon e Metal.
- **Substitui a barra do Windows** em todos os monitores e traz junto os apps fixados, na mesma ordem, e os ícones de segundo plano.
- **Windows 7 Raiz:** as medidas da barra do 7 (40 pixels de altura, botões de 62, ícones de 32), botão e menu do 7, botões empilhados quando há várias janelas e laranja piscando quando um app chama. Ao trocar de tema, seus ajustes voltam.
- **Mac:** dock solto no centro, com zoom que empurra os vizinhos, Launchpad, lixeira e pulo ao abrir, e barra de menus no topo com a maçã, o app em uso, os ícones de segundo plano e o relógio. As janelas maximizadas param logo acima do dock. Os menus de cada programa (Arquivo, Editar) não aparecem nela.
- **Atalhos do 7:** Shift+clique abre outra janela, Ctrl+Shift+clique abre como administrador e Ctrl+clique passa de uma janela para a outra. O nome ao lado do ícone é opcional.
- **Fixar e desafixar** pelo botão direito. A lista fica em `fixados.json`; o Windows também recebe o pedido, mas versões recentes costumam ignorá-lo.
- **Alt+Tab próprio**, com as janelas ao vivo em 7 formatos (roleta, cartões 3D, capas 3D, leque, grade, miniaturas e ícones do Mac) e 5 jeitos de aparecer. Shift volta, as setas andam, Delete fecha a janela e Esc desiste. Dá para desligar e ficar com o do Windows.
- **Menus e Iniciar mudam com o tema**, com vidro de verdade. O botão direito no Iniciar abre atalhos do sistema.
- **Borrão e transparência em porcentagem**, iguais em todos os monitores.
- **Janela de personalização** com temas, vidro, efeitos, ícones e barra. Tudo muda na hora, e cada tema aparece com a barra real dele.
- **Menu Iniciar próprio**, com busca, no botão e na tecla Windows.
- **Botão direito completo:** tarefas de cada app, fixar, finalizar tarefa e fechar janela.
- **Miniaturas ao vivo**, que deslizam de um app para o outro. Parar o mouse em uma delas faz a janela crescer até o lugar real.
- **Efeitos à escolha** ao clicar e abrir, no jeito de cada sistema, e 11 animações para minimizar, feitas na placa de vídeo. A de voltar pode ser igual ou outra.
- **Mostrar área de trabalho** como no Windows: clique mostra e devolve as janelas; parar o mouse deixa espiar.
- **Botões de janela no estilo do tema** (experimental, desligado por padrão), só em programas com a barra de título comum do Windows.
- **Arrastar arquivos** para um app ou para a barrinha da área de trabalho.
- **Ícone do Iniciar:** dez desenhados pelo próprio programa (Windows 95, XP, Vista, 7, 8, 10, 11, folha, gota e Launchpad), uma imagem sua ou um de 15 originais (Windows 95 a 11, Longhorn, Apple, Finder, Ubuntu, KDE, GNOME, Tux e Android), que só são baixados se você pedir.
- **Menu Iniciar em 12 estilos:** Lumaero, Windows 7, Vista, XP, 95, Metro (Windows 8), Windows 10, Windows 11, Launchpad e Spotlight do Mac, Bolhas e Lista simples. Todos com busca, teclado e os apps fixados na barra (menos os que só têm lista ou busca). Por padrão, combina com o tema.
- **Grupos de apps** nos menus Iniciar (Jogos, Internet, Criação, Sistema e outros), em pastas ou em títulos. O botão direito em um app muda o grupo dele, e dá para desligar tudo.
- **Entrada e saída animadas** em cada menu, com 8 animações para escolher.
- **Ordem dos ícones:** arraste um ícone para mudar de lugar. A ordem fica gravada e vale em todos os monitores.
- **Encaixe das janelas** nas barras arredondadas: a barra flutua com a tela livre e enche a largura toda quando uma janela encosta nela, sem vãos. Também há barra solta com respiro, moldura em volta da janela, encostada ou com a janela passando por baixo da barra.

## Usar

Abra o `lumaero.exe`. Para mudar tudo, clique com o botão direito em um espaço vazio da barra (no tema Mac, na barra do topo) e vá em **Personalizar**.

`Ctrl+Alt+B` desliga a barra e devolve a do Windows. O mesmo atalho liga de novo.

O programa guarda as preferências em `config.json` e os grupos de apps em `grupos.json`, ao lado dele. Temas extras vão na pasta `temas`, também ao lado. Há mais em [lumaero-temas](https://github.com/VictorKretschmer/lumaero-temas).

## Compilar

```
cargo build --release
cargo test
```

`lumaero --folha temas.png` desenha todos os temas em uma imagem.

## O que ele mexe no Windows

- Esconde a barra do Windows enquanto está aberto e a devolve ao sair.
- Recebe os avisos de ícones de segundo plano e repassa todos para o Windows.
- Observa o teclado para saber se a tecla Windows foi apertada sozinha e para fazer o Alt+Tab. Nenhuma tecla é guardada ou enviada.
- Só usa a internet se você escolher um ícone original. Ele pergunta antes, baixa a imagem do GitHub ou do Wikimedia Commons e confere se o arquivo é o esperado.

Algumas funções usam partes internas do Windows, sem documentação oficial (animações, espiar a área de trabalho e fixar apps). Uma atualização do Windows pode quebrá-las.

Com os botões de janela ligados, ele pinta a barra de título da janela em uso e devolve a cor ao desligar. Se o Lumaero for encerrado à força, a cor fica até o programa ser reaberto.

## Ainda não faz

Player de música, tela de configurações, loja de temas dentro do programa e animação própria ao fechar ou maximizar janelas.

O Alt+Tab do Windows ainda aparece quando a janela da frente roda como administrador, como o Gerenciador de Tarefas, e em jogos em tela cheia exclusiva.

## Créditos

O jeito de fixar apps segue a ideia de [Gee Law](https://geelaw.blog/entries/msedge-pins/), também usada pelo Firefox. Licença MIT.

Os ícones originais pertencem aos donos de cada marca e não fazem parte deste repositório nem do programa. São baixados a pedido de quem usa; os endereços estão em [src/originais.rs](src/originais.rs). O Lumaero não tem ligação com a Microsoft, a Apple nem com os outros projetos citados.
