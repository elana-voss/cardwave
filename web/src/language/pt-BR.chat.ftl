

## card-block (card/card-block.ts)

card-block-text = { $madeBy } · { $under }

## coding (chat/coding.ts)

coding-the-team = A equipe de IA
coding-open-task = Abrir tarefa de programação
coding-undo-all = Desfazer tudo
coding-put-the-folder-back = Deixar a pasta como estava antes da tarefa?
coding-add-an-export-of = Adicionar uma exportação de chats em Markdown, com um teste.
coding-c-users-you-projects =
    { $system ->
        [linux] /home/você/Projetos/app
       *[other] C:\Users\você\Projetos\app
    }
coding-start-a-coding-task = Iniciar uma tarefa de programação
coding-start = Iniciar
coding-goal = Objetivo
coding-a-checkpoint-is-kept = O Cardwave guarda uma cópia da pasta antes de cada passo, então cada passo pode ser desfeito.

## composer (chat/composer.ts)

composer-whoever-is-named-replies = Responde quem for citado
composer-the-character-named-in = Responde o personagem citado nas mensagens mais recentes e, quando nenhum é citado, um dos outros ao acaso.
composer-each-replies-in-turn = Cada um responde na sua vez
composer-the-characters-reply-one = Os personagens respondem um depois do outro, na ordem em que o painel lateral os lista.
composer-a-random-one-replies = Responde um ao acaso
composer-one-of-the-characters = Um dos personagens responde ao acaso, e não o que falou por último.
composer-keep-replying-by-themselves = Os personagens continuam conversando sozinhos
composer-write-for-me = Escrever por mim
composer-uses-what-you-typed = A IA escreve sua mensagem; o que você digitou a orienta e não é enviado.
composer-improve = Melhorar minha mensagem
composer-rewrites-what-you-typed = Reescreve o que você digitou
composer-attach-picture-or-document = Anexar imagem ou documento
composer-ai-draws-a-picture = A IA desenha uma imagem para a conversa; o que você digitou a orienta
composer-joins-this-chat = Outro personagem entra nesta conversa
composer-add-or-write = Anexar, ou deixar a IA escrever
composer-message = Mensagem
composer-send = Enviar
composer-writing-your-message = Escrevendo sua mensagem…
composer-who-replies = Quem responde: { $says }
composer-writes-every-reply = { $name } escreve todas as respostas.
composer-who-replies-group = Quem responde
composer-joined-the-chat = { $name } entrou no chat.
composer-message-improved = Mensagem melhorada.
composer-message-written-for-you = Mensagem escrita para você.
composer-message-2 = Mensagem para { $whom }
composer-replies = { $name } responde
composer-remove-the-quote = Remover a citação
composer-write-a-message-to-go = Escreva uma mensagem para acompanhar a citação

## dictate (chat/dictate.ts)

dictate-dictate = Ditar
mic-none = Nenhum microfone foi encontrado: conecte um e tente de novo.
mic-not-allowed-desktop = O Cardwave não tem permissão para usar o microfone: permita nas configurações de privacidade do seu computador, em Microfone.
mic-not-allowed-browser = Esta página não tem permissão para usar o microfone: permita nas configurações do navegador para este site.
mic-not-started = Não foi possível iniciar o microfone: feche outros programas que o estejam usando e tente de novo.
mic-not-offered = O navegador não oferece microfone neste endereço: use um no computador em que o Cardwave roda.
dictate-dictation-failed = O ditado falhou: { $reason }. Tente de novo.
dictate-writing-what-was-said = Escrevendo o que foi dito…
dictate-nothing-was-heard = Nada foi ouvido.
dictate-stop-dictating = Parar o ditado

## header (chat/header.ts)

header-chat-title = Título do chat
header-the-title-was-not = O título não foi salvo: { $reason }. Tente de novo.
header-automatic = Automático
header-automatic-sub = Escolhe um dos modos abaixo pelo que você escreve
header-new-chat-with-these = Novo chat com estes personagens
header-new-chat-with = Novo chat com { $name }
header-add-to-favourites = Adicionar aos Favoritos
header-remove-from-favourites = Remover dos Favoritos
header-chat-options = Opções do chat
header-with = com { $join }

## messages (chat/messages.ts)

