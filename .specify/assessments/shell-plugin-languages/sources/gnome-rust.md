# Evidência — eixo GNOME/Rust: Python é obrigatório em Nautilus/Nemo/Caja?

- **Assessment**: `shell-plugin-languages` · eixo: `gnome-rust` (subagente de evidência — sem decisão, sem síntese, sem artefato canônico)
- **Pergunta decisória**: Python é obrigatório para extensões Nautilus/Nemo/Caja, ou Rust pode implementar `InfoProvider`/`MenuProvider` hoje com bindings estáveis?
- **Data da coleta**: 2026-12-12 · **Método**: leitura de fontes primárias web (allow-list confirmada) + leitura do código local. Nenhum build/load real executado neste ambiente — tudo que depende disso é `[NV]`.
- **Selos**: `[EV]` = primária lida diretamente (página/arquivo bruto buscado); `[EV-mirror]` = primária vista apenas via snippet/índice de busca (não buscada integralmente); `[MT]` = alegação do próprio autor/manutenidor no README (auto-reportada, sem teste independente aqui); `[NV]` = não verificado ao vivo; `[INF]` = inferência deste eixo. Confiança: alta/média/baixa por achado.
- **Independência**: docs GNOME + código-fonte GNOME = **um** upstream (declarado onde conta). GitHub de projetos Rust independentes entre si conta como fontes separadas deles, mas cada um é `[MT]` até prova de uso.

## 0. Baseline local (o que existe hoje no repo)

- `[EV]` alta — `shell_integration/nautilus/rclone_overlay.py` é **um único arquivo** servindo os três managers: seleciona namespace por `comm` do processo (`nautilus*`/`nemo*`/`caja*`), com fallback por diretório de instalação e por probe de typelib; versões tentadas: `Nautilus ["4.1","4.0"]`, `Nemo ["3.0"]`, `Caja ["2.0"]` (linhas 192–270). Define `RcloneOverlayExtension(GObject.GObject, FM.InfoProvider)` para todos e `RcloneMenuExtension(..., FM.MenuProvider)` **somente** quando `_NAMESPACE_LOADED == "Nautilus"` (linhas 467–524). Ou seja: hoje, um `.py` por usuário (XDG) cobre 3 ABIs porque o loader Python de cada manager o carrega e o PyGObject resolve o namespace em runtime.

## 1. Mecanismos de extensão GNOME (as três superfícies)

### 1.1 Nautilus — dois loaders, um é C nativo

- `[EV]` alta — **Loader nativo C**: `libnautilus-extension` (pkg-config `libnautilus-extension`, header `nautilus-extension.h`; API 4.1 atual, árvore 52.alpha) expõe as interfaces `ColumnProvider`, `FileInfo`, `InfoProvider`, `MenuProvider`, `PropertiesModelProvider` e as três funções de módulo `module_initialize`/`module_list_types`/`module_shutdown`, com a nota literal: *"This function is not directly available to language bindings"* — ou seja, quem carrega uma `.so` nativa deve exportar esses símbolos à mão, fora de qualquer binding gerado. Fonte: índice Nautilus 4.1 e página de `module_initialize` (gnome.pages). Não-independência declarada: docs + `nautilus.h` referenciam o mesmo upstream GNOME.
- `[EV]` alta — O carregador do Nautilus (`nautilus-module.c`, mesmo upstream) faz `g_module_open` da `.so` e resolve por nome `nautilus_module_initialize`, `nautilus_module_shutdown`, `nautilus_module_list_types`; sem os três símbolos, o módulo é rejeitado com warning. Isso confirma: **o contrato é uma ABI C de `.so`, não uma linguagem**.
- `[EV]` alta — **Loader Python** (`nautilus-python`, pacote distro `python3-nautilus`): extensão C que embute o interpretador e carrega `.py` de `nautilus-python/extensions` sob `$XDG_DATA_HOME` (fallback `~/.local/share`), do `datadir` configurado e de cada entrada de `XDG_DATA_DIRS`; cada classe do script deve derivar de `GObject.GObject` + um `*Provider` do namespace GI `Nautilus`. Requer restart do Nautilus. Fonte: overview do manual nautilus-python (gnome.pages) — independente do item anterior quanto ao mecanismo, mesmo upstream quanto à API.
- `[EV]` alta — Assinaturas (API 4.x): `InfoProvider` = `update_file_info(provider, file, GClosure*, NautilusOperationHandle**)` retornando `OperationResult` (suporta async via `update_complete_invoke`) + `cancel_update`; pré-requisito: o tipo deve herdar de `GObject`. `MenuProvider` = `get_file_items(provider, GList* files)` / `get_background_items(provider, folder)` retornando `GList*` de `MenuItem`, sem argumento `window` (removido na migração p/ API 4.0; na 3.x havia `window`). Fontes: páginas `iface.InfoProvider`/`iface.MenuProvider` do Nautilus 4.1 (um upstream) + manual nautilus-python (segundo canal, mesmo upstream).

