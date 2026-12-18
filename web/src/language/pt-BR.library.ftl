### As palavras da interface em português do Brasil: a biblioteca, a ficha e os lorebooks (o cabeçalho de pt-BR.ftl diz como).

## sort-filter (library/sort-filter.ts)

sort-filter-apply = Aplicar
sort-filter-clear-all = Limpar tudo
sort-filter-sort-by = Ordenar por
sort-filter-find-a-tag = Procurar uma tag
sort-filter-tags = Tags
sort-filter-tags-every = Aparecem os personagens com todas as tags que você escolher.
sort-filter-no-tags-to-choose = Não há tags para escolher.

## card-block (card/card-block.ts)

card-untitled = Sem título
card-user-stand-in = Você
card-block-keep = Manter
card-block-undo = Desfazer
card-block-show-all = Mostrar tudo
card-block-restore-this-version = Restaurar esta versão
card-block-now = Agora
card-block-no-earlier-versions-yet = Ainda não há versões anteriores.

## card-box (card/card-box.ts)

card-box-chat-moved-to-trash = Chat movido para a Lixeira.
card-box-move-chat-to-trash = Mover o chat para a Lixeira
card-box-move-to-trash = Mover para a Lixeira
card-box-remove-from-this-card = Remover deste personagem
card-box-this-characters-own = { " " }· próprio deste personagem
card-box-copy-to-library = Copiar para a biblioteca

## card-expressions (card/card-expressions.ts)

card-expressions-add-expressions = Adicionar expressões
card-expressions-expressions-removed-from-this = Expressões removidas deste personagem.

## card-figure (card/card-figure.ts)

card-figure-add-a-3d-figure = Adicionar uma figura 3D
card-figure-3d-figure-removed-from = Figura 3D removida deste personagem.
card-figure-for = Usada para
card-figure-a-3d-figure-is = Uma figura 3D é um arquivo .vrm, .glb ou .fbx.

## card-languages (card/card-languages.ts)

card-languages-translate-the-card = Traduzir o personagem
card-languages-translate = Traduzir
card-languages-its-lorebook-too = O lorebook dela também
card-languages-choose-a-language = Escolha um idioma.

## card-modes (card/card-modes.ts)

card-modes-all-modes = Todos os modos
card-modes-a-text-for-each = Um texto para cada modo
card-modes-mode = Modo
card-modes-the-texts-below-are = Os textos abaixo são os que este modo usa.
card-modes-a-mode-needs-a = Um modo precisa de um nome.
card-modes-default = { " " }· padrão
card-modes-first-default = Roleplay
card-modes-make-default = Tornar padrão
card-modes-add-mode = Adicionar um jeito de conversar
card-modes-modes = Modos
card-modes-a-chat-starts-in = Um modo é outro jeito de este personagem agir, com textos próprios. Um chat começa no modo padrão e muda sozinho conforme a história avança.

## card-page (card/card-page.ts)

card-page-card-info = Informações da ficha

## card-picture (card/card-picture.ts)

card-picture-card-picture = Imagem do personagem
card-picture-card-picture-click-to = Imagem do personagem: clique para escolher uma imagem ou solte uma aqui
card-picture-card-picture-tap-to = Imagem do personagem: toque para escolher uma imagem
card-picture-make-a-picture = Criar uma imagem
card-picture-name-first = Dê um nome ao personagem primeiro
card-picture-earlier-pictures = Imagens anteriores
card-picture-click-or-drop-a = Clique para escolher uma imagem ou solte uma aqui
card-picture-tap-to-choose = Toque para escolher uma imagem
card-picture-drop-to-use-this = Solte para usar esta imagem
card-picture-set-up-an-image = Configure primeiro um modelo de imagem, em{ " " }
card-picture-settings-models = Configurações › Modelos
card-picture-previous-picture = Imagem anterior
card-picture-next-picture = Próxima imagem
card-picture-use-this-picture = Usar esta imagem
card-picture-make-another-picture = Desenhar de novo com estas palavras
card-picture-write-the-description-again = Deixar a IA descrever a imagem de novo
card-picture-what-the-picture-shows = O que a imagem mostra
card-picture-making-a-picture = Criando uma imagem…
card-picture-the-picture-made = A imagem nova
card-picture-reading-the-card = Lendo a ficha…
card-picture-no-answer = Seu provedor não respondeu em 30 segundos. Toque em “Deixar a IA descrever a imagem de novo” para perguntar outra vez.
card-picture-no-earlier-pictures = Não há imagens anteriores.

## card-texts (card/card-texts.ts)

card-texts-add-greeting = Adicionar uma primeira mensagem
card-texts-greeting-deleted-earlier-versions = Primeira mensagem excluída. As versões anteriores (o relógio) podem trazê-la de volta.
card-texts-first-message = Primeira mensagem
card-texts-delete-this-greeting = Excluir esta primeira mensagem
card-texts-start-with-this-greeting = Começar um chat com esta mensagem
card-texts-talkativeness = Loquacidade
card-texts-talkativeness-in-percent-from = Loquacidade, em porcentagem, de 0 a 100
card-texts-creator-notes = Notas do criador

## card-tools (card/card-tools.ts)

