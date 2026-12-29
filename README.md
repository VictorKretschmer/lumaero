# Lumaero

Barra de tarefas e menu Iniciar no estilo **Frutiger Aero** para Windows 11, feitos em Rust. Vidro, luz que segue o mouse e temas de verdade: cada estilo muda o formato da barra, não só a cor.

![Os temas do Lumaero](docs/temas.png)

> Versão 0.3, ainda em testes. Se o programa fechar ou travar e cair, a barra do Windows volta sozinha.

## O que já faz

- **7 estilos e 12 temas:** Windows 7, Vista, Frutiger Aero, Liquid Glass, Mac, Neon e Metal.
- **Substitui a barra do Windows** em todos os monitores e traz junto os apps fixados, na mesma ordem, e os ícones de segundo plano.
- **Fixar e desafixar** pelo botão direito. A lista fica em `fixados.json`; o Windows também recebe o pedido, mas versões recentes costumam ignorá-lo.
- **Menus e Iniciar mudam com o tema**, com vidro de verdade. O botão direito no Iniciar abre atalhos do sistema.
- **Borrão e transparência em porcentagem**, iguais em todos os monitores.
- **Janela de personalização** com temas, vidro, efeitos, ícones e barra. Tudo muda na hora.
- **Menu Iniciar próprio**, com busca, no botão e na tecla Windows.
- **Botão direito completo:** tarefas de cada app, fixar, finalizar tarefa e fechar janela.
- **Miniaturas ao vivo**, que deslizam de um app para o outro. Parar o mouse em uma delas faz a janela crescer até o lugar real.
- **Efeitos à escolha** ao clicar e abrir, no jeito de cada sistema, e 11 animações para minimizar, feitas na placa de vídeo. A de voltar pode ser igual ou outra.
- **Mostrar área de trabalho** como no Windows: clique mostra e devolve as janelas; parar o mouse deixa espiar.
- **Botões de janela no estilo do tema** (experimental, desligado por padrão), só em programas com a barra de título comum do Windows.
- **Arrastar arquivos** para um app ou para a barrinha da área de trabalho.
- **Ícone do Iniciar:** nove desenhados pelo próprio programa (Windows 95, XP, Vista, 7, 8, 10, 11, folha e gota), uma imagem sua ou o original do Windows 7, que só é baixado se você pedir.
- **Menu Iniciar em 12 estilos:** Lumaero, Windows 7, Vista, XP, 95, Metro (Windows 8), Windows 10, Windows 11, Launchpad e Spotlight do Mac, Bolhas e Lista simples. Todos com busca, teclado e os apps fixados na barra (menos os que só têm lista ou busca). Por padrão, combina com o tema.
- **Ordem dos ícones:** arraste um ícone para mudar de lugar. A ordem fica gravada e vale em todos os monitores.
- **Encaixe das janelas** nas barras arredondadas: barra solta com respiro, moldura em volta da janela ou encostada.

## Usar

Abra o `lumaero.exe`. Para mudar tudo, clique com o botão direito em um espaço vazio da barra e vá em **Personalizar**.

`Ctrl+Alt+B` desliga a barra e devolve a do Windows. O mesmo atalho liga de novo.

O programa guarda as preferências em `config.json`, ao lado dele. Temas extras vão na pasta `temas`, também ao lado. Há mais em [lumaero-temas](https://github.com/VictorKretschmer/lumaero-temas).

## Compilar

```
cargo build --release
cargo test
```

`lumaero --folha temas.png` desenha todos os temas em uma imagem.

## O que ele mexe no Windows

- Esconde a barra do Windows enquanto está aberto e a devolve ao sair.
- Recebe os avisos de ícones de segundo plano e repassa todos para o Windows.
- Observa o teclado só para saber se a tecla Windows foi apertada sozinha. Nenhuma outra tecla é guardada ou enviada.
- Só usa a internet se você escolher o ícone original do Windows 7. Ele pergunta antes, baixa uma única imagem do GitHub e confere se o arquivo é o esperado.

Algumas funções usam partes internas do Windows, sem documentação oficial (animações, espiar a área de trabalho e fixar apps). Uma atualização do Windows pode quebrá-las.

Com os botões de janela ligados, ele pinta a barra de título da janela em uso e devolve a cor ao desligar. Se o Lumaero for encerrado à força, a cor fica até o programa ser reaberto.

## Ainda não faz

Alt+Tab próprio, player de música, tela de configurações, loja de temas dentro do programa e animação própria ao fechar ou maximizar janelas.

## Créditos

O jeito de fixar apps segue a ideia de [Gee Law](https://geelaw.blog/entries/msedge-pins/), também usada pelo Firefox. Licença MIT.

O botão Iniciar original do Windows 7 pertence à Microsoft e não faz parte deste repositório nem do programa. Ele é baixado de [RetroBar_Windows7_Theme](https://github.com/DimonByte/RetroBar_Windows7_Theme), a pedido de quem usa. O Lumaero não tem ligação com a Microsoft.
