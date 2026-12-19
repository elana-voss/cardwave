# 0.5.2

Um visual mais calmo para os textos de um cartão, e correções.

- Os textos de um cartão ficam sobre um fundo suave, sem bordas nem linhas entre eles, em Vitrine, Detalhes, na página do personagem ao lado de um chat e em uma tradução. O texto em que você escreve tem um só anel em volta.
- Em Downtempo, Outrun e Retrowave, um campo em que você escreve não mostra mais duas molduras.
- O Retrowave usa a fonte normal do app em todo lugar, e suas palmeiras não ficam mais cortadas.
- Ao lado de um chat, a página do personagem não mostra mais "Começar um chat com esta mensagem"; a página do próprio personagem a mantém.
- Vitrine mostra os tokens de um cartão e o dia em que foi editado, cada um em sua própria linha.
- Em Detalhes, o painel Campos e o seu botão ficam enquanto uma tradução é mostrada.
- Uma palavra longa em um título ou em uma lista não sai mais do seu texto.

# 0.5.1

Correções de falhas encontradas depois da 0.5.0.

- "Tema do app" e "Cores das mensagens" do menu Exibir ficam dentro de uma janela estreita.
- Voltar ou avançar para um cartão, lorebook ou chat que outra aba mostra passa para essa aba.
- Um menu de clique direito fecha quando você volta, avança ou troca de aba.
- Apagar o chat aberto pela barra lateral, ou um lorebook no editor dele, mantém o aviso "foi para a Lixeira" e o seu Desfazer.
- Prompts alterados, adicionados ou apagados em outra janela aparecem na hora; uma entrada de prompt apagada e trazida de volta com Desfazer mantém suas versões anteriores.
- Depois que outra janela adiciona ou remove uma parte de um cartão, "Traduzir do [idioma]" e as ferramentas do cartão inteiro agem sobre o texto certo.
- Um download de modelo que parou bem no fim não recomeça mais do início.
- Ao remover uma voz, a leitura em voz alta não pode mais começar no meio; quando um arquivo não pode ser removido, o Cardwave avisa, e Remover de novo termina.
- Listas de nomes usam os separadores do seu idioma.

# 0.5.0

Os presets do SillyTavern podem ser importados como prompts, o cartão de um personagem em outro idioma pode ser traduzido ao abrir um chat, e os personagens criados juntos seguem mais regras de escrita.

- Biblioteca › Prompts lista os prompts. "Importar presets do SillyTavern" em Criar lê arquivos de presets, vários de uma vez. As entradas de um prompt podem ser ativadas ou desativadas, movidas, editadas, adicionadas e apagadas. "Default" não pode ser alterado; duplique-o para fazer o seu.
- Um cartão pode ter um prompt próprio, e um chat pode escolher um no painel lateral. Todo cartão sem prompt próprio usa Default.
- Quando o cartão de um personagem está em outro idioma que não o do Cardwave, o chat mostra "Este personagem está em [idioma]. Traduzir o cartão?" com "Traduzir" e "Agora não".
- "Criar um personagem juntos" escreve com mais regras de escrita e confere cada saudação quanto ao que ela faz você fazer, ver, sentir ou dizer. Um cartão de jogo curto não é mais enviado para revisão por causa do tamanho.
- Configurações › Vozes lê com os modelos mais novos do Pocket TTS da Kyutai para inglês, francês, alemão, italiano, português e espanhol. Ao criar uma voz a partir de uma gravação, um aviso lembra de usar apenas uma voz que possa ser copiada.
- Configurações › Ferramentas tem "Nomes por resposta" e "Enviar à IA as tags do nome" para a ferramenta de nomes.
- Quando uma atualização não consegue abrir seus dados, o Cardwave diz qual versão instalar antes. "Atualizar mesmo assim" deixa seus dados no computador, intactos.
- Conta › Compartilhamento avisa quando outros dispositivos acessam o Cardwave sem criptografia.
- Muitas falhas menores foram corrigidas.

# 0.4.2

As entradas do lorebook podem ser mantidas em segredo de alguns personagens, e um modelo de edição pode enxugar a resposta de um personagem antes de ela aparecer.

