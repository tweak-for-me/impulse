## Shared

off = Off
on = On
decrease = Diminuir
increase = Aumentar
reveal = Mostrar senha
previous = Anterior
next = Próximo
close = Fechar
clear-filter = Limpar filtro
cancel = Cancelar
done = Concluído
stop-first = Pare o trainer primeiro.
# today = Today
# yesterday = Yesterday
# The same inside a sentence: read today, 14:02.
# lately-today = today, { $time }
# lately-yesterday = yesterday
# spent-hours = { $hours } h { $minutes } min
# spent-minutes = { $minutes } min
day ={ $day } de { $month ->
    [1] jan
    [2] fev
    [3] mar
    [4] abr
    [5] mai
    [6] jun
    [7] jul
    [8] ago
    [9] set
    [10] out
    [11] nov
   *[12] dez
} de { $year }
# A number's marks: between thousands, before decimals.
number-group = .
number-decimal = ,

## Tray: Windows menu words

tray-open = Abrir Impulse
tray-stop = Parar todos os trainers
tray-overlay = Overlay
tray-quit = Sair

## Failures: a kind's words fit after "It could not be loaded:"

failure-offline = sem conexão
failure-server = o servidor não enviou o arquivo: tente de novo mais tarde
failure-no-browser = o Microsoft Edge WebView2 Runtime não está instalado
failure-signed-out = sem login
failure-full = sem espaço livre
failure-not-found = não encontrado
failure-unsupported = ainda sem suporte
failure-setup-needed = falta uma configuração: veja Configurações, Fontes
failure-game-not-found = jogo não encontrado
failure-launch-failed = o launcher não conseguiu iniciar o jogo: o log tem os detalhes
failure-not-started = o jogo não iniciou a tempo: verifique o launcher dele e tente de novo
failure-not-running = o jogo não foi iniciado a tempo: inicie o jogo e tente de novo
failure-external-launch = este trainer só funciona com um jogo que você inicia: inicie o jogo e depois pressione Conectar
failure-game-exited = o jogo fechou antes de o trainer entrar
failure-refused = recusado
failure-elevated = o jogo está rodando como administrador: reinicie o Impulse como administrador
failure-protected = a proteção do jogo bloqueia trainers
failure-needs-64 = o trainer precisa da versão de 64 bits do jogo: inicie essa
failure-needs-32 = o trainer precisa da versão de 32 bits do jogo: inicie essa
failure-load-failed = não foi possível carregar o trainer no jogo: o log tem os detalhes
failure-trainer-failed = o trainer não iniciou no jogo: o log tem os detalhes
failure-restart = o jogo já está em execução: feche-o e depois inicie-o por aqui
failure-internal = algo deu errado: o log tem os detalhes
failure-place = { $why }: veja Configurações, Fontes

## Page

catalog-failed-tag = [ Sem catálogo ]
catalog-failed = Catálogo de jogos indisponível
catalog-failed-body = Não deu para baixar o catálogo: { $why }. O Impulse tenta de novo na próxima vez que iniciar.
trouble-network-blocked-title = O acesso do Impulse à internet está bloqueado
trouble-network-blocked = Um firewall ou antivírus está bloqueando o acesso (erro 10013 do Windows). Libere o Impulse.exe lá e reinicie o Impulse.
library-filter = filtrar
picker-filter = nome do jogo
picker-find-filter = jogo, configuração ou ação
page-search-everything = buscar tudo
page-search-key = Ctrl K
page-add-game = Adicionar jogo
page-get-on = Obter em { $store }
page-add-manually = Adicionar jogo manualmente...
# home-desktop = Desktop
# home-open = Open { $name }
# home-hold = Hold
# home-key-open = Enter
# home-key-back = Esc
# home-key-x = Ctrl Enter
# home-key-y = Shift Enter
page-admin = Executando como administrador: jogos abertos como administrador também conectam
page-overlay = Overlay
page-process = Processo
page-overlay-mode = Modo do overlay
page-hotkeys = Atalhos
page-inherited = { $value } · Padrão
page-star = Adicionar aos favoritos
page-unstar = Remover dos favoritos
page-hide = Ocultar da lista
page-unhide = Mostrar na lista
page-hidden = { $name } ocultado da lista
page-folder = Abrir a pasta do jogo
page-launcher = Abrir em { $launcher }
page-source = Opções do jogo
page-menu-game = Jogo
page-game-source = Origem do jogo
page-engines = Motores
page-tab-none = Nenhum
page-tab-mods = { $count ->
    [0] { $count } mods
    [one] { $count } mod
   *[other] { $count } mods
}
page-tables = Tabelas
page-tables-yours = Suas tabelas
# page-tables-named = { $count ->
#     [one] { $count } of your tables has its name. A table may not fit every game version.
#    *[other] { $count } of your tables have its name. A table may not fit every game version.
# }
# page-tables-with-name = With its name
# page-table-use = Use
# page-tables-choose = Choose from your tables…
# page-tables-all-yours = All your tables
# page-table-used = { $name } is this game's table now
# choose-title = Choose a table for { $game }
# choose-filter = filter by name, file or game
# choose-several = Ctrl or Shift picks several
# choose-add = { $count ->
#     [one] Add { $count } table
#    *[other] Add { $count } tables
# }
# choose-first = { $name } is used now, the other waits in the game's list
# choose-none = { $count ->
#     [one] Your table does not match { $query }
#    *[other] None of your { $count } tables matches { $query }
# }
# choose-none-hint = Names, files and games were searched, not what is inside a table
# choose-plugin = From a plugin
page-table-import = Importar tabela…
page-table-all = Todas as tabelas
page-table-settings = Configurações
page-table-remove = Remover deste jogo
page-table-none = Nenhuma tabela ainda
page-table-yours = Seu arquivo
page-table-removed = { $name } removido deste jogo
page-undo = Desfazer
page-table-mods = { $count ->
    [0] { $count } mods
    [one] { $count } mod
   *[other] { $count } mods
}
page-table-wait = { $count } em espera
page-as-settings = Como nas configurações
page-custom = Manual
page-live = Ativo
page-active = { $active ->
    [0] { $active }/{ $total } ativos
    [one] { $active }/{ $total } ativo
   *[other] { $active }/{ $total } ativos
}
page-idle = Off
page-log = Log
page-hotkeys-on = Atalhos on
page-hotkeys-off = Atalhos off
disclaimer-title = Antes de começar
disclaimer-lead = O Impulse é um app não oficial para sua conta { $sources }, não criado nem endossado por { $sources }.
disclaimer-does = O que o Impulse faz
disclaimer-does-sign-in = Faz login na sua conta.
disclaimer-does-ask = Busca seus jogos, trainers e mapas em { $sources }.
disclaimer-does-download = Baixa os componentes ausentes do Wand só quando você clicar em Baixar.
disclaimer-does-local = Mantém seu login e suas configurações neste PC.
disclaimer-not = O que o Impulse não faz
disclaimer-not-password = Não salva sua senha nem a envia para outro lugar além de { $sources }.
disclaimer-not-change = Não altera sua conta nem o app { $sources }.
disclaimer-not-analytics = Não coleta estatísticas de uso nem envia nada sobre você aos desenvolvedores.
disclaimer-ban-risk = Trainers e tabelas podem causar banimento em jogos online. Tabelas são para single-player. Use por sua conta e risco.
disclaimer-everyone = Para todos
disclaimer-account = Sua conta { $sources }
disclaimer-turn-off = Desativar
disclaimer-understand = Entendi
first-step-engines = Motores
first-step-agree = Concordar
first-step-setup = Configurar
engines-title = O que o Impulse deve rodar?
engines-body = Escolha um ou os dois. Você pode mudar isso depois em Configurações, Fontes. O que ficar desativado não é baixado nem exibido.
engines-needs = Precisa de
first-overlay = Mods, mapas e notificações direto no jogo, sem Alt+Tab. Ative ou desative depois em Configurações, Overlay.
first-overlay-needs = uma pequena DLL que o Impulse baixa e carrega nos seus jogos. O antivírus pode alertar sobre ela.
engines-both = Os dois: cada jogo alterna entre eles
first-setup-title = Configurar
first-continue = Continuar
first-back = Voltar
first-finish = Concluir
first-finish-without = Concluir sem isso
first-folder-pick = Escolher pasta...
first-folder-change = Escolher outra pasta...
first-sign-in = Entrar em { $sources }
first-signed-in = Conectado como { $name }
disclaimer-accept = Concordo
disclaimer-exit = Sair
signed-out-title = Falha no login
signed-out-body = O Impulse não conseguiu fazer login em { $sources }. Confira se o app está instalado, se a conta está conectada neste PC e se há conexão com a internet. Depois, tente de novo. Sem login, os trainers não carregam.
signed-out-no-browser = O Impulse acessa { $sources } pelo Microsoft Edge WebView2 Runtime, que não está instalado neste PC. Instale-o e tente de novo. Os trainers não carregam enquanto isso não funcionar.
signed-out-get-browser = Obter WebView2
signed-out-retry = Tentar de novo
signed-out-why = Motivo: { $why }
signed-out-trying = Entrando…
signed-out-close = Fechar
signed-out-form-title = Entrar
signed-out-unofficial = Login não oficial
signed-out-form-body = O Impulse não é feito por { $sources }. Sua senha vai só para { $sources } e não fica salva.
signed-out-login = E-mail ou nome de usuário
signed-out-password = Senha
signed-out-sign-in = Entrar
signed-out-confirm = Confirme que você é humano na janela menor
signed-out-no-account = Não tem uma conta?
signed-out-sign-up = Criar uma
signed-out-reset = Esqueceu a senha?
signed-out-adopt = Usar o login do { $sources } neste PC
signed-out-or-off = Ou desative em Configurações
setup-title = Componentes
setup-title-missing = Faltando
setup-body = O Impulse precisa deles para fazer login e rodar os trainers.
setup-missing = Não está neste PC
setup-download = Baixar
setup-update = Atualizar para { $version }
setup-cancel = Cancelar
setup-retry = Tentar de novo
setup-why = Motivo: { $why }
setup-installing = Instalando…
setup-progress = { $done } de { $total } MB
setup-progress-open = { $done } MB
setup-checking = Verificando…
setup-version = Versão
setup-here = Neste PC
page-minimize = Minimizar
page-maximize = Maximizar
page-restore = Restaurar

## Library

library-favorites = Favoritos
library-games = Jogos
library-hidden = Ocultos
library-show-hidden = Mostrar jogos ocultos
library-no-match = Sem resultados
library-filtered = { $shown } de { $total }
library-no-trainers = Ocultos pelo filtro de trainer
library-show-all = Incluir todos os jogos
library-add = Jogo
library-add-game = Adicionar um jogo
library-resize = Redimensionar a lista de jogos
library-live = Ativo
library-waiting = Aguardando
library-outdated = Pode não funcionar
library-no-trainer = Sem trainer
library-engine-count = { $engine } { $count }
library-menu = Opções da lista
library-actions = Ações do jogo
library-sort = Ordenar
library-sort-played = Jogado por último
library-played-on = Jogado por último em { $date }
library-sort-most = Mais jogados
library-sort-name = Nome A-Z
library-sort-name-back = Nome Z-A
library-trainer-only = Só jogos com trainer
library-scanning-tag = [ Buscando ]
library-scanning = Buscando jogos instalados
library-scanning-body = Conferindo o catálogo e as instalações dos launchers.
library-empty-tag = [ Sem jogos ]
library-empty = Nenhum jogo instalado detectado
library-empty-body = O Impulse procura jogos que tenham trainer nas instalações da Steam, Epic, GOG, Ubisoft, Xbox, Rockstar, EA e Amazon Games.
library-source-own = .exe próprio
library-source-show = Mostrar na pasta
library-source-add = Adicionar .exe
library-source-change = Trocar .exe
library-source-remove = Remover .exe
library-source-trainer = Trocar trainer...
library-source-own-trainer = Trainer próprio
library-source-import = Importar { $name }...
library-import-pick = Escolher arquivo
library-imported = { $name } agora é o trainer deste jogo
library-held = Em uso por um jogo em execução
import-title = Importando { $name }
import-replace-title = Substituir { $name }?
import-done = { $name } importado
import-unlinked = { $name } importado, não definido como trainer deste jogo
import-failed = Não importado
import-replace-failed = O novo arquivo não foi usado
import-copied = { $done } de { $total }
import-holds = O que contém
import-wait-hint = ajustáveis depois que o script for ativado
import-hotkeys = { $count ->
    [one] 1 atalho do arquivo
   *[other] { $count } atalhos do arquivo
}
import-hotkeys-hint = redefina como os de qualquer trainer
# outdated, English now: Single-player only: tables write into the game's memory.
import-single = Só single-player: grava na memória do jogo.
# import-many-done = { $count ->
#     [one] { $done } of { $count } file imported
#    *[other] { $done } of { $count } files imported
# }
# import-many-title = Import tables
# import-many-code = { $mods }. Its code is off until you trust it
# import-many-into = Into the group
# import-many-here = Already in your tables, left where it is
# import-many-joined = They are in { $game }'s list now.
# import-many-more = Choose more files
# import-many-close = Done
import-checked = { $file } foi verificado.
import-mods = Mods
import-added = { $count ->
    [0] 0 adicionados
    [one] 1 adicionado
   *[other] { $count } adicionados
}
import-removed = { $count ->
    [0] 0 removidos
    [one] 1 removido
   *[other] { $count } removidos
}
import-kept = { $count ->
    [0] 0 mantidos
    [one] 1 mantido
   *[other] { $count } mantidos
}
import-yours = Seus dados
import-yours-kept = Atalhos, fixados e coleções dos mods mantidos continuam salvos
import-serves = { $count ->
    [one] Atende a 1 jogo
   *[other] Atende a { $count } jogos
}
import-replace = Substituir
import-replaced = { $name } substituído
import-stays = { $name } continua como estava.
import-another = Escolher outro arquivo
import-more = { $names } e mais { $count }
sources-tables-empty = Nenhuma tabela ainda
# outdated, English now: Import .CT files, several at once if you like, or drop them here. A table can be used for any of your games.
sources-tables-empty-hint = Importe uma pela aba Cheat Engine de um jogo, ou solte um arquivo .CT na janela.
# group-new = New group
# group-new-option = New group…
# group-import-into = Import into { $group }
# group-your-games = Your games
# group-none = No group
# group-new-takes = { $count ->
#     [one] { $count } table goes in
#    *[other] { $count } tables go in
# }
# group-new-named = A group named “{ $name }”
# group-new-no-game = For no game
# group-new-hint = Enter makes it, Esc drops it
# group-import = Import into it…
# group-rename = Rename
# group-game = Its game
# group-ungroup = Ungroup
# group-stays = Tables stay
# group-joins = They join the game's list too
# group-drop = { $count ->
#     [one] Drop to import { $count } file here
#    *[other] Drop to import { $count } files here
# }
# group-empty = Drop tables here
# your-tables-filter = filter
# your-tables-col-name = Table
# your-tables-col-mods = Mods
# your-tables-col-code = Code
# your-tables-col-used = Used by
# your-tables-col-imported = Imported
# your-tables-in-use = In use
# your-tables-running = Running
# your-tables-use-it = Use it
# your-tables-no-game = No game
# your-tables-games = { $count ->
#     [one] { $count } game
#    *[other] { $count } games
# }
# your-tables-use-for = Use for a game…
# your-tables-move = Move to group
# your-tables-rename = Rename
# your-tables-selected = { $count ->
#     [one] { $count } selected
#    *[other] { $count } selected
# }
# your-tables-delete-many = { $count ->
#     [one] Delete { $count } table?
#    *[other] Delete { $count } tables?
# }
# your-tables-delete-many-goes = Their pins, hotkeys and collections go with them. The files on your disk stay.
# your-tables-shared = Games that share a table share its pins, hotkeys and collections.
sources-table-serves = atende a { $games }
sources-table-serves-none = não atende a nenhum jogo no momento
sources-table-replace = Substituir por um arquivo mais novo
sources-table-show = Mostrar arquivo
sources-table-delete = Excluir
sources-table-delete-title = Excluir { $name }?
sources-table-delete-serves = { $count ->
    [one] Ela atende a { $games }.
   *[other] Ela atende a { $count } jogos: { $games }.
}
sources-table-delete-serves-none = Ela não atende a nenhum jogo no momento.
sources-table-delete-goes = Os fixados, atalhos e coleções dela vão junto. O arquivo no seu disco continua lá.
sources-table-not-deleted = Não excluída: { $why }
# outdated, English now: Trusted
sources-table-code-trusted = Código confiável
# outdated, English now: Off
sources-table-code-off = Código desativado
# sources-table-code-none = None
sources-table-code-trust = Confiar no código
sources-table-code-keep-off = Manter código desativado
sources-table-code-failed = Não alterado: { $why }
code-title = Esta tabela executa código próprio
code-cheats = Registros que o executam
code-more = e mais { $count }
code-hint = Perguntado uma vez por tabela. Se ficarem desativados, aparecem como sem suporte. Mude isso em Configurações, Fontes.
code-keep-off = Manter desativados
code-trust = Confiar nesta tabela
library-source-version = Versão
library-version-current-latest = Mais recente
library-version-newest = { $date } (mais recente)
library-version-undated = Sem data
library-version-loading = Carregando...
library-version-none = Nenhuma versão listada
library-version-reset = Saiu um trainer mais novo: a versão escolhida foi redefinida

