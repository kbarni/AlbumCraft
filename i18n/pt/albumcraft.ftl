# Texto da interface do AlbumCraft, em português (do Brasil).

language-name = Português

## Shared buttons and words

button-ok = OK
button-cancel = Cancelar
button-close = Fechar
button-remove = Remover
button-save = Salvar
add-folder = Adicionar pasta…
scan-again = Analisar novamente

## Settings dialog

settings-title = Configurações
settings-saved-note = As alterações são salvas na hora.

settings-section-interface = Interface
settings-section-folders = Pastas
settings-section-editing = Edição
settings-section-slideshow = Apresentação
settings-section-export = Exportação
settings-section-maps = Mapas
settings-section-storage = Armazenamento
settings-section-ai = Recursos de IA

## Settings > Interface

settings-language = Idioma
settings-language-system = Igual ao sistema ({ $language })
settings-language-note = Outros idiomas podem ser adicionados como arquivos de tradução; veja i18n/ no código-fonte.
settings-theme = Tema
theme-system = Igual ao sistema
settings-style = Estilo
style-calm = Sóbrio
style-bright = Luminoso
settings-style-note = Luminoso adiciona degradês e ícones coloridos.
theme-light = Claro
theme-dark = Escuro

## Dialogs (src/dialogs.rs)

dialog-new-album = Novo álbum
dialog-rename-album = Renomear álbum
dialog-tags = Tags e pessoas
dialog-gallery = Galeria web
dialog-movie = Filme
dialog-about = Sobre o AlbumCraft
dialog-online-maps = Mapas
dialog-faces = Rostos
dialog-print-review = Revisão
dialog-trash = Mover para a lixeira

new-album-name = Nome do álbum:
new-album-adds = { $n ->
    [one] A foto selecionada será adicionada a ele.
   *[other] As { $n } fotos selecionadas serão adicionadas a ele.
}
new-album-create = Criar
rename-album-rename = Renomear

tags-people = Pessoas:
tags-intro = { $n ->
    [one] Tags da foto selecionada. As mudanças valem na hora.
   *[other] Tags das { $n } fotos selecionadas. As mudanças valem na hora.
}
tags-type = Digite uma tag, ou várias separadas por vírgulas
tags-library = Suas tags (um clique coloca ou tira):
tags-none-yet = Ainda não há tags.
tags-chip-remove = { $n ->
    [one] Clique para tirar ({ $n } foto tem)
   *[other] Clique para tirar ({ $n } fotos têm)
}
tags-chip-some = { $n ->
    [one] Só algumas têm: clique para colocar em todas ({ $n } foto tem)
   *[other] Só algumas têm: clique para colocar em todas ({ $n } fotos têm)
}
tags-chip-add = { $n ->
    [one] Clique para adicionar ({ $n } foto tem)
   *[other] Clique para adicionar ({ $n } fotos têm)
}
tags-more = +{ $n } outras: digite para encontrá-las
tags-filter = Procurar uma tag…
tags-manage = Gerenciar tags…
tags-manage-title = Gerenciar tags
tags-manage-intro = Escolha uma tag à esquerda para renomeá-la, juntá-la com outra, colocá-la sob outra tag ou excluí-la.
tags-manage-note = Uma tag mostra também as fotos das tags que estão sob ela. As mudanças valem na hora.
tags-new = Nova tag
tags-create = Criar
tags-create-hint = Uma tag que nenhuma foto tem ainda, por exemplo um grupo para colocar outras tags sob ele
tags-count = { $n ->
    [one] { $n } foto
   *[other] { $n } fotos
}
tags-count-under = { $n ->
    [one] { $n } foto, { $total } com as tags sob ela
   *[other] { $n } fotos, { $total } com as tags sob ela
}
tags-name = Nome
tags-rename = Renomear
tags-merge = Juntar
tags-merge-note = { $tag } já existe: as duas viram uma só tag.
tags-merge-into = Juntar com
tags-merge-hint = As fotos com { $tag } recebem a tag escolhida no lugar
tags-choose = Escolher uma tag…
tags-under = Sob
tags-top = (nível principal)
tags-show = Ver as fotos
tags-delete = Excluir a tag
tags-delete-hint = { $n ->
    [one] Tira de { $n } foto; as tags sob ela sobem
   *[other] Tira de { $n } fotos; as tags sob ela sobem
}
tags-renamed = { $from } renomeada para { $to }
tags-merged = { $from } juntada com { $to }
tags-moved = { $tag } movida
tags-deleted = { $n ->
    [one] { $tag } tirada de { $n } foto
   *[other] { $tag } tirada de { $n } fotos
}
button-done = Pronto
info-all-tags = Todas as tags…
info-all-tags-hint = A janela Tags, com todas as tags da biblioteca
menu-manage-tags = Gerenciar tags…
bar-tags = Tags
bar-tags-hint = Suas tags: um clique mostra as fotos de uma tag
tags-add = Adicionar
tags-proposed = Sugestões:
tags-proposed-hint = Adicionar esta tag (clique direito: não serve)
tags-not-this = Não é “{ $tag }”: não sugerir aqui

gallery-intro = { $n ->
    [one] Uma página web com uma foto e as suas edições, que pode ser aberta em qualquer navegador ou colocada em um serviço de hospedagem.
   *[other] Uma página web com { $n } fotos e as suas edições, que pode ser aberta em qualquer navegador ou colocada em um serviço de hospedagem.
}
gallery-title = Título:
gallery-theme = Tema:
gallery-layout = Disposição:
gallery-size = Tamanho das fotos:
gallery-size-medium = Médio (1280 pixels, arquivos leves)
gallery-size-large = Grande (2048 pixels, para telas grandes)
gallery-captions = Mostrar as legendas
gallery-make = Escolher a pasta e criar…



# $fade and $motion are "yes" or "no"
movie-intro = { $n ->
    [one] Um vídeo de uma foto como na apresentação: { $seconds } s
   *[other] Um vídeo de { $n } fotos como na apresentação: { $seconds } s cada
}{ $fade ->
    [yes] , com transições suaves
   *[no] {""}
}{ $motion ->
    [yes] , com panorâmica e zoom
   *[no] {""}
}.
movie-length = Duração: cerca de { $seconds } s. Altere os tempos e os efeitos na barra da apresentação ou em Configurações.
movie-music = Música
movie-other-music = Outra música…
movie-add-music = Adicionar música…
movie-no-ffmpeg = Esta versão do AlbumCraft foi compilada sem suporte a vídeo, por isso não pode fazer filmes.
movie-make = Escolher o arquivo e criar…
movie-preview = Visualizar como apresentação

# $count is $n written with thousands separators; $size is like "12.5 MB"
trash-question = { $n ->
    [one] Mover a foto rejeitada ({ $size }) para a lixeira?
   *[other] Mover as { $count } fotos rejeitadas ({ $size }) para a lixeira?
}
trash-explain = Os arquivos são removidos de suas pastas. Você pode recuperá-los na lixeira do sistema enquanto ela não for esvaziada.
trash-move = Mover para a lixeira

print-review-remove = Remover essas fotos
print-review-print = Imprimir mesmo assim

about-text = Um organizador de fotos para o computador: navegue pelas suas pastas de fotos, crie álbuns, escolha, rejeite e avalie as fotos, corrija-as e retoque-as, e inicie apresentações.
about-edits = As edições nunca alteram os seus arquivos originais; elas são aplicadas quando você vê ou exporta uma foto.
about-credits = Mapa integrado: Natural Earth (domínio público). Lista de cidades: GeoNames (CC BY 4.0). Mapas online: © colaboradores do OpenStreetMap (ODbL).

first-start-title = Bem-vindo ao AlbumCraft
first-start-intro = Escolha onde estão suas fotos e onde guardar suas notas. Nada é lido antes de você clicar em Começar, e você pode mudar as duas coisas depois nas Configurações.
first-start-library-there = Já existe uma biblioteca do AlbumCraft nesta pasta. Ela será aberta com as pastas e notas salvas nela.
first-start-start = Começar

online-maps-question = Mostrar mapas detalhados da internet?
online-maps-what = O AlbumCraft pode mostrar onde as suas fotos foram tiradas. Com os mapas online, ele baixa mapas do OpenStreetMap e pode procurar endereços quando você informa um lugar.
online-maps-privacy = As suas fotos e os locais delas nunca são enviados. Os servidores de mapas veem o seu endereço de internet, as áreas que você olha e os lugares que você procura.
online-maps-offline = Sem os mapas online, o AlbumCraft usa o seu mapa-múndi e a lista de cidades integrados e não se conecta à internet.
online-maps-later = Você pode mudar isso depois no mapa ou em Configurações (menu principal): Mapas.
online-maps-use = Usar os mapas online
online-maps-builtin = Somente o mapa integrado
faces-question = Encontrar as pessoas nas suas fotos?
faces-what = O AlbumCraft pode encontrar os rostos nas suas fotos e agrupá-los por pessoa, para que você só precise dar um nome a cada grupo.
faces-privacy = Tudo acontece neste computador: nenhuma foto ou rosto é enviado, e o que descreve os rostos fica fora do arquivo da biblioteca e das cópias exportadas.
faces-download = É preciso baixar { $size } (o reconhecedor de rostos); depois a biblioteca é analisada em segundo plano.
faces-later = Você pode mudar isso depois em Configurações (menu principal): Recursos de IA.
faces-yes = Encontrar rostos
faces-not-now = Agora não

## Notices at the bottom of the window

notice-undo = Desfazer
notice-show = Mostrar na pasta
notice-close = Fechar esta mensagem
notice-no-file-manager = Não foi possível abrir o gerenciador de arquivos: { $error }

## Settings dialog sections (src/settings_view.rs)

count-pictures = { $n ->
    [one] { $n } foto
   *[other] { $n } fotos
}

settings-bar = Barra na parte inferior da biblioteca
settings-bar-compact = Compacta: uma única linha, mostrada quando há fotos selecionadas
settings-bar-tray = Bandeja: miniaturas das fotos selecionadas e botões grandes
settings-bar-note = Na barra compacta, os botões perdem o nome quando a janela é estreita. Quando os botões não cabem, a barra rola para o lado.
settings-scroll = Barra de rolagem da biblioteca
settings-scroll-position = Posição: o lugar da alça é o lugar na biblioteca
settings-scroll-speed = Velocidade: a alça fica no meio; quanto mais a arrasta para cima ou para baixo, mais rápido a biblioteca rola
settings-scroll-note = A alça tem sempre altura suficiente para ser agarrada. No modo Velocidade volta ao meio ao soltar; a roda do rato e as teclas funcionam como de costume.
settings-thumb-size = Tamanho das fotos na biblioteca
settings-updates = Atualizações
settings-updates-at-start = Procurar atualizações ao iniciar o AlbumCraft
settings-updates-note = Este é o AlbumCraft { $version }. A busca pergunta ao GitHub qual é a versão mais recente; nada mais é enviado. Se houver uma, você escolhe se quer instalá-la.
settings-updates-check-now = Procurar agora

settings-folders-intro = A biblioteca mostra as fotos dessas pastas e de suas subpastas onde elas estão: nada é copiado nem movido. Para copiar fotos de um cartão de memória ou de uma câmera, use Importar.
settings-folders-none = Nenhuma pasta ainda: fotos de exemplo são mostradas no lugar.
settings-folders-rescan-hint = Procurar agora fotos novas, alteradas e excluídas
folders-title = Pastas da biblioteca
folders-intro = Escolha quais pastas e subpastas a biblioteca mostra.
folders-safe = Os seus ficheiros ficam onde estão: nada é copiado, movido ou apagado.
folders-reading = A ler as pastas…
folders-search = Procurar uma pasta
folders-truncated = Há demasiadas pastas: só as primeiras 20 000 são listadas.
folders-legend-on = Mostrada
folders-legend-partial = Mostrada em parte
folders-legend-off = Excluída
folders-summary = { $roots ->
    [one] 1 pasta da biblioteca
   *[other] { $roots } pastas da biblioteca
} · { $out ->
    [0] nada excluído
    [one] 1 subpasta excluída
   *[other] { $out } subpastas excluídas
}
folders-note = Uma pasta desmarcada não é mostrada na biblioteca, com tudo o que contém; as suas notas sobre as fotos mantêm-se. As novas subpastas seguem a escolha da pasta onde estão.
folders-reread-hint = Ler de novo as pastas do disco
folders-save = Guardar
folders-saved = As pastas da biblioteca foram alteradas.
folders-root-on-hint = Desmarcar para retirar esta pasta da biblioteca
folders-root-off-hint = Marcar para manter esta pasta na biblioteca
folders-on-hint = Desmarcar para excluir esta pasta da biblioteca, com tudo o que contém
folders-off-hint = Marcar para mostrar esta pasta na biblioteca
folders-badge-removed = Retirada
folders-badge-off = Excluída
settings-folders-left-out = { $n ->
    [one] 1 subpasta está excluída.
   *[other] { $n } subpastas estão excluídas.
}
settings-folders-manage = Escolher pastas…
settings-folders-manage-hint = Adicionar pastas à biblioteca e marcar as subpastas a mostrar
hot-title = Pasta vigiada
hot-intro = Uma pasta vigiada para novas fotos, por exemplo aquela onde uma câmara ligada grava as fotografias: aparecem na biblioteca assim que são escritas.
hot-watch = Vigiar a pasta
hot-none = Nenhuma pasta escolhida.
hot-choose = Escolher…
hot-choose-title = Escolher a pasta vigiada
hot-show = Abrir cada nova foto
hot-show-hint = Mostrar a foto mais recente no visualizador assim que chega
hot-added-to-library = { $path } foi adicionada à biblioteca.
hot-left-out = Essa pasta está excluída da biblioteca: marque-a primeiro em Escolher pastas….
hot-new = { $n ->
    [one] Nova foto: { $name }
   *[other] { $n } novas fotos, a última { $name }
}

settings-edit-opens = A aba Editar abre em
settings-edit-basic = Básico: correções com um clique e ferramentas
settings-edit-advanced = Avançado: os controles deslizantes
settings-info-panel = Painel de informações
settings-info-show = Mostrar o painel de informações no editor (I)

settings-timing = Tempos
settings-next-after = Próxima foto após
settings-note-paused = A barra de espaço pausa a apresentação; ← e → permitem navegar.
settings-note-manual = Cada foto permanece na tela até você passar para a próxima com → ou com os botões. O visualizador em tela cheia (F11) continua avançando sozinho.
settings-effects = Efeitos
settings-fade = Transição suave entre as fotos
settings-motion = Panorâmica e zoom lentos
settings-motion-subtle = Sutil
settings-motion-medium = Médio
settings-captions = Mostrar as legendas
settings-viewer-note = O visualizador em tela cheia (F11 no editor) sempre começa sem transição suave e sem panorâmica e zoom.
settings-music = Música
settings-music-play = Tocar música durante as apresentações
settings-music-another = Escolher outra…
settings-music-choose = Escolher música…
settings-movies-note = Os filmes feitos com fotos também usam essas configurações.

settings-export-note = Com o que a tela Exportar começa.
settings-export-size = Tamanho das fotos
settings-export-quality = Qualidade JPEG
settings-export-info = Informações nas cópias
settings-export-gps = Incluir o local da foto (GPS)
settings-export-gps-hint = Desative antes de compartilhar fotos se não quiser que outras pessoas vejam o local.
settings-export-exif = Incluir os dados da câmera (EXIF)
settings-export-exif-hint = Câmera, lente, exposição e data da foto, copiados do arquivo original. O local segue a configuração acima.
settings-creator = Autor
settings-creator-hint = Seu nome
settings-copyright = Direitos autorais
settings-copyright-hint = © Seu nome
settings-credit-note = Gravados em cada cópia (EXIF), no lugar dos do original. As cópias enviadas por e-mail também seguem essas configurações. A assinatura ou o logotipo é escolhido na tela Exportar.

settings-maps-online = Mapas online
settings-maps-use = Usar os mapas online (OpenStreetMap)
settings-maps-note = Mapas detalhados e busca de endereços. As suas fotos e os locais delas nunca são enviados; os servidores de mapas veem o seu endereço de internet, as áreas que você olha e os lugares que você procura. Desativado: somente o mapa-múndi e a lista de cidades integrados, e nenhuma conexão com a internet.
settings-maps-tiles = Blocos de mapa baixados
settings-maps-tiles-after = Os blocos de mapa são baixados novamente quando necessário.

settings-notes = Suas anotações
settings-notes-note = Anotações, legendas, tags, edições e álbuns ficam em um único arquivo; os seus arquivos de fotos nunca são alterados.
settings-library-change = Mudar de pasta…
settings-library-change-hint = Guardar o arquivo da biblioteca em outra pasta, por exemplo ao lado das suas fotos
settings-library-default = Voltar à pasta padrão
settings-library-default-hint = Guardar de novo o arquivo da biblioteca na pasta do AlbumCraft
settings-library-note = Numa pasta que você escolher, o arquivo se chama albumcraft-library.json. Se a pasta já tiver um, o AlbumCraft oferece abri-lo.
settings-library-portable = Guarde-o na sua pasta de fotos e os dois ficam juntos: você pode mover essa pasta, restaurá-la de um backup ou abri-la em outro computador, e o AlbumCraft encontra as fotos de novo.
settings-library-moved = A biblioteca agora é salva em { $path }
settings-library-move-failed = Não foi possível mover a biblioteca: { $error }
settings-library-open-failed = Não foi possível abrir essa biblioteca: { $error }
settings-library-opened = Biblioteca aberta de { $path }
dialog-library-there = Já existe uma biblioteca aí
library-there-text =
    Essa pasta já contém uma biblioteca do AlbumCraft:
    { $path }

    Abri-la no lugar da atual?