- "Mais configurações" de uma entrada do lorebook tem "Conhecida por": só os personagens que você nomear ali conhecem a entrada. Se ficar vazio, todos a conhecem.
- "Prosa mais enxuta" em Configurações › Avançado faz o modelo de edição cortar o que está solto na resposta de um personagem em um roleplay antes de ela aparecer.
- "Top K" e "Min P" em Configurações › Avançado, para modelos em Este computador.
- A janela do companheiro mostra Parar no lugar de Enviar enquanto uma resposta é escrita.
- "Usado nesta resposta" mostra as entradas do lorebook, memórias e ferramentas em grupos; um grupo longo mostra os três primeiros, e "Mostrar tudo" abre o resto.
- Quando o Windows ainda bloqueia outros dispositivos, Conta › Compartilhamento diz onde permitir o Cardwave no Firewall do Windows.
- No Linux, uma pasta em que os comandos de uma tarefa de programação escreveram continua fechada para os comandos de outros projetos depois que o cache é limpo.
- Muitas falhas menores foram corrigidas.

# 0.4.1

As respostas começam mais cedo e terminam como devem, e os comandos das tarefas de programação ficam mais isolados.

- Uma resposta não espera mais enquanto a lista de modelos é carregada, o que podia atrasar a primeira resposta do dia.
- Uma resposta cortada em seu limite de tamanho não perde mais o fim de uma fala nem sua última frase completa. Se nada mais vier ao continuá-la, ela fica como estava.
- Em Configurações, Pesquisa diz quanto falta ler até ter lido tudo, e só então que está disponível.
- "Citar" pega o texto que você selecionou, e uma citação em espera some junto com seu chat.
- Em uma tarefa de programação, uma etapa cuja resposta foi cortada, ilegível ou recusada não conta mais como concluída.
- O que um comando de uma tarefa de programação escreve não abre mais nenhuma pasta para os comandos de outros projetos.
- No Linux, parar um comando de uma tarefa de programação encerra tudo o que ele iniciou, e programas de pacotes npm com escopo funcionam.
- As páginas da web são lidas com as células das tabelas separadas, o recuo do código e o título certo.
- Quando um provedor se recusa a desligar o raciocínio, o nível que você escolheu é mantido.
- No Linux, o Cardwave avisa quando o cofre de senhas do seu computador não pode ser acessado.
- Muitas falhas menores foram corrigidas.

# 0.4.0

As respostas são lidas em voz alta com duas vozes, o computador avisa quando uma resposta está pronta e a busca encontra as palavras dos seus chats.

- Ler em voz alta agora usa duas vozes: as falas de um personagem na voz dele, o resto na voz padrão. Um personagem sem voz ganha sozinho uma que combina; escolha outra na página Vozes, em "Vozes dos personagens".
- Enquanto você está em outro programa, o computador avisa quando uma resposta está pronta ou falhou, ou quando uma ferramenta aguarda sua permissão. "Notificações" em Configurações desliga isso.
- A lista de chats mostra três pontos cinza em um chat cuja resposta está sendo escrita e um ponto azul até você abrir a nova resposta.
- A busca (Ctrl+K) agora também encontra palavras nas mensagens dos seus chats, em "Mensagens".
- Na página Chats, "Selecionar" arquiva vários chats de uma vez ou os move para a Lixeira.
- Novo no menu de uma mensagem: "Citar" a leva para a sua próxima mensagem.
- A página de um personagem mostra as imagens de todos os chats dele, com um filtro por chat. Uma imagem abre grande, com setas e um link para o chat dela.
- Novo no menu de um personagem: "Jogar como este personagem" o torna uma das suas personas.
- Em "Usado nesta resposta", o painel lateral do chat agora também lista as memórias que uma resposta usou e, abaixo, o que foi memorizado dela.
- Um modelo de chat que não vê imagens agora recebe uma descrição de cada uma e, em um chat mais longo, as imagens antigas são enviadas como descrições curtas, o que economiza tokens. A configuração inicial escolhe um modelo auxiliar que vê imagens quando o seu provedor tem um barato.
- O Claude com a sua própria chave da Anthropic agora tem níveis de pensamento, cache de prompt e ferramentas, e as palavras dele aparecem conforme são escritas.
- Os tokens de uma resposta agora são a contagem do próprio provedor, e o chat ajusta a ela as mensagens antigas. Em um chat longo com o painel lateral aberto, a linha "Mensagens anteriores não são mais enviadas à IA" mostra de onde a IA começa a ler.
- Conta › Compartilhamento mostra um código QR para escanear com o celular e avisa quando o Firewall do Windows bloqueia outros dispositivos: "Permitir nesta rede" os deixa entrar.
- "Nomes para novos personagens" tem uma lista maior, nunca dá um nome que já está no chat e deixa de fora os nomes que você escrever em "Nomes excluídos", em Configurações › Avançado.
- Cada botão e linha de menu em cinza diz por que está assim, e "Copiar" em Sobre o Cardwave copia a versão.