messages-ai = IA
messages-you-2 = Você
messages-writing = Escrevendo…
messages-message-and-the-after = A mensagem e as { $after } depois dela foram apagadas.
messages-message-deleted = Mensagem excluída.
messages-branch-from-here = Tentar outro caminho daqui
messages-edit-message = Editar a mensagem
messages-quote = Citar
messages-stop-reading = Parar a leitura
messages-read-aloud = Ler em voz alta
messages-message-options = Opções da mensagem
messages-previous-version = Versão anterior
messages-next-version = Próxima versão
messages-write-again = Escrever de novo
messages-continue-reply = Continuar esta resposta
messages-version-of = Versão { $at } de { $count }
messages-delete-versions = Excluir, com todas as versões ({ $count })
messages-delete-version = Excluir esta versão
messages-continue-uses-what-you = Continuar esta resposta · as palavras do campo a orientam
messages-generate-reply = Gerar resposta

## narration (narration.ts)

narration-show-pictures-from-the = Mostrar imagens da web
narration-a-picture-from-another = Uma imagem de outro site está oculta: carregá-la informa a esse site que o chat foi aberto.
narration-you-can-change-this = Você pode mudar isso a qualquer momento em Configurações › Aparência.

## panel (chat/panel.ts)

panel-in-trash = { " " }(na Lixeira)
panel-remove-from-this-chat = Remover deste chat
panel-chat-details = Detalhes do chat
panel-in-trash-locked = Na Lixeira: restaure o chat para alterá-lo.
nodes-part = Diretor da história
nodes-dial = Intensidade
nodes-dial-off = Desligado
nodes-dial-gentle = Suave
nodes-dial-balanced = Equilibrado
nodes-dial-bold = Ousado
nodes-dial-total-chaos = Caos total
nodes-rhythm = Com que frequência atua
nodes-rhythm-every1 = Toda resposta
nodes-rhythm-every2 = A cada 2 respostas
nodes-rhythm-every3 = A cada 3 respostas
nodes-rhythm-every5 = A cada 5 respostas
nodes-show = Mostrar o que ele faz
nodes-none = Ainda não há estado do diretor: a próxima resposta o prepara.
nodes-turn = Turno { $turn }
nodes-goal = Objetivo: { $goal }
nodes-phase = Fase: { $phase }
nodes-scene = Cena: { $place }, { $time }; presentes: { $present }
nodes-characters = Personagens
nodes-pool = Reserva
nodes-node = { $kind } · chance { $chance } · espera { $wait } · dura { $lifetime } · quieto até { $quiet }
nodes-holds = vale agora
nodes-holds-not = não vale
nodes-record = Esse turno
nodes-roll = Rolagem com probabilidade { $likelihood } (taxa { $rate }, pressão { $pressure }): { $won ->
    [yes] ganhou
    [no] perdeu
   *[other] { $won }
}
nodes-roll-second = Segunda rolagem com probabilidade { $likelihood }: { $won ->
    [yes] ganhou
    [no] perdeu
   *[other] { $won }
}
nodes-ready = Prontos: { $nodes }
nodes-ready-none = Prontos: nenhum
nodes-drawn = Sorteado: { $node }
nodes-drawn-none = Sorteado: nenhum
nodes-fired = Disparados: { $nodes }
nodes-effects = { $node } mudou: { $changes }
nodes-effects-none = { $node } não mudou nada
nodes-effect-know = sabe { $topic }: { $value } (certeza { $sure })
nodes-effect-flag = marcador { $name }: { $value }
nodes-effect-event = registro de eventos: { $line }
nodes-effect-goal = objetivo: { $goal }
nodes-effect-phase = fase: { $phase }
nodes-effect-scene = a cena muda
nodes-phase-ended = A fase terminou
nodes-scene-ended = A cena mudou
nodes-follow-ups = Continuações adicionadas: { $nodes }
nodes-pushed-out = Removidos: { $nodes }
nodes-not-applied = Não aplicado: { $changes }
nodes-dropped-no-character = { $character } não está no chat
nodes-dropped-locked = { $emotion } está bloqueado
nodes-dropped-flags-full = marcador { $name }: sem espaço para um novo marcador
nodes-block = O bloco como foi enviado
nodes-block-none = Nenhum foi enviado
nodes-answer = A resposta do diretor
nodes-not-due = Não era a vez neste turno
nodes-setup-run = A execução de preparação
nodes-outcome = { $outcome ->
    [ran] Foi executado
    [failed] Falhou: a chamada falhou
    [timed_out] Falhou: o tempo esgotou
    [unreadable] Falhou: a resposta não pôde ser lida
    [cut] Falhou: a resposta foi cortada
    [played_again] Reproduzida de novo: a resposta guardada
   *[other] { $outcome }
}
nodes-unread = Por que não pôde ser lida: { $why ->
    [no_object] não contém nenhum objeto JSON
    [not_json] seu objeto não é JSON válido
   *[other] { $why }
}
nodes-verdict = { $verdict ->
    [mended] corrigido
    [refused] recusado
    [dropped] descartado
    [cut] cortado
   *[other] { $verdict }
}
nodes-why = { $code ->
    [not_a_part] nenhuma resposta tem esta parte
    [not_a_list] não é uma lista
    [not_a_text] não é um texto
    [not_true_or_false] nem verdadeiro nem falso
    [not_an_object] não é um objeto
    [unreadable] sua forma não pôde ser lida
    [not_a_phase] não é uma fase
    [not_a_time_of_day] não é um período do dia
    [not_in_pool] nenhum nó da reserva tem este nome
    [no_text] não tem texto
    [condition_not_a_text] sua condição não é um texto
    [not_a_value] não é um valor que um nó possa mudar
    [not_a_flag] não é um marcador do chat nem de um personagem
    [unknown_name] cita algo que nenhuma condição pode ler
    [no_character] cita um personagem que não está no chat
    [bad_name] um nome longo demais ou com sinais além de letras, algarismos e sublinhados
    [condition_unreadable] sua condição não pôde ser lida
    [usual_taken] ilegível: o valor de costume foi usado
    [limited] levado ao limite mais próximo, ou elevado por uma regra
    [unknown_word] uma palavra que não é das suas: o valor de costume foi usado
    [name_missing_or_taken] seu nome faltava ou já existia: recebeu um
    [scene_change_at_gentle] uma mudança de cena, omitida em { nodes-dial-gentle }
    [over_follow_ups] além do máximo de continuações de um nó
    [follow_up_of_follow_up] uma continuação abaixo da continuação de uma continuação
    [wrong_type] um efeito de tipo errado
   *[other] { $code }
}
nodes-left = { $why ->
    [over_count] além do número de nós permitido
    [over_drop] além do máximo de nomes a remover
    [not_asked] não pedido nesta execução
    [quoted] continha aspas
    [line_too_soon] uma fala foi mostrada em um dos dois turnos anteriores
    [repeated] um nome a remover dado de novo
   *[other] { $why }
}
nodes-no-answer = Nenhuma guardada
nodes-start-over = Recomeçar
nodes-start-over-ask = Apagar o estado do diretor em todos os ramos deste chat? Isso não pode ser desfeito.
panel-as-an-assistant = Personalidade como assistente
panel-kept-with-the-character = Fica com o personagem, para todo chat com este personagem.
panel-memory = Memória
panel-move-up = Mover para cima
panel-move-down = Mover para baixo
panel-in-speaking-order = Na ordem em que falam
panel-options-for = Opções de { $name }
panel-user = { card-user-stand-in }
panel-new-persona = Nova persona…
panel-not-used-this-model = Não usado: este modelo decide o tamanho da própria resposta
panel-not-used-while-a = Não usado enquanto a IA usa ferramentas
panel-very-short = Muito curta
panel-short = Curta
panel-medium = Média
panel-long = Longa
panel-very-long = Muito longa
panel-pause-between-replies = Pausa entre as respostas
panel-seconds-when-they-reply = Em segundos; só enquanto os personagens conversam sozinhos
panel-replies-in-a-row = Respostas seguidas
panel-by-themselves-then-they = Sozinhos, depois param
panel-reply-length = Tamanho da resposta
panel-small-tools-then-kept = A IA pode escrever pequenos programas para pesquisar ou calcular coisas; eles continuam disponíveis em todas as conversas
panel-the-characters-bring-none = Os personagens não trazem nenhum lorebook.
panel-restore = Restaurar
panel-put-back-2 = Recolocar { $name }
panel-left-out = Não usado nesta conversa
panel-in-trash-2 = Na Lixeira
panel-used-in-last-reply = Usado na última resposta
panel-used-in-this-reply = Usado nesta resposta
panel-memorized-from-last-reply = Memorizado da última resposta
panel-memorized-from-this-reply = Memorizado desta resposta
panel-tools-used = Ferramentas usadas
panel-lorebook-entries = Entradas do lorebook
panel-memories = Memórias
panel-group-count = { $name } · { $count }
panel-show-all = Mostrar tudo
panel-show-fewer = Mostrar menos
panel-call-not-allowed = não permitido
panel-call-failed = falhou
panel-call-stopped = interrompido
panel-tool-dice = Dados
panel-tool-names = Nome para um novo personagem
panel-tool-web-search = Busca na web
panel-tool-read-web-page = Página da web
panel-tool-list-files = Listar arquivos
panel-tool-read-file = Ler arquivo
panel-tool-write-file = Gravar arquivo
panel-tool-run-command = Executar comando
panel-tool-coding-task = Tarefa de programação
panel-tool-make-picture = Criar imagem
panel-tool-make-tool = Criar ferramenta
panel-tool-cardwave = Cardwave
panel-tool-cardwave-help = Ajuda do Cardwave
panel-this-character-has-no = Este personagem não tem imagem.
panel-show-portrait = Mostrar a imagem do personagem
panel-add-lorebook-to-chat = Adicionar um lorebook a esta conversa
panel-portrait-beside = Ao lado da conversa
panel-remove-from-this-chat-2 = Remover { $name } deste chat
panel-remove-lorebook-from-this = Remover o lorebook { $name } deste chat