card-tools-the-card-has-no = O personagem não tem texto para mudar.
card-tools-no-changes = Nenhuma mudança.
card-tools-ai-tools-for-the = Ferramentas de IA para o personagem

## held-dialog (card/held-dialog.ts)

held-dialog-from-a-file = De um arquivo…
held-dialog-from-files = De arquivos…

## add-character (library/add-character.ts)

add-character-add-a-character = Adicionar um personagem
add-character-archived = Arquivados
add-character-search-characters = Pesquisar personagens
add-character-name-or-tag = Nome ou tag
add-character-name-tag-or-about = Nome, tag ou do que se trata
add-character-holds-no-character = Este arquivo não tem nenhum personagem para conversar (pode ser um lorebook).
add-character-add-to-the-chat = Adicionar a um chat em grupo
add-character-in-the-new-chat = Neste chat
add-character-start-chat = Iniciar chat

## card-folder (library/card-folder.ts)

card-folder-change-the-cards-folder = Mudar a pasta de fichas
card-folder-c-users-you-cards =
    { $system ->
        [linux] /home/você/Fichas
       *[other] C:\Users\você\Fichas
    }
card-folder-its-card-files-and =
    As fichas dela, e das subpastas, são importadas para a sua biblioteca, assim como as que você puser nela depois. { $system ->
        [linux] Para obter o caminho de uma pasta no Linux, abra-a no seu gerenciador de arquivos e pressione Ctrl+L: o caminho aparece, pronto para copiar.
       *[other] Para obter o caminho de uma pasta no Windows, clique nela com o botão direito no Explorador e escolha Copiar como caminho.
    }
card-folder-use = Usar esta pasta

## importing (library/importing.ts)

importing-imported = Importadas
importing-html-title = Remover o HTML?
importing-html-cards = { $count ->
    [one] Uma ficha que você importou contém HTML.
    [many] { $count } das fichas que você importou contêm HTML.
   *[other] { $count } das fichas que você importou contêm HTML.
}
importing-html-kept = Remover tira as tags e os comentários e mantém as palavras deles. A versão anterior da ficha mantém o HTML.
importing-html-remove = Remover o HTML
importing-html-keep = Manter
importing-html-failed = Não foi possível remover o HTML de: { $cards }. { $reason }
importing-importing-cards = Importando fichas

## library-actions (library/library-actions.ts)

library-actions-add-document = Adicionar um documento
library-actions-add-document-sub = A IA o lê nos chats com este personagem
library-actions-favourite = Favorito
library-actions-unarchive = Desarquivar
library-actions-archive = Arquivar
library-actions-in-trash = { " " }· na Lixeira
library-actions-import-lorebooks-in-the = Importar lorebooks para a biblioteca…
library-actions-add-lorebook = Adicionar um lorebook
library-actions-add-lorebook-sub = Fatos sobre o mundo que a IA consulta durante o chat
library-actions-export = Exportar
library-actions-export-card = Exportar como arquivo de ficha

## play-as (card/play-as.ts)

play-as = Jogar como este personagem
play-as-done = “{ $name }” agora é uma das suas personas.

## list-screen (library/list-screen.ts)

list-screen-all = Todos
list-screen-all-but-archived = Todos, menos os arquivados
list-screen-favourites = Favoritos
list-screen-show = Mostrar

## persona-form (library/persona-form.ts)

persona-form-none-yet = Nenhum ainda.
persona-form-remove-from-this-persona = Remover desta persona
persona-form-used-in-every-chat = Fatos que a IA consulta enquanto você conversa como esta persona, além dos lorebooks dos próprios personagens.
persona-form-add-picture = Adicionar imagem
persona-form-description = Descrição
persona-form-description-hint = O que os personagens sabem sobre você: aparência, idade, como você fala

## lore-own (card/lore-own.ts)

lore-own-copied-to-the-library = Copiado para a biblioteca.
lore-own-moved-to-the-library = Movido para a biblioteca.
lore-own-move-to-library = Mover para a biblioteca

## lore-tools (lorebook/lore-tools.ts)

lore-tools-ai-tools-for-the = Ferramentas de IA para o lorebook
lore-tools-into-which-language = Para qual idioma?
lore-tools-every-entry-has-keywords = Todas as entradas têm palavras-chave.
lore-tools-no-entry-has-words = Nenhuma entrada tem palavras para mudar.
lore-tools-ai-change = Proposto pela IA
lore-tools-keywords = Palavras-chave:{ " " }
lore-tools-secondary-keywords = Palavras-chave secundárias:{ " " }

## lorebook-dialog (lorebook/lorebook-dialog.ts)

lorebook-dialog-messages-searched = Mensagens pesquisadas
lorebook-dialog-how-many-of-the = Quantas das mensagens mais recentes são pesquisadas em busca de palavras-chave. Deixe vazio para 4.
lorebook-dialog-token-limit = Limite de tokens
lorebook-dialog-the-most-tokens-its = O máximo de tokens que as entradas dele podem ocupar. Deixe vazio para não ter limite.
lorebook-dialog-use-in-every-chat = Usar em todos os chats
lorebook-dialog-every-chat-with-a = Todo chat com um personagem o usa, além dos lorebooks do próprio personagem. Um chat ainda pode desativá-lo.

## lorebook-entry (lorebook/lorebook-entry.ts)