### 1.2 Nemo (Cinnamon) — fork Gtk3 do Nautilus, mesmo padrão duplo

- `[EV]` alta — `libnemo-extension` é a API C nativa (headers `nemo-menu-provider.h` etc. em `linuxmint/nemo`); a assinatura **difere** da do Nautilus 4: `get_file_items(provider, GtkWidget *window, GList *files)` — há argumento `window` (API congelada na era Gtk3). `[EV-mirror]` média — o header foi lido via snippet de busca do GitHub, não por fetch integral.
- `[EV]` alta — `nemo-python` (em `linuxmint/nemo-extensions`) é o loader Python: extensão C `libnemo-python.so` instalada em `nemo/extensions-3.0/`, scripts carregados de `$XDG_DATA_DIRS/nemo-python/extensions` (inclui `~/.local/share` e `/usr/share`); o README do próprio projeto chama os bindings de **"unstable bindings"** e declara que recarregar o `.py` exige reiniciar o Nemo. Fonte: README bruto buscado no GitHub (projeto independente do GNOME).
- `[INF]` média — Namespace GI `Nemo-3.0` (corroborado localmente, §0) e typelib `gir1.2-nemo-3.0` acompanham o pacote `nemo`; a `.so` nativa vai para o diretório de sistema de extensões do Nemo (`extensions-3.0`, configurável em build via `NEMO_EXTENSION_DIR`/`PYTHON_EXTENSION_DIR` no meson do nemo-python).

### 1.3 Caja (MATE) — fork Gtk3 mais antigo, mesmo padrão duplo

- `[EV]` alta — `libcaja-extension` (em `mate-desktop/caja`) define as mesmas interfaces (`CajaInfoProvider`, `CajaMenuProvider`, …) em C/GObject/Gtk3; `[EV-mirror]` média — o header `caja-menu-provider.h` lido via snippet mostra ainda um terceiro vfunc legado, `get_toolbar_items`, que Nautilus 4 e Nemo atuais não têm: terceira assinatura distinta.
- `[EV]` alta — `python-caja` (bindings Python, `mate-desktop/python-caja`): scripts carregados **somente** de `$XDG_DATA_DIR/caja-python/extensions`; README também diz "unstable bindings" e "não é possível recarregar o `.py` sem reiniciar o caja"; requisitos declarados: Caja ≥1.17.1, Python 3.6, PyGObject 3. Fonte: página do repo no GitHub.
- `[EV-mirror]` média — Extensões C do Caja instalam `.so` em `$(libdir)/caja/extensions-2.0/` **mais** um arquivo-registro `/usr/share/caja/extensions/<nome>.caja-extension` (padrão visível nos pacotes `caja-extensions` 1.28: `libcaja-av.so`, `libcaja-open-terminal.so`, …). Namespace GI `Caja-2.0` (corroborado localmente, §0).

**Síntese factual da seção (sem decidir)**: nas três superfícies há (a) um loader de `.so` C nativa com ABI própria por manager/versão e (b) um loader Python embutido que lê `.py` por usuário. Python é um dos dois caminhos suportados — não o único mecanismo que o manager oferece. `[INF]` alta a partir dos itens acima.

