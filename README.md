# Lumaero

Barra de tarefas e menu Iniciar no estilo **Frutiger Aero** para Windows 11, feitos em Rust. Vidro, luz que segue o mouse e temas de verdade: cada estilo muda o formato da barra, não só a cor.

![Os temas do Lumaero](docs/temas.png)

> Versão 0.2, ainda em testes. Se o programa fechar ou travar e cair, a barra do Windows volta sozinha.

## O que já faz

- **7 estilos e 12 temas:** Windows 7, Vista, Frutiger Aero, Liquid Glass, Mac, Neon e Metal.
- **Substitui a barra do Windows** em todos os monitores e traz junto os apps fixados, na mesma ordem, e os ícones de segundo plano.
- **Fixar e desafixar** pelo botão direito. A lista fica em `fixados.json`; o Windows também recebe o pedido, mas versões recentes costumam ignorá-lo.
- **Menus próprios**, no vidro do tema, na barra e em cada app.
- **Vidro com borrão ou cristalino**, sempre transparente, e paisagens que se movem o tempo todo.
- **Menu Iniciar próprio**, com busca, no botão e na tecla Windows.
- **Botão direito completo:** tarefas de cada app, fixar, finalizar tarefa e fechar janela.
- **Miniaturas ao vivo**, que deslizam de um app para o outro. Parar o mouse em uma delas faz a janela crescer até o lugar real.
- **Efeitos à escolha** ao clicar e abrir, no jeito de cada sistema, e 11 animações para minimizar: Mac, Windows 7, elástico, arco, líquido, TV antiga e outras.
- **Arrastar arquivos** para um app ou para a barrinha da área de trabalho.
- **Ícone do Iniciar** trocável por uma imagem sua.

## Usar

Abra o `lumaero.exe`. Para mudar tudo, clique com o botão direito em um espaço vazio da barra e vá em **Personalizar o Lumaero**.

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
- Não usa a internet.

Algumas funções usam partes internas do Windows, sem documentação oficial (vidro e fixar apps). Uma atualização do Windows pode quebrá-las.

## Ainda não faz

Alt+Tab próprio, player de música, tela de configurações, loja de temas dentro do programa e animação própria ao fechar ou maximizar janelas.

## Créditos

O jeito de fixar apps segue a ideia de [Gee Law](https://geelaw.blog/entries/msedge-pins/), também usada pelo Firefox. Licença MIT.
