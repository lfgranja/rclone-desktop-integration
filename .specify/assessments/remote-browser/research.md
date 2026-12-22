# Research: remote-browser

**Pergunta decisória**: qual recorte dá poder de operação sem virar motor de sync nem oferecer ação destrutiva sem rede de segurança?

**Eixo** (`sources/operations.md`):

- `operations/*` cobre listar, stat, criar pasta, mover e apagar `[EV]`.
- `sync/copy` assíncrono devolve um job `[EV]`; o app já acompanha transferências por `core/stats` (grupo `job/N`), então o job é observável sem pollar `/job/list`.
- `operations/fsinfo` (spec 019) diz o que cada backend suporta: é o gate para desabilitar ações `[EV do 019]`.
- A anti-meta do projeto (nada de motor de sync/conflitos) limita o escopo: o app aciona o rclone e mostra o resultado.

**Síntese**: navegar e operar um remote com confirmação destrutiva e gate de fsinfo é viável e alinhado; o sync como job deve ser um disparo único com acompanhamento pelo painel de transferências existente, não um motor próprio.