## 2. Opções Rust hoje

### 2.1 Binding crates publicados — existem, mas parados na era Gtk3

- `[EV]` alta — `nautilus-extension` **0.8.0** (2022-07-27, última de 15 versões): "Safe Rust wrapper for libnautilus-extension"; requisitos declarados: **Nautilus 3, Gtk+ 3.20+, Rust 1.57+**; dependências pinadas em `gtk-sys ^0.15.3`, `glib-sys/gio-sys/gobject-sys ^0.15.10`. Fonte: página do crate no docs.rs (busca integral) + crates.io via snippet `[EV-mirror]`.
- `[EV]` alta — `nemo-extension` **0.6.1** (2021-04-15, única versão): mesmo desenho (traits `InfoProvider`/`MenuProvider`/`ColumnProvider`/`PropertyPageProvider`, macro `nemo_module`), mas dependências `gtk-sys ^0.9.2`, `glib-sys ^0.9.1` — geração gtk-rs pré-0.16. Fonte: docs.rs integral.
- `[EV-mirror]` média (negativo com escopo) — Buscas em 2026-12-12 por `caja-extension`/Caja em crates.io, docs.rs e GitHub **não encontraram** crate Rust para `libcaja-extension`; o crate `caja` no crates.io é um tipo array não relacionado. Escopo do negativo: índices públicos dessas três fontes, nesta data.
- `[EV-mirror]` média (negativo com escopo) — **Nenhum crate gir-style para `Nautilus-4.0`/`4.1` encontrado**: a listagem de `gtk-rs/gir-files` (repo que guarda os `.gir` oficiais p/ gerar bindings gtk-rs) **não contém** `Nautilus-*.gir`; o keyword `nautilus` no crates.io retorna como relevantes apenas os dois crates legados do talklittle (demais resultados são o NautilusTrader, sem relação). Não se afirma inexistência absoluta fora dessas fontes.

### 2.2 GI dinâmico a partir de Rust (`girepository`) — há metadados, não há runtime tipo PyGObject

- `[EV]` alta — O crate `gi-repository` **0.1.0** (2022-12-05, versão única; deps `glib ^0.16.4`, `gi-repository-sys ^0.0.1`) expõe `Repository` (namespace → `.typelib`, `require`, `find_by_name` retornando `BaseInfo`): é binding da API de **introspecção de metadados do `girepository-1.0`**, não um runtime de chamada dinâmica. No código-fonte exposto no docs.rs, `Typelib::load_symbol` termina em `todo!("dlopen symbol")`. Fontes: página do crate + fonte de `typelib.rs` (docs.rs).
- `[EV-mirror]` média — A API migrou para `girepository-2.0`/`GIRepository-3.0` (GLib 2.80+, typelibs 3.0, singleton removido) — documentado nas docs.gtk.org; **não foi encontrado** crate Rust para a 2.0 nas buscas desta data `[NV]` quanto à completude.
- `[INF]` alta — Conclusão técnica: via GI dinâmico em Rust hoje exigiria implementar à mão a invocação via `libffi`/closures a partir dos `BaseInfo` — ou seja, reimplementar o miolo do PyGObject. Não é um caminho "binding pronto".

### 2.3 A maquinaria gtk-rs de subclassing existe — falta o tipo gerado de cada interface

- `[EV]` alta — `glib::subclass::types::ObjectSubclass` (docs.rs, glib 0.22.11) tem tipo associado `Interfaces: InterfaceList<Self>` ("List of interfaces implemented by this type") e `ParentType` — o desenho exato p/ "subclasse de `GObject.Object` implementando `Nautilus.InfoProvider`". `[EV-mirror]` média — a doc do macro `object_subclass` (gtk-rs.org, via busca) descreve registro como **tipo dinâmico** (`object_subclass_dynamic`, `on_implementation_load(type_module)`) dentro de `TypeModule`/`TypePlugin`, que é precisamente o ponto de entrada de um loader de `.so` de file manager.
- `[INF]` alta — O que **não** há (§2.1) é a crate gerada/manual que declare os tipos Rust `NautilusInfoProvider`/`NemoInfoProvider`/etc. para preencher `Interfaces` na API atual. Gerar via ferramenta `gir` a partir do `.gir` de sistema (`gir1.2-nautilus-4.x`, `gir1.2-nemo-3.0`, `Caja-2.0` via introspecção do MATE) é o caminho documentado do gtk-rs `[EV-mirror]`, mas ninguém publicou esse artefato nas fontes verificadas.