library-there-current = A biblioteca atual fica como está, em { $path }.
library-there-open = Abrir essa biblioteca
settings-thumbs = Miniaturas
settings-thumbs-after = As miniaturas são refeitas a partir das fotos quando necessário (mais lento por um tempo).
cache-on-disk = { $size } no disco
cache-measuring = Medindo…
cache-empty = Esvaziar

settings-ai-soon = Ainda não disponível. Previsto:
settings-ai-faces = Rostos
settings-ai-faces-text = detectar os rostos e agrupá-los por pessoa; quem dá nome aos grupos é você. Um download de cerca de 10 a 40 MB.
settings-ai-search = Busca inteligente
settings-ai-search-text = encontrar fotos descrevendo-as (“neve”, “bolo de aniversário”). Leve (inglês, cerca de 100 MB) ou multilíngue (cerca de 400 MB).
settings-ai-tags = Sugestões de tags
settings-ai-tags-text = tags sugeridas com base no conteúdo da foto.
settings-ai-intro = Encontrar rostos, buscar descrevendo uma foto, sugerir marcadores. Tudo é calculado neste computador: nenhuma foto, rosto ou texto de busca é enviado a lugar nenhum. As redes de que esses recursos precisam só são baixadas quando você pede, das versões publicadas do AlbumCraft.
settings-ai-unavailable = Esta versão do AlbumCraft não consegue executar redes: esses recursos não estão disponíveis nela.
settings-ai-library-missing = O arquivo { $file } que acompanha o AlbumCraft não foi encontrado junto ao programa, que por isso não consegue executar redes: esses recursos não estão disponíveis. Instalar o AlbumCraft de novo o restaura.
settings-ai-networks = Redes
settings-ai-pack-size = { $size }  ·  licença: { $licence }
settings-ai-remove = Remover
settings-ai-enable = Usar os recursos de IA
settings-ai-enable-hint = Análise da biblioteca em segundo plano, busca inteligente, Mais fotos parecidas e tags sugeridas
settings-ai-off-note = Os recursos de IA estão desativados: nenhuma rede é carregada ou executada e a biblioteca não é analisada. As redes baixadas e o que já foi encontrado ficam neste computador.
settings-ai-other-kept = { $pack } ainda está neste computador ({ $size })
settings-ai-remove-hint = Remover as redes deste computador. O que foi encontrado nas suas fotos é mantido.
settings-ai-downloaded = Baixado
settings-ai-downloading = Baixando… (veja a barra embaixo)
settings-ai-download = Baixar
settings-ai-remove-failed = Não foi possível remover as redes: { $error }
settings-ai-search-uses = A busca inteligente usa
settings-ai-download-task = Baixando { $pack }
settings-ai-analysis = Análise da biblioteca
settings-ai-analysis-text = Cada foto é analisada uma vez, em segundo plano, quando o AlbumCraft não tem mais nada a fazer. Para quando o AlbumCraft fecha e continua na próxima vez que ele abrir.
settings-ai-progress = { $n ->
    [one] { $done } de { $total } foto analisada
   *[other] { $done } de { $total } fotos analisadas
}
settings-ai-progress-paused = { $n ->
    [one] { $done } de { $total } foto analisada (pausada)
   *[other] { $done } de { $total } fotos analisadas (pausada)
}
settings-ai-all-analysed = Todas as fotos estão analisadas.
settings-ai-nothing = Nada a analisar: nenhuma rede foi baixada.
settings-ai-pause = Pausar a análise
settings-faces-enable = Encontrar rostos e agrupá-los por pessoa
settings-faces-enable-hint = Os rostos são encontrados pela análise em segundo plano; a rede Rostos os agrupa por pessoa
settings-faces-privacy = Os dados dos rostos ficam neste computador, fora do arquivo da biblioteca, dos arquivos auxiliares e das cópias exportadas.
settings-faces-without-pack = Sem a rede Rostos, os rostos são encontrados, mas não agrupados por pessoa.
settings-faces-count = Rostos encontrados: { $faces }. Em um grupo: { $grouped }. Grupos de três rostos ou mais: { $groups }.

export-size-original = Tamanho original
export-size-very-large = Muito grande (2560 pixels)
export-size-large = Grande (1600 pixels)
export-size-small = Pequeno, para e-mail (800 pixels)

## Export view (src/export_view.rs)

filter-pictures = Fotos
view-back-editor = Editor
view-back-library = Biblioteca
view-back-hint = Voltar (Esc)

export-title = Exportar
export-count-all = { $n ->
    [one] { $n } foto
   *[other] { $n } fotos
}
export-count-some = { $n } de { $total } fotos
export-select-first = Selecione algumas fotos primeiro.
export-logo-unreadable = O logotipo { $path } não pode ser lido.
export-task = { $n ->
    [one] Exportando { $n } foto
   *[other] Exportando { $n } fotos
}
export-save-into = Salvar em
export-choose-folder = Escolher pasta…
export-choose-folder-hint = Escolher a pasta das cópias
export-safe = Nada é sobrescrito; os originais não são alterados.
export-go = { $n ->
    [one] Exportar { $n } foto
   *[other] Exportar { $n } fotos
}
export-dialog-title = Exportar as fotos para…

export-size = Tamanho
export-size-other = Outro:
export-size-pixels = { " " }pixels
export-size-note = O lado maior. As fotos nunca são ampliadas.
export-format = Formato
export-format-none = Livre (tamanho abaixo)
export-format-note = Cada cópia é recortada nesta forma e ajustada a este tamanho. Arraste a moldura numa imagem para escolher o que fica.
export-format-crop = Recortar na forma
export-format-fit = Ajustar a imagem inteira
export-fit-background = Fundo
export-fit-white = Branco
export-fit-black = Preto
export-fit-custom = Outra cor
export-fit-margin = Margem
export-fit-margin-hint = A borda mínima em cada lado, em porcentagem do lado menor do formato
export-fit-note = Cada cópia mantém a imagem inteira, com a cor de fundo em volta, nesta forma e neste tamanho.
export-leave-out-or-drag = Arraste para mover a moldura; clique para deixar esta imagem de fora
format-youtube-video = Vídeo do YouTube
format-youtube-thumbnail = Miniatura do YouTube
format-instagram-portrait = Instagram vertical
format-instagram-square = Instagram quadrado
format-instagram-landscape = Instagram horizontal
format-instagram-story = Story / reel do Instagram
format-tiktok = TikTok
format-facebook-post = Publicação do Facebook
format-x-post = Publicação do X
format-linkedin-post = Publicação do LinkedIn
format-pinterest-pin = Pin do Pinterest
format-screen-full-hd = Ecrã Full HD
format-screen-4k = Ecrã 4K
export-quality = Qualidade JPEG

export-signature = Assinatura
export-signature-on = Adicionar uma assinatura ou um logotipo
export-sig-text = Texto
export-sig-logo = Imagem (logotipo)
export-logo-other = Outra imagem…
export-logo-choose = Escolher uma imagem…
export-logo-dialog = Imagem do logotipo ou da assinatura
export-logo-note = Um PNG com fundo transparente dá o melhor resultado.
export-sig-text-hint = Seu nome, ou © Seu nome
export-sig-position = Posição
export-sig-size = Tamanho
export-sig-size-hint = Em relação ao lado menor da foto
export-sig-opacity = Opacidade
export-sig-colour = Cor
export-sig-shadow = Sombra
export-sig-shadow-hint = Um leve brilho para que o texto continue legível em qualquer foto

export-info = Informações nos arquivos
export-gps = Local da foto (GPS)
export-gps-hint = Desative antes de compartilhar fotos se não quiser que outras pessoas vejam o local.
export-exif = Dados da câmera (EXIF)
export-exif-hint = Câmera, lente, exposição e data da foto, copiados do arquivo original.
export-creator = Autor
export-creator-hint = Seu nome
export-copyright = Direitos autorais
export-copyright-hint = © Seu nome
export-credit-note = Gravados em cada cópia. A assinatura, o autor e os direitos autorais são lembrados para a próxima vez (também em Configurações, Exportação).

export-left-out = Excluída: clique para exportá-la também
export-leave-out = Clique para excluir esta foto

## Library: top bar, sidebar, grid (src/shell.rs)

nav-all = Todas as fotos
nav-picks = Escolhidas
nav-timeline = Cronologia
nav-timeline-hint = Todas as imagens por mês
timeline-year-only = { $year } · mês desconhecido
timeline-no-date = Sem data
timeline-select = Selecionar estas imagens
timeline-set-date = Definir a data…
timeline-scrubber-hint = Clique ou arraste para ir a um mês; Shift+arrastar mostra só essas datas
timeline-scrubber-hide = Ocultar as datas ao lado das fotos
timeline-scrubber-show = Mostrar as datas ao lado das fotos
timeline-range = { $from } – { $to }
timeline-range-hint = Só as imagens tiradas nesse período. Clique para mudar as datas.
filter-dates = Datas
filter-dates-hint = Mostrar só as imagens tiradas entre duas datas
dates-title = Tiradas entre
dates-all = Todas as datas
dates-none = Nenhuma imagem tem data ainda.
dates-hint = Arraste sobre os meses ou clique num; escolha um ano (Shift acrescenta anos). Shift+arrastar na faixa ao lado das imagens também funciona.
settings-timeline-order = Ordem da cronologia
timeline-newest-first = Mais recentes primeiro
timeline-oldest-first = Mais antigas primeiro
nav-places = Locais
nav-places-hint = Suas fotos em um mapa
nav-albums = Álbuns
nav-people = Pessoas
nav-folders = Pastas
nav-tags = Tags
folders-by-year = Por ano
folders-as-on-disk = Como no disco
settings-folder-view = Lista de pastas
people-hint = Indique as pessoas pela barra de seleção.
count-people = { $n ->
    [one] 1 pessoa
   *[other] { $n } pessoas
}
people-all = Todas as pessoas
people-unnamed = Pessoa sem nome
people-more = { $n ->
    [one] Mais uma pessoa…
   *[other] Mais { $n } pessoas…
}
people-page-off = Os rostos são encontrados e agrupados por pessoa quando o agrupamento de rostos está ligado (Configurações, menu principal: Recursos de IA).
people-page-count = Com nome: { $named }. Ainda sem nome: { $unnamed }. Digite um nome sob um rosto; um nome já dado faz dos dois uma só pessoa.
people-page-analysing = A biblioteca ainda está sendo analisada: mais rostos e pessoas vão aparecer.
people-add-name = Adicionar um nome
people-pictures = { $n ->
    [one] 1 foto
   *[other] { $n } fotos
}
people-show-pictures = Ver as fotos
people-merge-question = { $name } já existe. É a mesma pessoa?
people-merge-yes = Sim, adicionar a { $name }
people-is-it = É { $name }?
people-yes = Sim
people-no = Não
people-merged = Adicionado a { $name }
filter-people = Pessoas
filter-people-any = Com ou sem pessoas
filter-people-with = Com pessoas
filter-people-portrait = Uma pessoa
filter-people-group = Três pessoas ou mais
filter-people-none = Sem pessoas
faces-page-title = Rostos de { $name }
count-faces = { $n ->
    [one] 1 rosto
   *[other] { $n } rostos
}
faces-check = Verificar os rostos
faces-check-hint = Todos os rostos desta pessoa, para corrigir os que não são dela
faces-hide = Ocultar
faces-unhide = Mostrar de novo
faces-hide-hint = Desconhecidos, transeuntes: fora da lista de pessoas (seus rostos continuam agrupados)
faces-show-hidden = Mostrar os grupos ocultos ({ $n })
faces-same-person = A mesma pessoa que { $name }?
faces-same-person-unnamed = A mesma pessoa que esta?
faces-merge = Sim, uma só pessoa
faces-move-to = Mover para…
faces-new-person = Uma nova pessoa
faces-unnamed-n = Pessoa sem nome ({ $n } fotos)
faces-not-this-person = { $n ->
    [one] Não é esta pessoa
   *[other] Não é esta pessoa (estes { $n } rostos)
}
faces-ignore = { $n ->
    [one] Ignorar este rosto
   *[other] Ignorar estes { $n } rostos
}
faces-ignore-hint = Um desconhecido, um cartaz, uma estátua: fora dos grupos
faces-not-a-face = { $n ->
    [one] Não é um rosto
   *[other] Não são rostos ({ $n })
}
faces-corrected = { $n ->
    [one] 1 rosto corrigido
   *[other] { $n } rostos corrigidos
}
faces-selected = { $n ->
    [one] 1 rosto selecionado
   *[other] { $n } rostos selecionados
}
faces-select-all = Selecionar tudo
faces-clear = Limpar
faces-back = Pessoas
faces-hint = Clique nos rostos para selecioná-los, clique direito para corrigir um.
scanning = Procurando fotos…

bar-import = Importar
bar-import-hint = Copiar fotos de um cartão de memória, de uma câmera ou de uma pasta para a sua biblioteca
bar-folders = Pastas
bar-folders-hint = As pastas mostradas na biblioteca, onde elas estão (nada é copiado)
bar-size-hint = Tamanho das fotos
bar-picks-hint = Mostrar somente as fotos escolhidas
bar-hide-rejects = Ocultar as fotos rejeitadas

sort-name = Nome do arquivo
sort-taken = Data da foto
sort-rating = Avaliação
sort-hint = Ordem das fotos: { $order }

filter-any = Todas
filter-any-no-rejects = Todas, exceto as rejeitadas
filter-min = { $n }+
filter-min-no-rejects = { $n }+, exceto as rejeitadas
filter-hint = Filtrar por avaliação; ocultar as fotos rejeitadas
filter-any-rating = Todas as avaliações
filter-or-more = { $rating } ou mais

album-rename = Renomear…
album-delete = Excluir o álbum
album-show-map = Mostrar no mapa
album-slideshow = Reproduzir como apresentação
album-deleted = O álbum “{ $name }” foi excluído. As fotos dele estão intactas.

# smart albums: saved searches that stay up to date
smart-new-title = Novo álbum inteligente
smart-rename-title = Renomear o álbum inteligente
smart-new-note = Contém sempre as fotos que correspondem a esta busca:
smart-save-hint = Salvar esta busca como álbum inteligente, que se mantém atualizado sozinho
smart-text = “{ $text }”
smart-no-rejects = Sem as fotos rejeitadas
smart-edit = Editar a busca…
smart-edit-hint = Alterar a busca deste álbum inteligente
smart-editing = Editando a busca de “{ $name }”
smart-update = Atualizar
smart-duplicate = Duplicar
smart-copy-name = { $name } (cópia)
smart-to-album = Salvar como álbum comum
smart-to-album-hint = Um novo álbum com as fotos encontradas agora; ele não muda sozinho
smart-to-album-done = O álbum “{ $name }” foi criado
smart-delete = Excluir o álbum inteligente
smart-deleted = O álbum inteligente “{ $name }” foi excluído. As fotos dele estão intactas.
smart-empty = Nenhuma foto corresponde à busca deste álbum inteligente.
smart-not-here = Um álbum inteligente busca em toda a biblioteca: clique primeiro em “{ $all }” na barra lateral.
smart-name-person = Dê primeiro um nome a esta pessoa e depois salve a busca.
smart-no-like = Uma busca de fotos semelhantes não pode ser salva como álbum inteligente.
smart-nothing = Escolha primeiro o que procurar: palavras, tags, pessoas, lugares, estrelas ou datas.

empty-scanning = Procurando fotos…
empty-no-match = Nenhuma foto corresponde à sua busca ou ao seu filtro.
empty-album = Este álbum está vazio. Selecione fotos e adicione-as pela barra de seleção.
empty-person = Ninguém foi indicado ainda.
empty-picks = Nenhuma foto escolhida ainda. Passe o mouse sobre uma foto e clique na bandeira dela, ou pressione P.
empty-unreachable = Nenhuma foto foi encontrada nas pastas da sua biblioteca. Se elas estiverem em um disco não conectado, conecte-o e analise novamente.
empty-library = Sua biblioteca está vazia. Importe fotos ou adicione uma pasta que você já tenha.
empty-folders-hint = As pastas mostradas na biblioteca
empty-import = Importar fotos
empty-import-hint = Copiar fotos de um cartão de memória, de uma câmera ou de uma pasta
empty-add = Adicionar uma pasta
empty-add-hint = Mostrar as fotos de uma pasta onde elas estão, sem copiá-las