## Picker

picker-title = Adicionar jogo
picker-owned = Encontramos mais de um jogo. Qual deles é o certo?
picker-unowned = Sem resultados no catálogo. Busque pelo nome.
picker-in-library = { $store }  Na biblioteca
picker-prompt = Selecione o .exe do jogo
picker-trainer-title = Escolher um trainer
picker-trainer = Primeiro as outras lojas, depois por nome: um trainer de outra versão pode não servir
picker-in-use = Em uso
picker-find-title = Buscar
picker-find = Jogos, configurações e ações · ↑ ↓ para escolher, Enter para abrir
picker-switch = Mudar para { $engine }
picker-recent = Recentes
picker-none = Nada encontrado
add-program = Programa
add-trainer = Trainer
add-change = Alterar
add-yes = Adicionar
add-named-catalog = Chamado { $name }, do catálogo
add-named-folder = Chamado { $name }, da pasta
add-match-name = { $engine }: { $name }
add-match = correspondência do catálogo
add-no-trainer = ainda sem trainer
add-in-library = na sua biblioteca
add-find = Procurar no catálogo...
add-find-hint = nada correspondeu: escolha pelo nome
add-import-hint = um arquivo { $files } que você baixou
add-none = Nenhum por enquanto
add-none-hint = adicione um depois na página do jogo

## Drop

drop-import = Solte para importar
drop-import-for = { $kind } para { $game }
drop-open = Abra um jogo primeiro
drop-busy = Pare o trainer primeiro
drop-open-for = Depois solte { $kind } aqui
drop-add = Solte para adicionar um jogo
drop-refused = Solte um arquivo: { $types }

## Cheats

cheats-failed-tag = [ Sem dados ]
cheats-failed = Lista de mods não baixada
cheats-failed-body = Não foi possível baixar: { $why }. O Impulse tenta de novo ao abrir o jogo.
cheats-filter = Buscar mods, caminhos ou atalhos
cheats-all = Todos
cheats-layout = Exibição
cheats-auto = Auto
cheats-list = Lista
cheats-grid = Grade
cheats-collection = Coleção
cheats-toggle = Liga/desliga
cheats-reveal = Mostrar na lista
cheats-match = { $name } { $count }
cheats-state = Valor / estado
cheats-filter-key = Ctrl F
cheats-pinned = Fixados
cheats-kept = Depois do primeiro download, a lista fica salva neste PC.
cheats-notes = Leia antes de jogar
cheats-no-trainer-tag = [ Sem trainer ]
cheats-no-trainer = Ainda sem trainer para { $game }
cheats-no-trainer-body = Este jogo ainda não tem trainer. Quando sair um, o Impulse avisa na biblioteca.
cheats-unread = Sem trainer para esta cópia de { $game }
cheats-unread-body = Existe um trainer, mas { $file } não está na pasta do jogo ou não pode ser lido. Verifique os arquivos do jogo no launcher.
cheats-unread-linux = O trainer precisa da versão para Windows, mas { $file } não está na pasta do jogo ou não pode ser lido. Se você tem a versão nativa para Linux, abra Propriedades > Compatibilidade do jogo na Steam, force o Impulse ou outra ferramenta Proton e deixe a Steam baixar o jogo de novo. Se já usa o Proton, verifique os arquivos do jogo.
cheats-other-store = Ainda não há um para esta loja, mas a versão de { $store } tem. As versões podem variar entre lojas, então pode não servir na sua.
cheats-use-trainer = Usar o trainer de { $store }
cheats-other-trainer = Outro trainer...
cheats-not-installed = Não instalado · adicione o jogo para usar os mods
cheats-loading-tag = [ Carregando ]
cheats-loading = Carregando a lista de mods
# Optional selector: $count
cheats-shown = { $count ->
    [0] { $shown } mods
    [one] { $shown } mod
   *[other] { $shown } mods
}
cheats-filtered = { $shown } de { $total } mods
cheats-hidden = Opções da lista · { $count ->
    [one] 1 oculta
   *[other] { $count } ocultas
}
cheats-clashes = { $count ->
    [one] Opções da lista · 1 conflito de atalho
   *[other] Opções da lista · { $count } conflitos de atalho
}
cheats-all-hidden = Todas as categorias estão ocultas
cheats-no-visible-match = Nenhum resultado nas categorias visíveis
cheats-no-match = Nenhum mod encontrado
cheats-no-pinned = Nenhum mod fixado encontrado
cheats-no-active = Nenhum mod ativo encontrado
cheats-no-saved = Nenhum mod salvo encontrado
cheats-retired = Trainer descontinuado
cheats-retired-body = Não recebe mais atualizações e pode funcionar só em versões antigas do jogo.
cheats-refused = { $count ->
    [one] 1 mod não foi aplicado: o trainer pode não servir para esta versão do jogo
   *[other] { $count } mods não foram aplicados: o trainer pode não servir para esta versão do jogo
}
cheats-refused-body = Eles ficam marcados abaixo durante esta sessão.
cheats-refused-show = Mostrar
cheats-refused-all = Mostrar todos
cheats-set = Usar
cheats-add = Adicionar
cheats-apply = Aplicar
cheats-choose = Escolher…
cheats-set-done = OK
cheats-send = Enviar
cheats-actions = Ações
cheats-sent = Enviado
cheats-game = Jogo
cheats-game-tip = No jogo: { $value }
cheats-sent-tip = Enviado: { $value }
cheats-value = valor
cheats-text = texto
cheats-bytes = bytes hex
cheats-not-applied = Não aplicado
cheats-execute = Ativar
cheats-execute-done = Feito
cheats-save = Salvar
# Optional selector: $count
cheats-saved = { $count ->
    [one] { $saved } salvo
   *[other] { $saved } salvos
}
cheats-save-tip = Os mods ativos no fim da sessão são reativados na próxima.
cheats-unsaved = O trainer não permite manter este mod com Salvar.
cheats-never-save = Nunca salvar
cheats-never-saved = Você definiu que Salvar deve ignorar este mod.
cheats-unsave = Remover dos salvos
cheats-reset = Resetar
cheats-reset-all = Resetar tudo
cheats-clear-saved = Limpar salvos
cheats-menu = Opções da lista
cheats-menu-categories = Categorias
cheats-menu-keyboard = Teclado
cheats-menu-numpad = Mover teclas do numpad para Alt + números
cheats-numpad-moved = { $count ->
    [one] { $count } tecla movida do numpad
   *[other] { $count } teclas movidas do numpad
}
cheats-menu-reset-hotkeys = Redefinir atalhos
cheats-menu-reset-filters = Mostrar todas as categorias
cheats-reset-hotkeys-ask = Todas as teclas que você definiu para { $name } voltam para o padrão do trainer.
cheats-menu-unset-hotkeys = Remover todos os atalhos
cheats-unset-hotkeys-ask = Nenhuma tecla de { $name } fica vinculada, nem as do próprio trainer.
cheats-collection-empty = Vazia: clique com o botão direito em um mod para adicioná-lo ou pressione Editar
cheats-edit = Editar
cheats-delete = Excluir
cheats-name-field = nome
cheats-cancel = Cancelar
cheats-name = Nome
cheats-icon = Ícone
cheats-color = Cor
cheats-look = Cor e ícone
cheats-create = Criar
cheats-collect-live = { $count ->
    [one] Adicionar o mod ativo
   *[other] Adicionar os { $count } mods ativos
}
cheats-collection-with = { $count ->
    [0] Com { $count } mods
    [one] Com { $count } mod
   *[other] Com { $count } mods
}
cheats-edited = { $count ->
    [0] { $count } mods · sem alterar o jogo
    [one] { $count } mod · sem alterar o jogo
   *[other] { $count } mods · sem alterar o jogo
}
cheats-take = Pegar do jogo
cheats-take-tip = Os mods ativos agora, com seus valores
cheats-done = Concluir
cheats-only-shown = só exibido
cheats-activate = Ativar
cheats-turn-off = Desativar
cheats-start-first = Inicie o jogo primeiro
cheats-delete-collection = Excluir coleção
cheats-delete-collection-ask = Excluir { $name }? Os mods dela continuam como estão.
cheats-collections = Coleções
cheats-several = { $name } ({ $count })
cheats-leave = Remover de { $name }
cheats-new-collection = Nova coleção
cheats-new-collection-of = Nova coleção…
cheats-pin = Fixar
cheats-unpin = Desafixar
cheats-waits = Ative { $name } primeiro
cheats-unsupported = Sem suporte
cheats-on = { $count ->
    [one] { $count } ativo
   *[other] { $count } ativos
}
cheats-unsupported-fold = { $count } sem suporte: { $kinds }
cheats-unsupported-count = { $count } sem suporte
cheats-table-title = Nenhuma tabela para { $game }
cheats-table-drop = ou solte um arquivo na janela
cheats-table-imported = importada em { $day }
cheats-table-work = { $count ->
    [one] { $count } funciona
   *[other] { $count } funcionam
}
cheats-table-wait = { $count ->
    [one] { $count } aguarda um script
   *[other] { $count } aguardam um script
}

## Hotkeys

hotkeys-press-keys = Tecle
hotkeys-off = Off
hotkeys-in-game = No jogo
hotkeys-global = Global
hotkeys-enabled = Atalhos
hotkeys-enabled-hint = ativa os atalhos do trainer durante a sessão
hotkeys-works-in = Onde usar
hotkeys-works-in-hint = no jogo: só quando o jogo está em primeiro plano
hotkeys-bind-hint = Esc cancela · Bksp padrão · Del remove
hotkeys-bind-hint-required = Esc cancela · Bksp padrão
hotkeys-clash-tip = Também aciona: { $names } · Clique direito para corrigir
hotkeys-also-fires = Também aciona: { $names }
hotkeys-conflict = Atalhos: conflito
hotkeys-special = Atalhos: bloquear ou segurar ativo
hotkeys-conflict-special = Atalhos: conflito · bloquear ou segurar ativo
hotkeys-menu = Atalho
hotkeys-change = Mudar teclas
hotkeys-unset = Remover
hotkeys-default = Padrão: { $keys }
hotkeys-none = nenhum
hotkeys-unset-other = Remover de { $name }
hotkeys-block = Não repassar ao jogo
hotkeys-blocked-tip = O jogo não recebe esta tecla
hotkeys-hold = Só enquanto segurar
hotkeys-held-tip = Ativo só enquanto segurar
hotkeys-blocked-held-tip = Ativo só enquanto segurar · O jogo não recebe esta tecla
hotkeys-app = Atalhos do app
hotkeys-app-hint = teclas do overlay e do mapa
hotkeys-group-pins = Marcadores no mapa
hotkeys-pin-here-hint = cria um marcador onde você está
hotkeys-pin-shot-hint = cria um marcador onde você está, com captura de tela
hotkeys-pin-there-hint = mostra onde o marcador vai ficar, até pressionar de novo
# outdated, English now: puts the pin where the ring is
hotkeys-pin-put-hint = coloca o marcador onde está o anel. O jogo não recebe esta tecla
hotkeys-reset-app = Redefinir atalhos do app
hotkeys-reset-app-ask = Todos os atalhos do app voltam para o padrão.
hotkeys-unset-app = Remover atalhos do app
hotkeys-unset-app-ask = Nenhum atalho do app fica vinculado, exceto o do overlay.
hotkeys-button = Atalhos
hotkeys-set-to = Definir como { $value }
hotkeys-toggle-values = Alternar { $first } ↔ { $second }
hotkeys-second-value = Segundo valor
hotkeys-add-value = Adicionar tecla de valor
hotkeys-remove = Remover
hotkeys-bind-hint-value = Esc cancela · Del remove

## Trainer

trainer-none = Sem trainer
trainer-mods = { $count ->
    [0] { $count } mods
    [one] { $count } mod
   *[other] { $count } mods
}
trainer-from = Trainer de { $store }
trainer-from-tip = Feito para a versão de { $store }. As versões variam entre lojas, então pode não servir na sua.
trainer-version = v{ $version }
trainer-version-unknown = Versão desconhecida
trainer-not-installed = Não instalado
trainer-outdated = Trainer talvez desatualizado
trainer-outdated-body = Ele não corresponde à versão do seu jogo, mas ainda pode funcionar. As atualizações do trainer vêm de { $provider }, e o Impulse as baixa sozinho.
trainer-sessions = { $count ->
    [one] { $count } sessão
   *[other] { $count } sessões
}
trainer-played-min = { $count } min de jogo
# Optional selector: $count
trainer-played-hours = { $hours } h de jogo

## Run