## pictures (chat/pictures.ts)

pictures-open-the-picture = Abrir a imagem
pictures-change-prompt = Editar descrição
pictures-save-picture = Salvar a imagem
pictures-picture-options = Opções da imagem
pictures-prompt = Descrição
pictures-make-again = Gerar de novo

## split (chat/split.ts)

split-open-card-page = Abrir página do personagem
split-hide-card-editor = Ocultar página do personagem
split-card-editor = Página do personagem
split-changes-are-used-from = As alterações valem a partir da próxima resposta
split-this-card-is-in = Este personagem está na Lixeira.

## stats (chat/stats.ts)

stats-chat-history = Mensagens anteriores
stats-story-director = Diretor da história
stats-reply-statistics = Sobre esta resposta
stats-context-used = Quanto do que a IA consegue ler está em uso
stats-sent-to-the-ai = Enviado à IA · { $count } tokens
stats-in-all = { $seconds } ao todo
stats-to-the-first-word = { $seconds } até a primeira palavra · { $all }

## talk (chat/talk.ts)

talk-the-characters-stopped-after = Os personagens pararam depois de { $asked } respostas.
talk-go-on = Continuar

## title (chat-title.ts)

title-new-chat = Novo chat

## chat (companion/chat.ts)

chat-open-in-cardwave = Abrir no Cardwave
chat-compact-chat = Converse com sua companhia
chat-read-replies-aloud = Ler as respostas em voz alta
chat-reading-start = Mensagens anteriores não são mais enviadas à IA
chat-no-voice = Nenhuma voz configurada: escolha uma em Configurações › Vozes
chat-the-card-has-no = Este cartão não tem personagem para conversar. Escolha outro em Trocar de personagem.
chat-message = Mensagem para { $name }