folder-play-hint = Reproduzir esta pasta como apresentação
folder-edit-hint = Alterar a legenda e a descrição
folder-map-hint = Mostrar esta pasta no mapa
tile-pick-hint = Escolher (P): marcar esta foto como uma das melhores. Escolhidas, na barra lateral, mostra todas elas.
tile-reject-hint = Rejeitar (X): marcar esta foto como uma que você não quer. Nada é apagado: ela fica esmaecida, o filtro pode ocultá-la e o menu pode mover as fotos rejeitadas para a lixeira quando você decidir. X de novo desfaz.

## Library: menus, bars, tray (src/library_view.rs)

rating-none = Sem avaliação
rating-stars = { $n ->
    [one] { $n } estrela
   *[other] { $n } estrelas
}
flag-pick = Escolher
flag-unpick = Desfazer a escolha
flag-reject = Rejeitar
flag-unreject = Desfazer a rejeição
flag-rating = Avaliação
album-new = Novo álbum…
menu-copy-edits = Copiar as edições
menu-paste-edits = Colar as edições
menu-paste-n = { $n ->
    [one] Colar { $n } edição
   *[other] Colar { $n } edições
}
copy-edits-select-one = Selecione apenas uma foto para copiar as edições dela.
menu-import = Importar fotos…
menu-add-folder = Adicionar uma pasta à biblioteca…
menu-folders = Pastas da biblioteca…
menu-scan = Analisar as pastas novamente
menu-select-all = Selecionar tudo
menu-select-none = Limpar a seleção
menu-rotate-left = Girar para a esquerda
menu-rotate-right = Girar para a direita
menu-trash-rejects = Mover as fotos rejeitadas para a lixeira…
menu-trash-rejects-hint = Remover de suas pastas os arquivos das fotos rejeitadas, após confirmação
menu-contact-sheet = Folha de contato…
menu-contact-sheet-hint = Páginas de fotos pequenas com um título e os nomes dos arquivos, para imprimir ou salvar em PDF
menu-undo-edits = Desfazer todas as edições
menu-settings = Configurações…
menu-about = Sobre o AlbumCraft…
menu-check-updates = Procurar atualizações…
menu-exit = Sair
edits-removed = { $n ->
    [one] As edições de { $n } foto foram removidas.
   *[other] As edições de { $n } fotos foram removidas.
}

status-library = Biblioteca: { $folders ->
    [one] { $folders } pasta
   *[other] { $folders } pastas
}, { $pictures ->
    [one] { $pictures } foto
   *[other] { $pictures } fotos
}, { $size } no disco
status-importing = Importando { $done } de { $total }…
status-stop = Parar
status-stop-hint = Parar após a foto atual (as já copiadas permanecem)
task-running = { $label }…
task-stopping = { $label }: parando…
task-cancel-hint = Parar após a foto atual
status-samples = Fotos de exemplo estão sendo mostradas. Use Importar ou Pastas para adicionar as suas.
status-analysis = Analisando fotos { $done } / { $total }
status-analysis-paused = Análise das fotos pausada ({ $done } / { $total })
status-analysis-pause = Pausar
status-analysis-pause-hint = Parar a análise por enquanto. O que foi feito é mantido; ela também para quando o AlbumCraft fecha e continua na próxima vez que ele abrir.
status-analysis-resume = Continuar
status-analysis-resume-hint = Continuar analisando as fotos em segundo plano

selected-count = { $n ->
    [one] { $n } foto
   *[other] { $count } fotos
}
selected-all = { $n ->
    [one] { $pictures } selecionada
   *[other] { $pictures } selecionadas
}
selected-set = { $name } · { $pictures }
fallback-folder = Pasta
fallback-album = Álbum
tray-nothing = Nada selecionado
tray-click = Clique nas fotos para selecioná-las

output-web = Página web
output-web-tip = Criar uma galeria web com essas fotos
output-mail = E-mail
output-mail-tip = Pequenas cópias, anexadas a uma nova mensagem no seu programa de e-mail
output-print = Imprimir
output-print-tip = Imprimir essas fotos (Ctrl+P)
output-export = Exportar
output-export-tip = Salvar cópias editadas em uma pasta
output-collage = Colagem
output-collage-tip = Criar uma colagem ou uma folha de contato
output-movie = Filme
output-movie-tip = Criar um filme

bar-clear-hint = Limpar a seleção (Esc)
bar-pick-hint = Escolher / desfazer a escolha (P): marcar as fotos como as melhores. Escolhidas, na barra lateral, mostra todas elas.
bar-reject-hint = Rejeitar / desfazer a rejeição (X): marcar as fotos como fotos que você não quer. Nada é apagado: elas ficam esmaecidas, o filtro pode ocultá-las e o menu pode mover as fotos rejeitadas para a lixeira quando você decidir. U tira a marca de escolhida ou rejeitada.
stars-hint = Classificação de 1 a 5 estrelas (teclas 1–5; 0 a remove). Um clique na classificação atual a remove.
tile-select-hint = Selecionar esta foto (Ctrl+clique em fotos adiciona à seleção, Shift+clique seleciona um intervalo, Ctrl+A seleciona tudo)
nav-picks-hint = As fotos que você escolheu com a bandeira (P)
bar-hide-rejects-hint = Não mostrar as fotos marcadas como rejeitadas (X). Elas não são apagadas.
bar-to-album-hint = Adicionar estas fotos a um álbum ou a um novo. Você também pode arrastá-las para um álbum na barra lateral.
bar-tag-pictures-hint = Tags e pessoas: adicioná-las a estas fotos ou removê-las
app-menu-hint = Menu: pastas da biblioteca, tags, fotos rejeitadas, configurações (Ctrl+,) e mais
edit-back-hint = Voltar para a biblioteca (Esc)
edit-redo-hint = Refazer a alteração desfeita (Ctrl+Shift+Z ou Ctrl+Y)
bar-rotate-left = Girar para a esquerda (Ctrl+[)
bar-rotate-right = Girar para a direita (Ctrl+])
bar-location = Definir o local: onde essas fotos foram tiradas, em um mapa
bar-to-album = Para um álbum
bar-clear = Limpar

ctx-open = Abrir no editor
ctx-slideshow = Reproduzir a apresentação a partir daqui
ctx-more-like-this = Mais fotos parecidas
ctx-more-like-this-hint = Mostrar as fotos que se parecem com esta
ctx-add-to-album = Adicionar a um álbum
ctx-remove-from-album = Remover do álbum
ctx-tags = Tags e pessoas…
ctx-location = Definir o local…
ctx-export = Exportar…
ctx-show-file = Mostrar no gerenciador de arquivos
ctx-open-default = Abrir no programa padrão
ctx-open-with = Abrir com…
ctx-open-with-menu = Abrir com
ctx-copy-path = Copiar o caminho
ctx-rename = Renomear…
ctx-move = Mover para uma pasta…
ctx-trash = Mover para a lixeira…
notice-copied-path = { $n ->
    [one] Caminho copiado.
   *[other] { $n } caminhos copiados.
}
notice-open-failed = Não foi possível abrir o programa: { $error }
folder-select = Selecionar esta pasta
folder-texts = Legenda e descrição…
folder-open = Abrir no gerenciador de arquivos
folder-refresh = Atualizar as miniaturas
folder-refresh-hint = Refazer as miniaturas desta pasta a partir dos arquivos
folder-refreshing = As miniaturas de { $name } estão sendo refeitas.
folder-move = Mover para…
folder-remove = Remover da biblioteca
folder-remove-hint = Os arquivos e as suas anotações sobre eles não são alterados.
removed-folder = { $path } foi tirada da biblioteca. Os arquivos e as suas anotações sobre eles estão intactos.
dialog-folder-texts = Legenda e descrição
folder-caption-label = Legenda (uma linha, abaixo do nome da pasta):
folder-description-label = Descrição (acima das fotos da pasta):
dialog-rename-picture = Renomear a foto
dialog-rename-folder = Renomear a pasta
rename-label = Novo nome:
rename-keeps-ext = A extensão .{ $ext } é mantida.
rename-button = Renomear
dialog-move = Mover para uma pasta
move-pictures-into = { $n ->
    [one] Mover { $name } para:
   *[other] Mover as { $count } fotos para:
}
move-folder-into = Mover a pasta { $name } para:
move-filter = Filtrar pastas
move-other = Outra pasta…
move-none = Nenhuma outra pasta da biblioteca corresponde.
files-renamed = { $from } renomeado para { $to }.
folder-trash = Mover a pasta para a lixeira…
trash-folder-question = { $n ->
    [one] Mover para a lixeira a pasta { $name } com tudo o que contém (1 foto, { $size })?
   *[other] Mover para a lixeira a pasta { $name } com tudo o que contém ({ $count } fotos, { $size })?
}
dialog-delete-forever = Excluir definitivamente?
delete-forever-question = { $n ->
    [one] Este item não pôde ir para a lixeira (o disco dele não tem, por exemplo uma unidade de rede). Excluí-lo definitivamente? Ele não poderá ser recuperado.
   *[other] Estes { $n } itens não puderam ir para a lixeira (o disco deles não tem, por exemplo uma unidade de rede). Excluí-los definitivamente? Eles não poderão ser recuperados.
}
delete-forever-button = Excluir definitivamente
delete-forever-keep = Mantê-los
task-move-across = { $n ->
    [one] Movendo { $n } item para outro disco
   *[other] Movendo { $n } itens para outro disco
}
task-trash-folder = Movendo { $name } para a lixeira
task-delete = { $n ->
    [one] Excluindo { $n } item
   *[other] Excluindo { $n } itens
}
moved-across = { $n ->
    [one] { $n } item movido para outro disco.
   *[other] { $n } itens movidos para outro disco.
}
fail-move = Não foi possível mover os arquivos: erro inesperado.
fail-delete = Não foi possível excluir os arquivos: erro inesperado.
files-moved = { $n ->
    [one] { $name } movido para { $folder }.
   *[other] { $count } fotos movidas para { $folder }.
}
files-more-problems = …e mais { $n }.
trash-question-chosen = { $n ->
    [one] Mover esta foto ({ $size }) para a lixeira?
   *[other] Mover estas { $count } fotos ({ $size }) para a lixeira?
}

## Names of looks, effects and edit steps (src/labels.rs)

look-vivid = Vívido
look-vivid-tip = Cores ricas e saturadas de filme para slides, com pretos profundos
look-soft-film = Filme suave
look-soft-film-tip = Delicado filme de retrato: contraste suave, quente e favorável à pele
look-polaroid = Instantâneo
look-polaroid-tip = Cópia desbotada de câmera instantânea: pretos elevados, realces quentes, sombras frias
look-cross-process = Processamento cruzado
look-cross-process-tip = Realces amarelos, sombras azul-esverdeadas e contraste marcante
look-lomo = Lomo
look-lomo-tip = Visual saturado de câmera de brinquedo, com cantos escuros
look-matte = Fosco
look-matte-tip = Pretos chapados e desbotados, cores atenuadas
look-teal-orange = Azul-esverdeado e laranja
look-teal-orange-tip = Correção de cor de cinema: sombras azul-esverdeadas, pele e realces quentes
look-high-key = High key
look-high-key-tip = Luminoso e leve, com sombras abertas
look-cool = Frio
look-cool-tip = Uma dominante mais fria, mais azul
look-warm = Quente
look-warm-tip = Uma dominante mais quente, dourada
look-bw = P&B
look-bw-tip = Preto e branco clássico
look-dramatic-bw = P&B dramático
look-dramatic-bw-tip = Preto e branco com filtro vermelho: céus escuros, forte contraste local
look-sepia = Sépia
look-sepia-tip = Tom marrom de foto antiga
look-soft-focus = Foco suave
look-soft-focus-tip = Centro nítido, bordas suaves e sonhadoras
look-glow = Brilho
look-glow-tip = Um suave halo luminoso
look-film-grain = Granulação de filme
look-film-grain-tip = Granulação no estilo de filme
look-focal-bw = P&B focal
look-focal-bw-tip = Cor no centro, preto e branco ao redor
effect-sharpen = Nitidez
effect-sepia = Sépia
effect-bw = P&B
effect-warmify = Aquecer
effect-film-grain = Granulação de filme
effect-tint = Matiz
effect-saturation = Saturação
effect-soft-focus = Foco suave
effect-glow = Brilho
effect-filtered-bw = P&B filtrado
effect-focal-bw = P&B focal
effect-graduated-tint = Matiz graduado
op-rotate-right = Girar para a direita
op-rotate-left = Girar para a esquerda
op-rotate-half = Girar 180°
op-mirror-horizontal = Espelhar horizontalmente
op-mirror-vertical = Espelhar verticalmente
op-crop = Recortar
op-straighten = Endireitar { $angle }°
op-perspective-v = Perspectiva, vertical { $v }
op-perspective-h = Perspectiva, horizontal { $h }
op-perspective-both = Perspectiva { $v } / { $h }
op-redeye = Olhos vermelhos
op-lucky = Correção automática (sorte)
op-auto-contrast = Contraste automático
op-auto-color = Cor automática
op-tuning = Ajuste fino
op-look = { $look } { $amount } %
op-adjust = Ajuste
op-adjust-parts = Ajuste: { $parts }
adj-wb = balanço de branco
adj-exposure = exposição
adj-highlights = realces
adj-shadows = sombras
adj-blacks = pretos
adj-contrast = contraste
adj-saturation = saturação
adj-vibrance = vibração
adj-clarity = clareza
adj-sharpen = nitidez
adj-noise = redução de ruído
decor-vignette-light = Vinheta clara
decor-vignette = Vinheta
decor-instant = Moldura de instantâneo
decor-border = Borda
decor-shadow = Sombra projetada
decor-rounded = Cantos arredondados
decor-text = Texto “{ $text }”
wb-as-shot = Como foi tirada
wb-daylight = Luz do dia
wb-cloudy = Nublado
wb-shade = Sombra
wb-tungsten = Tungstênio
wb-fluorescent = Fluorescente
wb-flash = Flash
wb-custom = Personalizado
wb-auto = Automático
gallery-theme-paper = Papel
gallery-theme-night = Noite
gallery-theme-museum = Museu
gallery-theme-darkroom = Câmara escura
gallery-theme-instant = Instantâneas
gallery-theme-ocean = Oceano
gallery-theme-vintage = Retrô
gallery-theme-blossom = Pétalas
gallery-layout-grid = Grade quadrada
gallery-layout-masonry = Colunas
gallery-layout-rows = Linhas
crop-free = Livre
crop-original = Formato original
crop-square = Quadrado
crop-4-3 = 4 × 3
crop-3-2 = 3 × 2 (cópia 10 × 15)
crop-16-9 = 16 × 9 (tela panorâmica)

## Editor (src/edit_view.rs)

edit-slider-hint =
    { $tip }
    Clique duplo para redefinir
edit-loading = A foto ainda está sendo carregada.
edit-straightened = Endireitada em { $angle }°.
edit-straightened-perspective = Endireitada em { $angle }°, perspectiva corrigida ({ $vertical }).
edit-already-level = Esta foto já parece estar reta.
edit-no-horizon = Nenhum horizonte nem linha vertical nítida foi encontrado para endireitar.
edit-histogram = Histograma e informações da câmera
edit-hist-luma = Cinza
edit-hist-luma-hint = Luminosidade dos pixels
edit-hist-rgb = RGB
edit-hist-rgb-hint = Canais vermelho, verde e azul
edit-unknown-camera = Câmera desconhecida
edit-35mm = (equivalente a 35 mm: { $mm } mm)
edit-focal = Distância focal: { $mm } mm
edit-iso = ISO: { $iso }
edit-no-camera = Nenhuma informação da câmera nesta foto
edit-clip-shadows = sombras { $pct } %
edit-clip-highlights = realces { $pct } %
edit-clipped = Corte: { $parts }
edit-clipped-hint = Parte da foto que é preto puro ou branco puro
edit-back = Voltar para a biblioteca
edit-info = Info
edit-info-hint = Propriedades, local e tags (I)
edit-side-by-side-hint = Mostrar as fotos lado a lado
edit-stacked-hint = Mostrar uma foto acima da outra
edit-focus-hint = Mudar a foto que está sendo editada (a que recebe as suas alterações)
edit-compare = Comparar
edit-compare-hint = Esta foto ao lado de outra, lado a lado
edit-original = Original
edit-original-hint = Mantenha pressionado para ver a foto sem as suas edições (ou mantenha pressionado O)
edit-slideshow = Apresentação
edit-fullscreen-hint = Tela cheia (F11): a partir desta foto, uma após a outra, com música
edit-next = Próxima foto (→)
edit-previous = Foto anterior (←)
edit-position = { $n } de { $total }
edit-tab-edit = Editar
edit-tab-presets = Predefinições
edit-tab-effects = Efeitos
edit-undo = Desfazer
edit-undo-hint = Desfazer a última alteração (Ctrl+Z)
edit-redo = Refazer
edit-list = Edições desta foto:
edit-list-none = (nenhuma: é o original)
edit-step-hint =
    { $label }
    Clique para alterá-la