run-conflict-title = Usar os dois trainers?
run-conflict-body = Mods que mudam a mesma coisa podem entrar em conflito. Ative só uma versão de cada mod.
run-incompatible = Estes motores não podem rodar juntos.
run-first-only = Inicie este trainer primeiro. Ele precisa abrir o jogo.
run-needs-launch = Este trainer precisa iniciar o jogo por conta própria. Isso não funciona no Linux.
run-switching = um motor está ligando ou desligando, tente de novo em instantes
run-preparing = Preparando o trainer
run-launching = Iniciando o jogo
run-waiting = Aguardando o jogo
run-waiting-for = Aguardando { $exe }
run-process-choose = Escolher processo
run-process-auto = Auto
run-process-running = Em execução
run-process-none = Nenhum programa com janela
run-attaching = Carregando o trainer
run-stopping = Parando o trainer
run-stop = Parar
run-launch = Jogar + trainer
run-play = Jogar
run-play-alone = Iniciar sem mods
run-attach = Conectar
run-start-game = Iniciar jogo
run-start-first = Inicie o jogo e depois pressione Conectar
run-quit-first = Saia do Impulse, inicie o jogo e depois abra o Impulse com ele rodando
run-running = { $exe } está em execução
run-enter = Enter
run-session = Sessão
run-last-session = Última sessão
run-active = Ativos
run-hotkeys = Atalhos
run-idle = Trainer parado · inicie o jogo para usar os mods
run-unconfirmed-title = Jogo atualizado
run-unconfirmed-body = O trainer ainda não é compatível com esta versão do jogo. Alguns mods podem não funcionar até sair uma atualização do trainer. Jogar mesmo assim?
run-unconfirmed-skip = Sempre jogar
run-ask-cancel = Cancelar
run-unconfirmed-play = Jogar mesmo assim
run-unconfirmed-ask = Avisar quando o jogo atualizar
run-unconfirmed-ask-hint = perguntar antes de jogar quando a versão do jogo for mais nova que a suportada pelo trainer
run-elevate-title = O jogo roda como administrador
run-elevate-body = O Impulse também precisa rodar como administrador para se conectar a ele, incluindo os atalhos e o overlay.
run-elevate-restart = Reiniciar como administrador
run-restart-title = Feche o jogo primeiro
run-restart-body = Este trainer só funciona quando o Impulse inicia o jogo. Feche o jogo e inicie-o por aqui.
run-risk-title = Este jogo tem anti-cheat
run-risk-body = Os arquivos dele estão na pasta do jogo. O Impulse lê a memória e o overlay pode desenhar dentro do jogo: um anti-cheat pode banir sua conta por isso. Jogue só offline. Continuar por sua conta e risco?
run-rival-wait = Aguardando { $app } fechar
run-rival-close = Fechar { $app }
run-rival-elevated = { $app } está rodando como administrador: feche-o você mesmo e inicie de novo
run-unstopped = Os mods podem continuar ativos até o jogo reiniciar
run-ended = A sessão parou: { $why }

## Map

teleport-failed = Falha no teleporte: { $why }
map-failed-tag = [ Sem mapa ]
map-failed = Mapa indisponível
map-failed-body = Não foi possível carregar: { $why }.
map-title = Mapa
map-none = Sem mapa interativo para este jogo
map-link = Vincular mapa
map-unlink = Desvincular mapa
map-own-name = Mapa { $number }
map-own-add = Adicionar mapa próprio
map-own-about = Uma grade vazia para seus marcadores. Começa onde você estiver no jogo.
map-own-create = Adicionar mapa
map-own-edit = Clique com o botão direito para renomear ou excluir
map-own-rename = Nome do mapa
map-own-save = Salvar
map-own-delete = Excluir mapa…
map-own-delete-title = Excluir mapa
map-own-delete-ask = Excluir { $name } e todos os marcadores dele?
map-own-waits = O mapa começa onde você está: entre no jogo com o Impulse aberto
map-tie = Me mostrar neste mapa
map-tie-start = Inicie o jogo
map-tie-look = Entre no jogo e olhe ao redor uma vez
map-tie-put = Me arraste até onde você está
map-tie-told = Não ficou exato? Arraste o número. Depois se afaste
map-tie-walk = Afaste-se daí
map-tie-walked = { $n } de { $far } m
map-tie-next = Longe o bastante. Me arraste até onde você está agora
map-tie-check = Este é você. Fora do lugar? Arraste o marcador
map-tie-loose = Um ponto está fora. Arraste o número dele até onde você estava
map-tie-mend = Corrigir minha posição
map-untie = Parar de me mostrar neste mapa
map-here = Estou aqui
map-here-hint = Você está neste marcador: com alguns pontos assim, o mapa mostra sua posição
map-link-title = Vincular mapa
map-link-caption = Qual destes mapas é do seu jogo?
map-link-empty = Nenhum mapa encontrado com esse nome.
map-refresh = Atualizar
map-tour = Tour do mapa
map-data = Dados
map-download-media = Baixar mídia dos marcadores…
map-download-title = Mídia dos marcadores
map-download-region = Baixar esta região…
map-download-whole = Mapa inteiro
map-download-pictures = Prévias e originais
map-download-videos = Vídeos
map-download-cached = Em cache
map-download-missing = Indisponíveis: { $count }
map-download-budget = Disponível
map-download-estimate = Tamanho est.
map-download-unknown = Desconhecido
map-download-rate = Velocidade
map-download-eta = Tempo restante
map-download-parallel = Downloads simultâneos
map-download-volume = { $size } / ~{ $total }
map-download-speed = { $size }/s
map-download-seconds = ~{ $n } s
map-download-minutes = ~{ $n } min
map-download-hours = ~{ $n } h
map-download-empty = Nenhuma mídia de marcadores para baixar
map-download-progress = Arquivos: { $done } / { $total }
map-download-percent = { $percent }%
map-download-failed = Falha ao baixar: { $count }
map-download-full = Limite de download atingido. Confira o espaço do cache antes de retomar.
map-download-hint = Mantenha o mapa aberto. Você pode retomar depois.
map-import-from = Importar de { $source }
map-loading-tag = [ Carregando ]
map-loading = Carregando o mapa
map-loading-body = Os marcadores e as imagens do mapa ficam salvos neste PC depois do primeiro carregamento.
map-search = buscar local, grupo ou palavra
map-search-in = buscar aqui
map-search-key = Ctrl F
map-search-clear = Limpar busca
map-unfinished = O mapa ainda está em construção. Alguns marcadores podem mudar de lugar ou ainda não aparecer.
map-view = Ver
map-view-everything = Tudo
map-view-nothing = Nada
map-view-custom = Personalizado
map-view-count = { $view } ({ $count })
map-my-views = Minhas visualizações
map-view-save-current = Salvar atual como visualização…
map-view-rename = Renomear
map-view-delete = Excluir
map-view-changed = Você alterou esta visualização
map-view-reset = Redefinir
map-view-update = Atualizar
map-view-save-new = Salvar como nova…
map-view-show-only = Mostrar só este
map-view-show-all = Mostrar tudo
map-view-save = Salvar visualização
map-view-rename-title = Renomear visualização
map-view-name = Nome
map-view-cancel = Cancelar
map-view-keeps = O que ela guarda
map-view-groups = Grupos no mapa
map-view-found = Filtro de achados
map-view-all = Todos
map-view-none = Nenhum
map-view-some = { $names } ({ $shown } de { $all })
map-view-kept = Salva por mapa, neste PC.
map-found = Achado
map-found-count = Achados
map-found-in = Achados · { $group }
map-found-percent = · { $percent }%
map-mark-found = Marcar como achado
map-mark-all-found = Marcar todos como achados
map-clear-found = Limpar achados
map-bulk-mark = Marcar tudo em { $name } como achado?
map-bulk-clear = Limpar os achados de { $name }?
map-results-groups = Grupos
map-results-list = Locais
map-manage-groups = Mostrar grupos ocultos e vazios
map-results-only = Mostrar só grupos com resultados
map-unfound = Pendentes
map-back = Voltar a todos os grupos
map-on-map = No mapa
map-teleport = Teleportar
map-teleportable-only = Só teleportáveis
map-teleport-here = Teleportar aqui
map-autofind = Marcar achados automaticamente
map-autofind-help = Conta a altura também. Em marcador sem altura conhecida, fique 2 s. Seus marcadores ficam por sua conta
map-autofind-within = Distância
map-teleport-height = Altura do teleporte
map-teleport-height-hint = Somada à altura do teleporte até os marcadores e pontos do mapa, em unidades do jogo
map-pin-here = Marcar aqui
map-pin-shot = Marcar aqui com foto
map-pin-there = Marcar onde você olha
map-pin-put = Colocar marcador ali
map-confirm-teleport = Confirmar teleporte
map-delete-pin = Excluir marcador
map-delete-pin-hint = Remove de Meus marcadores
map-confirm-delete = Confirmar exclusão
map-confirm-delete-hint = Pressione de novo para excluir de vez
map-add-pin = Adicionar meu marcador aqui
map-my-pin = Meu marcador
map-my-pins = Meus marcadores
# Optional selector: $count
map-pin-name = Meu marcador { $number }
map-name-field = nome deste marcador
map-note-field = anotação
map-no-pins = Clique com o botão direito no mapa para adicionar um.
map-group = Grupo
map-group-none = Sem grupo
map-group-pick = Escolher um grupo
map-group-search = Buscar um grupo
map-built-in = Integrados
map-my-map = Meu mapa
map-mine = Meu
map-group-new-in = Novo grupo em { $category }…
map-category-new = Nova categoria…
map-group-new = Novo grupo
map-group-name = Nome
map-group-category = Categoria
map-category-name = Nome da nova categoria
map-group-color = Cor
map-group-color-follows = Da categoria
map-group-cancel = Cancelar
map-group-save = Salvar grupo
map-icon = Ícone
map-icon-pick = Escolher um ícone
map-icon-search = Buscar um ícone
map-icon-default = Padrão
map-icon-upload = Enviar…
map-my-icons = Meus ícones
map-my-icon = Meu ícone
map-regions = Regiões
map-layer-regions = Regiões
# Optional selector: $count
map-places = { $count ->
    [0] { $places } locais
    [one] { $places } local
   *[other] { $places } locais
}
map-no-matches = Nada encontrado. Tente o nome de um grupo ou um termo mais curto.
map-empty-view = Nenhum local nesta visualização.
map-show-more = Mostrar mais { $count }
map-nearby = Próximos
map-copy = Copiar
map-copied = Copiado
map-hide-group = Ocultar o grupo { $group } no mapa
map-hide-group-hint = Use o olho em Grupos para mostrar grupos ocultos
map-this-pin = Este marcador
map-pin-hide = Ocultar este marcador
map-pin-hide-hint = Sai do mapa e das contagens
map-pin-unhide = Mostrar este marcador
map-pin-unhide-hint = Volta ao mapa e às contagens
map-pin-copy = Criar minha cópia
map-pin-copy-hint = Oculta o original e coloca sua cópia no grupo
map-add-media = Adicionar mídia
map-media-remove = Remover
map-hidden-pins = Marcadores ocultos
map-pin-drag = Alt + arrastar move
map-video = Vídeo
map-video-no-av1 = O Windows precisa de uma extensão gratuita para reproduzir vídeo AV1
map-video-get-av1 = Obter AV1 Video Extension
map-photo = Foto
map-layer-labels = Nomes no mapa
map-layer-clusters = Agrupar marcadores
map-layer-mini-clusters = Também no minimapa
map-layer-rises = Alturas próximas
map-axis-x = X
map-axis-y = Y
map-axis-z = Z
map-open = Abrir mapa
map-sidebar = Mostrar/ocultar barra lateral
map-media = Mídia
map-follow = Seguir jogador
map-zoom-in = Aproximar
map-zoom-out = Afastar
map-layers = Camadas
map-style = Estilo do mapa
map-show-on-map = Mostrar no mapa
map-player = Jogador
map-player-accent = Destaque do tema
map-player-size = Tamanho
map-player-small = Pequeno
map-player-medium = Médio
map-player-large = Grande
map-player-shape = Formato
map-player-crosshair = Mira
map-player-arrow = Seta
map-player-dot = Ponto
map-player-cone = Cone de direção
map-player-cone-off = Off
map-player-cone-short = Curto
map-player-cone-long = Longo
map-more = Mais
map-keys-game = Com o jogo em primeiro plano
map-pin-off = Inicie o jogo para marcar onde você está
map-follow-off = Inicie o jogo para seguir
map-teleport-off = Inicie o jogo para teleportar
map-teleport-no-height = O trainer ainda não informou sua altitude
map-this-spot = Este ponto
map-pin-name-new = Meu marcador { $number }
map-teleported = Teleportado
map-pin-deleted = Marcador excluído
map-imported = Importado
map-import-counts = Achados: { $found } · novos marcadores: { $added } · atualizados: { $updated }
map-import-failed = Não importado: { $why }
map-pack-export = Exportar pacote…
map-pack-import = Importar pacote…
map-pack-export-title = Exportar pacote
map-pack-import-title = Importar pacote
map-pack-name = Nome
map-pack-author = Autor
map-pack-description = Descrição
map-pack-holds = O que contém
map-pack-counts = Marcadores: { $pins } · grupos: { $groups } · categorias: { $categories } · ocultos: { $hidden }
map-pack-size = Tamanho aproximado: { $size }
map-pack-with-progress = Com meu progresso
map-pack-with-views = Com minhas visualizações ({ $count })
map-pack-views = Visualizações: { $count }
map-pack-take-progress = Com o progresso do pacote (achados só somam)
map-pack-save = Exportar…
map-pack-take = Importar
map-pack-restore = Restaurar
map-pack-cancel = Cancelar
map-pack-pick = Escolher um pacote
map-pack-file = Pacote de mapa
map-pack-saved = Pacote exportado
map-pack-not-saved = Não exportado: { $why }
map-pack-taken = Pacote importado
map-pack-restored = Meu mapa restaurado
map-pack-unreadable = Não é um pacote ou está corrompido
map-pack-by = Por { $author } · revisão { $revision }
map-pack-revision = Revisão { $revision }
map-pack-elsewhere = Este pacote é de { $map }: abra esse mapa para importá-lo.
map-pack-own = Seu próprio mapa: Meu mapa volta para esta versão.
map-pack-newer = Atualiza o que você já tem (revisão { $revision }).
map-pack-older = Mais antigo que o que você já tem (revisão { $revision }).
map-pack-same = Você já tem esta revisão.
map-pack-remove = Remover pacote
map-pack-remove-again = Pressione de novo para remover
map-pack-not-removed = Não removido: { $why }
map-pack-pin-copy-hint = Fica livre para editar; este continua no pacote
map-pin-show-anyway = Mostrar mesmo assim
map-pin-show-anyway-hint = Volta ao mapa, mesmo com um pacote ocultando
map-pin-hidden-by = Ocultado por { $who }
map-hidden-by-you = você
map-actions = Ações
map-group-new-here = Novo grupo aqui…
map-show-all = Mostrar todos
map-hide-all = Ocultar todos
map-group-show = Mostrar no mapa
map-group-hide = Ocultar no mapa
map-mark-unfound = Marcar como não achado
map-group-edit = Editar grupo…
map-group-edit-title = Editar grupo
map-group-delete = Excluir grupo…
map-group-delete-title = Excluir grupo
map-group-delete-ask = Excluir { $name }? Os marcadores continuam em Meus marcadores.
map-category-edit = Editar categoria…
map-category-new-title = Nova categoria
map-category-edit-title = Editar categoria
map-category-save = Salvar categoria
map-category-delete = Excluir categoria…
map-category-delete-title = Excluir categoria
map-category-delete-ask = Excluir { $name } e seus grupos? Os marcadores continuam em Meus marcadores.
map-pin-delete = Excluir marcador…
map-pin-delete-ask = Excluir { $name } de vez?
map-delete = Excluir
map-pack-turn-on = Ativar
map-pack-turn-off = Desativar
map-pack-remove-menu = Remover pacote…
map-pack-remove-ask = Remover { $name }? Suas marcações de achado nos marcadores continuam salvas.
map-pack-remove-yes = Remover
map-fold-all = Recolher tudo
map-unfold-all = Expandir tudo
map-new = Novo
map-list-which = Quais marcadores
map-list-all = Todos
map-list-from-packs = Dos pacotes
map-pack-details = Detalhes…
map-pack-compare = Comparar no mapa
map-compare-original = Original
map-compare-with-packs = Com pacotes
map-pack-changes = O que este pacote altera
map-pack-added = Adicionados
map-pack-hidden = Ocultados
map-pack-replaced = Substituídos pelas cópias dele
map-pack-files = Arquivos
map-pack-in-group = { $category } / { $group }
map-pack-groups-pins = { $groups ->
    [0] 0 grupos
    [one] 1 grupo
   *[other] { $groups } grupos
} · { $pins ->
    [0] 0 marcadores
    [one] 1 marcador
   *[other] { $pins } marcadores
}
map-pack-pins = { $count ->
    [0] 0 marcadores
    [one] 1 marcador
   *[other] { $count } marcadores
}
map-pack-files-count = { $icons ->
    [0] 0 ícones
    [one] 1 ícone
   *[other] { $icons } ícones
} · { $media ->
    [0] 0 arquivos de mídia
    [one] 1 arquivo de mídia
   *[other] { $media } arquivos de mídia
}
map-with-key = { $name } ({ $key })
map-keys-map = No mapa
map-find = Buscar
map-sidebar-key = Ctrl B
map-follow-key = F
map-found-key = M
map-teleport-key = T
map-media-turn = Trocar mídia
map-media-turn-key = Shift ← →
map-turn = Girar o mapa
map-turn-key = Q E · Ctrl ou arrastar com a roda
map-north = Norte para cima
map-north-key = N
map-route-track = Rastrear
map-route-track-key = R
map-route-stop-tracking = Parar rastreio
map-route-next = Próximo pendente
map-route-nearest = Rastrear pendente mais próximo
map-sort = Ordenar
map-sort-default = Padrão
map-sort-nearest = Mais próximos
map-route-stop = Parar
map-route-off = Inicie o jogo para rastrear.
map-route-waiting = Aguardando sua posição
map-side-n = N
map-side-ne = NE
map-side-e = L
map-side-se = SE
map-side-s = S
map-side-sw = SO
map-side-w = O
map-side-nw = NO

