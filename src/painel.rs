//! Paginas de configuracao do Windows que a busca do menu Iniciar encontra. So abre a pagina: quem muda algo e o Windows.

/// (nome, o que abre, outras palavras que levam ate ela)
pub const LISTA: &[(&str, &str, &str)] = &[
    ("Personalização", "ms-settings:personalization", "aparência visual tema fundo cores"),
    ("Tela de fundo", "ms-settings:personalization-background", "papel de parede wallpaper plano imagem área de trabalho"),
    ("Cores do Windows", "ms-settings:colors", "modo escuro claro tema destaque transparência personalização"),
    ("Temas do Windows", "ms-settings:themes", "personalização visual cursor sons"),
    ("Tela de bloqueio", "ms-settings:lockscreen", "personalização imagem senha"),
    ("Fontes", "ms-settings:fonts", "letras tipografia personalização"),
    ("Barra de tarefas do Windows", "ms-settings:taskbar", "personalização taskbar"),
    ("Menu Iniciar do Windows", "ms-settings:personalization-start", "personalização start"),
    ("Aplicativos padrão", "ms-settings:defaultapps", "programas apps navegador abrir com default arquivos"),
    ("Aplicativos instalados", "ms-settings:appsfeatures", "programas apps desinstalar remover recursos"),
    ("Aplicativos de inicialização", "ms-settings:startupapps", "programas apps ligar abrir junto automático startup"),
    ("Recursos opcionais", "ms-settings:optionalfeatures", "adicionar componentes windows"),
    ("Modo de Jogo", "ms-settings:gaming-gamemode", "game mode jogos desempenho fps"),
    ("Xbox Game Bar", "ms-settings:gaming-gamebar", "jogos barra controle"),
    ("Capturas de jogos", "ms-settings:gaming-gamedvr", "gravar clipe vídeo tela game"),
    ("Tela", "ms-settings:display", "monitor resolução escala brilho vídeo tamanho orientação segundo dois"),
    ("Tela avançada", "ms-settings:display-advanced", "taxa de atualização hz hertz monitor"),
    ("Elementos gráficos", "ms-settings:display-advancedgraphics", "placa de vídeo gpu gráficos hdr desempenho jogos"),
    ("Luz noturna", "ms-settings:nightlight", "azul tela amarela olhos noite"),
    ("Som", "ms-settings:sound", "áudio volume alto falante caixa fone microfone saída entrada"),
    ("Mixer de volume", "ms-settings:apps-volume", "som áudio volume por aplicativo programas"),
    ("Som clássico", "mmsys.cpl", "áudio gravação reprodução sons dispositivos painel"),
    ("Notificações", "ms-settings:notifications", "avisos alertas silenciar"),
    ("Não perturbe e foco", "ms-settings:quiethours", "notificações concentração silencioso assistente"),
    ("Energia e bateria", "ms-settings:powersleep", "suspender dormir desligar tela economia"),
    ("Opções de energia", "powercfg.cpl", "plano alto desempenho bateria suspender painel"),
    ("Armazenamento", "ms-settings:storagesense", "disco espaço hd ssd limpar arquivos temporários"),
    ("Multitarefas", "ms-settings:multitasking", "janelas encaixar alt tab áreas de trabalho snap"),
    ("Área de transferência", "ms-settings:clipboard", "copiar colar histórico clipboard"),
    ("Projetar neste computador", "ms-settings:project", "tela sem fio miracast"),
    ("Área de trabalho remota", "ms-settings:remotedesktop", "acesso remoto rdp"),
    ("Sobre este PC", "ms-settings:about", "sistema nome do computador processador memória ram versão especificações"),
    ("Bluetooth e dispositivos", "ms-settings:bluetooth", "fone controle parear conectar"),
    ("Impressoras e scanners", "ms-settings:printers", "imprimir digitalizar"),
    ("Mouse", "ms-settings:mousetouchpad", "velocidade ponteiro rolagem botão cursor"),
    ("Propriedades do mouse", "main.cpl", "cursor ponteiro aceleração precisão painel"),
    ("Touchpad", "ms-settings:devices-touchpad", "gestos notebook"),
    ("Digitação", "ms-settings:typing", "teclado correção sugestões texto"),
    ("Câmeras", "ms-settings:camera", "webcam vídeo"),
    ("Reprodução automática", "ms-settings:autoplay", "pendrive usb autoplay"),
    ("USB", "ms-settings:usb", "dispositivos conexão pendrive"),
    ("Rede e Internet", "ms-settings:network-status", "conexão online"),
    ("Wi-Fi", "ms-settings:network-wifi", "wifi internet sem fio rede senha"),
    ("Ethernet", "ms-settings:network-ethernet", "cabo internet rede ip dns"),
    ("VPN", "ms-settings:network-vpn", "rede privada"),
    ("Hotspot móvel", "ms-settings:network-mobilehotspot", "compartilhar internet rotear"),
    ("Proxy", "ms-settings:network-proxy", "rede internet"),
    ("Modo avião", "ms-settings:network-airplanemode", "sem fio desligar"),
    ("Conexões de rede", "ncpa.cpl", "adaptador placa ip dns internet painel"),
    ("Suas informações", "ms-settings:yourinfo", "conta foto perfil usuário"),
    ("Opções de entrada", "ms-settings:signinoptions", "senha pin windows hello biometria digital login"),
    ("Contas e email", "ms-settings:emailandaccounts", "conta microsoft usuário"),
    ("Outros usuários", "ms-settings:otherusers", "conta família adicionar pessoa"),
    ("Data e hora", "ms-settings:dateandtime", "relógio fuso horário"),
    ("Idioma e região", "ms-settings:regionlanguage", "língua português inglês teclado país"),
    ("Voz", "ms-settings:speech", "fala microfone reconhecimento"),
    ("Tamanho do texto", "ms-settings:easeofaccess-display", "acessibilidade letra maior fonte"),
    ("Efeitos visuais", "ms-settings:easeofaccess-visualeffects", "acessibilidade animações transparência barra de rolagem"),
    ("Ponteiro do mouse e toque", "ms-settings:easeofaccess-mousepointer", "acessibilidade cursor cor tamanho"),
    ("Lupa", "ms-settings:easeofaccess-magnifier", "acessibilidade zoom ampliar"),
    ("Filtros de cor", "ms-settings:easeofaccess-colorfilter", "acessibilidade daltonismo cinza"),
    ("Narrador", "ms-settings:easeofaccess-narrator", "acessibilidade leitor de tela"),
    ("Teclado", "ms-settings:easeofaccess-keyboard", "acessibilidade teclas de aderência virtual"),
    ("Privacidade e segurança", "ms-settings:privacy", "permissões dados"),
    ("Permissão do microfone", "ms-settings:privacy-microphone", "privacidade aplicativos áudio"),
    ("Permissão da câmera", "ms-settings:privacy-webcam", "privacidade aplicativos webcam"),
    ("Localização", "ms-settings:privacy-location", "privacidade gps permissão"),
    ("Segurança do Windows", "windowsdefender:", "antivírus defender vírus proteção firewall"),
    ("Firewall do Windows", "firewall.cpl", "segurança rede bloquear painel"),
    ("Windows Update", "ms-settings:windowsupdate", "atualização atualizar atualizações"),
    ("Histórico de atualizações", "ms-settings:windowsupdate-history", "update desinstalar"),
    ("Recuperação", "ms-settings:recovery", "restaurar formatar redefinir pc reset"),
    ("Solução de problemas", "ms-settings:troubleshoot", "consertar erro ajuda reparar"),
    ("Ativação", "ms-settings:activation", "licença chave windows"),
    ("Para desenvolvedores", "ms-settings:developers", "programador modo"),
    ("Painel de Controle", "control.exe", "configurações clássico antigo"),
    ("Programas e Recursos", "appwiz.cpl", "desinstalar remover aplicativos painel"),
    ("Propriedades do Sistema", "sysdm.cpl", "avançado variáveis de ambiente desempenho memória virtual painel"),
    ("Gerenciador de Dispositivos", "devmgmt.msc", "driver drivers placa hardware"),
    ("Gerenciamento de Disco", "diskmgmt.msc", "partição formatar hd ssd volume"),
    ("Serviços", "services.msc", "sistema processos"),
];