edit-step-remove = Remover esta edição
edit-list-resize = Arraste para cima ou para baixo para deixar a lista mais alta ou mais baixa
edit-copy-hint = Copiar essas edições para colá-las em outras fotos (Ctrl+Shift+C)
edit-paste-n = Colar { $n }
edit-paste-hint = Adicionar as edições copiadas a esta foto (Ctrl+Shift+V)
edit-basic = Básico
edit-advanced = Avançado
edit-wb-help = Clique em um elemento da foto que deveria ser cinza neutro ou branco.
edit-crop-help = Arraste as bordas ou os cantos da moldura, arraste dentro dela para movê-la, ou desenhe uma nova moldura. Enter aplica.
edit-crop-shape = Formato
edit-crop-orientation = Orientação
edit-landscape = Paisagem
edit-landscape-hint = Mais larga que alta
edit-portrait = Retrato
edit-portrait-hint = Mais alta que larga
edit-apply = Aplicar
edit-remove-crop = Remover o recorte
edit-remove-crop-hint = Mostrar novamente a foto inteira
edit-redeye-help = Desenhe uma moldura ao redor dos olhos vermelhos. Somente as pupilas vermelhas dentro da moldura são escurecidas.
edit-straighten-title = Endireitar
edit-straighten-help = Mova o controle deslizante até o horizonte ficar alinhado com a grade.
edit-oneclick = Correções com um clique
edit-lucky = Estou com sorte
edit-lucky-hint = Exposição, balanço de branco, ponto preto e um pouco de vibração, tudo de uma vez (depois refine em Avançado)
edit-auto-exposure = Exposição automática
edit-auto-exposure-hint = Clarear ou escurecer para uma exposição equilibrada
edit-auto-colour = Cor automática
edit-auto-colour-hint = Balanço de branco automático: remover uma dominante de cor
edit-auto-contrast = Contraste automático
edit-auto-contrast-hint = Esticar os tons mais escuros e mais claros
edit-auto-straighten = Endireitar automaticamente
edit-auto-straighten-hint = Endireitar um horizonte ou verticais inclinados
edit-tools = Ferramentas
edit-pick-neutral = Ponto neutro
edit-pick-neutral-hint = Clique em um elemento cinza para ajustar o balanço de branco
edit-sec-wb = BALANÇO DE BRANCO
edit-sec-light = LUZ
edit-sec-colour = COR
edit-sec-detail = DETALHE
edit-sec-geometry = GEOMETRIA
edit-wb-pick = Escolher
edit-wb-pick-hint = Clique em um elemento cinza da foto
edit-s-temperature = Temperatura
edit-s-temperature-tip = Mais azul (à esquerda) ou mais quente (à direita)
edit-s-tint = Matiz
edit-s-tint-tip = Mais verde (à esquerda) ou mais magenta (à direita)
edit-s-exposure = Exposição
edit-s-exposure-tip = Brilho geral, em pontos de exposição
edit-s-highlights = Realces
edit-s-highlights-tip = Áreas claras: à esquerda recupera detalhes, à direita clareia
edit-s-shadows = Sombras
edit-s-shadows-tip = Áreas escuras: à direita as abre
edit-s-blacks = Pretos
edit-s-blacks-tip = Ponto preto: à esquerda aprofunda, à direita eleva
edit-s-contrast = Contraste
edit-s-contrast-tip = Distância entre o escuro e o claro
edit-s-saturation = Saturação
edit-s-saturation-tip = Todas as cores
edit-s-vibrance = Vibração
edit-s-vibrance-tip = Principalmente as cores opacas; poupa a pele e as cores já vivas
edit-s-clarity = Clareza
edit-s-clarity-tip = Contraste local nos tons médios
edit-s-sharpen = Nitidez
edit-s-sharpen-tip = Detalhes finos mais nítidos
edit-s-noise = Ruído
edit-s-noise-tip = Redução de ruído: suaviza a granulação mantendo os contornos
edit-reset-all = Redefinir tudo
edit-crop-btn = Recortar…
edit-crop-btn-hint = Escolher a parte da foto que fica, ou alterar o recorte
edit-s-straighten-tip = Girar um pouco a foto para endireitar o horizonte (amplia para esconder os cantos)
edit-s-vertical = Vertical
edit-s-vertical-tip = Perspectiva: à direita alarga a parte de cima, para endireitar prédios que parecem cair para trás quando fotografados de baixo
edit-s-horizontal = Horizontal
edit-s-horizontal-tip = Perspectiva: à direita amplia o lado direito, para uma parede vista de lado
edit-intensity = Intensidade
edit-remove-preset = Remover a predefinição
edit-presets-help = Visuais para a foto inteira. Clique em um e depois ajuste a intensidade dele.
lut-my-presets = As minhas predefinições
lut-my-presets-help = As predefinições criadas a partir de ficheiros LUT (.cube, ou uma imagem Hald CLUT em .png) aparecem aqui.
lut-apply = Aplicar LUT…
lut-apply-tip = Aplicar um ficheiro LUT (.cube ou Hald CLUT .png) só a esta imagem
lut-new = Nova predefinição a partir de LUT…
lut-new-tip = Guardar um ficheiro LUT (.cube ou Hald CLUT .png) em As minhas predefinições, para qualquer imagem
lut-apply-title = Aplicar uma LUT a esta imagem
lut-new-title = Nova predefinição a partir de uma LUT
lut-filter = Ficheiros LUT (.cube, Hald CLUT .png)
lut-preset-added = Predefinição «{ $name }» adicionada a As minhas predefinições.
lut-preset-removed = Predefinição «{ $name }» removida.
lut-preset-name = Nome
lut-preset-rename = Mudar o nome
lut-preset-remove = Remover de As minhas predefinições
lut-preset-tip = Uma predefinição criada a partir de um ficheiro LUT. Clique com o botão direito para mudar o nome ou remover.
lut-missing = O ficheiro LUT desta predefinição não está neste computador: a imagem é mostrada sem ele.
lut-no-folder = não há nenhuma pasta onde guardar as LUT
lut-too-big = { $file } é demasiado grande para uma LUT.
lut-not-hald = Esta imagem não é uma Hald CLUT.
lut-kind = Só os ficheiros .cube e as imagens Hald CLUT (.png) podem ser lidos como LUT.
lut-unreadable = Não é possível ler { $file } como LUT: { $error }
edit-effects-add = Adicionar sobre ou ao redor da foto
edit-add-instant = Moldura de instantâneo
edit-add-text = Texto
edit-your-text = Seu texto
edit-effects-note = Os efeitos são aplicados por cima de todas as outras edições, sempre na mesma ordem: vinheta, cantos arredondados, borda, texto, sombra. Escolha um para ajustá-lo aqui.
edit-p-amount = Intensidade
edit-p-size = Tamanho
edit-p-width = Largura
edit-p-bottom = Inferior
edit-p-colour = Cor
edit-p-darkness = Escuridão
edit-p-background = Fundo
edit-p-radius = Raio
edit-vignette-note = À esquerda do meio, os cantos são clareados em vez disso.
edit-halo = Brilho leve (legível em qualquer foto)
edit-font-default = Fonte integrada
edit-bold = Negrito
edit-italic = Itálico
edit-text-box-hint = Arraste o texto para o mover; o canto quadrado muda o tamanho e o redondo gira-o.
edit-text-level = Endireitar o texto
edit-remove-effect = Remover este efeito
edit-caption-hint = Adicione uma legenda!
edit-print-hint = Imprimir esta foto (Ctrl+P)
edit-album = Álbum
edit-zoom-hint = Zoom (100 % = os pixels reais da foto)
edit-zoom-slider-hint = Zoom: à esquerda = ajustada, no meio = 1:1, à direita = 400 % (a roda do mouse também funciona; arraste a foto para ampliar a 100 % e movê-la)
edit-one-to-one-hint = Tamanho original (100 %): um pixel da foto por pixel da tela
edit-fit = Ajustar
edit-fit-hint = Ajustar a foto inteira à janela (um clique duplo em uma foto ampliada faz o mesmo)
edit-people = Pessoas:
edit-person-remove = Remover a pessoa
edit-person-add = adicionar uma pessoa
edit-compare-none = Nenhuma outra foto nesta pasta
edit-compare-selected = Selecionada
edit-compare-swap-hint = Clique para editar esta foto em vez da outra
edit-view-loading = Carregando…
edit-sharpening = Aplicando nitidez…
edit-zoom-label = Zoom { $pct } %
edit-unreadable = Esta foto não pode ser lida.
edit-full-unreadable = A foto completa não pode ser lida.
edit-full-loading = Carregando a foto completa…
edit-draw-box = Arraste sobre a foto para desenhar uma moldura
edit-click-neutral = Clique em um elemento que deveria ser cinza ou branco
edit-wb-title = Balanço de branco

## Info panel, search, slideshow bar

info-hide-hint = Ocultar este painel (I)
info-properties = Propriedades
info-camera = Câmera
info-lens = Lente
info-taken = Tirada em
info-file-date = { $date } (data do arquivo)
info-size = Tamanho
info-megapixels = { $w } × { $h } ({ $mp } MP)
info-file = Arquivo
info-focal = Distância focal
info-focal-35 = { $f } mm (35 mm: { $e } mm)
info-aperture = Abertura
info-exposure = Exposição
info-folder = Pasta
info-sample = Foto de exemplo integrada
info-edits = Edições
info-no-exif = Nenhuma informação da câmera (EXIF) nesta foto.
info-exif = EXIF detalhado
info-flash = Flash
info-bias = Compensação de exposição
info-program = Programa
info-metering = Medição
info-distance = Distância
info-colour-space = Espaço de cor
info-gps = Posição GPS
info-digitized = Digitalizada
info-modified = Modificada
info-software = Software
info-preview = Visualização da câmera
info-preview-hint = { $w } × { $h } pixels, armazenada no arquivo
info-all-exif = Todos os dados EXIF ({ $n } entradas)
info-location = Local
info-set-in-app = Definido no AlbumCraft
info-from-gps = Do GPS da câmera
info-modify = Alterar…
info-modify-hint = Mover o marcador, renomear o local ou removê-lo
info-show-map-hint = Abrir Locais nesta foto
info-no-location = Nenhum local ainda.
info-set-location-hint = Encontrar o local ou clicar nele em um mapa
info-tags = Tags
info-no-tags = Nenhuma tag ainda.
info-remove-tag = Remover esta tag
info-add-tag = Adicionar uma tag…
info-coords = { $lat }° { $ns }, { $lon }° { $ew }
coord-n = N
coord-s = S
coord-e = L
coord-w = O
info-orient-2 = Espelhada
info-orient-3 = De cabeça para baixo
info-orient-4 = Espelhada, de cabeça para baixo
info-orient-5 = Espelhada, girada para a esquerda
info-orient-6 = Girada para a direita (câmera na vertical)
info-orient-7 = Espelhada, girada para a direita
info-orient-8 = Girada para a esquerda (câmera na vertical)
search-remove-hint = Remover da busca
search-hint = Buscar tags, locais, legendas…
search-and = e…
search-clear-hint = Limpar a busca
search-for = Buscar “{ $text }”
search-kind-tags = Tags
search-like-chip = Como { $name }
search-looks-like-title = Parece com
search-similar-title = Fotos parecidas
search-still-analysing = (análise em andamento: algumas fotos ainda não foram classificadas)
search-show-more = Mostrar mais
search-show-more-hint = { $n ->
    [one] Mais uma foto corresponde menos bem
   *[other] Mais { $count } fotos correspondem menos bem
}
search-like-no-pack = Para encontrar fotos parecidas, baixe um pacote de busca em Configurações › Recursos de IA.
search-failed-because = A busca inteligente falhou: { $error }
search-failed = a busca parou de forma inesperada
search-no-folder = O AlbumCraft não tem pasta para seus dados
search-pack-failed = A busca inteligente não pôde iniciar: { $error }
faces-failed = Não foi possível procurar os rostos: { $error }
search-not-analysed = Esta foto ainda não foi analisada.
music-dialog-title = Música para a apresentação
file-dialog-failed = Não foi possível mostrar o seletor de arquivos: { $error }
filter-music = Música
ss-previous = Anterior (←)
ss-play-pause = Reproduzir / pausar (Espaço)
ss-next = Próxima (→)
ss-seconds = Segundos por foto
ss-interval-off = Desativado: as fotos só mudam com → ou com os botões (Configurações, Apresentação)
ss-fade = Transição
ss-motion = Movimento
ss-other-music-hint = Escolher outro arquivo de música
ss-exit-full = Sair da tela cheia (F11 ou Esc)
ss-exit = Sair (Esc)

## Messages of the window (src/app.rs)

save-failed-prefix = Não foi possível salvar a sua biblioteca:
save-failed =
    { $prefix } { $error }
    As suas últimas alterações estão, por enquanto, apenas nesta janela; o AlbumCraft continua tentando.
save-ok-again = A sua biblioteca voltou a ser salva.
lib-unreadable-kept =
    Não foi possível ler o arquivo da sua biblioteca ({ $error }).

    Ele foi guardado em:
    { $backup }

    O AlbumCraft foi iniciado com uma biblioteca vazia. As suas fotos não foram tocadas.
lib-unreadable-nosave =
    Não foi possível ler o arquivo da sua biblioteca ({ $error }).

    O AlbumCraft foi iniciado com uma biblioteca vazia e, desta vez, não salvará nenhuma alteração, para não sobrescrever o arquivo.
dialog-library = Biblioteca
crash-title = O AlbumCraft foi encerrado inesperadamente
crash-text =
    O AlbumCraft parou por causa de um erro na última execução. As alterações feitas nos últimos segundos podem ter se perdido.

    Os detalhes foram gravados em:
    { $log }

    Anexe este arquivo se for relatar o problema.
picasa-imported =
    { $n ->
        [one] Anotações, legendas e edições importadas do arquivo .picasa.ini de { $n } pasta.
       *[other] Anotações, legendas e edições importadas dos arquivos .picasa.ini de { $n } pastas.
    }
copy-no-edits = Esta foto não tem edições para copiar.
copied-edits =
    { $n ->
        [one] { $n } edição copiada. Selecione fotos e cole-a (Ctrl+Shift+V).
       *[other] { $n } edições copiadas. Selecione fotos e cole-as (Ctrl+Shift+V).
    }
paste-first = Copie primeiro as edições de uma foto (Ctrl+Shift+C).
pasted-edits =
    { $n ->
        [one] Edições coladas em { $n } foto.
       *[other] Edições coladas em { $n } fotos.
    }
no-pictures-to-show = Não há fotos para mostrar.
music-error = Sem música: { $error }
choose-folder-dialog = Escolha uma pasta de fotos
added-to-album =
    { $n ->
        [one] { $n } foto adicionada a “{ $name }”.
       *[other] { $n } fotos adicionadas a “{ $name }”.
    }
trash-samples = As fotos de exemplo não podem ser movidas para a lixeira.
trash-no-rejects = Nenhuma foto está rejeitada. Pressione X para rejeitar uma.
task-trash =
    { $n ->
        [one] Movendo { $n } foto para a lixeira
       *[other] Movendo { $n } fotos para a lixeira
    }
task-email =
    { $n ->
        [one] Preparando { $n } foto para um e-mail
       *[other] Preparando { $n } fotos para um e-mail
    }
default-title = Minhas fotos
gallery-folder-dialog = Criar a galeria web em…
task-gallery =
    { $n ->
        [one] Criando a galeria web de { $n } foto
       *[other] Criando a galeria web de { $n } fotos
    }
movie-save-dialog = Salvar o filme como…
filter-mp4 = Vídeo MP4
task-movie = Criando o filme
scan-truncated = Somente as primeiras { $n } fotos são mostradas: remova pastas da biblioteca para ver as demais.
selection-none = Nada selecionado
selection-one = { $name }     { $date }     { $w }x{ $h } pixels     { $size }
selection-several = { $pictures }     { $a }      { $size } no disco
selection-range = { $pictures }     de { $a } a { $b }     { $size } no disco

## Collage and contact sheet (src/collage_view.rs)