# 0.3.3

O Cardwave agora sabe quanto cada IA lê de uma vez, e você escolhe quanto ela pensa e dá cor aos seus chats.

- Em Configurações › Provedores, um modelo que pode pensar mais ou menos agora oferece Desligado, Leve, Normal ou Profundo, guardado para cada modelo. Onde um provedor não consegue desligar o pensamento de um modelo, o Cardwave avisa.
- Novidade no menu de exibição: "Cores das mensagens" (Desativadas, Claras ou Escuras) mostra a fala entre aspas, itálico, negrito, links e código em cores próprias, no chat de um personagem e no companheiro.
- Uma resposta cortada no limite de tamanho agora termina na sua última frase inteira. Uma resposta que para no limite da própria IA é mantida como chegou, com uma linha cinza embaixo avisando, e "Continuar esta resposta" segue a partir da última palavra.
- Quando o modelo auxiliar não consegue manter a memória de um chat, o chat diz por quê.
- Chats longos com um modelo Claude pelo OpenRouter ou NanoGPT custam menos e respondem mais rápido, com cache de prompt.
- Em uma tarefa de programação, as linhas de cada passo ficam no seu idioma, e as páginas da web são lidas com mais precisão.
- Cada resposta cabe no que o modelo dela consegue ler. O Cardwave pega o tamanho da sua lista de modelos embutida, ou pergunta à própria IA quando ela está no seu computador (LM Studio, Ollama ou KoboldCpp) ou na sua rede local. Antes, todo modelo recebia 128.000 tokens.
- Um chat longo com um modelo que lê mais agora guarda mais do seu histórico.
- Quando o tamanho de uma IA não é conhecido, a resposta avisa, e você o define uma vez como tamanho do contexto em Configurações › Avançado. Até lá, nada é enviado.
- O tamanho do contexto em Configurações › Avançado agora limita o que é enviado a qualquer modelo.

# 0.3.2

O rosto do companheiro ganha vida, e ele responde ao seu toque.

- Uma figura 3D com formas de rosto pisca, olha para você e mostra no rosto os sentimentos e a voz, em VRM, GLB e FBX.
- Mesmo sem voz, os lábios do companheiro se mexem enquanto uma resposta chega.
- Clique na cabeça do companheiro, numa mão ou em outra parte do corpo: ele se assusta, e o personagem responde no balão de fala. Um clique duplo continua abrindo o chat.
- Em qualquer tamanho, o companheiro fica de pé, deita e anda com os pés na borda de baixo da janela, e não escorrega mais ao andar.
- Uma figura VRM que você adiciona mostra o nome de quem a criou.
- O painel lateral do chat lista cada ferramenta que uma resposta usou, em "Usado nesta resposta".
- Novo em Configurações › Avançado › Ferramentas para a IA: "Nomes para novos personagens" faz a IA tirar o nome de cada novo personagem de uma grande lista que combina com a cultura, a época e o gênero.

# 0.3.1

Uma pequena correção para Linux.

- Quando a leitura em voz alta não consegue começar no Linux, o Cardwave agora pede que você o reinstale, em vez de pedir um componente da Microsoft que o Linux não tem.

# 0.3.0

Cardwave no Linux.

- O Cardwave roda no Linux: a página da versão tem um AppImage, que roda na maioria dos computadores com Linux, e um .deb, que se instala no Ubuntu e no Debian.
- No Linux também, os rostos são encontrados na sua placa de vídeo, o microfone funciona na janela do Cardwave e as ferramentas de programação da IA executam comandos.
- Pequenas correções: os botões do topo de uma página cabem em uma janela estreita, e o menu da conta fica aberto enquanto suas contas carregam.