## main (companion/main.ts)

main-open-chat = Abrir o chat
main-figure-hint = Clique duas vezes para conversar, clique com o botão direito para mais
main-walk-around = Andar por aí
main-sit-still = Ficar no lugar
main-change-character = Trocar de personagem
main-hide-until-tomorrow = Ocultar até amanhã
main-quit-companion = Fechar companhia

## dialogs (dialogs.ts)

dialogs-folder-on-this-computer = Pasta neste computador

## dom (dom.ts)

dom-text = { $name }: { $reason }
dom-keep-all = Manter todas as alterações
dom-chosen-by-you = Escolhido por você
dom-address-copied = Endereço copiado.
dom-the-browser-did-not = copiar não foi permitido aqui; selecione o texto e pressione Ctrl+C

## edit-form (edit-form.ts)

edit-form-from-to = De { $least } a { $most }
edit-form-a-whole-number-from = Um número inteiro a partir de { $least }

## load (figures/load.ts)

load-this-figure-has-no = O Cardwave não consegue mover esta figura. Figuras feitas para Mixamo, VRChat, Unity ou Ready Player Me conseguem.

## format (format.ts)

format-today = Hoje
format-comma = { ", " }
format-day-at = { $day }, { $time }
format-yesterday = Ontem
format-kb = { $kb } KB
format-seconds = { $seconds } s

## downloaded (models/downloaded.ts)

downloaded-set-up = Configurar
downloaded-text = { $action } { $toLowerCase }
downloaded-local = Neste computador

## fit-models (models/fit-models.ts)