cstyle-pile = Pilha de fotos
cstyle-pile-tip = Fotos espalhadas, como cópias jogadas sobre uma mesa
cstyle-mosaic = Mosaico
cstyle-mosaic-tip = Fotos de tamanhos diferentes preenchem a página
cstyle-frame = Foto central
cstyle-frame-tip = Um mosaico ao redor de uma foto grande no centro
cstyle-grid = Grade
cstyle-grid-tip = Linhas e colunas regulares
cstyle-film = Tira de filme
cstyle-film-tip = Fotos em tiras de filme
cstyle-clothesline = Varal
cstyle-clothesline-tip = Fotos instantâneas presas com prendedores em cordas
cstyle-fan = Leque
cstyle-fan-tip = Abertas como um baralho
cstyle-shape = Forma
cstyle-shape-tip = Um coração, um círculo ou uma estrela feitos de fotos
cstyle-blend = Exposição múltipla
cstyle-blend-tip = As fotos aparecem umas através das outras (ideal com 2 a 4)
cstyle-sheet = Folha de contato
cstyle-sheet-tip = Páginas de fotos pequenas com um título e os nomes dos arquivos
shape-heart = Coração
shape-circle = Círculo
shape-star = Estrela
fmt-a4 = A4
fmt-a3 = A3
fmt-letter = Carta (EUA)
fmt-10x15 = 10 x 15 cm
fmt-13x18 = 13 x 18 cm
fmt-20x30 = 20 x 30 cm
fmt-square = Quadrado
fmt-wide = Tela (16:9)
grad-vertical = De cima para baixo
grad-diagonal = Diagonal
grad-radial = A partir do centro
collage-need-sheet = Selecione primeiro as fotos da folha de contato.
collage-need-two = Selecione pelo menos duas fotos para criar uma colagem.
collage-unreadable = Não foi possível ler esta foto.
collage-new-layout = Novo layout
collage-new-layout-hint = Outras posições, rotações e tamanhos
collage-shuffle = Embaralhar
collage-shuffle-hint = Colocar as fotos em ordem aleatória
collage-spacing = Espaço entre as fotos
border-none = Nenhuma
border-white = Branca
border-instant = Instantâneo
collage-frame-text = Texto nas molduras
cap-none = Nenhuma
cap-caption = Legenda
collage-shadows = Sombras
bg-gradient = Gradiente
bg-picture = Imagem
collage-to = para
collage-use-selected = Usar a foto selecionada
collage-use-selected-hint = Clique primeiro em uma foto da colagem
collage-choose-file = Escolher um arquivo…
collage-no-bg = Nenhuma imagem escolhida ainda
collage-bg-dialog = Imagem de fundo
collage-page = Página
collage-size = Tamanho da imagem
collage-px = { $px } pixels
collage-centre = Colocar no centro
collage-put-back = Recolocar
collage-put-back-hint = Desfazer os movimentos desta foto
collage-leave-out = Excluir
collage-leave-out-hint = Remover esta foto da colagem (Delete)
collage-title = Título
collage-no-title = Sem título
collage-no-subtitle = Sem segunda linha
collage-header = Título na primeira página
collage-under = Abaixo de cada foto
collage-date = Data
collage-pictures = Fotos
collage-page-numbers = Números de página
collage-sending = Enviando a página { $page } de { $total } para a impressora…
collage-count-pages =
    { $pictures }, { $pages ->
        [one] { $pages } página
       *[other] { $pages } páginas
    }
collage-no-printer = Nenhuma impressora disponível
collage-save-pdf = Salvar como PDF…
collage-save-picture = Salvar a imagem…
collage-save-picture-hint = Salvar a colagem como imagem JPEG ou PNG
collage-file-sheet = Folha de contato
collage-file-collage = Colagem
collage-save-pdf-title = Salvar como PDF
collage-save-picture-title = Salvar a colagem como imagem
filter-pdf = Documento PDF
filter-jpeg = Imagem JPEG
filter-png = Imagem PNG
collage-saving-sheet = Salvando a folha de contato…
collage-saving = Salvando a colagem…
task-save-collage = Salvando a colagem
collage-printed =
    { $n ->
        [one] { $n } página enviada para { $printer }.
       *[other] { $n } páginas enviadas para { $printer }.
    }
collage-print-failed = A impressão não foi concluída: { $error }
collage-hint-swap = Arraste uma foto sobre outra para trocá-las. Clique em uma foto para selecioná-la (Delete a exclui).
collage-hint-free = Arraste uma foto para movê-la, role sobre ela para girá-la. Clique em uma foto para selecioná-la (Delete a exclui).
collage-page-of = Página { $page } de { $total }

## Places map (src/map_view.rs)

map-search-still = As posições GPS das suas fotos ainda estão sendo procuradas: tente novamente em instantes.
map-none-located =
    { $n ->
        [one] Esta foto ainda não tem local. Selecione-a e clique em { $icon } (Definir o local) na barra de seleção para posicioná-la.
       *[other] Nenhuma destas { $n } fotos tem local ainda. Selecione-as e clique em { $icon } (Definir o local) na barra de seleção para posicioná-las.
    }
map-location-set =
    { $n ->
        [one] Local definido para { $n } foto.
       *[other] Local definido para { $n } fotos.
    }
map-location-removed =
    { $n ->
        [one] Local removido de { $n } foto.
       *[other] Local removido de { $n } fotos.
    }
map-nothing-online = Nada encontrado online.
map-set-location = Definir o local
map-sub-scope =
    { $n } de { $total ->
        [one] { $total } foto
       *[other] { $total } fotos
    } com local
map-sub-indexing = { $n } com local · procurando posições GPS…
map-sub-all =
    { $n ->
        [one] { $n } foto com local
       *[other] { $n } fotos com local
    }
map-title-scope = Locais · { $title }
map-show-whole = Mostrar toda a biblioteca
map-online = Mapa online
map-builtin = Mapa integrado
map-online-tip = O OpenStreetMap está sendo mostrado. Clique para usar somente o mapa integrado (sem conexão com a internet).
map-builtin-tip = O mapa-múndi integrado está sendo mostrado. Clique para mostrar os mapas detalhados do OpenStreetMap (baixa imagens de mapa da internet).
map-show-all = Mostrar tudo
map-show-all-hint = Ajustar o zoom para mostrar todas as fotos no mapa
map-search-online-hint = Buscar um lugar ou um endereço
map-search-builtin-hint = Buscar uma cidade ou coordenadas
map-no-city-builtin = Nenhuma cidade com esse nome na lista integrada.
map-no-city-hint = Nenhuma cidade com esse nome. Tente coordenadas, como 44,84, -0,58.
map-cities = CIDADES
map-cities-builtin = CIDADES (LISTA INTEGRADA)
map-searching = Buscando online…
map-places-osm = LUGARES E ENDEREÇOS (OPENSTREETMAP)
map-search-addresses = Buscar endereços online   (Enter)
map-where = Onde elas foram tiradas?
map-where-help = Busque um lugar acima ou clique no mapa para colocar um marcador. Depois você poderá arrastá-lo.
map-name-hint = Nome do local (opcional)
map-drag-pin = Arraste o marcador para ajustá-lo.
map-drag-pin-offline = Arraste o marcador para ajustá-lo. Os mapas online mostram as ruas.
map-set-n =
    { $n ->
        [one] Definir o local de { $n } foto
       *[other] Definir o local de { $n } fotos
    }
map-remove-location = Remover o local
map-remove-location-hint = Estas fotos ficarão sem local, mesmo que a câmera tenha registrado um (os arquivos não são alterados)
map-close-hint = Fechar (Esc)
map-change-location = Alterar o local…
map-select-in-library = Selecionar na biblioteca
map-select-in-library-hint = Selecionar estas fotos na biblioteca
map-show-hint = Mostrar no mapa
map-preparing = Preparando o mapa…
map-hover = { $pictures } · { $place }
map-credit-builtin = Mapa integrado: Natural Earth · GeoNames
map-problem = { $problem }. O mapa integrado está sendo mostrado.
map-empty-indexing = Procurando as posições GPS das suas fotos…
map-empty =
    Nenhuma foto com local ainda.

    As fotos de celulares e de câmeras com GPS aparecem aqui sozinhas. Para posicionar as demais, selecione-as e clique em { $icon } (Definir o local) na barra de seleção.

## Import (src/import_view.rs)

import-subtitle = Copiar fotos para a sua biblioteca
import-from = De
import-choose = Escolher…
import-refresh-hint = Procurar novamente cartões e discos, e reler a pasta
import-hide-dups = Ocultar as { $n } que já estão na biblioteca
import-dups-hint = Fotos com o mesmo conteúdo de uma foto da sua biblioteca, mesmo com outro nome
import-uncheck-all = Desmarcar todas
import-check-all = Marcar todas
import-copy-into = Copiar para
import-another-folder = Outra pasta…
import-name-hint = Nome da nova pasta, p. ex. Verão na Espanha
import-checked = { $chosen } de { $shown } marcadas. Nada é sobrescrito; os originais não são alterados.
import-go =
    { $n ->
        [one] Importar { $n } foto
       *[other] Importar { $n } fotos
    }
import-dest-dialog = Colocar a nova pasta em…
import-from-dialog = Importar fotos de…
import-pick-dest = Escolha onde colocar a nova pasta.
import-running = Uma importação ainda está em andamento: aguarde o término (veja a barra de status).
import-started =
    { $n ->
        [one] Importando { $n } foto para { $path }…
       *[other] Importando { $n } fotos para { $path }…
    }
import-listing-in = Procurando fotos em { $from }…
import-none-in = Nenhuma foto em { $path }.
import-choose-another = Escolher outra pasta…
import-heading = Importar de um cartão de memória, de uma câmera ou de uma pasta
import-copy-note = As fotos são copiadas para uma nova pasta da sua biblioteca. Os originais não são alterados.
import-no-cards = Nenhum cartão de memória nem câmera encontrado. Conecte um e clique em { $icon } acima.
import-instead = Para mostrar fotos onde elas já estão, sem copiá-las:
import-add-instead = adicione uma pasta à biblioteca
import-all-dups =
    { $n ->
        [one] A foto já está na sua biblioteca.
       *[other] Todas as { $n } fotos já estão na sua biblioteca.
    }
import-show-anyway = Mostrá-las mesmo assim
import-truncated = Somente as primeiras { $n } fotos são listadas.
import-group-hint = Marcar ou desmarcar todo este grupo
import-in-library = Na biblioteca
import-click-preview = Clique em uma foto para vê-la aqui
import-this = Importar esta foto
import-this-hint = Espaço
import-already = já está na sua biblioteca

## Print (src/print_view.rs)

print-select-first = Selecione primeiro as fotos que você quer imprimir.
print-page-layout = Layout da página
print-layout-full = Página inteira
print-size-add = Adicionar um tamanho…
print-size-usual = Tamanhos comuns
print-size-own = Ou o seu:
print-size-add-own = Adicionar este tamanho
print-size-remove = Remover este tamanho
print-size-too-large = Maior que o papel: impresso tão grande quanto couber.
print-shrink = Reduzir para ajustar
print-shrink-hint = A foto inteira é impressa, com branco onde as proporções diferem
print-crop = Recortar para ajustar
print-crop-hint = A foto preenche o formato de impressão; as bordas excedentes são cortadas
print-options = Opções de borda e de texto
print-border = Borda
print-no-border = Sem borda
print-thin-line = Linha preta fina
print-white-border = Borda branca
print-text-under = Texto abaixo de cada foto
print-no-text = Sem texto
print-printer = Impressora
print-no-printer-found = Nenhuma impressora encontrada
print-setup = Configurações da impressora…
print-setup-hint = Tamanho do papel, orientação e configurações próprias da impressora
print-paper = Papel
print-default = Padrão da impressora
print-no-answer = Nenhuma impressora respondeu: uma página A4 está sendo mostrada
print-paper-describe = { $dpi } dpi, { $w } x { $h } pol. ({ $orientation })
print-copies = Cópias por foto
print-copies-n =
    { $n ->
        [one] { $n } cópia
       *[other] { $n } cópias
    }
print-counts =
    { $pictures }, { $prints ->
        [one] { $prints } impressão
       *[other] { $prints } impressões
    }
print-cancel = Cancelar  { $icon }
print-go = Imprimir  { $icon }
print-review = Revisar
print-review-hint = Verificar se cada foto tem pixels suficientes para o tamanho de impressão
print-none-left = Não restou nenhuma foto para imprimir.
print-job-printed =
    { $n ->
        [one] { $n } página enviada para { $printer }.
       *[other] { $n } páginas enviadas para { $printer }.
    }
print-preview = Visualização
print-ready = Todas as suas fotos estão prontas para impressão.
print-too-small = Algumas das suas fotos são pequenas demais para serem impressas com boa qualidade.  Você pode remover essas fotos, imprimi-las mesmo assim, ou cancelar e mudar o tamanho de impressão.
print-quality-best = Qualidade ótima ({ $ppi } pixels/polegada)
print-quality-good = Boa qualidade ({ $ppi } pixels/polegada)
print-quality-bad = Qualidade ruim ({ $ppi } pixels/polegada)

## Results of background work (src/backend.rs)

backend-no-data-dir = Nenhuma pasta para os dados do aplicativo foi encontrada.
backend-cache-fail = Não foi possível esvaziar o cache ({ $error })
backend-save-both = Outro AlbumCraft tinha alterado as mesmas notas. As suas estão salvas; a biblioteca como o outro a deixou está guardada em { $path }
fail-export = Não foi possível exportar: erro inesperado.
fail-trash = Não foi possível mover as fotos para a lixeira: erro inesperado.
fail-email = Não foi possível preparar o e-mail: erro inesperado.
fail-gallery = Não foi possível criar a galeria web: erro inesperado.
fail-movie = Não foi possível criar o filme: erro inesperado
fail-collage = Não foi possível salvar a colagem: erro inesperado.
fail-download = O download parou: erro inesperado.
analysis-no-data-dir = Nenhuma pasta para os dados do aplicativo foi encontrada.
analysis-stopped = A análise das fotos foi interrompida: falhou { $n } vezes seguidas ({ $error }). Será tentada de novo na próxima vez que o AlbumCraft abrir.
pack-nothing-downloaded = Nada foi baixado: { $error }.
pack-downloaded = { $pack } foi baixado ({ $size }).
pack-download-stopped = O download de { $pack } foi interrompido. Iniciá-lo de novo continua de onde parou.
pack-download-failed = Não foi possível baixar { $pack }. { $error }
export-nothing = Nada foi exportado: { $error }.
export-result =
    { $ok } de { $total ->
        [one] { $total } foto exportada
       *[other] { $total } fotos exportadas
    } para { $path }
export-stopped = A exportação foi interrompida antes do fim.
export-failed-list = Não exportadas:
export-more = … e mais { $n }
gallery-ready =
    A galeria web está pronta:
    { $path }
gallery-left-out =
    { $n ->
        [one] { $n } foto não pôde ser lida e foi deixada de fora.
       *[other] { $n } fotos não puderam ser lidas e foram deixadas de fora.
    }
gallery-stopped = A galeria web não foi criada: interrupção solicitada.
gallery-failed = Não foi possível criar a galeria web: { $error }
movie-ready =
    O filme está pronto:
    { $path }
movie-stopped = O filme não foi criado: interrupção solicitada.
movie-symlink = O destino { $path } é um link simbólico. Escolha outro arquivo.
movie-adjusted-exists = Ao adicionar .mp4, o arquivo { $path } já existe. Escolha esse arquivo .mp4 para confirmar a substituição ou escolha outro nome.
movie-failed = Não foi possível criar o filme: { $error }
collage-saved-many =
    { $n } imagens salvas, a primeira é:
    { $path }
collage-saved =
    Salvo:
    { $path }
collage-save-failed = Não foi possível salvar a colagem: { $error }
import-unexpected = A importação foi interrompida inesperadamente.
import-summary =
    { $n ->
        [one] { $n } foto importada para { $path }.
       *[other] { $n } fotos importadas para { $path }.
    }
import-already-there =
    { $n ->
        [one] { $n } já estava lá.
       *[other] { $n } já estavam lá.
    }
import-was-stopped = A importação foi interrompida antes do fim.
import-failed-count = { $n } não puderam ser copiadas:

## Dates, numbers and sizes (applied to the core crate by src/i18n.rs)

locale-months-short = jan., fev., mar., abr., mai., jun., jul., ago., set., out., nov., dez.
locale-months-long = janeiro, fevereiro, março, abril, maio, junho, julho, agosto, setembro, outubro, novembro, dezembro
locale-date = { $day } { $month } { $year }
locale-decimal = ,
locale-group = .
locale-unit-kb = KB
locale-unit-mb = MB
locale-unit-gb = GB

## Messages made by the core crate (src/msg.rs in the core; each has its English at the place that makes it)