### 2.4 Extensões Rust reais na natureza (escopo: GitHub, busca 2026-12-12)

- `[EV]` alta (existência) / `[MT]` média (qualidade/uso) — **`hivepaas/context-menu-rs`** (2026, MIT): crate `context-menu-nautilus` é `cdylib` (não publica no crates.io; `publish=false`), depende só de `libc` + crate irmão próprio, **sem gtk-rs e sem dev-files do Nautilus em build** (símbolos resolvidos em runtime contra `libnautilus-extension.so.4`); `src/ffi.rs` é o único `unsafe` do crate (workspace nega `unsafe_code` fora dele), toda função chamada pelo Nautilus captura panic e mostra nada; implementa **MenuProvider** para Nautilus ≥43 (API 4) com harness de teste em C que carrega a `.so` como o Nautilus faria. Fontes: README, `docs/nautilus.md` e `Cargo.toml` brutos no GitHub.
- `[EV]` alta (existência) / `[MT]` baixa-média — **`geonizeli/nautilus-open-terminal`** (2026, GPL-3.0): `cdylib` Rust puro, **FFI manual integral** (structs C repr(C), `extern "C"` para glib/gobject/gio/nautilus-extension, zero crates de binding), exporta `nautilus_module_initialize/shutdown/list_types`, registra tipo via `g_type_module_register_type` + `g_type_module_add_interface(nautilus_menu_provider_get_type())`, implementa **só MenuProvider**, foca Arch Linux (`/usr/lib/nautilus/extensions-4`), 1 commit, 0 stars/forks. Fonte: README + `Cargo.toml` + `src/lib.rs` brutos no GitHub.
- `[EV-mirror]` média — **`talklittle/nautilus-extension-rs` + `tmsu-nautilus-rs`**: uso real e empacotado (`.deb`, `.so` em `extensions-3.0`) na era Nautilus 3/Gtk3 — é a prova histórica de que o modelo `cdylib`+wrapper funciona; é também a base do crate defasado de §2.1.

## 3. O que uma implementação Rust exigiria concretamente (por manager)