## Overlay

overlay-dock-mods = Mods
overlay-dock-map = Mapa
overlay-dock-session = Sessão
overlay-dock-minimap = Minimapa
overlay-dock-nearby = Por perto
overlay-dock-toasts = Notificações
# overlay-dock-hide = { $dock }: hide
overlay-dock-full = Tela cheia
overlay-dock-restore = Sair da tela cheia
overlay-nearby-sample-name = Marcador de exemplo
overlay-nearby-sample-group = Grupo dele
overlay-nearby-sample-note = A descrição do marcador aparece aqui, em até duas linhas.
overlay-nearby-picture = Mostrar imagem
overlay-nearby-description = Mostrar descrição
overlay-nearby-hotkey = Mostrar atalhos
overlay-nearby-hide-after = Ocultar aviso após
overlay-nearby-never = Nunca
overlay-nearby-seconds = { $n } s
overlay-nearby-radius = Raio
overlay-nearby-metres = ~{ $n } m
overlay-minimap-tag = [ Minimapa ]
overlay-no-live-map = Sem rastreio
overlay-no-live-map-hint = O minimapa só acompanha a posição do jogador se houver um mapa para o jogo e um trainer ativo que leia essa posição.
overlay-ready = Overlay pronto
overlay-ready-open = Pressione para abrir
overlay-pin-saved = Marcador salvo
overlay-mod-changed = Mod alterado
world-focus = Marcador na mira
# outdated, English now: Moving a pin
world-editing = Movendo marcador - teclas simples
world-found = Marcar achado
world-unfound = Não achado
world-track = Rastrear
world-edit = Mover
world-left = Esquerda
world-right = Direita
world-up = Subir
world-down = Descer
world-far = Afastar
world-near = Aproximar
world-fast = Mais rápido
world-save = Salvar
world-confirm = Pressione de novo para excluir
world-deleted = Marcador excluído
world-retry = O mapa não está pronto. Tente de novo
world-found-help = marca o marcador na mira como achado, de novo para desfazer
world-track-help = rastreia o marcador na mira, de novo para parar
world-travel-help = leva você ao marcador na mira
world-edit-help = move um marcador seu sem abrir o mapa
world-on-map-help = abre o mapa do overlay no marcador na mira
world-side-help = em 10 cm
world-height-help = em 10 cm
world-depth-help = em 10 cm rente ao chão
world-fast-help = segure para mover de 1 em 1 m
world-save-help = mantém a nova posição
world-cancel-help = deixa o marcador onde estava
world-delete-help = pressione duas vezes
world-sidebar-key = Ctrl P
world-off = Veja os marcadores do mapa direto no jogo, cada um com nome e distância.
world-turn-on = Ativar
world-show = Mostrar marcadores
world-show-help = mostra ou oculta os marcadores no jogo
world-style = Visual
world-style-round = Redondo
world-style-flag = Bandeira
world-style-icon = Ícone
world-style-diamond = Losango
world-solid = 3D
world-solid-medal = Medalhão
world-solid-beacon = Farol
world-solid-chevrons = Setas
world-size = Tamanho
world-dynamic = Menor à distância
world-grouping = Agrupar marcadores
world-walls = Atrás de paredes
world-walls-help = Quanto do marcador aparece. 100% desativa o esmaecimento
world-menus = Ocultar em menus
world-density = Densidade
world-few = Poucos
world-normal = Normal
world-everything = Tudo
world-shortcuts = Teclas no marcador
world-game = Este jogo
world-distant = Longe
world-medium = Médio
world-tracked = Rastreado
world-camp = Acampamento
world-look = Ver no jogo
world-look-back = Voltar ao overlay
world-names = Nomes
world-names-sights = Na mira
world-names-near = Perto
world-names-all = Todos
world-brief = Só distância
world-keys-bar = Barra
world-keys-wheel = Roda
world-wheel = Roda do marcador
world-wheel-help = segure sobre um marcador, aponte para a ação e solte
world-hold = Só enquanto segurar CTRL+SHIFT
world-moving = Movendo { $name }
world-moved = { $along } m à frente, { $up } m acima
world-names-help = Perto é até 20 m
world-level-help = Ficam na sua altura
world-aim-help = Se o personagem cobre o centro
world-behind-help = Auto aprende quando você para e olha ao redor. Ajuste se a seta estiver fora do lugar
overlay-world = Marcadores no mundo
overlay-world-radius = Raio
overlay-world-most = Marcadores por vez
overlay-world-heightless = Marcadores sem altura
overlay-world-aim = Mirar acima do centro
overlay-world-behind = Câmera atrás de você
overlay-world-behind-auto = auto
overlay-world-behind-told = Câmera { $n } m atrás de você
overlay-world-find = Procurar de novo
overlay-world-needs = Câmera: precisa de um trainer ou de um mapa que mostre você
overlay-world-waits = Câmera: aguardando o jogo
overlay-world-looks = Câmera: procurando
overlay-world-sees = Câmera: encontrada
overlay-world-unfound = Câmera não encontrada
overlay-world-off = Marcadores no mundo desativados
overlay-world-unfound-help = { $key } → Mapa → Marcadores no mundo
overlay-world-turn = Olhe ao redor por alguns segundos
overlay-world-found = Câmera encontrada
overlay-world-tie = Mostrar onde você está
overlay-tie-far = Longe o bastante
overlay-world-aiming = { $key } cancela
overlay-world-nowhere = Nada para marcar ali
overlay-world-inside = Precisa do modo de overlay No jogo
overlay-world-no-depth = Não funciona neste jogo
overlay-mod-refused = Não aplicado
overlay-collection-on = { $count ->
    [0] { $count } mods ativos
    [one] { $count } mod ativo
   *[other] { $count } mods ativos
}
overlay-toasts-show-for = Mostrar por
overlay-toasts-sample-map = Mapa de exemplo
overlay-toasts-sample-mod = Mod de exemplo
overlay-mods-numbers = Mostrar números
overlay-mods-hotkeys = Mostrar atalhos
overlay-mode = Modo
overlay-mode-hint = no jogo, a sobreposição é desenhada dentro da imagem do jogo quando o jogo permite, e o jogo mantém o foco
overlay-mode-over = Sobre o jogo
overlay-mode-in-game = No jogo
overlay-dll = Overlay no jogo
overlay-dll-downloading = baixando...
overlay-dll-missing = baixa na primeira vez que um jogo precisar
overlay-dll-failed = não baixado, { $why }
overlay-dll-downloaded = Overlay baixado
overlay-dll-updated = Overlay atualizado
overlay-dll-note = O antivírus pode alertar
overlay-unavailable = Overlay no jogo indisponível
overlay-unavailable-body = Parece que o overlay no jogo não funciona neste jogo pelo Proton. Use o painel remoto no celular ou no navegador do overlay da Steam (Shift+Tab).
overlay-other-gpu = O Impulse e o jogo rodam em GPUs diferentes. Para usar o modo No jogo, escolha a GPU do jogo para o Impulse nas configurações gráficas do Windows.
overlay-unavailable-off = Desativar overlay neste jogo
overlay-unavailable-ok = OK
overlay-hotkey = Atalho
# outdated, English now: keyboard or mouse, only while the game is in front
overlay-hotkey-hint = combine uma tecla com Ctrl, Shift, Alt ou Win; use um atalho que não esteja em uso em outros apps ou mods; só funciona com o jogo em primeiro plano
overlay-minimap-hotkey = Atalho do minimapa
overlay-minimap-hotkey-hint = mostra ou oculta o minimapa; só funciona com o jogo em primeiro plano
overlay-zoom-in-hotkey = Aproximar minimapa
overlay-zoom-in-hotkey-hint = aproxima o minimapa; só funciona com o jogo em primeiro plano
overlay-zoom-out-hotkey = Afastar minimapa
overlay-zoom-out-hotkey-hint = afasta o minimapa; só funciona com o jogo em primeiro plano
overlay-mark-nearby-hotkey = Marcar por perto como achado
overlay-mark-nearby-hotkey-hint = marca como achado o marcador exibido em Por perto
overlay-show-nearby-hotkey = Mostrar por perto no mapa
overlay-show-nearby-hotkey-hint = abre o mapa do overlay no marcador de Por perto
overlay-teleport-nearby-hotkey = Teleportar para marcador por perto
overlay-teleport-nearby-hotkey-hint = leva você até o marcador de Por perto quando o trainer permite
overlay-teleport-back-hotkey = Teleportar de volta
overlay-teleport-back-hotkey-hint = leva você de volta para onde estava antes do último teleporte
overlay-track-next-hotkey = Rastrear próximo pendente
overlay-track-next-hotkey-hint = rastreia o pendente mais próximo e passa para o seguinte a cada toque
overlay-dock-tracking = Rastreio
overlay-tracking-sample = Pressione Rastrear em um marcador para acompanhá-lo aqui
overlay-teleported-back = Onde você estava
overlay-back = Voltar
overlay-settings = Configurações do overlay
overlay-heading-up = Minimapa gira com você
overlay-minimap-nearby = Destacar o marcador por perto
overlay-exclusive-title = Tela cheia exclusiva
overlay-exclusive-body = Em tela cheia exclusiva, o overlay pode não aparecer e o jogo pode acabar minimizado. Para evitar isso, escolha Janela sem bordas nas configurações de vídeo do jogo.
overlay-exclusive-chip = Tela cheia exclusiva: use janela sem bordas
overlay-exclusive-skip = Não mostrar mais
overlay-exclusive-ok = OK
overlay-exclusive-ask-hint = perguntar quando o overlay abre sobre um jogo em tela cheia exclusiva

## Settings

settings = Configurações
settings-find = Buscar configurações
settings-find-none = Nenhuma configuração encontrada
settings-appearance = Aparência
settings-sources = Fontes
settings-overlay = Overlay
settings-hotkeys = Atalhos
settings-app = App
settings-resources = Recursos
settings-sync = Sincronização
settings-plugins = Plugins
settings-about = Sobre
sources-account = Conta
sources-signed-in = Conectado
sources-signed-out = Não conectado
sources-signed-out-hint = Necessário para trainers e mapas.
sources-signing-in = Entrando...
sources-sign-out = Sair
sources-sign-out-failed = Não foi possível sair, { $why }
sources-off-kept = Quando desativado, os trainers dele somem de todos os jogos. O que você criou com eles fica guardado.
sources-last-on = Um motor precisa ficar ativo
sources-held = Pare a sessão primeiro
accent = Destaque
accent-hint = Destaca seleções e controles ativos
sidebar = Barra lateral
sidebar-hint = o que aparece antes do nome do jogo
sidebar-number = Número
sidebar-thumbnail = Miniatura
badges = Selos
badges-hint = Trainers do jogo quando os dois motores estão ativos
badges-text = Texto
badges-dots = Pontos
badges-hidden = Ocultos
panels = Painéis
panels-hint = posição do mapa e da sessão em relação aos mods
panels-top = Acima
panels-side = Ao lado
banner = Banner do jogo
banner-hint = a arte do jogo atrás do título
language = Idioma
language-hint = idioma da interface do Impulse
language-system = Sistema
language-option = { $name } ({ $percent }%)
language-override = Substituído
language-folder = Abrir pasta
language-folder-tip = Abrir a pasta locales dos arquivos de tradução
language-export = Exportar
language-export-tip = Cria o arquivo deste idioma para traduzir o que falta, sem sobrescrever
language-reload = Recarregar
language-reload-tip = Recarregar os arquivos de tradução do disco
close-to-tray = Ocultar ao fechar
close-to-tray-hint = fechar a janela só oculta o Impulse; para sair, use o ícone perto do relógio
hide-from-capture = Ocultar na captura
hide-from-capture-hint = capturas de tela, gravações e transmissões não mostram a janela do Impulse
hide-from-capture-inside = oculta só a janela: o overlay no jogo continua aparecendo na captura
proxy = Proxy
proxy-hint = para downloads, atualizações e Drive; vazio usa o do sistema
proxy-placeholder = host:porta
proxy-refused = Endereço de proxy inválido: o último continua em uso
folder-path = caminho da pasta
folder-select = Selecione a pasta
folder-choices = Pastas encontradas
settings-sounds = Sons
sounds-toggle-on = Ligado
sounds-toggle-on-hint = um som que fica mais agudo ao ativar um mod
sounds-toggle-off = Desligado
sounds-toggle-off-hint = um som que fica mais grave ao desativar um mod
sounds-slider = Sliders
sounds-slider-hint = um clique a cada passo, que se repete ao arrastar
sounds-number = Números
sounds-number-hint = um clique quando o valor muda
sounds-button = Botões
sounds-button-hint = um clique ao acionar um mod pelo botão
sounds-selection = Opções
sounds-selection-hint = um som ao trocar de opção
sounds-rejected = Mod não aplicado
sounds-rejected-hint = um tom quando o trainer recusa uma alteração
sounds-listen = Ouvir
sounds-choose = Usar outro som (.wav)
sounds-reset = Voltar ao som padrão
sounds-refused = o arquivo não é WAV ou passa de 1 MB
sounds-prompt = Selecione um arquivo WAV

## Look