lorebook-entry-keywords = Palavras-chave
lorebook-entry-always = Sempre
lorebook-entry-by-meaning = Pelo sentido
lorebook-entry-keywords-said = Palavras-chave: { $keywords }
lorebook-entry-this-lorebook-has-no = Este lorebook ainda não tem entradas.
lorebook-entry-this-lorebook-has-no-2 = Este lorebook não tem essa entrada.
lorebook-entry-used-when = Usada quando
lorebook-entry-entry-name = Nome da entrada
lorebook-entry-name-the-entry = Dê um nome à entrada
lorebook-entry-delete-entry = Excluir entrada
lorebook-entry-entry-menu = Menu da entrada
lorebook-lorebook-menu = Menu do lorebook
lorebook-entry-content = Conteúdo
lorebook-entry-entry-added = Entrada adicionada.
lorebook-entry-the-entry-is-kept = Dê um nome e depois escreva o que a IA deve saber. Ela é guardada assim que tiver um nome; deixe vazio para não criar nenhuma.
lorebook-entry-how-many-messages-before = 0: depois da mensagem mais recente. 4: quatro mensagens atrás.
lorebook-entry-position = Onde a IA lê
lorebook-entry-secondary-count = Como as palavras-chave secundárias contam
lorebook-entry-a-keyword-alone-is = Então uma palavra-chave sozinha não basta: as palavras-chave secundárias também precisam aparecer, conforme escolhido acima.
lorebook-entry-order = Ordem
lorebook-entry-entries-with-a-higher = Entradas com número maior vêm depois no que a IA lê e, por isso, pesam mais.
lorebook-entry-chance = Chance (%)
lorebook-entry-the-chance-that-the = A chance de a entrada ser usada quando se aplica.
lorebook-entry-how-many-of-the = Quantas das mensagens mais recentes são pesquisadas em busca das palavras-chave. Deixe vazio para usar o valor do lorebook.
lorebook-entry-more-settings = Mais configurações

## character (views/character.ts)

character-showcase = Vitrine
character-details = Detalhes
character-facts = Fatos
character-fields = Campos
character-show-fields = Mostrar os campos
character-hide-fields = Ocultar os campos
character-tag = Tag
character-remove-tag = Remover a tag {$tag}
character-add-tag = Adicionar tag
character-tags-more = +{ $count } mais
character-new-chat-needs = Escreva um nome e uma primeira mensagem para começar um chat
character-saved = Salvo
character-name-in-the-chat = Nome no chat
character-name-line = Nome no chat: { $name }
character-name = o personagem do título
character-creator = Criador
character-add-creator = Adicionar criador
character-modes = Modos…
character-add-mode = Adicionar um jeito de conversar…
character-add-mode-sub = Outros textos para outro tipo de chat, como uma história
character-translate = Traduzir…
character-translate-card = Traduzir o personagem…
character-discard-card = Descartar personagem
character-card-menu = Menu do personagem
character-title = Título
character-click-to-edit = Clique para editar
character-name-the-card = Dê um nome ao personagem
character-summary = Resumo de uma linha para a biblioteca
character-this-card-is-in = Este personagem está na Lixeira.{ " " }
character-more-texts = Mais textos
card-new-help = Ou deixe a IA ajudar
card-new-generate-sub = Escolha alguns traços; a IA escreve o personagem, sua história e a primeira mensagem.
card-new-together-sub = Responda algumas perguntas sobre o que você quer; a IA escreve o personagem a partir delas.
character-describing = A IA está descrevendo o personagem…

## library (views/library.ts)

library-list = Lista
library-gallery = Galeria
library-discovery = Descobrir
library-by-need = Por necessidade
library-posters = Pôsteres
library-i-need = Eu preciso…
library-need-hint = Escolha uma ou mais. Aparecem os personagens com qualquer uma delas.
library-need-clear = Limpar
library-need-sorts = “Por necessidade” ordena os personagens pelo quanto combinam.
library-need-none = A IA lê seus personagens para ordená-los pelo que você pode precisar. Eles aparecem aqui quando ela terminar.
library-need-reading = A IA está lendo seus personagens · { $read } de { $of }
library-date-added = Data de inclusão
library-last-chat = Último chat
library-chatted = Chat: { $when }
library-continue-chat = Continuar o chat

## lorebook (views/lorebook.ts)

lorebook-lorebook-settings = Configurações do lorebook
lorebook-entry = Entrada
lorebook-entries = Entradas
lorebook-new-entry = Nova entrada
lorebook-find-an-entry = Procurar uma entrada
lorebook-on = Em uso
lorebook-this-cards-own = · próprio deste personagem
lorebook-use-this-entry = Usar esta entrada

## lorebooks (views/lorebooks.ts)

lorebooks-name-description-or-entry = Nome, descrição ou entrada
lorebooks-in-every-chat = Em todos os chats

## personas (views/personas.ts)

personas-name-or-description = Encontrar uma persona
personas-new-chats-start-without = Novos chats começam sem persona.
personas-remove-as-default = Deixar de ser padrão
personas-set-as-default = Definir como padrão

## card-box (card/card-box.ts)