import-name-empty = Digite um nome para a nova pasta.
import-name-chars = O nome de uma pasta não pode conter / \ : * ? " < > |
import-name-long = Este nome de pasta é longo demais.
import-drive = Disco { $letter }:
import-mkdir-fail = Não foi possível criar a pasta { $path }: { $error }
import-too-many = arquivos demais têm este nome
import-appeared = um arquivo com este nome apareceu durante a cópia
export-logo-bad = o logotipo { $path } não pode ser lido ({ $error })
export-unreadable = não foi possível ler a foto
gallery-too-many = galerias demais têm este nome aqui
gallery-none-read = nenhuma das fotos pôde ser lida
movie-no-pictures = nenhuma foto
root-already = Esta pasta já está na biblioteca.
root-inside = Esta pasta já está na biblioteca, dentro de { $outer }.
root-excluded = Esta pasta está dentro de { $folder }, que está excluída da biblioteca.
exclude-is-root = É uma pasta da biblioteca: remova-a em vez de excluí-la.
exclude-outside = Esta pasta não está dentro de nenhuma pasta da biblioteca.
tag-empty-name = Uma tag precisa de um nome.
tag-no-comma = Uma tag não pode conter vírgulas.
tag-not-found = Não há nenhuma tag { $tag }.
tag-into-own-child = { $tag } está sob { $from }: tire-a de lá primeiro.
tag-under-itself = Uma tag não pode ficar sob ela mesma nem sob uma tag que está sob ela.
tag-exists = Já existe uma tag { $tag }.
library-folder-unreachable = a pasta da biblioteca, { $folder }, não está acessível
library-not-a-folder = { $folder } não é uma pasta.
library-none-there = Não há nenhuma biblioteca em { $path }.
library-changed-unusable = { $path } foi alterado por outro programa e não pode mais ser lido: não foi sobrescrito.
exclude-already = Esta pasta já está excluída.
name-empty = Digite um nome.
name-bad-char = Um nome não pode conter { $char }.
name-dot = Um nome não pode terminar com ponto.
name-long = Esse nome é longo demais.
move-no-parent = { $path } não tem pasta.
move-no-name = { $path } não tem nome.
move-sample = As fotos de exemplo não podem ser movidas nem renomeadas.
move-missing = { $path } não está mais lá.
move-into-itself = Uma pasta não pode ser movida para dentro de si mesma.
move-no-folder = A pasta { $path } não existe.
move-taken = { $name } já existe lá.
move-failed = Não foi possível mover { $path }: { $error }
move-outside = { $path } não está na biblioteca: escolha uma pasta dentro de uma pasta da biblioteca.
move-stopped = Interrompido: { $path } não foi movido.
move-original-left = { $to } foi copiado, mas o original { $path } não pôde ser removido ({ $error }): agora os dois estão lá.
deleted-for-good = { $n ->
    [one] { $n } item excluído definitivamente.
   *[other] { $n } itens excluídos definitivamente.
}
deleted-stopped = Interrompido antes do fim.
online-tile-bad = não foi possível ler um bloco de mapa: { $error }
online-map-down = Mapa online inacessível ({ $error })
online-search-down = A busca online está inacessível ({ $error }).
online-search-odd = Resposta inesperada da busca online: { $error }
collage-nothing = não há nada para salvar
collage-extension = salve como .pdf, .png ou .jpg
collage-page-fail = não foi possível desenhar uma página
geo-near = Perto de { $name }
mail-no-pictures = nenhuma foto para anexar
mail-copies-fail = Não foi possível fazer as cópias para o e-mail: { $error }
mail-stopped = O e-mail não foi preparado: interrupção solicitada.
mail-none-read = Não foi possível fazer as cópias para o e-mail: nenhuma das fotos pôde ser lida.
mail-left-out =
    { $n ->
        [one] { $n } foto não pôde ser lida e foi deixada de fora.
       *[other] { $n } fotos não puderam ser lidas e foram deixadas de fora.
    }
mail-opened =
    Uma nova mensagem com { $n ->
        [one] { $n } foto
       *[other] { $n } fotos
    } foi aberta no seu programa de e-mail.{ $left_out }
mail-asked =
    Foi pedida ao seu programa de e-mail uma nova mensagem com { $n ->
        [one] { $n } foto
       *[other] { $n } fotos
    }. Se elas não estiverem anexadas, anexe-as a partir de:
    { $path }{ $left_out }
mail-open-fail =
    Não foi possível abrir o seu programa de e-mail ({ $error }).
    As pequenas cópias de { $n ->
        [one] { $n } foto
       *[other] { $n } fotos
    } estão em:
    { $path }
    Anexe-as à sua mensagem.{ $left_out }
mail-too-many = fotos demais
mail-no-mapi = nenhum programa de e-mail (mapi32.dll: { $error })
mail-no-attach = o programa de e-mail não aceita anexos (sem MAPISendMailW)
mail-refused = o programa de e-mail recusou a mensagem (erro MAPI { $code })
mail-open-mail = não foi possível abrir o Mail: { $error }
mail-open-mail-short = não foi possível abrir o Mail
mail-no-xdg = o xdg-email (do xdg-utils) não está instalado
mail-xdg-fail = não foi possível executar o xdg-email: { $error }
gallery-html-lang = pt-BR
gallery-count = { $n ->
    [one] { $n } foto
   *[other] { $n } fotos
}
gallery-close = Fechar
gallery-prev = Anterior
gallery-next = Próxima
gallery-zoom = Ampliar
sheet-count = { $n ->
    [one] { $n } foto
   *[other] { $n } fotos
}

# Tag proposals: the built-in vocabulary (core vocabulary.rs). Short tag names, capitalised.
tag-beach = Praia
tag-sea = Mar
tag-coast = Costa
tag-island = Ilha
tag-harbour = Porto
tag-lake = Lago
tag-river = Rio
tag-waterfall = Cachoeira
tag-mountain = Montanha
tag-hills = Colinas
tag-valley = Vale
tag-forest = Floresta
tag-countryside = Campo
tag-field = Campos
tag-vineyard = Vinha
tag-desert = Deserto
tag-glacier = Geleira
tag-volcano = Vulcão
tag-cave = Caverna
tag-park = Parque
tag-garden = Jardim
tag-city = Cidade
tag-skyline = Skyline
tag-street = Rua
tag-old-town = Centro histórico
tag-village = Aldeia
tag-market = Mercado
tag-square = Praça
tag-home = Em casa
tag-kitchen = Cozinha
tag-restaurant = Restaurante
tag-cafe = Café
tag-bar = Bar
tag-hotel = Hotel
tag-office = Escritório
tag-school = Escola
tag-museum = Museu
tag-stadium = Estádio
tag-airport = Aeroporto
tag-station = Estação de trem
tag-road = Estrada
tag-campsite = Acampamento
tag-farm = Fazenda
tag-zoo = Zoológico
tag-aquarium = Aquário
tag-underwater = Debaixo d'água
tag-sky = Céu
tag-architecture = Arquitetura
tag-church = Igreja
tag-cathedral = Catedral
tag-temple = Templo
tag-mosque = Mesquita
tag-castle = Castelo
tag-palace = Palácio
tag-ruins = Ruínas
tag-monument = Monumento
tag-statue = Estátua
tag-tower = Torre
tag-lighthouse = Farol
tag-bridge = Ponte
tag-house = Casa
tag-interior = Interior
tag-stairs = Escadas
tag-window = Janela
tag-door = Porta
tag-snow = Neve
tag-ice = Gelo
tag-rain = Chuva
tag-fog = Neblina
tag-storm = Tempestade
tag-rainbow = Arco-íris
tag-clouds = Nuvens
tag-sunset = Pôr do sol
tag-sunrise = Nascer do sol
tag-night = Noite
tag-northern-lights = Aurora boreal
tag-stars = Céu estrelado
tag-moon = Lua
tag-autumn = Outono
tag-spring = Primavera
tag-summer = Verão
tag-winter = Inverno
tag-flowers = Flores
tag-tree = Árvores
tag-leaves = Folhas
tag-mushroom = Cogumelos
tag-rocks = Rochas
tag-sand = Areia
tag-portrait = Retrato
tag-selfie = Selfie
tag-group = Foto de grupo
tag-family = Família
tag-couple = Casal
tag-baby = Bebê
tag-children = Crianças
tag-friends = Amigos
tag-crowd = Multidão
tag-wedding = Casamento
tag-birthday = Aniversário
tag-christmas = Natal
tag-easter = Páscoa
tag-halloween = Halloween
tag-new-year = Ano Novo
tag-fireworks = Fogos de artifício
tag-party = Festa
tag-concert = Show
tag-festival = Festival
tag-parade = Desfile
tag-graduation = Formatura
tag-picnic = Piquenique
tag-barbecue = Churrasco
tag-dinner = Jantar
tag-ceremony = Cerimônia
tag-performance = Espetáculo
tag-dance = Dança
tag-travel = Viagem
tag-hiking = Trilha
tag-climbing = Escalada
tag-skiing = Esqui
tag-snowboard = Snowboard
tag-sailing = Vela
tag-surfing = Surfe
tag-swimming = Natação
tag-diving = Mergulho
tag-kayak = Caiaque
tag-fishing = Pesca
tag-cycling = Ciclismo
tag-running = Corrida
tag-football = Futebol
tag-tennis = Tênis
tag-golf = Golfe
tag-basketball = Basquete
tag-horse-riding = Hipismo
tag-sport = Esporte
tag-camping = Camping
tag-gardening = Jardinagem
tag-cooking = Cozinhar
tag-reading = Leitura
tag-music = Música
tag-games = Jogos
tag-sightseeing = Turismo
tag-road-trip = Viagem de carro
tag-animals = Animais
tag-dog = Cachorro
tag-cat = Gato
tag-bird = Pássaro
tag-horse = Cavalo
tag-cow = Vacas
tag-sheep = Ovelhas
tag-goat = Cabra
tag-pig = Porco
tag-chicken = Galinhas
tag-duck = Patos
tag-fish = Peixes
tag-insect = Insetos
tag-butterfly = Borboleta
tag-rabbit = Coelho
tag-deer = Cervo
tag-wildlife = Vida selvagem
tag-whale = Baleia
tag-seal = Foca
tag-elephant = Elefante
tag-food = Comida
tag-meal = Refeição
tag-breakfast = Café da manhã
tag-cake = Bolo
tag-dessert = Sobremesa
tag-bread = Pão
tag-fruit = Frutas
tag-vegetables = Legumes
tag-seafood = Frutos do mar
tag-pizza = Pizza
tag-coffee = Xícara de café
tag-wine = Vinho
tag-beer = Cerveja
tag-drinks = Bebidas
tag-car = Carro
tag-vintage-car = Carro antigo
tag-motorbike = Moto
tag-bicycle = Bicicleta
tag-bus = Ônibus
tag-train = Trem
tag-tram = Bonde
tag-plane = Avião
tag-boat = Barco
tag-ship = Navio
tag-truck = Caminhão
tag-tractor = Trator
tag-toys = Brinquedos
tag-books = Livros
tag-art = Arte
tag-street-art = Arte de rua
tag-sculpture = Escultura
tag-instrument = Instrumento musical
tag-computer = Computador
tag-phone = Telefone
tag-clock = Relógio
tag-black-and-white = Preto e branco
tag-macro = Macro
tag-aerial = Vista aérea
tag-panorama = Panorama
tag-landscape = Paisagem
tag-silhouette = Silhueta
tag-reflection = Reflexo
tag-long-exposure = Longa exposição
tag-golden-hour = Hora dourada
tag-backlight = Contraluz
tag-minimalist = Minimalista
tag-abstract = Abstrato
tag-vintage = Vintage
tag-lights = Luzes da cidade
tag-screenshot = Captura de tela
tag-document = Documento
tag-receipt = Recibo
tag-whiteboard = Quadro branco
tag-map = Mapa
tag-sign = Placa
tag-ticket = Ingresso

## The check for a newer release and its prompt (src/updates.rs)
update-available = { $app } { $version } está disponível, com as novidades e correções mais recentes.
update-versions = v{ $from } para { $to }
update-by = por { $developer }
update-whats-new = Novidades
update-badge = Atualização
update-and-restart = Atualizar e reiniciar
update-restart = Reiniciar para atualizar
update-save-and-update = Salvar e atualizar
update-download = Baixar
update-later = Mais tarde
update-dismiss = Dispensar
update-close = Fechar
update-ok = OK
update-check-again = Verificar novamente
update-saving = Salvando seu trabalho...
update-downloading = Baixando e instalando a atualização…
update-checking = Procurando atualizações…
update-installing = Instalando a atualização…
update-ready-windows = Atualização pronta. Feche o { $app } para instalá-la.
update-ready = A atualização está instalada. Feche o { $app } para terminar; ele reinicia sozinho.
update-updated = { $app } foi atualizado para { $version }.
update-install-failed = Não foi possível instalar a atualização: { $reason }
update-failed = A atualização falhou inesperadamente.
update-stopped = A atualização parou inesperadamente.
update-check-failed = Não foi possível procurar atualizações.
update-all-releases = Todas as versões estão em { $url }
update-up-to-date = { $app } { $version } é a versão mais recente.
update-managed = { $app } { $version } segue a versão escolhida no inicializador, por isso não se atualiza sozinho.
update-manual = Este tipo de instalação não pode se atualizar sozinho. Baixe a nova versão.
update-start-failed = Não foi possível iniciar a atualização ({ $error })
update-wait-for-work = Espere o trabalho em andamento (exportação, importação…) terminar; a atualização reinicia o app.

## Videos (video_view.rs)
# the text the Immich server read in a picture (OCR)
info-text-found = Texto lido
# pictures and albums others share with the account on the Immich server
immich-shared-by = Compartilhado por { $name }
immich-album-view-only = “{ $name }” foi compartilhado com você por { $owner } apenas para ver: só essa pessoa pode alterá-lo.
immich-shared-local-hint = Foto de outra pessoa: só ela pode alterá-la no servidor. Suas anotações e edições ficam neste computador.
immich-trash-not-yours = { $n } destas fotos são compartilhadas por outra pessoa: só o dono pode excluí-las.
info-shared-by = Compartilhado por
info-length = Duração
video-panel = Vídeo
video-details = { $width } × { $height } · { $fps } fps · { $codec }
video-no-sound = Sem som
video-part = Parte reproduzida
video-plays = De { $from } a { $to }
video-set-start = Começar aqui
video-set-start-hint = O vídeo começa no fotograma mostrado ([)
video-set-end = Terminar aqui
video-set-end-hint = O vídeo termina no fotograma mostrado (])
video-whole = Reproduzir o vídeo inteiro
video-thumbnail = Miniatura
video-use-frame = Usar este fotograma
video-use-frame-hint = A biblioteca mostra o fotograma mostrado para este vídeo
video-default-frame = Fotograma predefinido
video-keys = Espaço reproduz e pausa, [ e ] definem o início e o fim, vírgula e ponto avançam um fotograma, M tira e repõe o som.
video-play = Reproduzir (Espaço)
video-pause = Pausa (Espaço)
video-sound-on = Som
video-sound-off = Sem som
video-sound-hint = Tirar ou repor o som (M)
video-unreadable = Este vídeo não pode ser reproduzido.

## Immich server
immich-title = Ligar a um servidor Immich
immich-intro = O AlbumCraft mostra as fotos do servidor com as suas classificações, favoritos, legendas, etiquetas, pessoas e álbuns. O que alterar aqui é enviado de volta ao servidor, e as aplicações do Immich também o mostram.
immich-address = Endereço do servidor
immich-email = E-mail
immich-password = Palavra-passe
immich-sign-in = Iniciar sessão
immich-signing-in = A iniciar sessão…
immich-bad-address = Este endereço não pode ser usado: { $why }
immich-unreachable = Não é possível contactar o servidor: { $error }
immich-wrong-login = O e-mail ou a palavra-passe estão errados.
immich-no-password = Este servidor só inicia sessão por OAuth, o que o AlbumCraft ainda não suporta.
immich-too-old = O Immich { $version } não é suportado: atualize o servidor para a versão mais recente do Immich.
immich-failed = Immich: { $error }
immich-trashed = { $n ->
        [one] 1 foto movida para o lixo do servidor.
       *[other] { $n } fotos movidas para o lixo do servidor.
    }
immich-waiting = { $n ->
        [one] 1 alteração pendente
       *[other] { $n } alterações pendentes
    }
immich-waiting-hint = Alterações feitas aqui que o servidor ainda não recebeu. Ficam guardadas neste computador e são enviadas assim que o servidor responder.
immich-refused = O servidor recusou uma alteração ({ $what }): { $error }
immich-edits-taken = { $n ->
        [one] Um recorte ou rotação feitos no Immich foram incluídos nas edições de 1 foto.
       *[other] Recortes ou rotações feitos no Immich foram incluídos nas edições de { $n } fotos.
    }
immich-recipe-too-large = as edições são demasiado grandes para guardar no servidor
ctx-publish-edited = Publicar a versão editada no Immich
ctx-publish-edited-hint = Enviar a foto tal como foi editada aqui, empilhada sobre a original, para que as aplicações do Immich a mostrem com todas as edições. Ocupa espaço no servidor; publicar de novo substitui-a.
task-publish = { $n ->
        [one] A publicar 1 foto editada
       *[other] A publicar { $n } fotos editadas
    }
immich-published = { $n ->
        [one] 1 foto editada publicada no servidor.
       *[other] { $n } fotos editadas publicadas no servidor.
    }
ctx-send-immich = Enviar para o Immich
folder-send-immich = Enviar a pasta para o Immich
ctx-send-immich-hint = Enviar para o servidor Immich as fotos que ainda não tem, com classificações, legendas, etiquetas, edições e álbuns. Os ficheiros daqui não são alterados.
task-send = { $n ->
        [one] A enviar 1 foto para o Immich
       *[other] A enviar { $n } fotos para o Immich
    }
immich-sent = Enviadas para o servidor: { $uploaded }. Já lá estavam: { $already }.
immich-send-was-stopped = Parado antes do fim: envie de novo para enviar o resto.
task-copy-from-server = { $n ->
        [one] A copiar 1 foto do Immich
       *[other] A copiar { $n } fotos do Immich
    }
drop-to-album = { $n ->
        [one] Pôr 1 foto em { $name }
       *[other] Pôr { $n } fotos em { $name }
    }
drop-send-immich = { $n ->
        [one] Enviar 1 foto para o Immich
       *[other] Enviar { $n } fotos para o Immich
    }