look-preset = Predefinições
look-preset-hint = Carregar ou salvar um visual
look-preset-default = Padrão
look-preset-hud = Acid HUD
look-preset-web = Web
look-preset-winter = Ano-Novo
look-name = Nome
look-save = Salvar
look-rename = Renomear
look-delete = Excluir
look-refused-name = Dê um nome
look-refused-full = Muitos visuais salvos: exclua um
look-refused-big = Grande demais para salvar
look-accent-auto = Auto
look-mode = Modo
look-mode-hint = Escuro ou claro
look-mode-dark = Escuro
look-mode-light = Claro
look-style = Estilo
look-style-hint = Suave, ou maiúsculas e molduras estilo HUD
look-style-soft = Suave
look-style-hud = HUD
look-surface = Superfície
look-surface-hint = Como os painéis ficam sobre a página
look-surface-flat = Plana
look-surface-subtle = Sutil
look-surface-glass = Vidro
look-stage = Fundo
look-stage-hint = O que fica atrás de tudo
look-stage-plain = Liso
look-stage-clean = Limpo
look-stage-noisy = Granulado
look-stage-grid = Grade
look-stage-image = Imagem
look-stage-video = Vídeo
look-stage-snow = Neve
look-media = Arquivo
look-media-none = Nenhum arquivo
look-media-choose = Escolher arquivo
look-blur = Desfoque
look-blur-hint = Sobre a imagem, em px
look-fps = FPS máximo
look-fps-hint = Quadros por segundo que o vídeo desenha
look-dim = Escurecimento
look-dim-hint = Quanto a cor da página cobre o fundo
look-density = Densidade
look-density-hint = Espaço ocupado por cada controle
look-density-compact = Compacta
look-density-comfortable = Confortável
look-density-spacious = Espaçosa
look-motion = Movimento
look-motion-hint = Quanto a interface se move
look-motion-none = Nenhum
look-motion-reduced = Reduzido
look-motion-full = Completo
look-speed = Velocidade de rolagem
look-speed-hint = Quanto a roda do mouse avança. 100% é o padrão do Windows
look-smooth = Rolagem suave
look-smooth-hint = Deslize da roda do mouse no movimento Completo (0 = desativado)
look-theme = Tema
look-layout = Layout
look-color = Cor
look-details = Detalhes
look-advanced = Avançado
look-lightness = Luminosidade do destaque
look-lightness-hint = Quão clara é a cor escolhida
look-chroma = Croma do destaque
look-chroma-hint = Quão viva é a cor
look-hue = Matiz do destaque
look-hue-hint = Posição no círculo cromático
look-contrast = Contraste
look-contrast-hint = Intensidade de destaque dos textos e bordas
look-ground = Base
look-ground-hint = Luminosidade da página
look-lift = Elevação
look-lift-hint = Quanto os painéis se destacam da página
look-pop-lift = Elevação de menus
look-pop-lift-hint = O mesmo para menus e caixas de diálogo
look-tint = Tonalidade
look-tint-hint = Quanto do destaque aparece nos cinzas
look-veil = Véu
look-veil-hint = Cor própria sobre o que está atrás
look-frost = Fosco
look-frost-hint = Desfoque atrás do painel, em px
look-pop-veil = Véu de menus
look-pop-veil-hint = O mesmo para menus e caixas de diálogo
look-pop-frost = Fosco de menus
look-pop-frost-hint = E o desfoque deles
look-lens = Lente
look-lens-hint = Quanto a borda distorce o que está atrás
look-radius = Arredondamento
look-radius-hint = Raio dos cantos arredondados, em px
look-text = Tamanho do texto
look-text-hint = Texto principal, em px
look-nose = Seta
look-nose-hint = Faz o menu apontar para o alvo
look-font = Fonte da interface
look-mono = Fonte monoespaçada
look-font-default = Padrão
look-font-list = Fontes instaladas
look-colors = Cores
look-colors-hint = #RRGGBB, vazio para derivar
look-color-page = Página
look-color-text = Texto
look-color-success = Sucesso
look-color-warning = Aviso
look-color-danger = Perigo
look-color-info = Info
look-color-unset = Derivada
look-file = Arquivo do tema
look-file-hint = O visual em JSON
look-copy = Copiar JSON
look-paste = Colar JSON
look-reset = Redefinir

## Remote

remote = Painel remoto
remote-open = Painel remoto: controlar o Impulse pelo celular
remote-switch = Acesso pelo celular
remote-hint = permite controlar o Impulse pelo celular na mesma rede
remote-map-media = Compartilhar fotos do mapa
remote-map-media-hint = permite que dispositivos pareados vejam fotos de marcadores pessoais e de pacotes
remote-address = Endereço
remote-address-hint = escaneie o QR Code com a câmera do celular; vale para um pareamento e muda a cada cinco minutos
remote-copy-link = copiar link de pareamento
remote-failed = nenhum endereço de rede disponível para o painel
remote-network = Rede
remote-network-hint = a mesma rede em que o celular está
remote-network-auto = Automática
remote-network-auto-on = Automática ({ $network })
remote-network-adapter = { $adapter } · { $address }
remote-network-lost = Fora deste PC no momento
remote-network-lost-on = Fora deste PC no momento: usando { $network }
remote-devices = Dispositivos
remote-devices-hint = celulares e navegadores pareados; remover o acesso desconecta o dispositivo na hora
remote-no-devices = nenhum dispositivo pareado
remote-device = dispositivo { $number }
# $client: the app or browser it paired through, by its own name (Chrome, Impulse).
remote-device-via = { $client } · dispositivo { $number }
remote-unknown-device = Navegador
remote-revoke = Remover
remote-trust = A conexão usa HTTP sem criptografia. Quem está na mesma rede pode ver o tráfego. Use só em redes confiáveis.
remote-blocked = O Firewall do Windows bloqueia celulares
remote-blocked-body = Libere o Impulse em redes privadas: o Windows vai pedir permissão de administrador.
remote-allow = Liberar no firewall
remote-allowing = Aguardando o Windows
remote-allow-failed = A regra do firewall não foi adicionada: veja o log.
remote-public = Esta rede é Pública
remote-public-body = O Windows bloqueia celulares em rede Pública: mude para Privada se você confia nela.
remote-network-settings = Configurações de rede
remote-app = Impulse para Android
remote-app-body = Escaneia o código e mantém a tela ligada
remote-app-get = Baixar app
remote-tips = Se o celular não conectar
remote-tip-network = Conecte o celular à mesma rede do PC, sem usar dados móveis, Wi-Fi de convidados ou VPN.
remote-tip-firewall = O Firewall do Windows pode bloquear o Impulse sem avisar, principalmente em redes públicas. Mude o perfil para uma rede privada ou libere o Impulse em Segurança do Windows > Firewall e proteção de rede > Permitir um aplicativo pelo firewall.
remote-tip-isolation = Alguns roteadores impedem que os dispositivos do Wi-Fi se comuniquem. Desative o isolamento de AP ou de cliente no roteador, ou tente outra rede.
remote-tip-tailscale = Com o Tailscale nos dois dispositivos, escolha o endereço dele em Rede.
remote-note-changed = A lista mudou. Tente de novo.
remote-note-not-live = Inicie o jogo primeiro.
remote-note-unsaved = A configuração do mapa mudou, mas o PC não conseguiu salvá-la. Tente de novo.
remote-note-busy = Já tem uma sessão em andamento ou a lista de mods ainda não carregou.
remote-start-busy = Já tem outra sessão em andamento.
remote-start-not-installed = Não está instalado neste PC.
remote-start-no-trainer = O trainer ainda não carregou.
remote-start-not-running = Inicie o jogo no PC primeiro.
remote-run-ended = A sessão parou: { $why }. Os mods podem continuar ativos até o jogo reiniciar.

## Plugins

plugins-install = Instalar
plugins-install-hint = selecione uma pasta ou um .zip com um manifest.json e confirme as permissões
# outdated, English now: Choose a folder
plugins-folder = Pasta
# outdated, English now: Choose a .zip
plugins-zip = ZIP
plugins-pick-folder = Selecione a pasta do plugin
plugins-pick-zip = Selecione o .zip do plugin
# plugins-safe = Plugins are off for this start
# plugins-access = Permissions
# plugins-items = Contributions
# plugins-upgrade = Made for another version of Impulse
# plugins-upgrade-hint = Install it again to get one that works here. Your settings stay.
# outdated, English now: No plugins yet
plugins-none = nenhum plugin instalado
plugins-approve-title = Instalar { $name } { $version }?
plugins-replaces = substitui a versão { $version }
plugins-hosts = Acessa
plugins-links = Abre links em
plugins-no-hosts = nenhum
plugins-new = Novo
# outdated, English now: Check the requested access. A plugin can send data it reads to the listed hosts. Install only plugins you trust.
plugins-sandbox = O plugin roda isolado e só pode acessar os endereços da lista. Instale apenas plugins confiáveis.
plugins-approve = Aprovar
plugins-cancel = Cancelar
plugins-version = versão { $version } · { $size } em disco
plugins-remove = Remover
# plugins-storage = Saved data: { $size }. Disable the plugin to clear its data.
# plugins-clear-storage = Clear
# plugins-first = Move to front
plugins-value = valor
# plugins-progress = Progress
# A part and the plugin that adds it: "Try counter, from Boss timers".
# plugins-from = { $part }, from { $plugin }
# The head over what plugins add to a menu or a search.
# plugins-group = From plugins
# plugins-part-menu = { $part }: what adds it, move, turn off
# The head over a plugin's name: this part is added by it.
# plugins-part-by = Added by
# plugins-part-late = It did not answer in time
# plugins-part-failed = It ran into an error
# plugins-part-at = At { $time }.
# plugins-part-at-own = At { $time }. Impulse's own card can stand in.
# plugins-part-old = These numbers are from { $time }
# plugins-part-old-late = The last try to refresh them ran past its time.
# plugins-part-old-failed = The last try to refresh them failed.
# plugins-part-refused = { $plugin } could not do that now
# plugins-try-again = Try again
# plugins-use-own = Use Impulse's own
# plugins-see-why = See why
# plugins-turn-off = Turn off
# plugins-move-up = Move { $name } up
# plugins-move-down = Move { $name } down

## Resources

media-pictures = Imagens
media-pictures-hint = artes dos jogos e imagens dos marcadores
media-tiles = Imagens do mapa
media-tiles-hint = imagens de fundo dos mapas já abertos
media-videos = Vídeos
media-videos-hint = vídeos dos marcadores
resources-reading = Calculando uso...
resources-in-use = Em uso
resources-in-use-hint = tudo o que o Impulse guarda neste PC
resources-clear = Limpar
resources-on-restart = Ao reiniciar
resources-clears-on-restart = Limpeza ao reiniciar
resources-clear-caches = Limpar todos os caches
resources-clear-caches-hint = mantém os dados listados abaixo
resources-clear-all = Limpar tudo
resources-limit = Limite de mídia
resources-limit-hint = ao passar do limite, o Impulse apaga as mídias que estão há mais tempo sem uso
resources-limit-500m = 500 MB
resources-limit-1g = 1 GB
resources-limit-2g = 2 GB
resources-limit-5g = 5 GB
resources-limit-10g = 10 GB
resources-limit-none = Nenhum
resources-kept = Preservados
resources-progress = Progresso nos mapas
resources-progress-hint = marcadores já encontrados e marcadores pessoais
resources-synced = sincronizado
resources-hotkeys = Atalhos
resources-hotkeys-hint = combinações de teclas configuradas
resources-logs = Logs
resources-logs-hint = até dois arquivos, disponíveis na tela de log
resources-reset = Redefinir
resources-reset-title = Redefinir atalhos
resources-reset-ask = Todas as teclas que você definiu voltam para o padrão do trainer.
resources-data-folder = Pasta de dados
resources-open = Abrir
resources-map-delete = Excluir
resources-map-shown = Na tela
resources-delete-title = Excluir os dados deste mapa?
resources-delete-ask = { $name }: o que você achou, seus marcadores, grupos e pacotes serão excluídos deste PC.
resources-unused = Imagens e clipes sem uso
resources-unused-hint = nenhum marcador aponta para eles
resources-clean-up = Limpar
resources-bytes = { $size } B
resources-kilobytes = { $size } KB
resources-megabytes = { $size } MB
resources-gigabytes = { $size } GB
resources-terabytes = { $size } TB
uninstall-title = Desinstalar o Impulse
uninstall-hint = o app e tudo o que ele guarda neste PC
uninstall = Desinstalar
uninstall-body = O Impulse fecha e se remove com tudo o que guarda neste PC. Não dá para desfazer.
uninstall-data = Seus mapas, atalhos, configurações, logins e downloads
uninstall-app = O app
uninstall-rule = Remover a regra de firewall do painel remoto
uninstall-rule-hint = O Windows vai pedir sua permissão.
uninstall-drive = Apagar a cópia no Google Drive
uninstall-drive-hint = A sincronização também para nos seus outros PCs. O que eles já têm continua lá.
uninstall-stays = Seus jogos, os saves deles e o Wand não são afetados.
uninstall-step-copy = Preparando...
uninstall-step-rule = Aguardando o Windows...
uninstall-step-drive = Limpando o Google Drive...
uninstall-denied = O Windows não deixa o Impulse remover o próprio arquivo. Inicie o Impulse como administrador e tente de novo.
uninstall-failed = O Impulse não conseguiu iniciar a desinstalação. Nada foi removido deste PC.
uninstall-rule-declined = A regra do firewall precisa da sua permissão. Tente de novo ou desmarque para mantê-la.
uninstall-rule-failed = Não foi possível remover a regra do firewall. Desmarque para mantê-la.
uninstall-drive-failed = O Google Drive não foi totalmente limpo. Tente de novo ou desmarque para deixar o que ainda está lá.
uninstall-in-use = Algo ainda está usando um arquivo do Impulse. Feche os jogos que você jogou com ele e clique em Repetir. Cancelar deixa o resto onde está.

## Log

log-title = Log
log-error = Erro
log-warn = Aviso
log-info = Info
log-debug = Debug
log-filter = filtrar log
log-follow = Seguir
log-copy-all = Copiar tudo
log-copy = Copiar { $count }
log-copied = Copiado
log-clear = Limpar
log-folder = Pasta
log-detail-empty = Clique em uma linha para ler e selecionar o log completo

## About

about-version = Versão { $version }
about-tagline = Gratuito e de código aberto
about-intro = O Impulse é feito por uma pessoa só, no tempo livre. É gratuito e de código aberto. Uma estrela, um relato de bug ou um café ajudam a manter o projeto vivo.
about-github = GitHub
about-github-hint = leia o código, acompanhe as versões e deixe uma estrela para mais gente encontrar
about-star = Estrela
about-discord = Discord
about-discord-hint = tire dúvidas, peça um jogo ou um recurso e converse com outros usuários
about-join = Entrar
about-bug = Achou um bug?
about-bug-hint = abra uma issue com o que aconteceu e o que você esperava; o Log da barra de status ajuda
about-report = Reportar
about-support = Apoiar o Impulse
about-support-hint = gratuito e de código aberto; um café paga o tempo de cada atualização
about-coffee = Pagar um café
about-contact = Contato
about-contact-hint = para qualquer outro assunto ou algo privado: { $address }
about-email = E-mail

## Updates

update-title = Atualizações
update-state-idle = versão { $version }
update-state-current = você está na versão mais recente, { $version }
update-state-checking = procurando atualizações...
update-state-available = a versão { $version } está disponível
update-state-available-unreached = a versão { $version } está disponível, mas não foi possível acessar a lista de versões
update-state-downloading = baixando a { $version }...
update-state-ready = a { $version } está pronta: reinicie o Impulse para instalá-la
update-state-permission = A { $version } está pronta. Clique em Reiniciar agora e o Windows vai pedir sua permissão para instalá-la.
update-check-failed = não foi possível acessar a lista de versões
update-install-failed = não foi possível instalar a atualização
update-check = Verificar
update-changelog = Novidades
update-channel = Canal de atualização
update-channel-hint = as pré-versões chegam antes e podem ser instáveis; voltar para o estável nunca instala uma versão anterior
update-channel-stable = Estável
update-channel-pre = Pré-versão
update-auto = Procurar atualizações
update-auto-hint = ao iniciar e a cada poucas horas; só a lista de versões é pedida, nada sobre você é enviado
update-title-available = Atualização disponível
update-title-new = Novidades da { $version }
update-from-to = da { $current } para a { $latest }
update-later = Depois
update-restart = Reiniciar agora
update-close = Fechar
update-busy = um trainer está em execução: a atualização é instalada quando você fechar o Impulse
update-at-quit = a atualização é instalada ao sair do Impulse
update-no-notes = sem notas da versão
update-chip-available = Atualizar { $version }
update-chip-downloading = Baixando...
update-ask-title = Reiniciar e atualizar para { $version }?
update-ask = Caso contrário, ela é instalada quando você fechar o Impulse.
update-ask-permission = Só um administrador pode alterar a pasta do Impulse, por isso o Windows vai pedir sua permissão. Mova o Impulse.exe para outra pasta e as atualizações vão se instalar sozinhas.
update-changelog-hint = o que mudou em cada versão
update-open = Abrir