card-box-expressions = Expressões
card-box-3d-figure = Figura 3D
card-box-none-the-companion-shows = Nenhuma ainda · a figura do próprio Cardwave representa o personagem
card-box-expressions-none = Nenhuma ainda · o chat mostra a imagem do personagem
card-box-this-cards-chats = Chats deste personagem
card-pictures = Imagens dos chats
card-pictures-all-chats = Todos os chats
card-pictures-from = De { $chat }
card-pictures-picture-from = Imagem de { $chat }, { $when }
card-pictures-newer = Imagem mais nova
card-pictures-older = Imagem mais antiga
card-pictures-show-all = Mostrar todas as imagens

## importing (library/importing.ts)

importing-why = Por quê?
importing-prompts-done = { $failed ->
    [0] { $count } prompts importados
   *[other] { $count } prompts: { $imported } importados, { $failed } com falha
}

## lorebook-entry (lorebook/lorebook-entry.ts)

lorebook-entry-add-a-keyword = Adicione uma palavra-chave e prima Enter
lorebook-entry-by-meaning-used-when = Pelo sentido: usada quando o chat trata do mesmo assunto, mesmo sem as palavras-chave. Precisa do modelo de pesquisa (Configurações › Modelos); sem ele, as palavras-chave decidem.
lorebook-entry-secondary-keywords = Palavras-chave secundárias
lorebook-entry-known-by = Conhecida por
lorebook-entry-not-known-by = Não conhecida por
lorebook-entry-known-by-hint = Deixe vazio para todos.
lorebook-entry-add-a-character = Adicione uma personagem
lorebook-entry-not-in-your-library = Não está na sua biblioteca
lorebook-entry-also-by-tag = Também por etiqueta: { $tags }
lorebook-entry-where-the-ai-reads = Onde a IA lê a entrada: junto com os textos do próprio personagem ou entre as mensagens do chat.
lorebook-entry-case-sensitive = Respeitar maiúsculas e minúsculas
lorebook-entry-whole-words = Só palavras inteiras

## character (views/character.ts)

character-example-dialogue = Diálogo de exemplo

## lorebooks (views/lorebooks.ts)

lorebooks-search-lorebooks = Pesquisar lorebooks
lorebooks-couldnt-load = Não foi possível carregar seus lorebooks.

## personas (views/personas.ts)

personas-search-personas = Pesquisar personas
personas-couldnt-load = Não foi possível carregar suas personas.

## list-screen, o que uma lista vazia diz (library/list-screen.ts)

list-screen-none-match = Não há { $many }{ $having } que correspondam a “{ $q }”.
list-screen-no-favorites-having = Não há favoritos{ $having }.
list-screen-no-favorites = Ainda não há favoritos.
list-screen-none-archived = Não há { $many }{ $having } em Arquivados.
list-screen-all-archived = Seus { $many }{ $having } estão todos em Arquivados.
list-screen-none-having = Não há { $many }{ $having }.
list-screen-last-seen = { $about }: { $at }
list-screen-chats = chats
list-screen-lorebooks = lorebooks
list-screen-personas = personas
list-screen-prompts = prompts

sort-filter-sort-and-filter = Ordenar e filtrar
sort-filter-sort = Ordenar
sort-filter-tags-chosen = { $count ->
    [one] { $count } tag escolhida
    [many] { $count } tags escolhidas
   *[other] { $count } tags escolhidas
}
sort-filter-by = por { $order }
sort-filter-name-chosen = { $name }: { $chosen }
sort-filter-no-tags-match = Nenhuma tag corresponde a “{ $typed }”.

card-folder-none = Arquivos de ficha de uma pasta e das subpastas dela, importados para a sua biblioteca

library-actions-document-added = “{ $name }” foi adicionado a { $to }.
library-actions-kind-pdf = PDF
library-actions-kind-word = Word
library-actions-kind-markdown = Markdown
library-actions-kind-text = Texto
library-actions-done-archived = “{ $title }” foi para Arquivados: está em Mostrar › Arquivados.
library-actions-done-unarchived = “{ $title }” saiu de Arquivados.
library-actions-done-trashed = “{ $title }” foi para a Lixeira.
library-actions-exported = Exportação concluída: { $what }.
library-actions-exported-to = Exportação para { $folder } concluída: { $what }.
library-actions-exported-alone = Exportação concluída: { $what }, só com { $alone }: um arquivo de ficha contém um único personagem.
library-actions-exported-to-alone = Exportação para { $folder } concluída: { $what }, só com { $alone }: um arquivo de ficha contém um único personagem.
library-actions-quoted = “{ $name }”

## Os personagens da biblioteca (views/library.ts)

library-with-tags = { " " }com { $count ->
    [one] a tag
    [many] as tags
   *[other] as tags
} { $named }
library-characters = personagens
library-with-needs = { " " }para as necessidades que você escolheu
library-no-cards = Ainda não há personagens. Crie um ou importe uma ficha de personagem (um arquivo PNG ou JSON de um site de fichas ou de outro app de chat).
library-couldnt-load = Não foi possível carregar seus personagens.
library-as = como { $names }

## add-character (library/add-character.ts)

add-character-the-library-has-no = A biblioteca ainda não tem personagens.
add-character-in-this-chat = Neste chat
add-character-added = Adicionado
add-character-add-to-the-chat-2 = Adicionar { $title } a um chat em grupo
add-character-chat-with = Conversar com { $title }
add-character-add = Adicionar { $title }
add-character-remove = Remover { $name }
add-character-with = Conversar com
add-character-change = Alterar