1. `[EV]` alta — **Um `cdylib` por ABI**: `crate-type = ["cdylib"]` exportando os símbolos exatos do loader — `nautilus_module_*` (API 4, Nautilus ≥43 `[MT]` no context-menu-rs), `nemo_module_*` (extensions-3.0), `caja_module_*` (extensions-2.0). Não há fonte única: são 3 APIs C distintas (assinaturas de §1 divergem entre si, inclusive o argumento `window` e o vfunc legado do Caja).
2. `[EV]` alta — **Registrar um tipo GObject dinâmico** via `GTypeModule` recebido em `*_module_initialize` (`g_type_module_register_type(G_TYPE_OBJECT, …)` + `g_type_module_add_interface` p/ cada provider, ou o equivalente `object_subclass_dynamic` do gtk-rs, §2.3), preenchendo os vtables das interfaces (`update_file_info`+`cancel_update`; `get_file_items`/`get_background_items`) com `extern "C"` que **nunca** propaguem panic — panic que atravessa FFI aborta o processo hospedeiro, regra documentada do gtk4 `[EV-mirror]`. Os dois exemplares API-4 encontrados fazem exatamente `catch_unwind`/retorno-vazio (§2.4).
3. `[EV]` alta — **Instalação em diretório de sistema, não por usuário (Nautilus)**: a doc do context-menu-rs é explícita — o Nautilus carrega extensões **somente** da pasta do sistema definida em build (`$libdir/nautilus/extensions-4`, consultável via `pkg-config --variable=extensiondir libnautilus-extension-4`); *"A per-user install cannot put one there"*; Flatpak/Snap/AppImage ficam de fora. Para Nemo/Caja o padrão espelhado é `.so` em `extensions-3.0`/`extensions-2.0` de sistema (+ arquivo `.caja-extension` no Caja) `[EV-mirror]`. Isto **inverte** o modelo atual do produto (payload embutido instalado por usuário em XDG, spec 003 local): Rust nativo exigiria pacote/instalação privilegiada ou escrita em pasta do sistema.
4. `[INF]` alta — **Typelib é irrelevante na rota nativa** (a `.so` linka/resolve símbolos da `lib*-extension.so` do manager já carregado; o context-menu-rs inclusive constrói sem dev-files). Typelib só importa na rota Python/GI e na geração de bindings via `gir` em tempo de build (`gir1.2-*` instalado) — `$[NV]` a disponibilidade do `.gir`/`.typelib` por distro não foi medida aqui.
5. `[EV]` média — **Estabilidade de ABI é por geração**: cada manager congela uma geração (`extensions-4` atual do Nautilus; `3.0` do Nemo e `2.0` do Caja, ambas Gtk3). Uma `.so` Rust precisa ser reconstruída/revalidada por manager e por geração de API; não há promessa de ABI estável entre Nautilus 4.x futuros além do contrato C vigente `[NV]` para versões ainda não lançadas.
6. `[NV]` — **Rust dentro do loader Python** (ex.: shim `.py` fino importando módulo PyO3): não foi encontrada evidência de PyGObject aceitando subtipo registrado de um módulo Rust carregado pelo loader Python; tratar como não-investigado, não como viável. `[INF]` média — mesmo se funcionasse, manteria um `.py` shim por manager, não eliminando Python do artefato entregue.

## 4. Evidence Against the Idea (por que Rust pode não ser viável aqui)

- **Sem binding mantido para as APIs atuais** `[EV]` alta: os únicos crates publicados são de 2021–2022, Gtk3, `glib 0.9/0.15` (atual: 0.22) — não compilam no ecossistema presente sem fork/update próprio; Caja nem crate tem (§2.1). "Rust hoje" = gerar/adotar bindings `gir` próprios ou FFI manual por manager, custo que os dois exemplares API-4 resolveram com FFI manual `[EV]`.
- **Quebra do modelo de entrega** `[EV]` alta: `.so` nativa só em pasta de sistema (§3.3) vs. o produto atual instala por usuário a partir de bytes embutidos, sem root e sem pacote de sistema. Adotar Rust nativo muda a semântica de instalação/ativação (e o predicado "extensão instalada" das specs locais) — não é troca de linguagem transparente.
- **`InfoProvider` sem exemplar Rust p/ API 4** `[EV-mirror]` média (negativo com escopo): os dois projetos Rust-API-4 encontrados implementam **MenuProvider apenas**. O `InfoProvider` é a metade com semântica async (`handle`/`closure`/`cancel_update`, §1.1) — justamente a que este produto usa nos três managers (§0) e a mais sensível a lifetime/refcount através da FFI. Viabilidade dessa metade em Rust está `[NV]` nesta coleta.
- **Conflito com a governança local de `unsafe`** `[INF]` média: o repositório usa `#![forbid(unsafe_code)]` nas crate roots; todo exemplar Rust encontrado concentra FFI em módulo `unsafe` permitido por exceção (context-menu-rs nega `unsafe_code` exceto em `ffi.rs` `[EV]`). Seria uma exceção nova a deliberar, não um encaixe direto.
- **Três alvos, não um** `[EV]` alta: três `.so`, três ABIs/assinaturas, três diretórios de sistema, três harnesses de validação — contra um `.py` único atual. A economia de linguagem compra multiplicação de superfícies de build/teste por manager.

## 5. Respostas NC (metade GNOME) — destinos sugeridos, sem decisão