## Help

help = Ajuda
help-filter = buscar na ajuda
help-tour = Tour
help-no-match = Nada encontrado: pergunte no Discord
tour-next = Próximo
tour-done = Concluir
tour-back = Voltar
tour-skip = Pular etapa
tour-exit = Encerrar tour
tour-missing = Não está na tela: pule esta etapa ou encerre o tour.
tour-onboarding-title = Primeiros passos
tour-onboarding-keywords = começar início básico visão geral onde tour boas-vindas
tour-onboarding-search = Encontre aqui qualquer jogo com trainer, ou pressione Ctrl K em qualquer tela.
tour-onboarding-search-own = Encontre seus jogos aqui, ou pressione Ctrl K em qualquer tela.
tour-onboarding-add = Algum jogo faltando na lista? Adicione aqui pelo executável dele.
tour-onboarding-links = Entre no nosso Discord para acompanhar as novidades, relate bugs no GitHub ou apoie o Impulse como patrocinador.
tour-onboarding-log = Algo deu errado? O log aqui mostra o motivo. Anexe-o ao abrir uma issue.
tour-onboarding-hotkey = Clique em uma tecla para defini-la. O ícone de teclado abre mais atalhos.
tour-onboarding-hotkeys = Os atalhos funcionam com o jogo aberto. Clique com o botão direito em uma tecla para ver as opções.
tour-onboarding-settings = Abra as Configurações para ajustar overlay, atalhos, sons, idioma e visual do Impulse.
tour-onboarding-remote = Controle os mods pelo celular ou pelo navegador no overlay da Steam.
tour-onboarding-help = Precisa de ajuda? Os tours e respostas ficam aqui, e F1 também abre esta tela.
tour-map-title = O mapa
tour-map-view = Escolha aqui o que o mapa mostra, ou salve os filtros escolhidos como uma visualização para voltar a eles em um clique. Os pacotes também podem trazer visualizações próprias.
tour-map-menus = Clique com o botão direito em uma linha para mostrar só esse grupo, marcar todos os marcadores dele como achados ou editar um grupo que você criou. Clique com o botão direito no mapa para adicionar seu marcador ali, ou teleportar até lá quando o trainer permitir.
tour-map-pins = Os marcadores do mapa podem aparecer direto no jogo. Este botão abre as configurações deles, assim como Ctrl P.
tour-map-pins-on = Ative-os aqui. Depois disso, este painel também mostra o visual e a distância deles.
tour-map-layers = Mude o estilo do mapa e escolha o que ele exibe.
tour-map-more = Este menu reúne marcadores na sua posição, pacotes e as teclas do mapa. Abra para continuar.
tour-map-pin-here = Com o jogo rodando, marque onde você está, com foto se quiser. Os dois têm atalhos que também funcionam dentro do jogo.
tour-map-packs = O mapa está desatualizado ou faltando detalhes? Um pacote de outro jogador adiciona os marcadores dele, oculta os que sumiram do jogo e move os que mudaram de lugar. Importe um aqui ou exporte o seu para compartilhar. Você pode desativar um pacote a qualquer momento, e seus próprios marcadores continuam iguais.
tour-map-again = Você pode refazer este tour aqui a qualquer momento.

## Wand

wand-store-maps = Mapas
wand-store-maps-hint = marcadores, regiões e ícones
wand-store-catalog = Catálogo
wand-store-catalog-hint = jogos e nome da conta
wand-store-trainers = Trainers
wand-store-trainers-hint = listas de mods
wand-store-trainer-files = DLLs dos trainers
wand-store-trainer-files-hint = DLLs dos trainers baixadas da CDN
wand-store-browser = Navegador
wand-store-browser-hint = cache do WebView2
wand-engine = Trainers do Wand
wand-mod-broken = Este mod está marcado como quebrado neste trainer.
wand-engine-hint = Trainers do catálogo do Wand, executados pelo runtime do Wand. Precisa da sua conta Wand e dos componentes dele.
wand-engine-tag = Wand
wand-engine-about = Trainers do catálogo do Wand para milhares de jogos, com notas de versão, verificação da compilação do jogo e mapas com sua posição.
wand-engine-needs-account = sua conta do Wand
wand-engine-needs-parts = os componentes do Wand, baixados ao clicar em Baixar
wand-folder = Pasta do Wand
wand-folder-hint = onde ficam os arquivos dos trainers
wand-folder-empty = esta pasta não tem arquivos de trainer do Wand
wand-folder-unset = os arquivos de trainer do Wand estão faltando
wand-folder-real = Wand instalado
wand-folder-ours = Cópia própria do Impulse
wand-part-files = Arquivos de trainer
wand-part-files-site = Ou instale o Wand pelo site oficial
wand-part-files-about = Arquivos do Wand que rodam os trainers, cerca de 70 MB
wand-part-files-real = Lidos do Wand instalado, que se atualiza sozinho
wand-part-files-ours = Mantidos e atualizados pelo Impulse
wand-part-browser = WebView2 Runtime
wand-part-browser-about = Navegador da Microsoft usado para fazer login, cerca de 300 MB
tables-name = Tabelas de cheat
tables-kind = Tabela do Cheat Engine
tables-kind-about = Uma tabela é um arquivo .CT compartilhado por jogadores. Seu próprio Cheat Engine a executa em segundo plano; pode não servir em todas as versões do jogo.
tables-kind-off = Desativar restaura o código do jogo, não os valores que um mod escreveu
tables-engine = Tabelas CE
tables-engine-hint = Tabelas que você importa ou que vêm de plugins, executadas em segundo plano pelo seu próprio Cheat Engine. Precisa do Cheat Engine instalado.
tables-engine-tag = CE
tables-engine-about = Tabelas compartilhadas por jogadores (arquivos .CT) para jogos sem suporte no catálogo, ou trainers melhores. Seu próprio Cheat Engine as executa em segundo plano.
tables-engine-needs-install = Cheat Engine, instalado por você
tables-engine-needs-tables = tabelas que você baixa, ou um plugin que as traga
tables-folder = Pasta do Cheat Engine
tables-folder-hint = de onde o Cheat Engine das tabelas é copiado
tables-folder-empty = nenhum Cheat Engine nesta pasta
tables-folder-ours = esta é a cópia do próprio Impulse; escolha a instalação do Cheat Engine
tables-folder-old = o Cheat Engine { $version } é antigo demais, as tabelas precisam da { $oldest } ou mais recente
tables-part-about = executa tabelas de cheat, cerca de 90 MB
tables-part-site = Baixe no site do criador
tables-read-failed = O Cheat Engine não conseguiu ler esta tabela
tables-start-failed = O Cheat Engine não iniciou
tables-get-changed = o instalador baixado não é o do Cheat Engine que o Impulse conhece
tables-get-unfinished = o instalador do Cheat Engine não terminou
tables-not-a-table = não é uma tabela do Cheat Engine
tables-step-checked = Arquivo verificado
tables-step-checked-detail = uma tabela do Cheat Engine, { $count ->
    [0] 0 registros
    [one] 1 registro
   *[other] { $count } registros
}
tables-step-copying = Copiando o Cheat Engine para o Impulse
tables-step-copying-detail = uma vez só, na primeira utilização
tables-step-reading = Lendo a tabela
tables-step-reading-detail = cerca de um segundo
tables-taken = Este arquivo já é a tabela { $name }
tables-changed = Esta tabela mudou depois que o arquivo foi verificado
tables-ce-closed = O Cheat Engine fechou
tables-set-refused = A tabela pode não servir para esta versão do jogo
tables-unreached = Ainda não alcançado: continue jogando e tente de novo
tables-text-long = { $count ->
    [0] No máximo 0 caracteres
    [one] No máximo 1 caractere
   *[other] No máximo { $count } caracteres
}
tables-bytes-long = { $count ->
    [0] No máximo 0 bytes
    [one] No máximo 1 byte
   *[other] No máximo { $count } bytes
}
tables-bytes-bad = Bytes hex, como 90 90 ??
tables-ungrouped = Geral
tables-freeze = Congelar
tables-unsupported-lua = Lua
tables-unsupported-other = outro tipo
tables-lua-about = { $count ->
    [one] Um registro de { $name } executa Lua
   *[other] { $count } registros de { $name } executam Lua
}. Lua pode fazer qualquer coisa neste PC que você possa fazer. Só confie nesta tabela se confiar na origem dela.
tables-lua-about-start = { $count ->
    [0] { $name } executa Lua ao iniciar
    [one] { $name } executa Lua ao iniciar, e um registro também
   *[other] { $name } executa Lua ao iniciar, e { $count } registros também
}. Lua pode fazer qualquer coisa neste PC que você possa fazer. Só confie nesta tabela se confiar na origem dela.
tables-trust-changed = Esta tabela mudou enquanto isso
wand-files-unsigned = um arquivo baixado não tem assinatura da WeMod
wand-files-in-use = em uso, pare o trainer primeiro
wand-browser-unfinished = o instalador do WebView2 não terminou
wand-category-challenge = Mods de desafio
wand-category-enemies = Inimigos
wand-category-game = Jogo
wand-category-inventory = Inventário
wand-category-physics = Física
wand-category-player = Jogador
wand-category-stats = Atributos
wand-category-teleport = Teleporte
wand-category-vehicles = Veículos
wand-category-weapons = Armas
wand-signed-out = sua sessão do Wand expirou: faça login de novo
wand-not-installed = você não fez login no Wand
wand-login-refused = e-mail, nome de usuário ou senha incorretos
wand-login-unchecked = a verificação de segurança não foi aceita, tente de novo
wand-login-unfinished = a verificação de segurança não foi concluída, tente de novo
wand-form-google = Uma conta criada com o Google ainda não tem senha: redefina para criar uma.
wand-form-wine = Ou copie %APPDATA%\wemod de um PC Windows com login no Wand para ~/.local/share/impulse/Roaming/wemod e abra de novo.
wand-probe-failed = o teste de conexão com o Wand também falhou. Verifique sua conexão e as configurações de VPN ou proxy
wand-probe-ok = o teste de conexão com o Wand funcionou, mas a solicitação à API falhou por um motivo desconhecido
wand-proxy-missing = a pasta do Wand não tem o GameLauncher.exe, atualize o Wand ou defina a pasta atual dele
wand-proxy-failed = não foi possível preparar o jogo para iniciar sem o anti-cheat
wand-proxy-restart = o anti-cheat do jogo está em execução: feche o jogo e inicie-o com o trainer
wand-service-silent = O serviço do Wand não respondeu, atualize o Wand ou defina a pasta atual dele
wand-service-blocked = Algo neste PC está bloqueando conexões locais. Verifique seu antivírus, VPN ou AdGuard
wand-service-taken = Outro trainer ainda está rodando no jogo: reinicie o jogo e tente de novo
wand-activate-unsupported = este trainer precisa do modo de carregamento próprio do Wand, que ainda não é suportado
wand-trainer-file-missing = arquivo do trainer não encontrado (404): abra o jogo de novo ou execute o trainer uma vez no Wand

## Panel

panel-drawer-close = Fechar
panel-enter-fullscreen = Entrar em tela cheia
panel-exit-fullscreen = Sair da tela cheia
panel-search-clear = Limpar a busca
panel-link-open = Online
panel-link-connecting = Conectando
panel-link-lost = Offline
panel-connection-title = Conexão
panel-connection-pairing = Para parear outro dispositivo, clique no ícone de celular no topo do Impulse e escaneie o QR Code com o dispositivo que quer conectar.
panel-connection-follows = O idioma e o tema seguem os do Impulse.
panel-connection-address = PC
panel-connection-link = Conexão
panel-connection-since = Desde
panel-link-lost-body = Conexão perdida. Os mods aguardam até o Impulse responder de novo.
panel-placeholder-refused = Falha no pareamento
panel-placeholder-refused-body = O código já foi usado, expirou ou atingiu o limite de tentativas. Escaneie o QR Code do Impulse de novo.
panel-placeholder-outdated = Recarregue a página
panel-placeholder-outdated-body = O Impulse foi atualizado. Recarregue a página para continuar.
panel-placeholder-reload = Recarregar
panel-placeholder-offline = Sem conexão
panel-offline-step-1 = Abra o Impulse no seu PC.
panel-offline-step-2 = Clique no botão de celular na barra de título.
panel-offline-step-3 = Ative o acesso pelo celular e escaneie o QR Code.
panel-offline-step-4 = Mantenha este dispositivo na mesma rede.
panel-placeholder-connecting = Conectando ao Impulse
panel-placeholder-pick = Escolha um jogo
panel-placeholder-pick-body = Abra a biblioteca e escolha um jogo.
panel-placeholder-browse = Abrir a biblioteca
panel-library-title = Biblioteca
panel-library-count = { $count ->
    [0] { $count } jogos
    [one] { $count } jogo
   *[other] { $count } jogos
}
panel-library-search = Buscar jogos
panel-library-playing = Em jogo
panel-library-favorites = Favoritos
panel-library-all = Todos os jogos
panel-library-live = Ativo
panel-library-no-match = Nenhum jogo encontrado para “{ $query }”
panel-library-empty = A biblioteca está vazia.
panel-game-start = Iniciar o jogo e o trainer
panel-game-stop = Parar o trainer
panel-game-favorite = Adicionar aos favoritos
panel-game-unfavorite = Remover dos favoritos
panel-run-idle = Trainer parado
panel-run-starting = Iniciando
panel-run-live = Trainer ativo
panel-run-stopping = Parando
panel-run-failed = Falhou
panel-run-start = Iniciar
panel-run-attach = Conectar
panel-run-stop = Parar
panel-session = Sessão
panel-session-on = { $on }/{ $toggles } ativos
panel-sheet-none = Ainda sem trainer
panel-sheet-none-body = Este jogo ainda não tem trainer. Quando sair um, o Impulse avisa na biblioteca.
panel-sheet-pending = Carregando a lista de mods
panel-sheet-failed = Lista de mods não baixada
panel-sheet-search = Buscar mods
panel-sheet-start-first = Inicie o jogo para usar os mods.
panel-sheet-no-match = Nenhum mod encontrado para “{ $query }”
panel-sheet-refused = { $count ->
    [one] 1 mod não foi aplicado: o trainer pode não servir para esta versão do jogo
   *[other] { $count } mods não foram aplicados: o trainer pode não servir para esta versão do jogo
}
panel-sheet-refused-body = Eles ficam marcados abaixo durante esta sessão.
panel-sheet-matches = { $count ->
    [0] { $count } resultados
    [one] { $count } resultado
   *[other] { $count } resultados
}
panel-section-mods = { $count ->
    [0] { $count } mods
    [one] { $count } mod
   *[other] { $count } mods
}
panel-section-unsupported = { $count } sem suporte: { $kinds }
panel-section-unsupported-found = { $count } sem suporte
panel-cheat-pin = Fixar { $name }
panel-cheat-unpin = Tirar { $name } dos fixados
panel-cheat-keys = Atalhos: { $keys }
panel-cheat-collections = Coleções: { $names }
panel-off = Off
panel-on = On
panel-cheat-waits = Ative { $name } primeiro
panel-cheat-unsupported = Sem suporte
panel-cheat-refused = Não aplicado
panel-cheat-sent = Enviado: { $value }
panel-cheat-game = Jogo: { $value }
panel-actions-reset = Resetar
panel-collections-all = Todos
panel-collections-activate = Ativar
panel-collections-off = Desativar
panel-collections-empty = Nenhum mod aqui ainda
panel-reset-title = Desativar todos os mods?
panel-reset-body = Todos os mods são desativados agora. Fixados e coleções continuam salvos.
panel-cancel = Cancelar
panel-control-press = Ativar
panel-control-apply = Aplicar
panel-control-add = Adicionar
panel-control-choose = Escolher…
panel-control-send = Enviar
panel-control-value-placeholder = valor
panel-control-text-placeholder = texto
panel-control-bytes-placeholder = bytes hex
panel-control-staged = Não aplicado
panel-control-value = { $name }: valor
panel-control-decrease = Diminuir { $name }
panel-control-increase = Aumentar { $name }
panel-control-no-options = Sem opções
panel-notes = Avisos
panel-note-dismiss = Fechar
panel-scan = Escanear QR Code
panel-map = Mapa
panel-map-loading = Carregando o mapa
panel-map-failed = Não foi possível carregar o mapa
panel-map-retry = Tentar de novo
panel-map-missing = Faltam partes do mapa
panel-map-browse = Locais
panel-map-search = Buscar locais e grupos
panel-map-search-in = Buscar neste grupo
panel-map-view = Ver
panel-map-view-count = { $view } ({ $count })
panel-map-built-in = Integradas
panel-map-my-views = Minhas visualizações
panel-map-everything = Tudo
panel-map-nothing = Nada
panel-map-custom = Personalizado
panel-map-unlisted = Visualização salva
panel-map-changed = Alterada
panel-map-found = Achados
panel-map-unfound = Pendentes
panel-map-found-in = Achados · { $group }
panel-map-progress = { $done } / { $total } · { $percent }%
panel-map-on-map = No mapa
panel-map-show-only = Mostrar só este
panel-map-teleportable = Só teleportáveis
panel-map-my-pins = Meus marcadores
panel-map-pack-pins = Marcadores de pacotes
panel-map-manage = Mostrar grupos ocultos e vazios
panel-map-matches = Mostrar só grupos com resultados
panel-map-layers = Camadas
panel-map-style = Estilo do mapa
panel-map-labels = Nomes no mapa
panel-map-regions = Regiões
panel-map-clusters = Agrupar marcadores
panel-map-groups = Grupos
panel-map-empty = Nenhum local encontrado
panel-map-zoom-in = Aproximar
panel-map-zoom-out = Afastar
panel-map-tilt = Inclinar
panel-map-fit = Redefinir visão
panel-map-card-failed = Não foi possível carregar os detalhes
panel-map-photo = Foto
panel-map-photo-failed = Não foi possível carregar esta foto
panel-map-mine = Meu marcador
panel-map-above = Acima do solo
panel-map-below = Abaixo do solo
panel-map-stack = Locais aqui
panel-map-next = Próximo
panel-map-previous = Anterior
panel-map-track = Rastrear
panel-map-stop = Parar
panel-map-follow = Seguir jogador
panel-map-unfollow = Parar de seguir
panel-map-teleport = Teleportar
panel-map-teleport-confirm = Teleportar para { $name }?
panel-map-start = Trainer parado
panel-map-teleport-done = Teleportado
panel-map-no-fix = Aguardando posição do jogador
panel-map-no-height = Altura do jogador indisponível
panel-map-refused = Falha na ação. Confira o mapa no PC.