## importing (library/importing.ts)

importing-importing = Importando { $some }
importing-imported-2 = Importação concluída: { $some }{ $lost }
importing-of = { $imported } de { $count }{ $lost }
importing-brings-a-lorebook = Traz um lorebook: { $name }
importing-in-the-library-as = Na biblioteca como “{ $made }”
importing-importing-2 = Importando…
importing-the-lorebook-is-in = O lorebook está na biblioteca como “{ $copy }”.
importing-looking-for-card-files = Procurando arquivos de ficha…
importing-importing-3 = Importando { $cards }
importing-imported-3 = Importação concluída: { $cards }{ $had }{ $lost }
importing-failed = { " " }· { $failed } com erro
importing-failed-2 = { " " }· { $count } com erro
importing-already-in-the-library = { " " }· { $skipped } já na biblioteca
importing-some = { $kind ->
    [card] { $count ->
        [0] Nenhuma ficha
        [one] { $count } ficha
        [many] { $count } fichas
       *[other] { $count } fichas
    }
    [lorebook] { $count ->
        [0] Nenhum lorebook
        [one] { $count } lorebook
        [many] { $count } lorebooks
       *[other] { $count } lorebooks
    }
    [prompt] { $count ->
        [0] Nenhum prompt
        [one] { $count } prompt
        [many] { $count } prompts
       *[other] { $count } prompts
    }
   *[file] { $count ->
        [0] Nenhum arquivo
        [one] { $count } arquivo
        [many] { $count } arquivos
       *[other] { $count } arquivos
    }
}
importing-one = Importação concluída: “{ $title }”.
importing-open = Abrir
importing-one-with-lorebook = Importação concluída: “{ $title }”. Traz o lorebook “{ $name }”.
importing-done-of = { $done } de { $found }{ $lost }

## personas (views/personas.ts)

personas-no-personas-yet-a = Ainda não há personas. Uma persona é quem você é em um chat: um nome e uma descrição.
personas-added = “{ $name }” adicionada.
personas-new-chats-start-as = Novos chats começam como “{ $name }”.

## persona-form (library/persona-form.ts)

persona-form-remove-from-this-persona-2 = Remover { $name } desta persona

## character (views/character.ts)

character-edited = editado em { $day }
character-continue-chat = Continuar o chat
character-rating-sfw = Para todos
character-rating-suggestive = Sugestivo
character-rating-nsfw = Para adultos
character-rating-nsfw-extreme = Para adultos, extremo
character-by-2 = por { $creator }
character-tokens = { $count ->
    [one] { $shown } token
    [many] { $shown } tokens
   *[other] { $shown } tokens
}

## card-page (card/card-page.ts)

card-page-scenario = Cenário
card-page-instructions-for-the-ai = Instruções para a IA
card-page-instructions-after-the-chat = Instruções finais
card-page-the-description = quem é o personagem: aparência, passado, situação
card-page-the-personality = como o personagem pensa, fala e age
card-page-the-scenario = onde e quando o chat começa
card-page-example-dialogue = algumas falas que mostram como o personagem fala
card-page-the-system-prompt = instruções que a IA segue em todo chat
card-page-instructions-after-the-chat-2 = instruções que a IA lê depois das últimas mensagens

## card-box (card/card-box.ts)

card-box-show-all = Mostrar todos os { $count }: { $key }
card-box-chat-ago = { " " }· { $ago }
card-box-copied-to-the-library = Copiado para a biblioteca como “{ $name }”.
card-box-remove-from-this-card-2 = Remover { $name } deste personagem
card-box-copy-to-library-2 = Copiar { $name } para a biblioteca

## card-block (card/card-block.ts)

card-block-changed-as-asked = Alterado como pedido
card-block-earlier-versions-of = Versões anteriores de { $label }
card-block-ai-tools-for = Ferramentas de IA para { $label }
card-block-empty-click-to-write = Vazio · { $what }
card-block-change-said = { $said } · { $counted }
card-block-deleted-greeting = Primeira mensagem excluída
card-block-changes = { $count ->
    [0] nenhuma mudança
    [one] { $count } mudança
    [many] { $count } mudanças
   *[other] { $count } mudanças
}
card-block-translate-from = Traduzir do { $from }
card-block-version-of = Versão de { $when }
card-block-deleted-greeting-of = Primeira mensagem excluída de { $when }
card-block-translated-into = Traduzido para { $given }

## art (art.ts)

art-is-not-a-png = “{ $name }” não é uma imagem PNG, JPEG ou WebP. Escolha outro arquivo.
art-cannot-be-read-as = Não é possível ler “{ $name }” como imagem. Escolha outro arquivo.
art-cannot-be-made-a = Não é possível usar “{ $name }” como imagem. Escolha outro arquivo.

## card-text (card/card-text.ts)