fit-models-cancel = Cancelar { $name }
fit-models-download = Baixar { $name }
fit-models-model-menu-delete = Menu do modelo: excluir { $name }
fit-models-delete-this-model = Excluir este modelo deste computador? Isso libera { $size }.
fit-models-gb-of-memory = { $round } GB de RAM · { $folder }
fit-models-downloading = { $fits } · baixando { $percent }%
fit-models-downloaded = { $fits } · baixado
fit-models-model-deleted = Modelo “{ $name }” excluído.

## images-setup (models/images-setup.ts)

images-setup-image-model = Modelo de imagem
images-not-set-up = Imagens dos seus personagens · não configurado

## kinds (models/kinds.ts)

kinds-chat-model = Modelo de chat
kinds-models-from-all-your = Modelos de todos os seus provedores que escrevem texto. O que você escolher escreve os chats, seja de qual provedor for.
kinds-models-from-all-your-2 = Modelos de todos os seus provedores que escrevem texto. O que você escolher é o modelo auxiliar, seja de qual provedor for.
kinds-models-from-all-your-edits = Modelos de todos os seus provedores que escrevem texto. O que você escolher é o modelo de edição, seja de qual provedor for.
kinds-images-model = Modelo de imagens
kinds-models-from-all-your-3 = Modelos de todos os seus provedores que criam imagens. O que você escolher cria as imagens, seja de qual provedor for.
kinds-search-model = Modelo de pesquisa
kinds-models-on-this-computer = Modelos deste computador e de todos os seus provedores que encontram textos pelo significado. O que você escolher faz as buscas, venha de onde vier.
kinds-models-on-this-computer-2 = Modelos deste computador e de todos os seus provedores que leem as mensagens em voz alta. O que você escolher lê as mensagens, venha de onde vier.
kinds-loading-models = Carregando modelos…
kinds-couldnt-load-the-models = Não foi possível carregar os modelos.
kinds-search-the-models = Pesquisar os modelos
kinds-use-this-model = Usar este modelo
kinds-model = Modelo
kinds-type-unknown = Não se sabe se consegue fazer isso
kinds-this-computer = Um programa neste computador
kinds-asking-the-provider = Consultando o provedor…
kinds-own-on-this-computer = { $own } · neste computador
kinds-none-of-the-kind = Nenhum dos seus provedores tem um modelo que faça isso.

## language-line (models/language-line.ts, settings/app-language.ts)

language-line-taken-from-this-computer = O mesmo deste computador até você escolher outro
language-line-follows-the-app = Segue o idioma do aplicativo até você mudá-lo

## models-group (models/models-group.ts)

models-group-not-configured = Não configurado
models-group-no-longer-offered = Seu provedor não oferece mais este modelo: escolha outro.

## provider-form (models/provider-form.ts)

provider-form-a-key-is-saved = Há uma chave salva
provider-form-asking-the-provider-for = Pedindo ao provedor os modelos dele…
provider-form-the-provider-lists-no = O provedor não lista modelos. Digite o nome do modelo exatamente como o site do provedor o escreve.
provider-form-no-image-models = O provedor não lista nenhum modelo que faça imagens. Digite o nome do modelo exatamente como o site do provedor o escreve.
provider-form-text = { $action } { $what }
provider-form-test-passed = { " " }· teste aprovado
provider-form-testing = { " " }· testando…
provider-form-is-saved = ····{ $key_end } está salva
provider-form-or-type-the-models = { $listedCount }{ $have }. Ou digite o nome do modelo exatamente como o site do provedor o escreve.
provider-form-test-failed = O teste falhou: { $failed }. Confira a chave e o endereço.
provider-form-test-failed-own = O teste falhou: { $failed }. Escolha outro modelo ou baixe este de novo.

## search-setup (models/search-setup.ts)

search-setup-not-downloaded = Não baixado
search-setup-ready = Disponível
search-setup-on-this-computer-download = { $name } · neste computador · download de { $bytes }
search-setup-the-librarys-search-then = A pesquisa da biblioteca passa então a encontrar personagens pelo assunto deles, não só pelas palavras.
search-setup-reading-left = { " " }· lendo, faltam { $left }
search-setup-reading-left-2 = Lendo · faltam { $left }

## find (shell/find.ts)

find-pages = Páginas
find-messages = Mensagens
find-page = Página

## search-panel (shell/search-panel.ts)