## Android app

android-pair-title = Parear com seu PC
android-pair-body = No Impulse do seu PC, clique no botão de celular na barra de título e escaneie o QR Code.
android-scan = Escanear QR Code
android-scan-prompt = Aponte para o QR Code no Impulse
android-scan-wrong = Não é um QR Code do Impulse
android-connecting = Conectando ao Impulse
android-unreachable-title = Não foi possível conectar ao Impulse
android-unreachable-body = Confira se o Impulse está aberto com o acesso pelo celular ativado, na mesma rede.
android-retry = Tentar de novo
android-camera-off-title = Sem acesso à câmera
android-camera-off-body = Permita o acesso à câmera nas configurações para escanear o QR Code.
android-network-off-title = Sem acesso à rede local
android-network-off-body = Permita dispositivos por perto nas configurações para alcançar seu PC.
android-settings = Abrir configurações
android-webview-old-title = Atualize o Android System WebView
android-webview-old-body = Esta versão é antiga demais para exibir o painel.
android-update = Atualizar
android-app-update = Há uma nova versão do app
android-app-update-failed = A atualização falhou
android-close = Fechar

## SYNC
sync-title = Mantenha seus mapas em todos os PCs
sync-intro = Entre com o Google uma vez. Os marcadores achados e os que você criou acompanham você em qualquer PC com o Impulse.
sync-connect = Conectar Google Drive
sync-reconnect = Reconectar
sync-waiting = Conclua o login no seu navegador.
sync-open-again = Abrir navegador de novo
sync-cancel = Cancelar
sync-refused = Nada foi conectado.
sync-not-connected = O login não funcionou. Tente de novo.
sync-unreachable = Não foi possível acessar o Google Drive.
sync-note-folder = Só uma pasta oculta do próprio Impulse no seu Drive. Seus outros arquivos ficam fora de alcance.
sync-note-newest = A alteração mais recente prevalece, marcador por marcador, sem perguntas.
sync-note-disconnect = Desconecte quando quiser. O que foi sincronizado continua neste PC.
sync-kept = Sincronizado
sync-kind-maps = Progresso nos mapas e marcadores
sync-kind-maps-hint = marcadores achados, seus marcadores, grupos, ícones
sync-kind-files = Imagens e clipes
sync-kind-files-hint = as mídias dos seus marcadores
sync-kind-keys = Atalhos
sync-kind-keys-hint = os do app e os de cada trainer
sync-connected = Google Drive, conectado
sync-disconnect = Desconectar
sync-state-synced = Sincronizado
sync-state-synced-now = Sincronizado agora mesmo
sync-state-synced-minutes = Sincronizado há { $n } min
sync-state-synced-hours = Sincronizado há { $n } h
sync-state-syncing = Sincronizando
sync-state-unchecked = Ainda não sincronizado
sync-state-offline = Offline
sync-state-signed-out = Entre de novo
sync-state-full = Google Drive cheio
sync-state-failed = Falha na última sincronização
sync-about-synced = verifica a cada poucos minutos e quando você muda algo
sync-about-manual = a sincronização automática está desativada
sync-about-checking = verificando o Google Drive
sync-about-progress = mapa { $done } de { $of }
sync-about-files = imagens e clipes, { $done } de { $of }
sync-about-writing = salvando no Google Drive
sync-about-offline = as alterações esperam aqui até a rede voltar
sync-about-offline-manual = pressione Sincronizar agora quando a rede voltar
sync-about-failed = tentando de novo em alguns minutos
sync-about-failed-manual = pressione Sincronizar agora para tentar de novo
sync-about-unchecked = pressione Sincronizar agora para enviar o que mudou aqui
sync-about-pending = a primeira verificação ainda não rodou
sync-signed-out-title = O Google não aceita mais o login salvo.
sync-signed-out-hint = Nada se perdeu: as alterações aguardam neste PC.
sync-full-title = O Google Drive está cheio.
sync-full-hint = Nada sincroniza até haver espaço.
sync-files-full-hint = Imagens e clipes aguardam espaço. Progresso e marcadores continuam sincronizando.
sync-now = Sincronizar agora
sync-in-drive = No Google Drive
sync-in-drive-hint = tudo o que o Impulse guarda lá
sync-in-drive-of = tudo o que o Impulse guarda lá, dos seus { $size }
sync-auto = Sincronizar automaticamente
sync-auto-hint = ao alterar algo, ao iniciar e a cada poucos minutos
sync-stays = Fica em cada PC: câmera e visualização, instalações, janela.
sync-privacy = Política de privacidade

## Table search

# your-tables-find = Find tables
# your-tables-get-finder = Get a plugin that finds them
# your-tables-none-hint = { $about } A plugin can look for one on the sites players use.
# discovery-hint = { $count ->
#     [one] The name goes to the site below, through { $plugin }. Nothing else does.
#    *[other] The name goes to the { $count } sites below, through { $plugin }. Nothing else does.
# }
# discovery-query = Name of the game
# discovery-col-table = Table
# discovery-col-version = For version
# discovery-col-date = Date
# discovery-col-site = Site
# discovery-site-found = { $count ->
#     [one] { $count } found
#    *[other] { $count } found
# }
# discovery-site-none = Nothing there
# discovery-site-wait = { $minutes ->
#     [one] Busy, again in { $minutes } minute
#    *[other] Busy, again in { $minutes } minutes
# }
# discovery-site-closed = Lets no programs in
# discovery-site-open = Open
# discovery-unchecked = Impulse does not check what a table does. Your Cheat Engine runs its scripts.
# discovery-add = Add
# discovery-added = Added
# discovery-in-library = { $file } is in your tables
# discovery-use = Use it for { $game }
# discovery-search = Search
# discovery-long = Sites often use a shorter name. Try { $name }, or import a file you have.
# discovery-loading = Looking for tables…
# discovery-downloading = Downloading table…
# discovery-empty = No site has a table under this name
# discovery-unavailable = Enable the tables engine to import a table.

# plugins-draft = Draft
# plugins-draft-hint = Runs a plugin from your folder and reloads it on every save, for this session only. You approve its access first.
# plugins-watch = Watch a folder
# plugins-digest = Digest
# plugins-watch-warning = Whoever can change this folder can run code with this access
# plugins-watch-approve = Approve and watch
# plugins-watching = Watching for this session: { $folder }
# plugins-watch-stop = Stop watching
# plugins-watch-review = Watching stopped: the draft asks for more
# plugins-watch-stopped = Watching stopped. Check the plugin and its folder before starting again.

# plugins-by = by { $author }
# plugins-adds = What it adds
# plugins-adds-dock = A dock in the overlay
# plugins-adds-panel = A panel on the game page
# plugins-adds-status = A line in the status bar
# plugins-adds-menu = An entry in a game's menu
# plugins-adds-command = A command in search
# plugins-adds-settings = A page of its own settings
# plugins-adds-looks = { $count ->
#     [one] A look in Appearance
#    *[other] { $count } looks in Appearance
# }
# plugins-adds-effects = Moving effects. They follow your Motion setting: still when reduced, off when none
# plugins-adds-maps = Maps for your games
# plugins-adds-pins = A pin style, on the map and in the game
# plugins-adds-pack = Cheat Engine tables that come with it
# plugins-adds-tables = A search for Cheat Engine tables, on the page of a game that has none
# plugins-adds-home = A full-screen home, in place of the library and the game page
# plugins-adds-session = The session view, in place of Impulse's own
# plugins-adds-found = What marks pins found, in place of Impulse's own
# plugins-adds-search = Results in search
# plugins-adds-background = Runs on a schedule
# plugins-adds-automation = Runs by itself
# plugins-approve-sub = by { $author }, from { $repo }. { $size }.
# plugins-trust = Install only plugins you trust.
# access-none = Asks for nothing
# access-sum-sees = Sees { $what }. It connects to nothing, so nothing leaves this PC.
# access-sum-sends = It can send your data out
# access-sum-sends-what = It reads { $what }, and it connects to { $hosts }. What it reads, it can send there.
# access-group-sends = It can send to { $host }
# access-group-changes = It changes
# access-group-sees = It sees
# access-group-connects = Connects to
# access-group-also = Also
# access-read-games = Your list of games: names, favorites, how many mods
# access-read-game = Which game is open
# access-read-run = Whether a game is running
# access-read-sheet = The open game's mods and collections
# access-read-values = The values you set in mods
# access-read-map = Which map is open and how much is found
# access-read-player = Where you are in the game, while a map shows it
# access-read-settings = Two settings: the banner and the trainer filter
# access-sees-games = Sees your list of games: names, favorites, how many mods
# access-sees-game = Sees which game is open
# access-sees-run = Sees whether a game is running
# access-sees-sheet = Sees the open game's mods and collections
# access-sees-values = Sees the values you set in mods
# access-sees-map = Sees which map is open and how much is found
# access-sees-player = Sees where you are in the game, while a map shows it
# access-sees-settings = Sees two settings: the banner and the trainer filter
# access-write-favorite = Adds and removes favorites
# access-write-selection = Opens a game's page, leaves a full-screen home and looks for games again
# access-write-collection = Turns collections on and off in a running game
# access-write-value = Changes mods in a running game
# access-write-found = Marks pins as found
# access-write-setting = Changes those two settings
# access-run = Starts games you press
# access-event-pin = Acts when a pin is found
# access-background = Runs on a schedule while Impulse is open
# access-storage = Keeps up to { $size } of its own data
# access-hosts = Connects to { $hosts }
# access-links = Opens links to { $hosts } in your browser
# plugins-update-title = Update { $name }?
# plugins-update-sub = from { $old } to { $new }, by { $author }, from { $repo }. { $size }.
# plugins-update-more = It asks for more: now it can send your data out
# plugins-group-new = New access
# plugins-group-before = As before
# plugins-group-parts = Parts
# plugins-gone = Gone
# plugins-update-keep = Keep { $version }
# plugins-update-approve = Approve and update
# plugins-watch-title = Watch { $name } for this session?
# plugins-watch-private = Impulse reloads what is saved there without asking again. Use a private folder, not a shared or synced one.
# access-table = Sees the game name you search for
# access-query = Sees what you search for
# access-found = Sees pins while you play to mark them as found
# access-search-out = Searching sends the game name you type to the sites below. It sees nothing else of yours.
# access-sum-empty = Asks for nothing. It reads nothing and connects to nothing.
# access-sum-changes = { $what }. It connects to nothing.
# access-sum-both = { $what }. It also sees { $reads }. It connects to nothing.
# access-event-live = Acts when mods go live
# access-event-end = Acts when a session ends
# plugins-trust-site = Install it only if you trust the author and the site.
# plugins-no-author = Author not named
# plugins-watch-foot = If its access changes, watching stops and asks.
# plugins-update-foot = { $version } stays as it is if you leave it.
# plugins-what-changed = What changed
# plugins-local = This PC
# plugins-path = Folder
# plugins-item = { $place }: { $title }

# plugins-kind-all = All
# plugins-kind-themes = Themes
# plugins-kind-interface = Interface
# plugins-kind-maps = Maps
# plugins-kind-tables = Tables
# plugins-kind-automation = Automation
# plugins-kind-pins = Pin styles
# plugins-kind-tools = Tools
# plugins-place-home = Home
# plugins-place-session = Session
# plugins-place-found = Found pins
# plugins-place-page = On the game page
# plugins-place-overlay = In the overlay
# plugins-place-status = In the status bar
# plugins-place-menu = Game menu
# plugins-place-command = Commands
# plugins-place-background = Schedule
# plugins-place-search = Search
# plugins-place-settings = Settings