card-text-improve-the-prose = Melhorar a escrita
card-text-improving-the-prose = Melhorando a escrita…
card-text-fix-grammar-and-spelling = Corrigir gramática e ortografia
card-text-fixing-grammar-and-spelling = Corrigindo gramática e ortografia…
card-text-make-it-shorter = Encurtar
card-text-making-it-shorter = Encurtando…
card-text-make-it-longer = Alongar
card-text-making-it-longer = Alongando…
card-text-translating = Traduzindo…
card-text-ask-for-a-change = Pedir uma mudança…
card-text-changing-it = Mudando…
card-text-what-should-change = O que deve mudar?
card-text-edited-by-you = Editado por você
card-text-restored = Restaurado
card-text-translated = Traduzido
card-text-html-removed = HTML removido

## card-texts (card/card-texts.ts)

card-texts-greeting-at = { $at } / { $count }
card-texts-the-first-message = a mensagem que começa um chat
card-texts-first-message-empty = Vazio · a primeira mensagem; *asteriscos* deixam a narração em itálico
card-texts-the-greeting = outra mensagem com que um chat pode começar
card-texts-notes-for-those-who = notas para quem usa este personagem; a IA não as lê
card-texts-previous-greeting = Primeira mensagem anterior
card-texts-next-greeting = Próxima primeira mensagem
card-texts-talkativeness-said = { $percent } % · com que facilidade o personagem responde num chat de vários em que um, ao acaso, responde
card-texts-note = Nota
card-texts-the-note = a nota

## card-languages (card/card-languages.ts)

card-languages-original = Original
card-languages-texts = { $count ->
    [one] { $count } texto
    [many] { $count } textos
   *[other] { $count } textos
}
card-languages-translating-into = Traduzindo para { $name }: { $doing }…
card-languages-first-message = Primeira mensagem { $at }
card-languages-of = { $ready } de { $texts }
card-languages-translated-into-keep-the = Tradução para { $name } concluída: { $texts }{ $entries }. Mantenha a tradução ou desfaça.
card-languages-numbered = { $name } { $at }
card-languages-its-lorebook = o lorebook dela
card-languages-and-entries = { " " }e { $count ->
    [one] { $count } entrada de lorebook
    [many] { $count } entradas de lorebook
   *[other] { $count } entradas de lorebook
}

## card-tools (card/card-tools.ts)

card-tools-of-texts = { $working } · { $done } de { $count } textos

## held-dialog (card/held-dialog.ts)

held-dialog-cards = { $count ->
    [0] não é usado por nenhum personagem
    [one] usado por { $count } personagem
    [many] usado por { $count } personagens
   *[other] usado por { $count } personagens
}
held-dialog-added-to = “{ $name }” adicionado a { $addedTo }.
held-dialog-item-about = { $about } · { $usedBy }
held-dialog-this-card = este personagem

## card-picture (card/card-picture.ts)

card-picture-from-a-file = De um arquivo
card-picture-made = Criada pela IA
card-picture-of = { $at } de { $count }
card-picture-drawn-by = Desenhada por { $provider }. A IA leu a ficha e escreveu estas palavras; mude o que quiser e desenhe de novo.
card-picture-drawn-here = Desenhada por um programa deste computador. A IA leu a ficha e escreveu estas palavras; mude o que quiser e desenhe de novo.
card-picture-in-use = Em uso
card-picture-tile = { $came } · { $on }

## card-expressions (card/card-expressions.ts)

card-expressions-moods = { $count ->
    [one] { $count } expressão
    [many] { $count } expressões
   *[other] { $count } expressões
}
card-expressions-pack-moods = { " " }· { $moodCount }
card-expressions-search-packs = Buscar conjuntos
card-expressions-no-expression-packs-yet = Ainda não há expressões: imagens dos humores do personagem, que o chat mostra conforme cada resposta. Adicione um conjunto de arquivos: um arquivo zip (uma pasta compactada) ou as imagens de uma pasta, cada uma com o nome do humor dela em inglês (joy.png, anger.png). Os humores: admiration, amusement, anger, annoyance, approval, caring, confusion, curiosity, desire, disappointment, disapproval, disgust, embarrassment, excitement, fear, gratitude, grief, joy, love, nervousness, optimism, pride, realization, relief, remorse, sadness, surprise e neutral, mostrado quando um humor não tem imagem.

## card-figure (card/card-figure.ts)

card-figure-3d-figure-removed-from-2 = Figura 3D removida de { $mode }.
card-figure-remove-from = Remover { $name } de { $mode }
card-figure-search-figures = Pesquisar figuras
card-figure-no-3d-figures-yet = Ainda não há figuras 3D. Adicione uma de um arquivo: um modelo 3D de uma pessoa que pode se mover (um arquivo .vrm, como o VRoid Studio faz; também .glb ou .fbx).
card-figure-in = { " " }· em { $mode }
card-figure-by = { " " }· por { $maker }
card-figure-made-by = por { $maker }
card-figure-the-card = O personagem
card-figure-what = A figura com que o personagem aparece na janela do companheiro.

## card-modes (card/card-modes.ts)

card-modes-modes-of = Modos de { $label }: { $modeTag }
card-modes-only = Só { $one }
card-modes-adds-an-empty-for = Adiciona ao lado deste um { $label } em branco que só { $join } usa
card-modes-the-card-has-a = O personagem já tem um modo “{ $typed }”.
card-modes-rename-mode = Renomear modo

## modes (card/modes.ts)

