# Lumaero

**Personalize o Windows 11 inteiro:** barra de tarefas, menu Iniciar, Alt+Tab, animações das janelas, ilha e player de música, em um programa só e leve, feito em Rust.

Tem barras clássicas (Windows XP, 7, 8, 10 e 11), versões **revitalizadas** delas, o estilo do Mac e visuais novos, como Liquid Glass, Neon e Frutiger Aero. Cada estilo muda o formato e o jeito de funcionar da barra, não só a cor, e você pode criar o seu.

![Os 24 temas do Lumaero](docs/temas.png)

> Ainda em testes. Este texto descreve o código deste repositório; a última versão pronta para baixar pode ter menos funções. Se o programa fechar ou travar e cair, a barra do Windows volta sozinha.

**Neste texto:** [Temas](#temas) · [Barra](#barra-de-tarefas) · [Menu Iniciar](#menu-iniciar) · [Janelas e Alt+Tab](#janelas-e-alttab) · [Música](#música) · [Ilha](#ilha) · [Primeira vez](#primeira-vez) · [Personalizar](#personalizar) · [Como usar](#como-usar) · [Privacidade](#o-que-ele-mexe-no-windows)

## Temas

São 24 temas em 14 estilos.

| Família | Temas |
|---|---|
| **Windows 7** | Raiz, Azul, Escuro, Revitalizado e Revitalizado Noite |
| **Windows XP, Vista e 8** | Windows XP, Vista Preto e Windows 8 |
| **Windows 10** | Escuro, Claro e Revitalizado |
| **Windows 11** | Claro, Escuro, Revitalizado e Revitalizado Noite |
| **Mac** | Claro e Escuro |
| **Frutiger Aero** | Céu e Grama, Aquário e Aurora |
| **Outros** | Liquid Glass claro e escuro, Neon Roxo e Metal Cromado |

- **Os que imitam um sistema** (Windows 7 Raiz, XP, 8, 10, 11 e Mac) mudam também medidas, efeitos, botão Iniciar, menu e pesquisa. Ao sair deles, seus ajustes voltam.
- **Os revitalizados** partem do original e modernizam o vidro e a luz.
- **O Mac** tem dock solto com zoom, lixeira, pulo ao abrir e barra de menus no topo, com o app em uso, os ícones de segundo plano e o relógio. Clicar no nome do app abre as opções dele: minimizar, maximizar, ocultar os outros, nova janela, lista de janelas e encerrar. Os menus próprios de cada programa (Arquivo, Editar) não aparecem nela.
- **Vidro ajustável:** borrão e transparência em porcentagem. Nos temas do Windows 7 dá para escolher a cor do vidro: 16 prontas ou a sua, com matiz, saturação e brilho.
- **Temas extras** são arquivos `.json`. Há mais em [lumaero-temas](https://github.com/VictorKretschmer/lumaero-temas).

## Barra de tarefas

- **Substitui a barra do Windows** em todos os monitores e traz os apps fixados, na mesma ordem, e os ícones de segundo plano.
- **Fixar, desafixar e reordenar:** pelo botão direito ou arrastando o ícone. A ordem vale em todos os monitores.
- **Botão direito completo:** tarefas de cada app, fixar, finalizar tarefa e fechar janela. No espaço vazio há Gerenciador de Tarefas, ajustes rápidos e **organizar janelas** (em cascata, lado a lado ou uma sobre a outra).
- **Cliques repetidos sem engasgo:** clicar de novo no meio da animação inverte o caminho da janela, e cada janela se move por conta própria. Com várias janelas, o clique abre a primeira. Clicar mais de uma vez em um app que está abrindo não abre outro.
- **Fechar com cuidado:** se o programa perguntar algo, como salvar, a pergunta vem para a frente. Fechar uma miniatura mantém as outras na tela.
- **Miniaturas ao vivo**, que deslizam de um app para o outro. Parar o mouse em uma delas mostra a janela no lugar real, e a distância até a barra é ajustável.
- **Controles na miniatura:** pausar, pular e adiantar a música ou o vídeo sem abrir a janela, quando o programa informa ao Windows o que está tocando.
- **Avisos nos ícones:** número de mensagens e progresso de downloads, para os programas que mandam isso à barra do Windows.
- **Esconder sozinha** (opcional): desce quando o mouse sai e volta na borda de baixo da tela. Se preferir, só a tecla Windows a traz: um toque mostra a barra e outro abre o menu. Pode ficar sempre à vista quando só a área de trabalho aparece.
- **Colada na borda** (opcional): tira o vão entre a barra solta e o fim da tela.
- **Ícones perto do relógio:** aparecem só os que você fixou no Windows; os outros ficam na setinha. Dá para mostrar todos.
- **Barra de menus do Mac:** janelas e avisos que nascem embaixo dela (o de um antivírus, por exemplo) descem para logo abaixo.
- **Ícone da barra de cima:** troque o do canto esquerdo por outro da lista ou por uma imagem sua, sem mexer no botão do menu Iniciar. Fica em **Personalizar → Ícone do Iniciar** ou no botão direito dele.
- **Tela cheia:** some no monitor do jogo ou do vídeo e continua nos outros.
- **Mostrar área de trabalho:** um clique mostra e devolve as janelas; parar o mouse deixa espiar.
- **Arrastar arquivos** para um app ou para o canto da área de trabalho.
- **Rede, volume e bateria** com o estado de verdade. A roda do mouse no volume muda o som.
- **Botões opcionais:** pesquisar, visão de tarefas e notificações.
- **Encaixe das janelas** nas barras arredondadas: automático, sempre solta, com moldura, encostada ou com a janela por baixo.
- **Também dá para mudar** a altura, os ícones no centro, o zoom com o mouse (e o tamanho dele) e o nome ao lado do ícone.

## Menu Iniciar

- **12 estilos:** Lumaero, Windows 7, Vista, XP, 95, Metro (Windows 8), 10, 11, Launchpad e Spotlight do Mac, Bolhas e Lista simples. Por padrão, combina com o tema.
- **Páginas do Launchpad:** troque com a roda, com as setas ou arrastando em qualquer lugar, como no celular.
- **Nomes compridos:** pare o mouse em um app com o nome cortado e ele aparece inteiro.
- **Launchpad do Mac organizável:** no modo de arrumar, arraste para mudar a ordem, com os ícones deslizando para abrir espaço, solte um app em cima do outro para criar uma pasta e esconda o que não usa.
- **Tudo congelado ao arrastar:** os ícones só abrem espaço quando você descansa o mouse em um lugar. Os tempos do tremor, do deslize e das pastas foram medidos em gravações do Launchpad.
- **Páginas que não se misturam:** cada página do Launchpad guarda os próprios apps. Tirar um deixa a vaga nela, e no fim sempre dá para começar outra.
- **Pastas do Launchpad como no Mac:** a pasta cresce a partir do ícone. Arraste um app para fora e ela fecha com ele na mão; pare em cima de uma pasta e ela abre. Clique no nome para mudar.
- **Sua arrumação nunca se perde:** troque para ordem automática ou grupos e volte para a sua quando quiser, com as mesmas pastas e nomes. Dá para ter mais de uma.
- **Modo de arrumar, como no macOS:** segure um ícone, ou escolha **Arrumar os ícones** no botão direito, e todos tremem, com um X para ocultar. Só nesse modo os ícones mudam de lugar; fora dele, arrastar vira a página. Esc ou um clique no vazio termina.
- **Botão direito e rodinha:** abra o local do arquivo, veja as Propriedades ou abra o app clicando com a rodinha.
- **Pesquisa** de programas e de configurações do Windows. Também faz contas: digite `15% de 80` ou `12,5 * 4` e aperte Enter para copiar o resultado.
- **Painel de pesquisa próprio** nos temas do Windows 10 e 11, e Spotlight no Mac e no Liquid Glass.
- **Grupos de apps** (Jogos, Internet, Criação, Sistema e outros). O botão direito muda um app de grupo, e dá para desligar tudo. O menu do Mac vem sem pastas prontas, com opção de ligar.
- **Botão direito nos programas:** abrir como administrador, fixar na barra ou só no Iniciar e desinstalar.
- **Arquivos recentes** no menu do Windows 11 (opcional) e a foto da sua conta nos menus que mostram o usuário.
- **8 animações** de entrada e de saída.
- **Ícone do botão:** 3 desenhos do Lumaero, uma imagem sua ou um de 20 originais (Windows de 95 a 11, Mac, Ubuntu, Mint, Arch, CachyOS, Fedora, Zorin, Android e outros). Nenhum logo de sistema vem no programa: os originais só são baixados se você pedir.

## Janelas e Alt+Tab

- **14 animações para minimizar**, como a sugada do Mac, a do Windows 7, Líquido, Persiana e TV antiga, feitas na placa de vídeo. A de voltar pode ser igual ou outra.
- **Efeitos ao clicar e ao abrir** um app, no jeito de cada sistema.
- **Abrir, fechar e maximizar com suavidade**, usando a animação do Windows só enquanto o Lumaero está ligado (opcional). Trocar entre janelas já abertas é direto, como no Mac.
- **Alt+Tab próprio** com as janelas ao vivo em 8 formatos: roleta, cartões 3D, capas 3D, leque, grade, miniaturas, ícones do Mac e roda no mouse. São 5 jeitos de aparecer, e dá para ficar com o do Windows.
- **Botões de janela no estilo do tema** (experimental, desligado por padrão), só em programas com a barra de título comum do Windows.

## Música

Funciona com Spotify, navegadores e outros programas que avisam o Windows do que está tocando.

- **Player na barra**, normal ou pequeno, com um painel de capa grande e linha do tempo. A roda do mouse em cima dele muda o volume.
- **Player solto na tela** em 11 formatos: Vidro Aero, Mídia clássica, vinil, CD, fita cassete, player de bolso, rádio retrô, ilha, bolha, aquário e só o essencial. Três tamanhos, na frente das janelas ou na área de trabalho.
- **Luz da música na barra** em 6 estilos: aurora, onda, barras do som, fio de luz, luz sob os ícones e clarão. Ela segue o grave, o médio e o agudo, com força ajustável e a cor da capa, do tema ou arco-íris. Pode acender com qualquer som do PC, como as vozes no Discord.

## Ilha

Uma ilha no alto da tela, que cresce quando há algo para mostrar. Vem ligada nos temas Mac e Liquid Glass e é opcional nos outros.

- **Música**, volume, bateria e aviso de app chamando.
- **Painel ao passar o mouse:** timer de 5, 15, 25 ou 60 minutos, volume, uso de CPU e RAM e um botão para o PC não dormir.
- **Volume de cada programa:** Spotify, Discord e o que mais estiver com som, cada um com a sua barra.
- **Guarda arquivos** que você solta nela, para arrastar depois a outro programa. Ela guarda só o caminho, até o Lumaero fechar.
- **Aparência:** presa na borda ou solta em cápsula, preta ou com as cores do tema.

## Primeira vez

![As boas-vindas](docs/boas-vindas.png)

Na primeira vez que abre, uma tela de boas-vindas ajuda a escolher o idioma, um de nove visuais (com a barra mudando na hora) e o que ligar. Ela também mostra, em movimento, tudo que o Lumaero muda. Dá para pular, e para ver de novo em **Personalizar → Sobre**.

O programa está em **português e inglês**. Por padrão usa o idioma do Windows.

## Personalizar

![A janela Personalizar](docs/personalizar.png)

- **Busca:** digite uma palavra ("borrão", "dock", "som") e use a opção ali mesmo. Basta começar a escrever ou apertar Ctrl+F.
- **Desfazer:** o botão no alto da janela, ou Ctrl+Z, volta as últimas mudanças.
- **Tudo muda na hora.** Cada opção mostra uma pequena cena do que faz, e cada tema aparece com a barra real dele.
- **Criar um tema:** escolha as cores do vidro, da luz, do botão e das letras, o formato da barra e o enfeite, com a barra de verdade mudando na prévia. O tema vira um arquivo pequeno para mandar a alguém, que abre ele pela mesma página.
- **Sons:** toques curtos ao abrir, minimizar e trazer janelas, feitos pelo próprio programa. Vêm desligados.
- **Minhas configurações:** guarde conjuntos com nome (Jogo, Trabalho...), troque com um clique, renomeie ou apague.
- **Resetar tudo** volta ao padrão, sem apagar as configurações guardadas nem os apps fixados.

## Como usar

Abra o `lumaero.exe`. Ele pergunta se você quer instalar: vai para `%LOCALAPPDATA%\Programs\Lumaero`, sem precisar de administrador, aparece nas pesquisas do Windows e pode ser removido em Aplicativos instalados. Também dá para usar sem instalar. A versão instalada abre junto com o Windows, o que dá para desligar em **Personalizar → Sobre**.

**Atualizações:** ele procura versões novas neste repositório, confere o arquivo e troca quando o PC fica parado. Um aviso no canto da tela mostra quando a versão está pronta, com a opção de trocar na hora, e outro confirma a troca. Dá para desligar em **Personalizar → Sobre**, onde também fica o registro de erros.

**Antivírus:** o programa não tem assinatura digital, e o Windows Defender pode apontar um falso positivo. O código está todo aqui para conferir ou compilar.

Para mudar tudo, clique com o botão direito em um espaço vazio da barra (no tema Mac, na barra do topo) e vá em **Personalizar**.

| Atalho | O que faz |
|---|---|
| `Ctrl+Alt+B` | Desliga o Lumaero e devolve a barra do Windows; de novo, liga |
| `Win` | Abre o menu Iniciar |
| `Win+1` a `Win+0` | Abre ou minimiza o app daquela posição; com `Shift`, abre outra janela |
| `Alt+Tab` | Troca de janela; `Shift` volta, as setas andam, o clique escolhe, `Delete` fecha a janela e `Esc` desiste |
| `Shift`+clique | Abre outra janela do app |
| `Ctrl+Shift`+clique | Abre como administrador |
| `Ctrl`+clique | Passa de uma janela do app para a outra |

As preferências ficam em arquivos ao lado do programa: `config.json`, `fixados.json`, `grupos.json`, `inicio-fixos.json`, `launchpad.json` e a pasta `predefinicoes`. Temas extras vão na pasta `temas`, e os erros ficam em `registros`.

## Compilar

```
cargo build --release
cargo test
```

`lumaero --folha temas.png` desenha todos os temas em uma imagem.

## O que ele mexe no Windows

- **Barra do Windows:** fica escondida enquanto o Lumaero está aberto e volta ao sair.
- **Menu Iniciar do Windows:** fica pausado, sem aparecer e quase sem usar memória. Volta a funcionar quando o Lumaero é desligado ou fechado. Nada é apagado do Windows.
- **Ícones de segundo plano:** ele recebe os avisos e repassa todos para o Windows.
- **Teclado:** observa a tecla Windows, `Win` com números e o Alt+Tab. Nenhuma tecla é guardada ou enviada.
- **Som:** com a luz da música ligada, escuta o som que sai do PC, só na memória, para separar grave, médio e agudo. Nada é gravado ou enviado.
- **Música, arquivos recentes e foto da conta:** são lidos do próprio Windows e não saem do PC.
- **Internet:** é usada para procurar versões novas (dá para desligar) e se você escolher um ícone original. Nenhum dado seu é enviado. No caso dos ícones, ele pergunta antes, baixa a imagem do GitHub ou do Wikimedia Commons e confere se o arquivo é o esperado.

Algumas funções usam partes internas do Windows, sem documentação oficial (animações, espiar a área de trabalho e fixar apps). Uma atualização do Windows pode quebrá-las. O pedido de fixar também vai para o Windows, mas versões recentes costumam ignorá-lo.

Com os botões de janela ligados, ele pinta a barra de título da janela em uso e devolve a cor ao desligar. Se o Lumaero for encerrado à força, a cor fica até o programa ser reaberto.

## Ainda não faz

- Animação própria ao fechar ou maximizar janelas.
- Tela de configurações do Windows no estilo do tema e loja de temas dentro do programa.
- Alt+Tab próprio quando a janela da frente roda como administrador, como o Gerenciador de Tarefas. Nesse caso aparece o do Windows.

## Créditos

O jeito de fixar apps segue a ideia de [Gee Law](https://geelaw.blog/entries/msedge-pins/), também usada pelo Firefox. Licença MIT.

Os ícones originais pertencem aos donos de cada marca e não fazem parte deste repositório nem do programa. São baixados a pedido de quem usa; os endereços estão em [src/originais.rs](src/originais.rs). O Lumaero não tem ligação com a Microsoft, a Apple nem com os outros projetos citados. Os nomes dos sistemas aparecem só para dizer em que estilo cada tema se inspira.

As bibliotecas usadas e as licenças delas estão em [LICENCAS-DE-TERCEIROS.txt](LICENCAS-DE-TERCEIROS.txt), e também dentro do programa, em **Personalizar → Sobre**.