# plugins-browse = Browse plugins
# plugins-search = search by name, author or text
# plugins-count = { $count ->
#         [one] One plugin
#        *[other] { $count } plugins
#     }
# plugins-count-of = { $shown } of { $count }
# plugins-sort-name = By name
# plugins-sort-new = Newest first
# plugins-kind-more = More { $count }
# plugins-repo-all = All repositories
# plugins-works-here = Works here
# plugins-none-match = Nothing matches { $query }
# plugins-none-match-hint = { $count ->
#         [one] One repository was searched.
#        *[other] { $count } repositories were searched.
#     } A plugin from elsewhere can be added by its link.
# plugins-offline-copy = Offline. This is the copy from { $when }.
# plugins-repo-stale = { $name } did not answer. Its copy is from { $when }.
# plugins-no-description = No description
# plugins-no-readme = The author wrote no description
# plugins-not-stated = Not stated
# plugins-about = About
# plugins-changes = { $count ->
#     [0] Changes
#    *[other] Changes { $count }
#     }
# plugins-settings = Settings
# plugins-size = Size
# plugins-license = License
# plugins-source = Source
# plugins-support = Author
# plugins-can = What it can do
# plugins-looks = Looks / { $count }
# plugins-needs-app = Needs Impulse { $version }, this is { $current }
# plugins-needs-app-older = Version { $version } of this plugin still works here.
# plugins-withdrawn = { $repo } withdrew { $version } on { $date }
# plugins-withdrawn-reason = Its reason: { $reason }. Impulse turned it off here.
# plugins-two-repos = Two repositories have it
# plugins-follow = Use this one
# plugins-followed = Followed
# plugins-download-progress = { $done } of { $size }
# plugins-next-theme = Installed. Its look is not on yet
# plugins-next-place = Installed. Impulse's own { $place } is still in place
# plugins-next-tables = { $name } works now
# plugins-use = Use it
# plugins-show-where = Show me where
# plugins-not-now = Not now
# plugins-fail-network = Nothing was downloaded
# plugins-fail-hash = The file is not the one the repository listed
# plugins-fail-manifest = Its manifest has a mistake
# plugins-report = Report to copy
# plugins-tab-installed = Installed
# plugins-tab-places = Places
# plugins-tab-repos = Repositories
# plugins-tab-authors = For authors
# plugins-add = Add
# plugins-update = Update
# plugins-count-themes = { $count ->
#         [one] One theme
#        *[other] { $count } themes
#     }
# plugins-looking = Looking at what is there
# plugins-looking-hint = Impulse reads the list from { $host }. Nothing about you is sent.
# plugins-reading = Reading { $name }
# plugins-open = Open
# plugins-off = Turn off
# plugins-older = Install { $version }
# plugins-needs = Needs { $version }
# plugins-not-linux = Not on Linux
# plugins-not-windows = Not on Windows
# plugins-withdrawn-label = Withdrawn
# plugins-stale = Its repository did not answer
# plugins-offline = No connection
# plugins-offline-detail = Installed plugins work as they are. New ones and updates wait for the network.
# plugins-empty-catalog = No plugins in these repositories
# plugins-clear-search = Clear the search
# plugins-by-link = Add by link
# plugins-grid-back = All themes
# plugins-percent = { $count } %
# plugins-away = { $host } did not answer.
# plugins-interrupted = The download stopped at { $done }. Nothing was installed.
# plugins-no-space = No room on drive { $drive }
# plugins-space = It needs { $needed }, { $free } is free.
# plugins-bad-file = Impulse threw it away. Nothing was installed. The author may have replaced it a moment ago.
# plugins-again = Read the repository again
# plugins-failed = The plugin was not installed
# plugins-notes = The same settings are in Settings, Plugins, { $name }.
# plugins-yours = Yours
# plugins-next-fill = One thing to fill in before it works
# plugins-came-from = Comes from
# plugins-from-installed = { $from }, installed { $installed }
# plugins-from-checked = { $from }, installed { $installed }, checked { $checked }
# plugins-other-hint = Using the other one installs its copy of this plugin. You approve it first, and keep your settings.
# plugins-none-here = Nothing here works on this PC
# plugins-details = Details
# plugins-nothing-read = No repository answered
# plugins-next-use = Use in place of Impulse's own
# plugins-no-date = Date not stated
# plugins-support-link = Support
# plugins-no-readme-hint = What it adds and what it can do is shown above.

# plugins-own = Impulse's own
# plugins-repo-skipped = { $count ->
#         [one] One entry cannot be read
#        *[other] { $count } entries cannot be read
#     }
# plugins-repo-line-skipped = { $line }. { $count ->
#         [one] One entry cannot be read:
#        *[other] { $count } entries cannot be read:
#     }
# plugins-repo-why = see why
# plugins-file-at = { $file }, line { $line }, column { $column }
# plugins-field = { $field } is not a field.
# plugins-field-hint = { $field } is not a field. Did you mean { $near }?

# plugins-trying = Trying { $name }
# plugins-trying-hint = Yours comes back unless you keep this one
# plugins-try-keep = Keep
# plugins-try-back = Back to { $look }
# look-in-use = In use
# look-yours = Yours
# look-more = More themes
# look-effects = Its effects move with Motion, now { $motion }. Reduced keeps them still, None takes them away.
# look-by-impulse = Impulse
# look-browse = In Browse

# plugins-none-hint = A plugin adds to Impulse or takes the place of a part of it: a look, a home, maps, a search for tables. You see what it can do before it is installed.
# plugins-add-file = Add from a link or a file
# plugins-updates = { $count ->
#         [one] One update
#        *[other] { $count } updates
#     }
# plugins-updates-ask = { $count ->
#         [one] One asks for more access
#        *[other] { $count } ask for more access
#     }
# plugins-check = Check now
# plugins-checked = Checked { $when }
# plugins-update-all = Update all
# plugins-review = Review
# plugins-out = { $version } is out. Nothing new in access
# plugins-out-asks = { $version } is out and asks for more access
# plugins-updating = { $count ->
#         [one] Updating one plugin
#        *[other] Updating { $count } plugins
#     }
# plugins-updated = { $count } updated
# plugins-updated-row = Updated to { $version } just now
# plugins-whats-new = What's new
# plugins-on-not-in-place = On, but Impulse's own { $place } is in place
# plugins-one-at-a-time = One at a time
# plugins-one-hint = Turning one on turns the other off
# plugins-order = Order
# plugins-approved-on = You approved this on { $date }
# plugins-saved = Saved data
# plugins-clear-off = Turn it off to clear
# plugins-files = Files
# plugins-open-folder = Open the folder
# plugins-other-repos = Other repositories
# plugins-remove-title = Remove { $name }?
# plugins-remove-body = Its files go from this PC, { $size }.
# plugins-remove-keep = Keep its settings and saved data
# plugins-remove-keep-hint = { $size }. They are there if you install it again.
# plugins-stopped = Stopped after { $count } failures in a row, { $when }
# plugins-stopped-title = It stopped after { $count } failures in a row
# plugins-turn-on-again = Turn on again
# plugins-write-author = Write to the author
# plugins-changed = Its files are not the ones you approved
# plugins-reinstall = Install { $version } again
# plugins-safe-title = This start runs without plugins
# plugins-safe-hint = The last start did not finish. { $name } was starting when Impulse closed, so it may be the reason.
# plugins-safe-rest = Turn { $name } off, start the rest
# plugins-safe-all = Start all
# plugins-waits = Waits for the next start
# plugins-offline-hint = Installed plugins work. Last checked { $when }.
# plugins-on-pc = On this PC
# plugins-page = Its page
# plugins-part-position = { $place }, { $position } of { $count }
# plugins-no-update = Up to date
# plugins-always = Always
# plugins-see = See plugins
# plugins-no-start = The last start did not finish. You can start the plugins again here.
# plugins-save-first = It asks what to do with its settings and saved data
# plugins-faults = What failed
# plugins-disabled = Not running
# plugins-copy = Copy
# plugins-offline-label = Offline
# plugins-moving = position
# plugins-mods = Mods
# plugins-more-menu = More actions
# plugins-update-wait = Waiting to update
# plugins-home-help = The library and the game page
# plugins-session-help = The card beside the map
# plugins-found-help = What counts as found while you play
# plugins-page-help = Under the map, left to right
# plugins-overlay-help = Top right, downwards
# plugins-status-help = After the state
# plugins-checked-never = Not checked yet
# plugins-on-off = { $name }: on or off

# plugins-add-title = Add a plugin or a repository
# plugins-add-link = Link
# plugins-add-placeholder = owner/name, a GitHub link or an index.json
# plugins-add-look = Look
# plugins-add-looking = Looking at { $host }
# plugins-add-hint = Impulse looks what is there and tells you before it adds anything.
# plugins-add-local = From this PC
# plugins-drop = or drop one on the window
# plugins-drop-now = Drop to add { $file }
# plugins-found-repo = { $name }, a repository
# plugins-found-trust = Whoever runs it decides what it offers. Each plugin still asks you before it is installed.
# plugins-add-repo = Add repository
# plugins-found-one = One plugin, not a repository. Impulse looks at this address for its updates.
# plugins-see-page = See its page
# plugins-found-none = Nothing for Impulse there
# plugins-found-none-hint = The address answers, but it has no index.json and no manifest.json.
# plugins-not-address = This is not an address. Try owner/name, a GitHub link or the address of an index.json.
# plugins-repo-line = { $count ->
#         [one] One plugin
#        *[other] { $count } plugins
#     }, read { $when }
# plugins-repo-silent = Did not answer since { $date }. { $count ->
#         [one] One plugin in the last copy
#        *[other] { $count } plugins in the last copy
#     }
# plugins-repo-moved = It moved to { $address }
# plugins-repo-remove = Remove { $name }?
# plugins-repo-remove-body = { $count ->
#         [one] One plugin from it is installed. It stays and works, and gets no more updates.
#        *[other] { $count } plugins from it are installed. They stay and work, and get no more updates.
#     }
# plugins-direct = Plugins followed by their own address
# plugins-reloaded = Reloaded at { $time }, in { $ms } ms
# plugins-not-loaded = This save did not load: { $count ->
#         [one] one mistake
#        *[other] { $count } mistakes
#     }
# plugins-not-loaded-hint = The save from { $time } keeps running. Impulse tries again on the next save.
# plugins-log = Log
# plugins-check-folder = Check a plugin
# plugins-guide = The author's guide
# plugins-drop-detail = You see what it can do before it is installed.
# plugins-repo-add = Add a repository
# plugins-repo-add-hint = A link to it is enough
# plugins-repo-intro = A repository is a list of plugins at an address. Whoever runs it decides what it offers. Impulse reads it when it checks for updates, and keeps the last copy for when it cannot.
# plugins-repo-known = This repository is already on the list.
# plugins-repo-reread = Read again
# plugins-repo-move = Follow the new address
# plugins-repo-problem = { $entry }, line { $line }: { $why }
# plugins-repo-unread = Not read yet
# plugins-start-rest = Start the rest
# plugins-watch-access = Access you approved
# plugins-guide-hint = The parts a plugin can add, the widgets, six small examples
# plugins-publish-hint = A GitHub repository with an index.json is a repository of plugins. The guide has the file.
# plugins-check-hint = Reads the manifest and says what is wrong. Runs nothing.
# plugins-ok = Nothing to fix
# plugins-show-how = Show me how
# plugins-log-all = All
# plugins-log-warnings = Warnings
# plugins-log-errors = Errors
# plugins-log-clear = Clear
# plugins-level-info = info
# plugins-level-warn = warn
# plugins-level-error = error
# plugins-reloads = Reloads
# plugins-slowest = Slowest draw
# plugins-problems = Problems
# plugins-stay = Stay stopped
# plugins-resume = Review and go on
# plugins-browse-search = Search the repositories you have
# plugins-install-file = Install this file
# plugins-install-local = Impulse does not check for updates to a plugin from a file or folder.

# plugins-publish = Publish
# plugins-slow = { $part }, { $ms } ms of { $max }
# plugins-log-empty = No messages
# plugins-watch-ended = Stopped at { $time }

# plugins-find-copy = From the repository
# plugins-file-listed = The repositories also list a plugin with this ID. Install from there to get updates. The files may differ.
# plugins-not-installed = No changes were made.

# plugins-check-app = Check for app updates
# plugins-see-space = See what takes space
# plugins-my-draft = It is my draft
# plugins-source-stale = You see the copy from { $when }. Installing needs the site back.
# plugins-failed-update = { $version } was not installed. Your version still works.
# plugins-page-missing = This plugin is no longer listed.
# plugins-looks-short = { $count } looks
# plugins-was-starting = Was starting when Impulse closed
# plugins-next-dock = Its dock is in the overlay
# plugins-next-dock-hint = It shows over a running game, in the top right corner.
# plugins-next-panel = Its panel is on the game page
# plugins-next-panel-hint = It shows under the map, for the games it knows.
# plugins-next-status = Its line is in the status bar
# plugins-next-status-hint = It shows at the bottom, after the state.
# plugins-next-settings = Its page is in Settings
# plugins-next-settings-hint = It has a tab of its own there.
# plugins-next-maps = { $count ->
#         [one] One of your games has a map now
#        *[other] { $count } of your games have a map now
#     }
# plugins-next-map-open = Open the map of { $game }
# plugins-next-save = Save and start
# plugins-place-it = Place it
# plugins-where-empty = It has nothing to show there now.


# your-tables-change-failed = The table list could not be changed.
# your-tables-save-failed = The table list could not be saved. The changes are here until you close Impulse.
# your-tables-moved = { $count ->
#     [one] Moved one table
#    *[other] Moved { $count } tables
# }
# your-tables-held = { $name }: stop the running trainer first.
# your-tables-removed = { $name } removed from this game
# your-tables-use-many = { $name } is used now, the others wait in the game's list
# your-tables-reading = Reading
# your-tables-mods-imported = { $mods }, { $when }
# your-tables-mods-code = { $mods }, code { $code }
# your-tables-find-more = Choose from your tables
# discovery-site-unavailable = Unavailable
# discovery-site-searching = Searching…
# discovery-site-until = Busy until { $time }
# discovery-not-table = Not a table
# discovery-games = { $count ->
#     [one] One game
#    *[other] { $count } games
# }

# discovery-by = by { $author }
# discovery-not-said = Not said
# discovery-keep = Keep looking
# discovery-open-page = Open its page
# discovery-short = Search for { $name }
# discovery-dropped = A table you find in the browser can be dropped on this window.
# discovery-runs = Cheat Engine will run it with the game, hidden.
# discovery-pending = Searching, { $count } so far
# discovery-next = More files
# discovery-too-long = This name is too long. Try a shorter name.
# discovery-no-site = Nothing for this game
# discovery-stopped = Stopped
# your-tables-clear = Clear
# your-tables-actions = Actions for { $name }
# your-tables-description = Mods: { $mods }. Code: { $code }. Used by: { $usage }.
# your-tables-in-group = in { $group }
# your-tables-out-of = { $count } of { $total }
# your-tables-delete-linked = { $used ->
#     [one] One of them serves
#    *[other] { $used } of them serve
#     } { $count ->
#     [one] one game
#    *[other] { $count } games
#     }: { $games }.
# your-tables-not-changed = Not changed: { $why }
# your-tables-choose-game = Choose a game
# your-tables-in-progress = { $file }: { $stage }
# your-tables-loading = Reading { $file }…
# your-tables-deleting = Deleting tables…
# your-tables-delete-unused = None of them serve a game now.
# plugins-next-find = Find tables for a game
# plugins-see-approved = See what it could do
# plugins-turned-off = Turned off
# access-data-game = the open game
# access-data-games = your list of games
# access-data-run = session activity
# access-data-sheet = mods and collections
# access-data-values = your mod values
# access-data-map = map progress
# access-data-player = your position in the game
# access-data-settings = banner and trainer filter settings
# access-data-pins = pin activity
# access-data-table = the game name you search for
# access-data-query = your searches
# plugins-next-finder-hint = Type a game's name in the finder to look for tables.
# plugins-numbered = { $name } / { $count }
# plugins-in-place = In place
# plugins-waiting-network = { $version } is known, and waits for the network
# plugins-awaiting-review = { $name } waits for your review
# plugins-no-connections = Connects to nothing
# plugins-changed-detail = { $count } of { $total } files changed on this PC. Impulse does not run them. Your settings stay.
# plugins-watch-kept = The save from { $time } keeps running until you decide or close Impulse.
# plugins-load-failed-at = Not loaded at { $time }
# plugins-read-again = Look again
# plugins-group-removed = Access no longer requested
# plugins-new-parts = New parts
# plugins-watch-changed = Watching stopped: the draft changed
# plugins-watch-id = The draft has a different plugin ID.