modes-pictures = Imagens
modes-let-the-ai-write = Deixar a IA escrever ferramentas
modes-coding-tasks = Tarefas de programação
modes-group-chat-greeting = Saudação do chat em grupo
modes-automatic = { $mode } · automático
modes-group-chat-greeting-2 = Saudação do chat em grupo { $at }
modes-note = { $depth ->
    [one] Nota, { $depth } mensagem atrás
    [many] Nota, { $depth } mensagens atrás
   *[other] Nota, { $depth } mensagens atrás
}

## lorebooks (views/lorebooks.ts)

lorebooks-no-lorebooks-yet-make = Ainda não há lorebooks. Crie um ou importe um arquivo de lorebook (world info do SillyTavern, .json). Um chat leva um junto por Opções do chat › Adicionar um lorebook.
lorebooks-entries = { $count ->
    [one] { $count } entrada
    [many] { $count } entradas
   *[other] { $count } entradas
}
lorebooks-entries-named = { $count ->
    [one] { $count } entrada: { $names }
    [many] { $count } entradas: { $names }
   *[other] { $count } entradas: { $names }
}
lorebooks-no-entries = Ainda não há entradas
lorebooks-in = em { $title }
lorebooks-used-by = Usado por { $names }
lorebooks-in-chats = { $count ->
    [one] Em { $count } chat
    [many] Em { $count } chats
   *[other] Em { $count } chats
}
lorebooks-used-by-in-chats = Usado por { $names } · { $count ->
    [one] em { $count } chat
    [many] em { $count } chats
   *[other] em { $count } chats
}
lorebooks-not-used = Ainda não usado
prompts-default = Padrão
prompts-default-line = Os textos do próprio cartão na ordem de sempre · todo cartão sem prompt segue este
prompt-card-about = O que a IA recebe nos chats deste personagem, e em que ordem
prompt-open = Abrir “{ $name }”
prompts-entries-on = { $on } de { $count } entradas ligadas
prompts-used-by = { $count ->
    [0] nenhum cartão usa
    [one] usado por { $count } cartão
    [many] usado por { $count } cartões
   *[other] usado por { $count } cartões
}
prompts-delete-ask = Excluir “{ $name }”?
prompts-delete-ask-cards = Excluir “{ $name }”? { $count ->
    [one] O cartão dele segue o Padrão a partir daí.
    [many] Os { $count } cartões dele seguem o Padrão a partir daí.
   *[other] Os { $count } cartões dele seguem o Padrão a partir daí.
}
prompts-deleted = “{ $name }” excluído.
prompts-only-default = Importe presets do SillyTavern, um arquivo JSON cada, vários de uma vez, ou crie o seu.
prompts-couldnt-load = Não foi possível carregar seus prompts.
prompts-search = Buscar prompts
prompts-name-or-entry = Nome ou entrada
prompts-prefer-prompt = Preferir as instruções do cartão para a IA
prompts-prefer-instructions = Preferir as instruções finais do cartão
prompts-prefer-hint = Onde um cartão as tem, elas tomam o lugar das do prompt
prompts-came = { $count ->
    [one] { $count } entrada
    [many] { $count } entradas
   *[other] { $count } entradas
} · { $on } ligadas
prompts-renamed = Importado como “{ $name }”: “{ $taken }” já existia
prompts-refused-text-completion = Este é um preset de text completion; só presets de chat completion têm entradas.
prompts-refused-not-a-preset = Não é um preset do SillyTavern
prompts-refused-broken = Não foi possível ler o arquivo
prompt-entry = Entrada
prompt-entries-label = Entradas
prompt-entries = Entradas · { $on } de { $all } ligadas
prompt-entries-all = Entradas · { $all }
prompt-new-entry = Nova entrada
prompt-find-entry = Encontrar uma entrada
prompt-no-entry-found = Nenhuma entrada corresponde
prompt-head-entry = Entrada, na ordem em que a IA as lê
prompt-on = Ligada
prompt-off = Desligada
prompt-drag = Arraste para mover
prompt-default-meta = Todo cartão sem prompt
prompt-default-line = Default não pode ser alterado. Duplique-o para fazer o seu.
prompt-name = Nome do prompt
prompt-rename = Renomear
prompt-gone = Este prompt não existe mais.
prompt-entry-gone = Esta entrada foi excluída em outro lugar, então sua alteração não foi salva.
prompt-entry-name = Nome da entrada
prompt-entry-menu = Menu da entrada
prompt-delete-entry = Excluir entrada
prompt-main = Instruções para a IA
prompt-post-history = Instruções finais
prompt-special-about = Todo prompt a tem; pode ser esvaziada e desligada, não excluída.
prompt-role-system = Sistema
prompt-role-user = Você
prompt-role-assistant = IA
prompt-said-as = Dito como
prompt-where = Onde
prompt-in-place = No seu lugar
prompt-in-chat = No chat
prompt-where-hint = No seu lugar: onde está na lista. No chat: entre as mensagens do chat, tantas atrás quanto definido abaixo.
prompt-messages-back = Mensagens atrás
prompt-messages-back-hint = 0: após a mensagem mais recente. 4: quatro mensagens atrás.
prompt-text = Texto
prompt-empty = Vazia · aqui nada é dito à IA
prompt-empty-special = Vazia · aqui nada é dito à IA, a menos que o cartão tenha instruções próprias
prompt-card-may-replace = O cartão pode substituir isto
prompt-may-replace-main = As instruções próprias de um cartão para a IA tomam o lugar deste texto enquanto “Preferir as instruções do cartão para a IA” estiver ligado
prompt-may-replace-post = As instruções finais próprias de um cartão tomam o lugar deste texto enquanto “Preferir as instruções finais do cartão” estiver ligado
prompt-off-main = Desligado em todos os prompts: “Preferir as instruções do cartão para a IA” está desligado
prompt-off-post = Desligado em todos os prompts: “Preferir as instruções finais do cartão” está desligado
prompt-from-card = Do cartão
prompt-from-persona = Da sua persona
prompt-from-lorebooks = Dos lorebooks
prompt-from-chat = As mensagens do chat
prompt-slot-description = Descrição
prompt-slot-personality = Personalidade
prompt-slot-scenario = Cenário
prompt-slot-persona = Persona
prompt-slot-lorebook = Lorebooks
prompt-slot-examples = Exemplos de diálogo
prompt-slot-chat = Chat
prompt-slot-description-about = A descrição do cartão, como escrita na página dele.
prompt-slot-personality-about = A personalidade do cartão, como escrita na página dele.
prompt-slot-scenario-about = O cenário do cartão, como escrito na página dele.
prompt-slot-examples-about = Os exemplos de diálogo do cartão, como escritos na página dele.
prompt-slot-persona-about = A persona com que você conversa, como escrita na página dela.
prompt-slot-lorebook-about = As entradas dos lorebooks que as mensagens mais recentes ativam.
prompt-slot-chat-about = As mensagens do chat, a mais recente por último.
prompt-line-special = { $role } · o cartão pode substituir
prompt-line-in-place = { $role } · no seu lugar
prompt-line-back = { $role } · { $count ->
    [one] { $count } mensagem atrás
    [many] { $count } mensagens atrás
   *[other] { $count } mensagens atrás
}