drop-copy-here = { $n ->
        [one] Copiar 1 foto do Immich para { $folder }
       *[other] Copiar { $n } fotos do Immich para { $folder }
    }
immich-copied = Copiadas do servidor para { $folder }: { $copied }. Já lá estavam: { $already }.
immich-copy-was-stopped = Parado antes do fim: copie de novo para copiar o resto.
immich-no-original = não foi possível transferir o original
immich-not-signed-in = Inicie sessão primeiro no servidor Immich.
immich-send-stopped = { $n } não enviadas: { $error }
immich-notes-unreadable = As notas guardadas para este servidor não podem ser lidas ({ $error }); foram deixadas como estavam.
immich-not-here = Não disponível para as fotografias de um servidor Immich.
immich-switch-hint = As fotografias de { $server }
immich-section = Immich – { $name }
immich-all-pictures = Todas as fotografias do servidor
immich-new-album = Novo álbum no servidor
immich-sync-now = Ler as alterações agora
immich-empty = Ainda não há fotografias no servidor.
immich-album-local-left = { $n ->
    [one] 1 fotografia deste computador ficou de fora: um álbum do servidor só contém as fotografias dele. Envie-a primeiro para o servidor.
   *[other] { $n } fotografias deste computador ficaram de fora: um álbum do servidor só contém as fotografias dele. Envie-as primeiro para o servidor.
}
immich-syncing = Immich: a ler alterações…
immich-up-to-date = Immich: atualizado
immich-offline = Immich: sem ligação
immich-signed-out = Immich: sessão terminada
immich-reading-tags = A ler etiquetas { $done } / { $total }
immich-search-failed = A pesquisa inteligente do servidor falhou: { $error }
immich-person-hide-hint = Tirar esta pessoa da lista de pessoas, também no servidor (um desconhecido). Os seus rostos ficam no servidor.
immich-person-from-server = Immich
immich-person-from-server-hint = Rostos encontrados e agrupados pelo servidor Immich
immich-person-name-empty = É preciso um nome.
immich-person-hidden = uma pessoa oculta
menu-immich-connect = Ligar ao Immich…
menu-immich-sign-out = Terminar sessão no Immich
menu-immich-show = Mostrar as fotografias do servidor
menu-immich-hide = Ocultar as fotografias do servidor
# XMP (xmp_view.rs, backend.rs, settings_view.rs)
ctx-write-xmp = Escrever as notas em XMP
ctx-write-xmp-hint = Colocar a classificação, a legenda, as etiquetas, as pessoas e as edições no XMP das fotos, para outros programas de fotos
settings-xmp-title = XMP
settings-xmp-intro = A cada análise, o AlbumCraft lê as notas que outros programas de fotos guardam em XMP, dentro da foto ou num ficheiro complementar ao lado. Escrever as notas em XMP, no menu de uma foto, coloca lá as notas do AlbumCraft.
settings-xmp-embedded = Alterar o XMP dentro dos ficheiros de foto
settings-xmp-embedded-hint = Quando uma foto já contém XMP (JPEG, PNG), escrever lá as notas. Desligado: vão para um ficheiro complementar (foto.jpg.xmp) e o ficheiro da foto não é alterado.
xmp-read = { $n ->
        [one] Notas de uma foto trazidas do seu XMP
       *[other] Notas de { $n } fotos trazidas do seu XMP
    }
xmp-read-failures = Não foi possível ler o XMP de { $n } imagens. As notas da biblioteca foram preservadas.
xmp-write-unverified = O XMP foi gravado para { $n } imagens, mas não foi possível verificar as alterações. Faça uma nova verificação para conferir o XMP salvo.
xmp-task = { $n ->
        [one] A escrever o XMP de uma foto
       *[other] A escrever o XMP de { $n } fotos
    }
xmp-result =
    Notas escritas no XMP de { $ok } de { $total ->
        [one] { $total } foto
       *[other] { $total } fotos
    } ({ $sidecars } em ficheiros complementares, { $inside } dentro das fotos)
xmp-stopped = A escrita foi parada antes do fim.
xmp-failed-list = Não escritas:
fail-xmp = Não foi possível escrever o XMP: erro inesperado.
settings-export-notes = Incluir as notas (XMP)
settings-export-notes-hint = A classificação, a legenda, as etiquetas e as pessoas, no XMP da cópia, para outros programas de fotos e sites. O local segue a definição acima.
export-notes = Notas (XMP)
export-notes-hint = A classificação, a legenda, as etiquetas e as pessoas, no XMP da cópia.
settings-export-original-colours = Manter o espaço de cor do original
export-original-colours = Espaço de cor original
export-original-colours-hint = Cópias de imagens Display P3 ou Adobe RGB mantêm suas cores e seu perfil, para impressão ou edição em outro programa. Desmarcado: toda cópia é sRGB, que todas as telas e sites mostram corretamente. Cópias enviadas por e-mail são sempre sRGB.

# folder_dates.rs: a folder's pictures were taken from one date to another
folder-dates = { $first } – { $last }

## Date taken (src/date_view.rs; taken-* are made by the core crate's taken.rs)

ctx-date = Data da foto…
info-date-hint = Alterar a data da foto…
date-title = Data da foto
date-intro = { $n ->
    [one] Quando esta foto foi tirada. O arquivo em si não é alterado.
   *[other] Quando estas { $n } fotos foram tiradas. Os arquivos em si não são alterados.
}
date-mode-set = A mesma data para todas
date-mode-shift = Mover todas as datas pelo mesmo valor (o relógio da câmera estava errado)
date-shift-intro = Digite a data e a hora reais de { $name } (agora { $date }): as outras se movem pelo mesmo valor.
date-shift-by = Move cada foto em { $by }
date-shift-none = sem alteração
date-shift-years = { $n ->
    [one] { $n } ano
   *[other] { $n } anos
}
date-shift-days = { $n ->
    [one] { $n } dia
   *[other] { $n } dias
}
date-unknown-parts = Deixe o mês, o dia ou a hora em branco se não os souber.
date-year = Ano
date-month = Mês
date-day = Dia
date-time = Hora
date-time-hint = se souber
date-unknown = Desconhecido
date-apply = Definir a data
date-reset = Usar a data do arquivo
date-reset-hint = Esquecer a data definida no AlbumCraft e voltar a usar a do arquivo
date-bad-year = Digite um ano, por exemplo 1978.
date-bad-day = Esse dia não existe.
date-bad-time = Escreva a hora como 10:30.
date-shift-needs-day = Para mover as datas é preciso o dia exato.
date-changed = { $n ->
    [one] Data alterada em 1 foto.
   *[other] Data alterada em { $n } fotos.
}
date-left-alone = { $left ->
    [one] 1 foto sem data exata ficou como estava.
   *[other] { $left } fotos sem data exata ficaram como estavam.
}
date-month-year = { $month } de { $year }
taken-bad-date = { $text } não é uma data (escreva-a como 1978, 1978-07, 1978-07-14 ou 1978-07-14T10:30)
taken-bad-year = o ano deve estar entre { $first } e { $last }

# Locations from a GPS track (geotag_view.rs; core geotag.rs)
ctx-geotag = Locais a partir de um trajeto GPS…
ctx-geotag-hint = Colocar as fotos ao longo de um trajeto GPX, pela hora de cada uma
geotag-title = Locais a partir de um trajeto GPS
geotag-intro = { $n ->
    [one] A foto recebe a posição que o trajeto GPS tinha quando foi tirada. O ficheiro não é alterado.
   *[other] Cada uma destas { $n } fotos recebe a posição que o trajeto GPS tinha quando foi tirada. Os ficheiros não são alterados.
}
geotag-pick-title = Trajetos GPX
geotag-filter = Trajetos GPX
geotag-no-file = Ainda nenhum trajeto escolhido.
geotag-pick = Escolher ficheiros GPX…
geotag-reading = A ler o trajeto e as datas das fotos…
geotag-read-failed = não foi possível ler o trajeto
geotag-track-span = { $points ->
    [one] 1 ponto, em { $from } (hora deste computador)
   *[other] { $points } pontos, de { $from } a { $to } (hora deste computador)
}
geotag-zone = Fuso horário das fotos
geotag-zone-pictures = O que as fotos indicam, senão o deste computador
geotag-clock = Relógio da câmara
geotag-clock-right = Certo
geotag-clock-slow = Atrasado
geotag-clock-fast = Adiantado
geotag-by = { "" }
geotag-gap = No máximo
geotag-gap-hint = de um ponto do trajeto
geotag-replace = Substituir também os locais que as fotos já têm
geotag-will-place = { $n ->
    [one] Será colocada 1 foto.
   *[other] Serão colocadas { $n } fotos.
}
geotag-outside = { $n ->
    [one] 1 tirada quando nada era registado
   *[other] { $n } tiradas quando nada era registado
}
geotag-kept = { $n ->
    [one] 1 mantém o seu local
   *[other] { $n } mantêm o seu local
}
geotag-no-date = { $n ->
    [one] 1 sem data e hora
   *[other] { $n } sem data e hora
}
geotag-best-zone = { $n ->
    [one] Em { $zone }, seria colocada 1.
   *[other] Em { $zone }, seriam colocadas { $n }.
}
geotag-use-zone = Usar
geotag-apply = Definir locais
geotag-apply-show = Definir e ver no mapa
geotag-done = { $n ->
    [one] Local definido para 1 foto.
   *[other] Local definido para { $n } fotos.
}
geotag-map-title = Colocadas a partir do trajeto
geotag-gpx-too-large = { $name } é demasiado grande para ser um trajeto GPS
geotag-no-points = o trajeto não tem pontos com hora

info-persons = Pessoas
persons-show-boxes = Mostrar os rostos na foto
persons-no-faces = Nenhum rosto encontrado nesta foto.
persons-unnamed = Pessoa sem nome
persons-add-face = Adicionar um rosto
persons-add-face-hint = Desenhe uma caixa em volta de um rosto que o programa não encontrou
persons-remove-face = Remover este rosto
face-added = Rosto adicionado
face-removed = Rosto removido

ctx-not-person = Não é { $name }
ctx-not-this-person = Não é esta pessoa
ctx-not-person-hint = Estas fotos não são desta pessoa: os rostos são retirados do grupo e o nome digitado nelas é removido
ctx-split-person = Criar uma nova pessoa com estas
ctx-split-person-hint = Para um grupo que mistura duas pessoas parecidas: os rostos das fotos selecionadas viram uma pessoa separada, e os outros rostos que combinam com eles vão junto
persons-use-name = Atribuir este rosto a esta pessoa
dialog-person = Pessoa
person-name-label = Nome
person-name-empty = Digite um nome.
person-name-taken = Outra pessoa já se chama { $name }. Para torná-las uma só, arraste uma sobre a outra na barra lateral.
person-edit = Editar pessoa…
person-edit-hint = Nome, legenda e descrição desta pessoa
person-remove = Remover pessoa
person-remove-hint = Tira o nome das fotos e tira os rostos da lista de pessoas (podem ser mostrados de novo na página Pessoas)
person-removed = { $name } removido
person-removed-unnamed = Pessoa removida
dialog-delete-faces = Excluir todos os dados dos rostos
delete-faces-question = Excluir deste computador todos os rostos encontrados nas suas fotos, os grupos e as imagens de rostos salvas? Os nomes que você deu, suas correções e os nomes digitados nas fotos são mantidos. A busca de rostos é desligada; você pode ligá-la de novo em Configurações, e as fotos serão analisadas novamente.
delete-faces-yes = Excluir os dados dos rostos
delete-faces-done = Dados dos rostos excluídos
settings-faces-delete = Excluir todos os dados dos rostos…
settings-faces-delete-hint = Remove deste computador os rostos encontrados, seus grupos e as imagens de rostos salvas; os nomes e as correções são mantidos
ctx-no-faces = Excluir da detecção de rostos
ctx-no-faces-hint = Pinturas, cartazes, capturas de tela de jogos: seus rostos não são procurados nem mostrados com as pessoas
ctx-faces-again = Procurar rostos de novo
ctx-faces-again-hint = Os rostos voltam a ser procurados aqui e mostrados com as pessoas
ctx-no-faces-by-folder = Excluída da detecção de rostos com { $folder }
notice-no-faces = Excluída da detecção de rostos
notice-faces-again = Os rostos voltam a ser procurados
settings-faces-excluded = Excluídos da detecção de rostos
settings-faces-excluded-none = Nada está excluído. Clique com o botão direito em fotos ou em uma pasta para excluí-las (pinturas, capturas de tela de jogos).
settings-faces-excluded-remove-hint = Procurar rostos aqui de novo
movie-encode-failed = Não foi possível fazer o filme: { $error }

## Batch rename
ctx-batch-rename = Renomear imagens…
ctx-batch-rename-hint = Procurar e substituir texto nos nomes das imagens escolhidas, com pré-visualização
folder-batch-rename = Renomear imagens…
batch-rename-title = Renomear imagens
batch-rename-intro = { $n ->
    [one] Procurar texto no nome de uma imagem e substituí-lo. Os ficheiros com o mesmo nome (um raw e o seu JPEG) e os ficheiros XMP associados são renomeados com ela.
   *[other] Procurar texto nos nomes de { $count } imagens e substituí-lo. Os ficheiros com o mesmo nome (um raw e o seu JPEG) e os ficheiros XMP associados são renomeados com elas.
}
batch-rename-no-files = As imagens de exemplo e as do servidor não podem ser renomeadas.
batch-rename-preset = Predefinição:
batch-rename-preset-none = Nenhuma
batch-rename-preset-empty = Ainda não há predefinições guardadas
batch-rename-preset-name = Nome da predefinição
batch-rename-preset-save = Guardar predefinição
batch-rename-preset-saved = Predefinição { $name } guardada
batch-rename-preset-delete = Eliminar predefinição
batch-rename-find = Procurar:
batch-rename-replace = Substituir por:
batch-rename-match-case = Maiúsculas/minúsculas
batch-rename-lower-ext = Extensões em minúsculas (.JPG → .jpg)
batch-rename-jpeg = Escrever .jpeg como .jpg
batch-rename-jpeg-hint = Só o nome muda: o ficheiro não é convertido.
batch-rename-will = { $n ->
    [one] Um ficheiro a renomear
   *[other] { $count } ficheiros a renomear
}
batch-rename-unchanged = { $n ->
    [one] um sem alterações
   *[other] { $count } sem alterações
}
batch-rename-skipped = { $n ->
    [one] um não pode ser renomeado
   *[other] { $count } não podem ser renomeados
}
batch-rename-unchanged-row = sem alterações
batch-rename-companion = mesmo nome
batch-rename-sidecar = ficheiro associado
batch-rename-case = só maiúsculas
batch-rename-nothing = Escreva o texto a procurar ou escolha uma opção de extensão.
batch-rename-button = Renomear
batch-rename-confirm = { $n ->
    [one] Renomear um ficheiro?
   *[other] Renomear { $count } ficheiros?
}
batch-rename-confirm-safe = Nenhum ficheiro é substituído, e pode anular.
batch-rename-confirm-skipped = { $n ->
    [one] Um ficheiro não pode ser renomeado e mantém o nome.
   *[other] { $count } ficheiros não podem ser renomeados e mantêm o nome.
}
batch-rename-back = Voltar
batch-rename-changed = Os ficheiros mudaram desde a pré-visualização: verifique a nova pré-visualização.
batch-rename-done = { $n ->
    [one] Um ficheiro renomeado
   *[other] { $count } ficheiros renomeados
}
batch-rename-undone = { $n ->
    [one] Um ficheiro voltou ao nome anterior
   *[other] { $count } ficheiros voltaram ao nome anterior
}
rename-preset-no-name = Escreva um nome para a predefinição.
rename-problem-taken = Esse nome já existe.
rename-problem-duplicate = Outro ficheiro receberia o mesmo nome.
rename-problem-missing = O ficheiro já não está lá.
rename-problem-not-local = Não é um ficheiro deste computador.
rename-problem-group = Fica com um ficheiro do mesmo nome que não pode ser renomeado.
rename-problem-shared-sidecar = Fica: o seu ficheiro XMP também pertence a um ficheiro que não é renomeado.
rename-problem-split = Fica: os ficheiros com este nome receberiam nomes diferentes.
rename-problem-notes-there = A biblioteca guarda notas de uma imagem com esse nome.
rename-problem-hidden = Um nome começado por . ou $ esconderia a imagem da biblioteca.
rename-notes-there = A biblioteca guarda notas de { $name } (uma imagem que esteve aí): nada foi renomeado.
rename-no-library = Renomear precisa de uma biblioteca guardada: nada foi renomeado.
rename-recover-undecided = O registo de uma renomeação em lote na biblioteca não pode ser lido, por isso as renomeações em { $path } ficam como estão: veja ambos antes de o remover.
library-rename-pending = Uma renomeação em lote parada a meio tem de ser terminada primeiro: inicie o AlbumCraft de novo e depois mova a biblioteca.
rename-problem-name-in-use = Outros ficheiros já têm esse nome com outra extensão.
rename-problem-spaces = Um nome não pode começar nem acabar com um espaço.
rename-problem-no-stem = O nome ficaria vazio.
rename-failed = Não foi possível renomear { $path }: { $error }
rename-changed = { $name } mudou desde a pré-visualização: veja de novo.
rename-stranded = Alguns ficheiros não puderam ser repostos: { $list }. A lista está em { $journal }.