# 0.2.0

Cardwave no seu celular, e muitas correções.

- Abra o Cardwave de qualquer lugar: com o Tailscale, Conta › Compartilhamento mostra o endereço para abri-lo no seu celular ou em outro computador, e todas as telas cabem em um celular.
- As memórias pertencem a um personagem e à sua persona: trocar a persona de um chat começa memórias novas, e voltar encontra as antigas.
- O companheiro se move mais: muitos movimentos novos, escolhidos pelo humor dele, e mais quatro sentimentos: assustado, brincalhão, tímido e cansado.
- As figuras 3D são desenhadas com WebGPU onde o seu computador tem suporte.
- Um backup pode ser restaurado já na primeira inicialização, e um backup restaurado mantém a senha.
- Configurações mais organizadas: as ferramentas da IA foram para Avançado, e as abas podem ser desligadas em Configurações › Aparência.
- Os textos de um personagem mostram "Clique para editar" quando você aponta para eles, e o ícone da barra de tarefas preenche seu quadrado.
- Muitas correções encontradas numa busca pelo app inteiro.

# 0.1.3

Pequenas correções.

- Abrir o Cardwave quando ele já está aberto traz a janela para a frente, e quando ele não consegue iniciar porque outros programas usam as portas dele, ele avisa.
- Mais fácil de ler: as palavras dos botões azuis e as dicas de campos vazios no tema escuro, suas iniciais no tema claro.
- Chats: dados, escolhas aleatórias e variáveis de uma mensagem enviada continuam iguais em todas as respostas seguintes.
- Datas e horas na biblioteca e na página de um personagem seguem o seu idioma.
- O ditado ouve até uma única palavra curta, e frases longas sem pontuação são lidas em voz alta por inteiro.

# 0.1.2

Mais correções, de uma terceira rodada de testes.

- Memórias: o que você alterou ou apagou continua assim quando uma mensagem anterior é editada, e renomear um personagem ou uma persona mantém o que eles lembram.
- Chats: as palavras digitadas enquanto uma mensagem é enviada ficam no campo, o ditado mantém suas últimas palavras quando você troca de aba, e as datas nas saudações seguem o seu idioma.
- Mensagens mais claras quando um modelo deste computador falha no teste, quando o servidor de um download falha e quando a verificação de atualizações não consegue terminar.
- As abas cabem em uma janela estreita, seja como for que ela ficou estreita.

# 0.1.1

Correções de uma segunda rodada de testes.

- Backups: uma restauração espera o trabalho que ainda está em andamento, e o arquivo de backup leva a sua própria data.
- Primeira execução: um provedor adicionado em Configurações segue para a escolha dos modelos, uma chave recusada é informada como recusada, e configurar de novo com uma chave corrigida mantém um só provedor.
- Chats: um personagem longo demais para o modelo é avisado, não deixado de fora; imagens anexadas são reduzidas uma vez e continuam anexadas quando você sai do chat.
- A tela de senha e o login de outros dispositivos no seu idioma, e configurações que cabem na largura de um celular.
- Muitas correções menores em textos, abas, imagens e importações.

# 0.1.0

O Cardwave, refeito do zero: converse com os personagens da sua biblioteca, com modelos neste computador ou em um provedor.

- Sua biblioteca: importe fichas do SillyTavern e CCV4 ou crie as suas, e encontre-as pelas palavras ou pelo significado.
- Conversas com um personagem ou vários, que falam em turnos ou respondem sozinhos, com versões, outros caminhos, personas e lorebooks.
- Qualquer provedor: cole uma chave de API e o Cardwave sabe de quem ela é, ou escolha um modelo GGUF neste computador.
- Memórias: os personagens lembram o que aconteceu nas suas conversas.
- Vozes: respostas lidas em voz alta neste computador, na voz de cada personagem, e ditado.
- Ferramentas, conforme você as liga: busca na web, os arquivos de uma pasta, imagens.
- Doze idiomas, um tema claro e um escuro, uma senha e backups.