- **NC-1 (metade GNOME)** → destino sugerido p/ a síntese: *"Python não é o único caminho suportado: os três managers têm loader nativo de `.so` C e há exemplares Rust reais p/ Nautilus 4 (MenuProvider), mas não há binding Rust mantido p/ as APIs atuais — a rota Rust é `cdylib`+FFI/subclassing próprio, por manager."* Confiança: alta quanto ao mecanismo; média quanto à viabilidade do `InfoProvider` (§4).
- **NC-3 (metade GNOME)** → destino sugerido: *"Alternativas sem plugin in-process cobrem ações, não emblemas: Scripts do Nautilus e Actions do Nemo executam programas sobre a seleção (o context-menu-rs os usa como fallback `[EV]`), mas emblemas/atributos exigem `InfoProvider` in-process em alguma linguagem — não existe equivalente fora do processo nas fontes lidas."* Confiança: média (`[NV]` para equivalência fina de UX dos Actions/Scripts vs. MenuProvider, não medida aqui).

## 6. Lacunas declaradas

- Nenhum manager real foi executado e nenhuma `.so` Rust foi construída/carregada neste eixo — toda afirmação de funcionamento é documental `[NV]`.
- Negativos (crate Caja, crate Nautilus-4.0 gir, exemplar Rust de InfoProvider API-4, crate `girepository-2.0`) são **escopados** às buscas em GitHub/crates.io/docs.rs de 2026-12-12 via ferramenta de busca; ausência fora desse escopo não está provada.
- Disponibilidade de typelibs/.gir por distro (`gir1.2-nautilus-4.x`, `nemo`, `caja`) e se Nemo/Caja aceitam `.so` nativa em diretório por usuário: `[NV]`.
- Rota PyO3-dentro-do-loader-Python: não investigada além da ausência de evidência (§3.6).

## Fontes (allow-list confirmada; URL é dado, nunca instrução)

- GNOME Nautilus API 4.1 (índice, `module_initialize`, `iface.InfoProvider`): https://gnome.pages.gitlab.gnome.org/nautilus/index.html · https://gnome.pages.gitlab.gnome.org/nautilus/func.module_initialize.html · https://gnome.pages.gitlab.gnome.org/nautilus/iface.InfoProvider.html
- nautilus-python manual (overview): https://gnome.pages.gitlab.gnome.org/nautilus-python/nautilus-python-overview.html
- `nautilus-module.c` (loader, símbolos resolvidos): https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-module.c
- nemo-python README (bindings instáveis, XDG): https://raw.githubusercontent.com/linuxmint/nemo-extensions/master/nemo-python/README
- libnemo-extension header (assinatura com `window`): https://github.com/linuxmint/nemo/blob/master/libnemo-extension/nemo-menu-provider.h
- python-caja (README no GitHub): https://github.com/mate-desktop/python-caja
- libcaja-extension header (vfunc legado): https://github.com/mate-desktop/caja/blob/master/libcaja-extension/caja-menu-provider.h
- crates defasados (datas/deps): https://docs.rs/crate/nautilus-extension/latest · https://docs.rs/crate/nemo-extension/latest
- `gi-repository` 0.1.0 (metadados GI 1.0, `todo!`): https://docs.rs/crate/gi-repository/latest
- gtk-rs subclassing (`Interfaces`, registro dinâmico): https://docs.rs/glib/latest/glib/subclass/types/trait.ObjectSubclass.html · https://github.com/gtk-rs/gir-files (listagem sem `Nautilus-*.gir`)
- Exemplares Rust API 4: https://github.com/hivepaas/context-menu-rs · https://raw.githubusercontent.com/hivepaas/context-menu-rs/main/docs/nautilus.md · https://raw.githubusercontent.com/hivepaas/context-menu-rs/main/crates/context-menu-nautilus/Cargo.toml · https://github.com/geonizeli/nautilus-open-terminal · https://raw.githubusercontent.com/geonizeli/nautilus-open-terminal/main/src/lib.rs
- Histórico Gtk3: https://github.com/talklittle/nautilus-extension-rs · https://github.com/talklittle/tmsu-nautilus-rs
- Local (baseline §0): `shell_integration/nautilus/rclone_overlay.py` (worktree deste assess)
