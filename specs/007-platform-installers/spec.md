# Feature Specification: Instaladores por plataforma no release (deb+rpm, gate por formato)

**Feature Branch**: `feature/164-platform-installers`
**Created**: 2026-12-13
**Status**: Draft
**Input**: Assess `platform-installers` — `Verdict: go` (Option A, decisão de 2026-12-13); R1 satisfeito pelo gatilho do operador nomeando o assess.

## User Stories & Testing

### User Story 1 - Instalar nativamente no Fedora (Priority: P1)

Como usuária Fedora, quero instalar o app pelo `.rpm` oficial da release e ver os emblemas do Dolphin funcionando nas imagens Fedora 44 (Qt 6.11) e 45 (Qt 6.12), sem converter pacotes nem compilar da fonte.

**Why this priority**: é a fricção observada que originou o assess — usuário RPM não tem instalador nativo e o plugin empacotado hoje não carrega em Qt < 6.12.

**Independent Test**: publicar uma release de teste com os dois formatos e instalar em containers fedora:44 e fedora:45 limpos (`dnf install` do `.rpm` com rc=0; `ldd` do plugin sem `version ... not found` — nível biblioteca; o carregamento em janela Dolphin GUI segue `[NV]`).

**Acceptance Scenarios**:

1. **Given** uma tag de release sem assets, **When** o workflow de release roda, **Then** `.deb` e `.rpm` são construídos e anexados à mesma pré-release.
2. **Given** o `.rpm` publicado, **When** instalado num container fedora:44 limpo, **Then** o `dnf install` do `.rpm` termina com rc=0 e o `ldd` do plugin instalado não reporta `version 'Qt_6.12' not found` (com a stack Qt/KF presente).
3. **Given** o mesmo `.rpm`, **When** instalado num container fedora:45, **Then** o `dnf install` termina com rc=0 e o `ldd` do plugin não reporta libs não resolvidas (com a stack Qt/KF presente).

### User Story 2 - Rerun anexa só o formato que falta (Priority: P2)

Como mantenedor, quero que um rerun da release com `.deb` presente mas `.rpm` ausente anexe só o que falta (os bundles são reconstruídos quando qualquer formato falta, mas só o upload do formato ausente roda), em vez de pular tudo ou re-anexar tudo.

**Independent Test**: simulação local do gate com listas de assets falsas (só-deb, só-rpm, ambos, nenhum) produzindo as saídas esperadas por formato.

**Acceptance Scenarios**:

1. **Given** release existente só com `.deb`, **When** o gate roda, **Then** `needed_rpm=true` e `needed_deb=false`.
2. **Given** release existente com os dois formatos, **When** o gate roda, **Then** `needed=false` para ambos (nenhum build, nenhum upload).

### User Story 3 - O `.deb` continua íntegro (Priority: P3)

Como usuário Debian/Ubuntu, quero o mesmo `.deb` de sempre, agora com plugin Dolphin construído sobre uma base mais antiga — que também deve carregar em distribuições mais novas.

**Independent Test**: CI-heavy verde (staging do deb com o novo build do plugin, hash conferido) + install probe do `.deb` existente no gate.

**Acceptance Scenarios**:

1. **Given** o build do plugin na imagem fedora:44, **When** o artefacto é inspecionado em fedora:45, **Then** carrega sem símbolos faltantes (forward-compat a provar no probe).

### Edge Cases

- Release pré-existente sem asset algum (criada pelo workflow antigo): os dois formatos são construídos (comportamento atual preservado).
- Falha de build num formato: nenhum release novo é criado com asset parcial fingido de completo; rerun do mesmo SHA recupera (build-before-create mantido).
- `rpmbuild` ausente no runner: o passo de prerequisites instala o pacote `rpm` — se a instalação falhar, o job falha explicitamente, nunca publica `.deb` "completo" em silêncio parcial sem registro.

## Requirements

### Functional Requirements

- **FR-001**: O release publica `.rpm` ao lado do `.deb` para a mesma tag/versão, a partir do mesmo binário e do mesmo staging de resources (`overlay-payload/*`).
- **FR-002**: O plugin Dolphin empacotado é buildado na imagem **fedora:44** (base mais antiga suportada do par provado), de modo que um único artefato do `.so` sirva a Fedora 44 e 45; o piso formal do binário principal permanece o da base do runner Ubuntu atual (declarado como resíduo no plan).
- **FR-003**: O gate de presença de assets é **por formato** (`needed_deb`/`needed_rpm` independentes); build roda se qualquer formato faltar; uploads são separados por formato com `--clobber` só no seu arquivo.
- **FR-004**: Nenhum workflow existente vira gate novo: `platform-probe.yml` e `android-emulator-probe.yml` permanecem opt-in/dormentes; `ci.yml`/`verify.sh` não mudam de escopo.
- **FR-005**: A geração do `.rpm` é provada localmente ou em container antes do merge sempre que possível; o que não for provável localmente fica registrado como `[NV]` com o run de release pós-merge como prova definitiva (nunca como fato silencioso).
- **FR-006**: Falha em qualquer etapa de build continua não-criando release (build-before-create) e rerun no mesmo SHA recupera assets faltantes.

### Key Entities

- **Formato de release**: deb | rpm — asset nomeado, presença verificável por nome de arquivo no gate.
- **Piso de runtime**: par (imagem do plugin, base do binário) que define o ambiente mínimo de carga, provado por install probe.

## Success Criteria

- **SC-001**: `.rpm` instala limpo em containers fedora:44 **e** fedora:45; `ldd` do plugin em cada um sem `version ... not found`.
- **SC-002**: Simulação do gate cobre os 4 estados de presença (nenhum, só-deb, só-rpm, ambos) com saídas `needed_*` corretas.
- **SC-003**: `.deb` continua sendo construído e staged pelo CI-heavy verde com o plugin da nova base (hashes novos registrados).
- **SC-004**: `verify.sh` local PASS no head final; nenhum gate relaxado (diff sem tocar baselines/checks além da adição da entrada converge 007, se houver).

## Assumptions

- Runners standard gratuitos (repo público) bastam para o job Linux produzir deb+rpm num build só [EV billing].
- O target `rpm` do bundler aceita as dependências Fedora declaradas explicitamente (nomes `qt6-*`/`kf6-*` etc.) — a validar no probe de instalação, não assumido.
- Forward-compat do plugin F44→runtime F45 é `[INF]` até o probe de instalação nas duas imagens (assess, item 2).