/// Quao bem a pagina combina com as palavras (0 = melhor). Texto e nomes ja vem sem acento e em minusculas.
fn nota(nome: &str, mais: &str, busca: &str) -> Option<u8> {
    if nome.starts_with(busca) { return Some(0); } let corta = |s: &str| s.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).map(String::from).collect::<Vec<_>>(); let (n, m, b) = (corta(nome), corta(mais), corta(busca)); if b.is_empty() { return None; }
    let tem = |l: &[String], p: &String| l.iter().any(|x| x.starts_with(p.as_str())); if b.iter().all(|p| tem(&n, p)) { return Some(1); }
    // com uma ou duas letras, as palavras extras trariam quase tudo
    if busca.len() > 2 && b.iter().all(|p| tem(&n, p) || tem(&m, p)) { Some(3) } else { None }
}
/// (nota, posicao na lista) do que combina; o nome exato vem antes.
pub fn procurar(busca: &str, simples: impl Fn(&str) -> String) -> Vec<(u8, usize)> { let b = simples(busca.trim()); let mut v: Vec<(u8, usize)> = LISTA.iter().enumerate().filter_map(|(i, l)| { let em = crate::idioma::t; let n = nota(&simples(l.0), &simples(l.2), &b); let n = if crate::idioma::ingles() { [n, nota(&simples(em(l.0)), &simples(em(l.2)), &b)].into_iter().flatten().min() } else { n }; Some((n?, i)) }).collect(); v.sort_by_key(|x| (x.0, simples(LISTA[x.1].0) != b)); v }

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn sem_repetidas() { for (i, a) in LISTA.iter().enumerate() { assert!(a.1.contains(':') || [".cpl", ".msc", ".exe"].iter().any(|f| a.1.ends_with(f)), "{}", a.1); for b in &LISTA[i + 1..] { assert!(a.0 != b.0 && a.1 != b.1, "{} {}", a.0, b.0) } } }
    /// Os paineis antigos existem neste Windows.
    #[test] fn arquivos_existem() { for l in LISTA.iter().filter(|l| !l.1.contains(':')) { assert!(std::path::Path::new(&crate::modelo::sistema(l.1)).exists(), "{}", l.1) } }
}