## lorebook (views/lorebook.ts)

lorebook-entries-2 = Entradas · { $count }
lorebook-on-2 = { $label } ativo
lorebook-no-entries-yet = Ainda não há entradas.
lorebook-no-entry-found = Nenhuma entrada encontrada.

## entry (lorebook/entry.ts)

entry-no-keywords = Sem palavras-chave
entry-remove = Remover { $key }

## lore-own (card/lore-own.ts)

lore-own-a-separate-lorebook-to = Um lorebook separado, para usar em outro lugar. Este personagem mantém o próprio.
lore-own-one-lorebook-in-the = Um único lorebook na biblioteca, ainda usado por este personagem. As alterações valem em todo lugar onde ele é usado.

## lore-tools (lorebook/lore-tools.ts)

lore-tools-write-missing-keywords = Escrever as palavras-chave que faltam
lore-tools-writing-missing-keywords = Escrevendo as palavras-chave que faltam…
lore-tools-fix-grammar-in-every = Corrigir a gramática em todas as entradas
lore-tools-fixing-grammar-in-every = Corrigindo a gramática em todas as entradas…
lore-tools-translate-the-lorebook = Traduzir o lorebook…
lore-tools-translating-the-lorebook = Traduzindo o lorebook…
lore-tools-working = { $working } · { $many }
lore-tools-keywords-written = Palavras-chave escritas
lore-tools-grammar-fixed = Gramática corrigida
lore-tools-translated-into = Traduzido para { $given }

## lorebook-entry (lorebook/lorebook-entry.ts)

lorebook-entry-any-of-these = qualquer uma destas
lorebook-entry-all-of-these = todas estas
lorebook-entry-none-of-these = nenhuma destas
lorebook-entry-not-all-of-these = nem todas estas juntas
lorebook-entry-what-the-ai-is = o que a IA recebe quando a entrada é usada
lorebook-entry-with-the-character = Junto com o personagem
lorebook-entry-at-depth-in-the = Em uma profundidade do chat
lorebook-entry-entry-deleted = Entrada “{ $label }” excluída.
lorebook-entry-ai-change = Proposto pela IA · { $said }
lorebook-entry-about = entrada de lorebook
# O que uma importação diz de um arquivo que aceitou com um defeito (os códigos de ImportNote).
import-note-asset = arquivo
import-note-entries-not-a-list = não foi possível ler as entradas do lorebook; o lorebook ficou de fora
import-note-outlet-entries-off = entradas de lorebook para uma saída foram importadas desativadas ({ $count })
import-note-asset-only-linked = { $kind } "{ $name }": só há um link, não faz parte da ficha; o download não foi feito
import-note-asset-unreadable = { $kind } "{ $name }": não foi possível ler, por isso ficou de fora
import-note-unlisted-files = arquivos extras dentro da ficha ficaram de fora ({ $count })
import-note-first-character-kept = Só o primeiro personagem, “{ $name }”, foi mantido: o Cardwave guarda um personagem por ficha.
import-note-misplaced = { $kind } está na parte errada da ficha ({ $file })
import-note-dangling = { $owner } se refere a “{ $reference }”, que a ficha não tem
import-note-unknown-placeholder = { $owner } tem um marcador que o Cardwave não conhece: { $placeholder }
import-note-missing-asset = { $owner } cita o arquivo “{ $file }”, que a ficha não tem