search-panel-nothing-found-for = Nada encontrado para “{ $asked }”.
search-panel-show-all = Mostrar todos os { $count }
search-panel-open-in-a-new = Abrir em uma nova aba
search-panel-what = Personagens, chats e suas mensagens, lorebooks, memórias, documentos e páginas

## advanced (views/advanced.ts)

advanced-sillytavern-v3 = SillyTavern V3
advanced-ccv4 = Character Card V4

## chat (views/chat.ts)

chat-your-next-message-starts = Sua próxima mensagem tenta outro caminho a partir da mensagem marcada.{ " " }
chat-this-chat-is-in = Este chat está na Lixeira. Restaure-o para continuar escrevendo.
chat-hide-side-panel = Ocultar o painel lateral
chat-show-side-panel = Mostrar o painel lateral
chat-show-card-editor = Mostrar a página do personagem
chat-set-up-a-model = Configurar um modelo
chat-the-characters-keep-replying = Os personagens continuam respondendo sozinhos: { $asked } de { $talk_replies } respostas.{ " " }

## chats (views/chats.ts)

chats-last-message = Última mensagem
chats-date-started = Data de início
chats-no-chats-yet = Nenhum chat ainda.
chats-search-chats = Pesquisar chats
chats-couldnt-load = Não foi possível carregar seus chats.
chats-chat-character-or-card = Encontrar um chat ou personagem
chats-with = com { $others }
chats-from = em Personagens como { $join }
chats-select = Selecionar
chats-select-chats = Selecionar chats
chats-selected = { $count ->
    [one] { $count } selecionado
    [many] { $count } selecionados
   *[other] { $count } selecionados
}
chats-select-all = Selecionar tudo
chats-select-none = Não selecionar nada
chats-select-first = Selecione um chat primeiro
chats-done-archived = { $count ->
    [one] { $count } chat arquivado.
    [many] { $count } chats arquivados.
   *[other] { $count } chats arquivados.
}
chats-done-unarchived = { $count ->
    [one] { $count } chat desarquivado.
    [many] { $count } chats desarquivados.
   *[other] { $count } chats desarquivados.
}
chats-done-trashed = { $count ->
    [one] { $count } chat movido para a Lixeira.
    [many] { $count } chats movidos para a Lixeira.
   *[other] { $count } chats movidos para a Lixeira.
}

## coding-task (views/coding-task.ts)

coding-task-checkpoints = Pontos para desfazer
coding-task-put-the-folder-back = Deixar a pasta como { $toLowerCase }?
coding-task-none-yet = Nenhum ainda
coding-task-changed-files = Arquivos alterados
coding-task-text = { " " }· { $stepSays }
coding-task-team-started = { $folder } · equipe { $team } · iniciada { $format } ·{ " " }
coding-task-steps = Passos
coding-task-undone = { $detail } · desfeito

## documents (views/documents.ts)

documents-no-documents-yet-a = Nenhum documento ainda. Adicione um aqui ou anexe um em um chat.
documents-needs-an-owner = Um documento pertence a um personagem ou a um chat. Crie um deles primeiro.
documents-what-they-are = A IA lê estes arquivos ao responder: os de um personagem em todo chat com esse personagem, os de um chat nesse chat.
documents-found-by-meaning-once = A IA encontra as partes certas pelo significado assim que a Pesquisa estiver configurada.
documents-set-up-search = Configurar a Pesquisa em Configurações
documents-no-document-found = Nenhum documento encontrado.
documents-search-documents = Pesquisar documentos
documents-name-chat-or-character = Nome, chat ou personagem
documents-document-deleted = Documento excluído.
documents-for-the-character = Para o personagem{ " " }
documents-for-the-chat = Para o chat{ " " }

## memories (views/memories.ts)

memories-nothing-remembered-yet = Nenhuma memória ainda.
memories-come-from-chats = As memórias vêm dos seus chats: a cada 20 mensagens, o Cardwave guarda o que cada personagem deve lembrar. Aqui você pode alterá-las ou excluí-las.
memories-no-memory-found = Nenhuma memória encontrada.
memories-search-memories = Pesquisar memórias
memories-text-chat-or-character = Texto, chat ou personagem
memories-known-by = Conhecida por
memories-known-by-hint = Quem no chat sabe disso e pode mencionar.
memories-you = você
memories-you-alone = Você
memories-edit-memory = Editar a memória
memories-memory-deleted = Memória excluída.
memories-from-the-chat = { " " }· Do chat{ " " }
memories-from-your-chat-with = { " " }· Do seu chat com{ " " }
memories-because = porque { $end }
memories-so = então { $end }