## Batch rename: camera numbering
batch-rename-mode-replace = Localizar e substituir
batch-rename-mode-camera = Numeração da câmara
batch-camera-label = Câmara:
batch-camera-none = Escolher uma câmara
batch-camera-edit = Editar…
batch-camera-new = Nova câmara…
batch-camera-no-profiles = Crie primeiro uma câmara: os nomes que dá (como DSC_####), o início dos novos nomes e o ciclo.
batch-camera-counter = Contador: ciclo { $cycle }, foto { $frame }
batch-camera-counter-date = Contador: ciclo { $cycle }, foto { $frame } ({ $date })
batch-camera-counter-none = O contador ainda não está definido.
batch-camera-learn = Ler o contador destas imagens
batch-camera-learned = Encontrado: ciclo { $cycle }, foto { $frame }. Nomes renomeados: { $renamed } · nomes da câmara: { $camera } · deixados de fora: { $other }.
batch-camera-learned-nothing = Estas imagens não dão nenhum contador: nenhuma tem um nome renomeado ou uma data.
batch-camera-use-counter = Usar este contador
batch-camera-counter-set = Contador definido: ciclo { $cycle }, foto { $frame }.
batch-camera-start = Ciclo da primeira imagem:
batch-camera-start-auto = Automático
batch-camera-start-auto-hint = Voltar a tirar o ciclo do contador da câmara
batch-camera-from-counter = (do contador)
batch-camera-span = As imagens vão do ciclo { $first } ao { $last }.
batch-camera-checked = Verifiquei o ciclo
batch-camera-checked-counter = Verifiquei o contador
batch-camera-check-first = Verifique primeiro o ciclo.
batch-camera-name = Nome
batch-camera-make = Marca
batch-camera-model = Modelo
batch-camera-serial = Número de série
batch-camera-from-pictures = Das imagens
batch-camera-patterns = Nomes da câmara
batch-camera-patterns-hint = Os nomes que a câmara dá, # para cada algarismo, separados por vírgulas: DSC_####, _DSC####
batch-camera-prefix = Os novos nomes começam por
batch-camera-cycle-digits = Algarismos do ciclo
batch-camera-first-cycle = Primeiro ciclo
batch-camera-example = Exemplo: { $from } → { $to }
batch-camera-set-counter = Definir o contador:
batch-camera-cycle = ciclo
batch-camera-frame = foto
batch-camera-set = Definir
batch-camera-clear-counter = Limpar
batch-camera-save = Guardar câmara
batch-camera-delete = Eliminar câmara
batch-camera-confirm-counter = O contador da câmara ficará no ciclo { $cycle }, foto { $frame }.
camera-check-pattern = Indique os nomes da câmara com um # para cada algarismo, como DSC_####.
camera-check-digits = Todos os padrões precisam do mesmo número de #.
camera-check-cycle = O número do ciclo tem de 1 a 4 algarismos.
camera-check-name = Dê um nome à câmara.
camera-check-same-name = Outra câmara tem esse nome.
camera-cycle-too-big = O ciclo { $cycle } precisa de mais algarismos do que o perfil dá.
camera-doubt-no-counter = O contador desta câmara ainda não está definido: verifique o ciclo inicial.
camera-doubt-older = Algumas imagens são mais antigas do que o contador da câmara: verifique o ciclo inicial.
camera-doubt-reset = O número desce de { $after } para { $then }: a numeração da câmara pode ter sido reiniciada. Verifique os ciclos.
camera-doubt-same-frame = A fotografia { $frame } está lá duas vezes (cópias em duas pastas, ou outra câmara): ambas recebem o mesmo ciclo. Verifique-as.
camera-doubt-bodies = Estas imagens vêm de vários corpos deste modelo ({ $bodies } números de série), com contagens separadas: dê um número de série à câmara, ou verifique os ciclos.
camera-doubt-no-serial = Imagens sem o número de série da câmara: { $pictures }. Verifique que vêm desta câmara.
camera-doubt-out-of-order = Imagens renomeadas fora de ordem por data: { $pictures }. Verifique o contador.
camera-doubt-no-date = Nomes da câmara sem data de captura, deixados de fora: { $pictures }. O contador pode ficar demasiado baixo.
camera-doubt-same-second = Nomes da câmara tirados no mesmo segundo que o mais alto renomeado, sem fração de segundo para os ordenar: { $pictures }. O contador pode ficar um ciclo demasiado alto.
rename-problem-no-number = O nome não segue o padrão da câmara.
rename-problem-other-camera = Tirada com outra câmara.
rename-problem-no-date = Sem data de captura: o seu lugar na contagem da câmara não é conhecido.
rename-problem-disagree = O ficheiro raw e o seu JPEG não concordam na data, na câmara ou no número de série.
batch-rename-intro-camera = { $n ->
    [one] Nomear uma imagem segundo a numeração da sua câmara: um prefixo, o ciclo (quantas vezes o contador da câmara deu a volta) e o número da câmara. Um raw e o seu JPEG recebem o mesmo nome.
   *[other] Nomear { $count } imagens segundo a numeração da sua câmara: um prefixo, o ciclo (quantas vezes o contador da câmara deu a volta) e o número da câmara. Um raw e o seu JPEG recebem o mesmo nome.
}
rename-journal-failed = Não foi possível guardar a lista de renomeações ({ $error }): nada foi renomeado.
rename-recover-unreadable = A lista de renomeações { $path } não pode ser lida: verifique-a antes de a apagar.
rename-recover-kept = Algumas renomeações interrompidas não puderam ser concluídas sem adivinhar: { $list }. A lista está em { $path }.
rename-recover-missing = { $name } não está onde foi deixado
rename-recover-taken = { $name } está ocupado por outro ficheiro
rename-recover-twice = { $name } tem vários nomes
rename-undo-unknown = Esta renomeação não é conhecida da biblioteca (já não pode ser desfeita).
rename-undo-twice = Esta renomeação já foi desfeita.
rename-undo-undo = Um Desfazer não pode ser desfeito: renomeie os ficheiros de novo.
rename-undo-changed = { $name } mudou desde a renomeação: fica como está.
rename-undo-gone = { $name } já não está na biblioteca.
rename-unsafe-disk = este disco não consegue renomear um ficheiro sem o risco de substituir outro ({ $error })
rename-twice = { $name } aparece duas vezes na lista.
rename-not-saved = Os ficheiros foram renomeados mas a biblioteca não pôde ser guardada ({ $error }): o AlbumCraft conclui no próximo arranque.
batch-rename-undo-sidecars = { $n ->
    [one] Um ficheiro XMP foi reescrito desde a renomeação ({ $names }). Desfazer devolve-o tal como está agora.
   *[other] { $n } ficheiros XMP foram reescritos desde a renomeação ({ $names }). Desfazer devolve-os tal como estão agora.
}

## Stacks
info-stack = Pilha
stack-open = Abrir pilha
stack-close = Fechar pilha
stack-make-cover = Pôr no topo da pilha
stack-unstack = Desfazer a pilha
stack-unstack-hint = Mostrar estas fotos separadamente de novo
stack-unstacked = { $n ->
    [one] Pilha desfeita
   *[other] { $n } pilhas desfeitas
}
stack-cover-set = { $name } está agora no topo da sua pilha
rename-stack-too = { $n ->
    [one] A outra foto da sua pilha recebe o mesmo nome.
   *[other] As outras { $n } fotos da sua pilha recebem o mesmo nome.
}
menu-open-stacks = Abrir todas as pilhas
menu-close-stacks = Fechar todas as pilhas
settings-stacks = Pilhas
settings-stacks-by-name = Empilhar as fotos que só diferem na extensão
settings-stacks-by-name-hint = Um ficheiro RAW e o seu JPEG (DSC_0001.NEF e DSC_0001.JPG), ou uma foto e o seu vídeo Live Photo, são mostrados como uma só foto com um número. O JPEG é mostrado no topo.

## Settings › Interface › Monitor colour profile (monitor.rs)
settings-monitor = Perfil de cor da tela
settings-monitor-system = O perfil do sistema para esta tela
settings-monitor-off = Nenhum (mostrar as imagens em sRGB)
settings-monitor-file = Um arquivo de perfil
settings-monitor-choose = Escolher arquivo…
settings-monitor-pick-title = Perfil de cor da tela
settings-monitor-filter = Perfis ICC
settings-monitor-reading = Lendo o perfil…
settings-monitor-converted = As imagens são mostradas através de “{ $name }”.
settings-monitor-same = “{ $name }” descreve sRGB: as imagens são mostradas tal como são.
settings-monitor-unusable = Este perfil não pode ser usado ({ $why }): as imagens são mostradas em sRGB.
settings-monitor-problem = Não foi possível ler o perfil: { $why }
settings-monitor-none = O sistema não indica nenhum perfil: as imagens são mostradas em sRGB.
settings-monitor-macos = O macOS já mostra cada janela através do perfil da tela.
settings-monitor-from = De { $from }
settings-monitor-again = Ler novamente
settings-monitor-again-hint = Depois de mudar o perfil da tela nas configurações do sistema
settings-monitor-note = Em uma tela de gama ampla, as imagens parecem saturadas demais sem o seu perfil. O perfil da tela principal é usado em todas as telas.

## Print screen: the printer's colours (print_view.rs, printer_colours_ui)
print-colours-driver = Cores: ajustadas pelo CUPS ao perfil do driver “{ $name }” (perceptual).
print-colours-none = Cores: enviadas em sRGB (o driver desta impressora não tem perfil de cor).
print-colours-unknown = Cores: não foi possível ler o perfil do driver ({ $why }).
print-colours-hint = { $n ->
    [one] O driver tem um perfil de cor.
   *[other] O driver tem { $n } perfis de cor; o CUPS usa o do tipo de papel e da qualidade definidos para esta impressora nas configurações do sistema.
}

## Named imports (core)
import-name-no-camera = O perfil de câmara escolhido para os nomes já não existe: escolha outro.
import-name-no-cameras = Ainda não há nenhum perfil de câmara: crie primeiro um em Mudar o nome das imagens…
import-name-no-preset = Não há nenhuma predefinição de nomes chamada { $name }.
import-name-preset-camera = A predefinição { $name } indica um perfil de câmara que já não existe: altere a predefinição.
import-reason-taken = Já existe um ficheiro com esse nome na pasta.
import-reason-twice = Outra imagem receberia o mesmo nome.
import-reason-in-use = Já existem imagens com esse nome na pasta, ou outra imagem também o recebe.
import-reason-notes = A biblioteca guarda notas de uma imagem com esse nome nesse local.
import-reason-no-profile = Nenhum perfil de câmara corresponde sem dúvida: escolha um.
import-reason-unknown-profile = O seu perfil de câmara já não existe.
import-reason-unsupported = { $name } não pode ser importado por esta versão, e a imagem não é separada dele.
import-reason-unreadable = { $name } não pode ser lido no cartão.
import-reason-in-library = A biblioteca já tem estas imagens.
import-reason-imported = Uma importação anterior copiou estas imagens.
import-reason-partly = A biblioteca tem alguns destes ficheiros, não todos: copie a imagem inteira ou deixe-a.
import-dest-bad = O destino tem de ser o caminho completo de uma pasta dentro de uma pasta existente.
import-dest-name = O nome da pasta de destino não pode ser lido como texto: escolha outro.
import-dest-parent = Não é possível usar { $folder }: { $error }
import-dest-unreadable = Não é possível ler a pasta { $folder }: { $error }
import-dest-not-folder = { $folder } não é uma pasta.
import-dest-overlap = O destino não pode estar dentro da pasta de origem nem contê-la.
import-name-no-library = Dar nomes ao importar precisa de uma biblioteca guardada.
import-source-bad = A origem tem de ser o caminho completo de uma pasta.
import-source-unreadable = Não é possível ler { $folder }: { $error }
import-source-not-folder = { $folder } não é uma pasta.
import-files-unknown = Não são imagens da origem: { $files }
import-commit-unreadable = Não é possível ler o registo { $path }: veja-o antes de o apagar.
import-busy = Está a decorrer outra importação para esta biblioteca: tente de novo quando terminar.
import-stale = Algo mudou desde a pré-visualização (um ficheiro, um nome, o contador de uma câmara): veja a nova pré-visualização.
import-confirm = Verifique primeiro as dúvidas da numeração da câmara e confirme-as.
import-conflicts = { $n } imagens não podem ser copiadas com os nomes mostrados: deixe-as de fora ou mude os nomes.
import-named-truncated = A pasta tem mais imagens do que uma importação lista: escolha uma pasta mais pequena.
import-nothing = Nada para copiar.
import-dest-unsafe = Em { $folder } não é possível dar nome às cópias sem o risco de substituir um ficheiro ({ $error }): escolha uma pasta noutro disco.
import-source-changed = { $name } mudou no cartão desde a pré-visualização.
import-source-gone = Já não é possível ler { $name }.
import-copy-failed = Não foi possível copiar { $name }: { $error }
import-verify-failed = A cópia de { $name } não é igual ao original: o disco pode estar a falhar.
import-name-appeared = { $name } apareceu na pasta desde a pré-visualização.
import-publish-failed = Não foi possível dar o nome a { $name }: { $error }
import-commit-failed = Não foi possível registar a importação ({ $error }): a imagem foi retirada.
import-recover-unreadable = Não é possível ler o registo de uma importação em { $path }: veja-o antes de o apagar.
import-recover-changed = { $path } mudou desde que o AlbumCraft o criou: veja-o antes de o apagar.
import-recover-unproven = { $path } tem um nome que uma importação reservou, mas o AlbumCraft não o criou: veja-o antes de o apagar.
import-recover-evidence = O registo { $path } de uma importação não pode ser lido ({ $error }): as suas cópias são mantidas.
import-library-unreadable = Não foi possível ler a biblioteca durante a importação ({ $error }): as fotos copiadas até agora ficam.
import-profile-changed = A câmara { $name } foi alterada noutra janela ou programa durante a importação: as fotos copiadas até agora ficam; pré-visualize de novo para importar o resto.
import-copy-changed = { $name } foi alterado, substituído ou removido na pasta durante a importação: o que lá está agora fica.
import-name-claimed = { $name } recebeu notas na biblioteca durante a importação: pré-visualize de novo para importar o resto.
import-request-reused = O id de pedido { $id } foi usado noutra importação ({ $transaction }): use um id novo para uma importação nova.
import-unresolved = Uma importação anterior para esta biblioteca não pôde ser concluída; nada é importado até que isto seja verificado:
import-recovered = O AlbumCraft parou durante esta importação; foi concluída quando a biblioteca voltou a ser aberta.
library-import-pending = Há uma importação em curso ou parada a meio: deixe-a terminar (ou abra de novo o AlbumCraft) e depois mova a biblioteca.

## Named imports (window)
import-names = Nomes
import-names-keep = Manter os nomes do cartão
import-names-preset = Predefinição de nomes
import-names-camera = Numeração da câmara
import-names-replace = Localizar e substituir
import-names-each-camera = A câmara de cada imagem
import-names-no-presets = Ainda não há nenhuma predefinição de nomes guardada.
import-names-no-cameras = Ainda não há perfis de câmara: crie um em Mudar o nome das imagens…
import-names-find = Localizar
import-names-replace-with = Substituir por
import-names-match-case = Diferenciar maiúsculas
import-names-lower-ext = Extensão em minúsculas
import-names-jpg = .jpeg como .jpg
import-names-planning = A calcular os nomes…
import-names-summary = { $n ->
    [one] Uma imagem ({ $files } ficheiros) será copiada com o novo nome.
   *[other] { $n } imagens ({ $files } ficheiros) serão copiadas com os novos nomes.
}
import-names-example = { $from } → { $to }
import-names-counter = { $camera }: { $before } → { $after }
import-names-dups = { $n ->
    [one] Uma imagem já está na biblioteca.
   *[other] { $n } imagens já estão na biblioteca.
}
import-names-held = { $n ->
    [one] Uma imagem não pode ser copiada como previsto: { $why }
   *[other] { $n } imagens não podem ser copiadas como previsto, por exemplo: { $why }
}
import-names-skip = Copiar as outras e deixar essas no cartão
import-names-doubts = { $camera }: { $doubts }
import-names-confirm = Verifiquei a numeração: está certa
import-names-no-undo = Uma importação não pode ser anulada; o seu recibo lista cada cópia.
import-names-new = Novo nome: { $name }
import-names-held-one = Fica no cartão: { $why }
import-named-done = { $n ->
    [one] Uma imagem ({ $files } ficheiros) copiada para { $path }.
   *[other] { $n } imagens ({ $files } ficheiros) copiadas para { $path }.
}
import-named-held = { $n ->
    [one] Uma imagem ficou no cartão.
   *[other] { $n } imagens ficaram no cartão.
}
import-named-failed = A importação não começou: { $error }
