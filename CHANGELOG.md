# Changelog

## [0.0.16-alpha] — 2026-12-19

Shell do desktop ajustado à janela (PR #714): o frame passa a ocupar exatamente `100dvh` com rolagem interna por coluna (`workspace` e `aside`) em vez de a página inteira crescer — em 1024×768 a página media 1761px e em 1160×928, 2577px; agora igual à janela, com todos os painéis alcançáveis por rolagem própria. Corrige também o encolhimento dos painéis dentro da coluna lateral (`flex-shrink: 0` via `:global`, achado pelo `paths.spec`). Bump sincronizado nos três sítios vivos (`tauri.conf.json`, `Cargo.toml` do crate Tauri e a entrada correspondente no `Cargo.lock`); a tag `v0.0.16-alpha` é criada pelo workflow de release na promoção a `main`.

## [0.0.15-alpha] — 2026-12-19

Escrita SAF no provider Android (spec 012, PR #707): `createDocument`, `deleteDocument`, `renameDocument` e `openDocument` para `"w"`/`"wt"` sobre o engine Go in-process, com staging privado e fail-closed — o destino só muda quando o upload conclui, FD fechado sem bytes nunca trunca, cancelamento aborta a escrita e há uma escrita por documento. Validação instrumentada no device 2201117TY registrada em `.specify/validations/android-write/evidence.md` (suíte instrumentada verde: 0 failed, 1 skipped, incluindo os três de escrita contra o engine real). Registro das decisões de 2026-12-19 (PR #705): R4 completo da spec 001 aprovado com ressalvas nomeadas, R7 do produto unificado no release train, overlays Windows/macOS em defer com gatilho de venue, e o contrato do fork provado no cliente contra fork + daemon reais (suíte de integração 6/6 e `/vfs/file-status` respondendo em mount FUSE). Bump sincronizado nos três sítios vivos (`tauri.conf.json`, `Cargo.toml` do crate Tauri e a entrada correspondente no `Cargo.lock`); a tag `v0.0.15-alpha` é criada pelo workflow de release na promoção a `main`.

## [0.0.14-alpha] — 2026-12-19

Módulo Android `:app` instalável (#696): empacota o `:provider` e o engine Go in-process, com uma `MainActivity` que mostra o que o engine enxerga e inicialização do engine uma única vez por processo. DocumentsUI interativa (#695): exercitada no device 2201117TY (Android 13) navegando `uiprobe → bucket → ui-probe.txt` e abrindo um arquivo real de nuvem servido pelo provider. Correção do painel de pré-flight em janelas ≤1180px (PR #697): a regra responsiva do frame voltava a dividir o layout em duas colunas e espremia o painel na faixa da rail (174px de largura); `.frame.frame--setup` mais `margin-inline: auto` restauram a coluna única centralizada (736px = 46rem), com regressão Playwright. Reconciliações `main → dev` sem mudança de conteúdo (#693, #701) e consolidação documental com mídia MDMV (#694, #698, #700). Bump sincronizado nos três sítios vivos (`tauri.conf.json`, `Cargo.toml` do crate Tauri e a entrada correspondente no `Cargo.lock`); a tag `v0.0.14-alpha` é criada pelo workflow de release na promoção a `main`.

## [0.0.13-alpha] — 2026-12-18

Provider SAF read-only do Android completo (spec 001 P4, ciclos 213–230, PRs #644–#688): contrato de status Android lossless no domínio Rust (`libs/domain/src/android.rs`) com espelho Kotlin testado por proptest, `DocumentsProvider` com document ids endurecidos (confinamento à raiz, rejeição de alias/UTF-8 inválido), política de disponibilidade, ponte de status sobre o engine Go e `openDocument` servindo bytes por `StorageManager.openProxyFileDescriptor` com plano de chunks e fail-closed. Bytes vêm do librclone in-process via AAR gomobile: AAR multi-ABI arm64-v8a+x86_64 publicado e pinado por SHA-256 (`062f981a…`), `libgojni.so` carregado no device real (2201117TY, Android 13) e `config/listremotes` respondendo 200 (ciclos 224/227/228, PRs #655/#685/#686). Decisão C3 (ciclo 229, PR #687): engine Go é dono do provider Android; status por arquivo fica deferido com gatilho mensurável (VFS sem mount native ou método RC de status independente de mount), apresentando `Unmanaged`/`Unavailable` honestamente até então. Ciclo 230 (PR #688): `GomobileStatusBridge` sobre o engine Go e `openDocument` sem exigir estado VFS (decisão, linha 68), provado no device com 5/5 testes instrumentados em duas rodadas consecutivas, incluindo leitura real de arquivo pelo proxy FD. Bump sincronizado nos três sítios vivos (`tauri.conf.json`, `Cargo.toml` do crate Tauri e a entrada correspondente no `Cargo.lock`); a tag `v0.0.13-alpha` é criada pelo workflow de release na promoção a `main`.

## [0.0.12-alpha] — 2026-12-17

Contrato de status do fork alinhado ao daemon real (ciclo 209, PR #639): o parser fork aceita o payload atual `statuses[]` (`path`, `local`, `upload`, `bytes`, `error`) além do shape legado `paths[].statuses`; `not_held` vira `RemoteOnly` (o arquivo existe no remoto mesmo com tamanho 0/indeterminado; inexistente vem como `error.not_found`), progresso é derivado de `bytes` só durante `Uploading` e `error.outside_any_mount` vira `Unmanaged`. Novo teste de integração `#[ignore]` sobe um mount FUSE real do fork via `RCLONE_BIN` e dirige o `HttpRcClient` de produção contra ele (com stock, imprime skip e passa). O provisionamento per-user passa a instalar o build pinado do fork (`v1.76.0-beta.10544.45a804510.001-vfs-file-status`, SHA-256 `7248173a…`) em vez do rclone oficial 1.76.1, preservando a preferência por binário já existente e o pipeline checksum→extração→instalação atômica (ciclo 211, PR #641). Registro documental das assinaturas R4 do SWE para as specs 002/004/005/006/007 e formalização da 010 (ciclo 210, PR #640; a 001 permanece no R4-1). Reconciliação `main → dev` sem mudança de conteúdo (ciclo 208, PR #638), tornando `main` ancestral de `dev`. Bump sincronizado nos três sítios vivos (`tauri.conf.json`, `Cargo.toml` do crate Tauri e a entrada correspondente no `Cargo.lock`); a tag `v0.0.12-alpha` é criada pelo workflow de release na promoção a `main`.

## [0.0.11-alpha] — 2026-12-16

Setup zero-terminal completo (spec 010, ciclos 196–197, PRs #621/#623): o diagnóstico de primeira execução deixa de ser somente-leitura — quando falta o binário rclone, a credencial RC ou o daemon, a própria janela resolve sem terminal nenhum: baixa a versão pinada (1.76.1) com checksum SHA-256 commitado para `~/.local/bin` por usuário, gera a credencial RC em arquivo `0600` sem sobrescrever existente (a senha nunca aparece na tela), e sobe o daemon autenticado em loopback por um serviço `systemd --user` gerado pelo app (segredo só em envfile `0600`, nunca em argv; unidade iniciada sem `enable` e parada ao fechar o app quando subida na sessão; daemon manual preexistente é adotado, nunca morto nem disputado). A raiz da credencial passa a ser resolvida pelo app (env quando presente, senão o padrão por usuário). Sobre esse núcleo, o assistente OAuth guiado cria remotes de provedor OAuth (Drive, OneDrive, Dropbox, pCloud, Box) pela própria janela: perguntas pré-OAuth respondidas pelo diálogo medido contra o daemon real, browser aberto na autorização do provedor com URL loopback validada, polling de estado e cancelamento limpo — sem terminal e sem colar token como caminho primário (fallback manual `rclone authorize` nomeado só quando a porta 53682 está bloqueada; Drive exige pré-condição nomeada na UI porque o `client_id` compartilhado está aposentando). Reconciliação do backlog legado #107–#135 (ciclo 198, sem código de produto). Bump sincronizado nos três sítios vivos (`tauri.conf.json`, `Cargo.toml` do crate Tauri e a entrada correspondente no `Cargo.lock`; ciclo 199); a tag `v0.0.11-alpha` é criada pelo workflow de release na promoção a `main`. Verificação: suítes completas + spike contra o daemon real até a borda do browser; login ponta-a-ponta com provedor real, download em CI e janela WebKitGTK real seguem `[NV]`.

## [0.0.10-alpha] — 2026-12-15

Diagnóstico de primeira execução (spec 009, ciclo 188, PR #596): sem credencial ou endpoint válidos, o app não sai mais antes de abrir a janela — abre em modo pré-flight com um painel somente leitura que classifica cada pré-condição (binário rclone, env e arquivo de credencial `0600` sem newline, endpoint, porta do daemon) e mostra o comando externo exato de correção por item e família de distro, com reverificação ao vivo; nesse modo não existe cliente RC, broker nem comando mutante (handler mínimo com um único comando read-only), e o caminho pronto permanece inalterado. Painel de transferências ganha ETA humanizado nas durações longas (ex.: `~1h02`, ciclo 180, PR #572). Manutenção do design system: utilities Tailwind nos nove painéis operacionais pixel-idênticas (prova AE=0; ciclos 177/182–186/189–191), `lucide-svelte` ligado atrás da API de `Icon.svelte` com troca de glifos restrita ao desenho dos ícones (ciclo 181), `cn()` de `$lib/utils` ligado (ciclo 192, sem call site ainda) e README de produto reescrito (spec 008, ciclo 179). Bump sincronizado nos três sítios vivos (`tauri.conf.json`, `Cargo.toml` do crate Tauri e a entrada correspondente no `Cargo.lock`; ciclo 195); a tag `v0.0.10-alpha` é criada pelo workflow de release na promoção a `main`.

## [0.0.9-alpha] — 2026-12-14

Seção **Falharam** no painel de transferências: cópias assíncronas que terminaram com erro passam a ser listadas por id (retidas na sessão), sem expor o texto de erro do daemon; paradas feitas pelo botão **Parar** nunca aparecem como falha. O botão inline, a velocidade e o `~eta` já haviam sido publicados na `v0.0.8-alpha`. Bump sincronizado nos três sítios vivos (`tauri.conf.json`, `Cargo.toml` do crate Tauri e a entrada correspondente no `Cargo.lock`; ciclo 176); a tag `v0.0.9-alpha` é criada pelo workflow de release na promoção a `main`.

## [0.0.8-alpha] — 2026-12-14

Painel de transferências completo contra o daemon real: cada linha em curso exibe a velocidade reportada (`1.5 MiB/s`) e o ETA estimado (`~42s`) quando positivos e válidos na resposta — zero/ausente/malformado não renderiza nada — e ganha botão **Parar** próprio sobre o job vinculado (`TransferView.job_id` derivado do `group: "job/N"`, exposto no DTO e validado no frontend), sem fabricar ids para linhas sem vínculo (ciclos 171–172, PRs #543/#544/#546). Bump sincronizado nos três sítios vivos (`tauri.conf.json`, `Cargo.toml` do crate Tauri e a entrada correspondente no `Cargo.lock`; ciclo 173); a tag `v0.0.8-alpha` é criada pelo workflow de release na promoção a `main`.

## [0.0.7-alpha] — 2026-12-14

Painel de transferências contra o rclone real: o snapshot passa a ler só `/core/stats` (o upstream omite `transferring` quando ocioso) e a derivar os jobs paráveis do `group: "job/N"` das transferências em curso, em vez de `/job/list` — que devolve outros nomes e lista cada chamada RC como job, inclusive o próprio poll — e as cópias concluídas passam a aparecer na seção "Concluídos", rastreadas no app via `/job/status` com retenção de sessão (fecha o FR-005 da spec 006; ciclos 167–168, PRs #534 e #536). Bump sincronizado nos três sítios vivos (`tauri.conf.json`, `Cargo.toml` do crate Tauri e a entrada correspondente no `Cargo.lock`; ciclo 169); a tag `v0.0.7-alpha` é criada pelo workflow de release na promoção a `main`. Sem mudança de formato de DTO; o frontend real fica inalterado (apenas o mock de transferências foi alinhado no ciclo 168).

## [0.0.6-alpha] — 2026-12-14

Instalador nativo `.rpm`: a release passa a publicar `.deb` e `.rpm` na mesma tag, com gate por formato (release que já tem um dos dois reconstrói e anexa só o ausente) e o plugin Dolphin recompilado na base Fedora 44 — instalação e resolução de símbolos provadas em Fedora 44 (Qt 6.11) e 45 (Qt 6.12), fechando o achado `Qt_6.12` da matriz do ciclo 149; o carregamento em janela Dolphin real segue `[NV]` (spec 007, FR-001..FR-003, T001–T006). Bump sincronizado nos três sítios vivos (`tauri.conf.json`, `Cargo.toml` do crate Tauri e a entrada correspondente no `Cargo.lock`; ciclo 165); a tag `v0.0.6-alpha` é criada pelo workflow de release na promoção a `main`. Sem mudança de comportamento na GUI.

## [0.0.5-alpha] — 2026-12-13

Conteúdo pós-`0.0.4-alpha` acumulado em `dev` e promovido nesta leva: auditoria de acessibilidade axe zerada nas superfícies auditadas, com correção dos 5 rótulos WCAG 2.5.3 (ciclo 147); lab de FUSE real neste host (leitura, escrita com write-back e desmontagem limpa; ciclo 148); matriz de build Qt/KF em Fedora 44/45 com o achado de que o artefato fedora:45 exige Qt ≥6.12 em runtime (ciclo 149); probes opt-in de runners Windows/macOS gratuitos, com portabilidade localizada (broker `sun_path` `[INF]` no macOS — 79/80 na suíte `--lib` executada, causa-raiz a confirmar; APIs Unix não gated no Windows; ciclo 150); probe do emulador Android headless via TCG (ciclo 151); fundação Tailwind v4 (plugin Vite sem preflight), ponte `@theme` dos tokens `--ds-*` e adoção piloto pixel-idêntica no `/design-system` (ciclos 152–153); e o fechamento da spec 006 na T012 — labs de cópia click-through nos dois managers + gate completo + `converge.md` registrado (ciclo 155). A publicar na próxima promoção a `main` (a tag `v0.0.5-alpha` é criada pelo workflow de release nesse merge).

## [0.0.4-alpha] — 2026-12-13

Bump sincronizado nos três sítios vivos (`tauri.conf.json`, `Cargo.toml` do crate Tauri e a entrada correspondente no `Cargo.lock`; ciclo 133) e primeira release real do produto (run 49048840390, 2026-12-13): pré-release publicada com `.deb` de payload completo (plugins Dolphin construídos em container, com hash conferido no staging). O asset publicado às 01:06Z de 2026-12-13 inclui o bump, a ADR 0008 (exceção controlada do `Preference` não fiado — a GUI persiste só tema/dispensa em `localStorage`) e a política de bump do assess `auto-release-main` (bump + entrada de CHANGELOG obrigatórios em toda promoção com mudança releasável; sem release automática por merge). Fora do asset, apenas em `main` via promoção #509 (merge `94fe68a` em 2026-12-13, sem nova release — no-op asset-gated): a fatia de paridade da spec 006, T010 painel de transferências com cota gated por remote e ação Parar (ciclo 142) e T011 testes de paridade (ciclo 143, pin da suíte Python em 34).

## [0.0.3-alpha] — 2026-12-10

Tag sobre a correção do ciclo 091 (Nautilus sem glifo de emblema quebrado, PR #389) e mudança no workflow de release: a GitHub Release passa a nascer com o instalador `.deb` anexado (build dos mesmos steps provados no `ci.yml` antes da criação, gate pela presença do asset: release que já tem o `.deb` continua no-op sem build; release sem asset é completada no rerun).

## [0.0.2-alpha] — 2026-12-10

Release formal do ciclo 089/090 (`specs/003-overlay-python-delivery`, FR-001..FR-008): o payload Python do overlay (script + seis ícones) passa a ser compilado no binário e instalado da memória ao ativar a família Nautilus/Nemo/Caja — sem diretório de payload, sem rede e sem passo manual. Precedência determinística: `RCLONE_OVERLAY_PAYLOAD_DIR` válido > embutido; override incompleto falha com erro fixo, sem fallback silencioso; o tier XDG é legado e não tem branch de código. Validação R4 com ressalvas em `.specify/validations/overlay-python-delivery/validate.md` (deb real instalando os nove arquivos pela UI; emblemas observados visualmente no Nemo e no Caja em sandbox; Nautilus: provedor executado, desenho do emblema não confirmado).

### Changed

- Instalador por bytes em `libs/infra` (`PythonOverlayBytes`), compartilhando atomicidade e rollback created-only com o instalador por caminho; Dolphin inalterado.
- Sem comando, permissão ou estado novo; rollback completo revertendo a promoção (o comando volta a exigir payload externo e o uninstall remove os arquivos instalados).

## [1.3.0] — 2026-11-29

Ratificação da emenda redigida em 2026-11-28. Base: constituição v1.2.0 da mdmv-dark-factory, ratificada em 2026-11-23.

### Added

- **Princípio VII — Estado Operacional Pertence ao rclone**: remotes, cache VFS, uploads e jobs permanecem apenas na configuração e na API RC; `StateStore` persiste somente `Preference` e configuração de conexão com escrita atômica e `0o600`; sem banco local, SQLite, Postgres, ORM ou IdP neste cliente.
- **Princípio VIII — Contrato de Status Trocável por Configuração**: dois formatos de status obrigatórios (`paths`/`statuses` do fork e `status`/`percentage`/`vfs/dir-status` da proposta upstream), escolha por configuração externa à apresentação, suíte de 20 casos aprovada nos dois formatos; issue #8779 permanece `[NV]` e é risco carregado, não bloqueio.
- **Requisitos de Segurança, Persistência e Desempenho**: bind RC em loopback com autenticação, segredos em `.tokens/` com `0o600`, `PathValidator` antes de I/O, degradação limitada, p95 de 5 s, no máximo quatro consultas agrupadas por ciclo e cobertura das quatro plataformas.
- **Stack, Workspace e Gates de Qualidade**: Aroeira adaptada, Rust edition 2021 com toolchain fixada, Svelte 5 Runes, TDD obrigatório e `verify.sh` como gate autoritativo.

### Changed

- Textos dos princípios I–VI reescritos para o objetivo do satélite; nenhum princípio renomeado, removido ou enfraquecido.
- `Ratified` passa de `2026-11-23` (v1.2.0) para `2026-11-29` (v1.3.0); `Last Amended` permanece `2026-11-28`.
- Bloco HTML de rascunho removido do topo da constituição; frase sobre a ausência de `.git` corrigida para refletir o worktree git próprio do satélite.
- `AGENTS.md` e `.specify/memory/STATE.md` sincronizados com a autoridade ratificada, o HEAD `7f561df` e as portas implementadas no Ciclo 008.

### Versioning

- SemVer 2.0.0: **MINOR** (`1.2.0 → 1.3.0`), pois adiciona funcionalidade compatível e não remove seções nem quebra API. Fonte: https://semver.org/ (regras 3, 7 e 8).
- Commits seguem Conventional Commits 1.0.0 com prefixo do repositório em PT-BR; `docs` para ratificação documental, sem `BREAKING CHANGE`. Fonte: https://www.conventionalcommits.org/en/v1.0.0/.