## dictation-setup (voice/dictation-setup.ts)

dictation-setup-on-this-computers-graphics = { $name } · na placa de vídeo deste computador · { $bytes }
dictation-setup-the-microphone-beside-the = O microfone ao lado do campo de mensagem passa a escrever o que você diz, em português, inglês e outros idiomas. O que você diz fica neste computador.

## make-voice (voice/make-voice.ts)

make-voice-my-voice = Minha voz
make-voice-make-voice = Criar a voz
make-voice-choose-a-file = Escolher um arquivo
make-voice-record = Gravar
make-voice-play-back = Ouvir
make-voice-record-again = Gravar de novo
make-voice-the-recording-is-too = A gravação é curta demais: no mínimo { $SHORTEST } segundos.
make-voice-cardwave-cant-read-choose = O Cardwave não consegue ler “{ $name }”. Escolha um arquivo WAV ou MP3.
make-voice-recording = Gravação
make-voice-a-short-recording-of = Uma gravação curta de uma pessoa falando com clareza: de 10 a { $LONGEST } segundos. WAV ou MP3.
make-voice-consent = Use só a sua própria voz ou a de alguém que concordou expressamente com a cópia dela.
make-voice-give-the-voice-a = Dê um nome à voz.

## voice-setup (voice/voice-setup.ts)

voice-setup-made-from-your-recording = Criada a partir da sua gravação
voice-setup-on-this-computer-download = Neste computador · download de { $bytes }
voice-setup-play-a-sample-of = Ouvir uma amostra de { $name }
voice-setup-stop-the-sample-of = Parar a amostra de { $name }
voice-setup-messages-are-read-aloud = As mensagens são lidas em voz alta em inglês, neste computador.
voice-setup-use-this-voice = Usar esta voz
voice-setup-hello-im-this-is = Olá, aqui é { $name }. É assim que suas mensagens soam quando são lidas em voz alta.

## voice (voice/voice.ts)

voice-the-voice-stopped-answering = A voz parou de responder. Tente de novo ou escolha outra voz em Configurações › Vozes.
voice-this-window-cannot-play = Esta janela não consegue tocar som: { $reason }. Verifique a saída de som deste dispositivo.

## Written by hand: plurals, conditions and numbers

client-backup-failed = Não foi possível fazer o backup. Verifique se a pasta pode receber arquivos e tente de novo.
composer-tokens-of = { NUMBER($used, useGrouping: "auto") } de { NUMBER($size, useGrouping: "auto") } tokens
header-chat = Chat
header-chat-archived = Chat arquivado.
header-chat-unarchived = A conversa voltou do arquivo.
messages-tokens = { $count ->
    [one] { $count } token
    [many] { NUMBER($count, useGrouping: "auto") } tokens
   *[other] { NUMBER($count, useGrouping: "auto") } tokens
  }
dom-texts-changed-by-ai = { $count ->
    [one] { $count } texto alterado
    [many] { $count } textos alterados
   *[other] { $count } textos alterados
  } pela IA
format-days-ago = { $count ->
    [one] há { $count } dia
    [many] há { $count } dias
   *[other] há { $count } dias
  }
format-weeks-ago = { $count ->
    [one] há { $count } semana
    [many] há { $count } semanas
   *[other] há { $count } semanas
  }
format-months-ago = { $count ->
    [one] há { $count } mês
    [many] há { $count } meses
   *[other] há { $count } meses
  }
format-years-ago = { $count ->
    [one] há { $count } ano
    [many] há { $count } anos
   *[other] há { $count } anos
  }
format-mb = { NUMBER($mb, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB
format-gb = { NUMBER($gb, minimumFractionDigits: 1, maximumFractionDigits: 1) } GB
fit-models-fits = Funciona neste computador
fit-models-too-large = Grande demais para este computador
fit-models-sized = { $size } · { $says }
fit-models-used-for = { $fits } · usado para { $kinds }
provider-form-models = { $count ->
    [one] { $count } modelo
    [many] { NUMBER($count, useGrouping: "auto") } modelos
   *[other] { NUMBER($count, useGrouping: "auto") } modelos
  }
provider-form-listed = { $count ->
    [one] { $count } modelo listado
    [many] { NUMBER($count, useGrouping: "auto") } modelos listados
   *[other] { NUMBER($count, useGrouping: "auto") } modelos listados
  }
provider-form-listed-not-all = { $count ->
    [one] { $count } modelo listado
    [many] { NUMBER($count, useGrouping: "auto") } modelos listados
   *[other] { NUMBER($count, useGrouping: "auto") } modelos listados
  }; não foi possível carregar o resto
provider-form-have = ; { NUMBER($count, useGrouping: "auto") } contêm “{ $part }”
coding-task-verdict-passed = Veredito do auditor: aprovado
coding-task-verdict-not-passed = Veredito do auditor: reprovado
documents-words = { $count ->
    [one] { $count } palavra
    [many] { NUMBER($count, useGrouping: "auto") } palavras
   *[other] { NUMBER($count, useGrouping: "auto") } palavras
  }
memories-known-by-everyone = Conhecida por todos
memories-known-by-these = Conhecida por { $names }
memories-known-by-nobody = Conhecida por ninguém
lore-tools-entries-changed-by-ai = { $count ->
    [one] { $count } entrada alterada
    [many] { $count } entradas alteradas
   *[other] { $count } entradas alteradas
  } pela IA
coding-failed-with-error = Falhou: { $error }
coding-planner-doing = Planejador: { $what }
coding-step-doing = Passo { $begun } de { $planned } · { $who }: { $what }
coding-worker = Executor { $number }
coding-plans = Planeja os passos
coding-planned = { $steps ->
    [one] { $steps } passo planejado
    [many] { $steps } passos planejados
   *[other] { $steps } passos planejados
  }
coding-fixes = Corrige o que o auditor encontrou
coding-checks-step = Confere o passo { $step }
coding-checks-all = Verifica cada passo e roda os testes
coding-verdict-tests = { $said } · { $tests }
coding-show-plan = Mostrar o plano
coding-before-step = Antes do passo { $step }
coding-before-fix = Antes da correção
coding-looking-at-folder = Olhando a pasta
coding-looking-at = Olhando { $target }
coding-reading = Lendo { $target }
coding-writing = Escrevendo { $target }
coding-running-command = Executando: { $target }
coding-installing = Instalando: { $target }
coding-searching-web = Pesquisando na web: { $target }
coding-files = { $files ->
    [one] { $files } arquivo
    [many] { $files } arquivos
   *[other] { $files } arquivos
  }
coding-no-files-changed = Nenhum arquivo alterado
coding-lines-files = { $lines } · { $files }
coding-output-cut-off = (A resposta atingiu o limite de tamanho do modelo.)
coding-output-plan = O plano:
coding-output-tests = Testes: { $command }
coding-output-refused = Você não permitiu isso.
coding-output-cut-text = … (cortado em { $kept } de { $whole } caracteres)
coding-output-empty-folder = A pasta está vazia.
coding-output-more = [mais { $more }]
coding-output-wrote = { $size } gravados em { $path }.
coding-output-no-results = Nenhum resultado para “{ $query }”.
coding-output-exit-code = Código de saída { $code }.
coding-output-stopped-after = Parado após { $seconds } s.
coding-output-drive-refused = (A sandbox não deixa nenhum comando ler a unidade.)
messages-copy-refused = copiar não foi permitido aqui; selecione o texto e pressione Ctrl+C
panel-book-persona = persona
panel-book-every-chat = todos os chats
stats-model = Modelo
stats-response-time = Tempo de resposta
stats-context = Contexto
stats-context-says = { $used } de { $size } tokens usados · { $free } livres
documents-the-chat = o chat
models-download-recommended = Encontra personagens pelo que eles são · download de { $size } · recomendado
search-model-name = Encontra personagens pelo que eles são
models-downloading = { $name } · baixando { $percent }%
models-on-this-computer = { $name } · Este computador{ $reading }
voice-setup-voice-download = Lê as respostas em voz alta · { $name } ({ $about }) · download de { $size }
voice-setup-downloading = Baixando { $percent }%
panel-persona-default = Usada em novos chats
panel-prompt-about = O que a IA recebe, e em que ordem
panel-prompt-cards = { $name } (o do cartão)
panel-prompt-default-cards = Padrão (o do cartão)
panel-prompt-each-own = O de cada personagem
panel-who-you-are-in-this-chat = Quem você é neste chat
panel-use-in-this-chat = Usar neste chat
panel-click-a-reply = Clique em uma resposta para ver o que ela usou.
chat-translate-offer = Este personagem está em { $name }. Traduzir o cartão?
