# Feature Specification: README verídico do produto shipped (front door enxuto)

**Feature Branch**: `feature/179-readme-rewrite`
**Created**: 2026-12-14
**Status**: Draft
**Input**: Assess `readme-rewrite` — `Verdict: go` em `.specify/assessments/readme-rewrite/decision.md` (2026-12-14); R1 satisfeito pelo gatilho do operador citando o `Verdict: go` e o prompt 80/20 v5.1. Conceito aprovado: Option B (lean truthful rewrite delegando profundidade a docs/specs existentes).

## User Stories & Testing

### User Story 1 - Entender o que o produto é (Priority: P1)

Como leitora de primeira visita ao repo, quero saber nas primeiras linhas o que o app shipped é (painel desktop Tauri sobre a RC API do rclone, com emblemas de gerenciador) e o que ele não é (não é o rclone, não é sincronização automática, não é multiplataforma shipped), para não instalar nem configurar a coisa errada.

**Why this priority**: o README atual reduz o produto a "coleção de extensões" e promete Selective Sync/offload automático inexistentes (research C1/C3).

**Independent Test**: leitura do README novo contra a lista de divergências D1–D11 do research — zero divergências materiais restantes.

**Acceptance Scenarios**:

1. **Given** o README novo, **When** procuro a identidade do produto, **Then** ela nomeia o app Tauri ("VFS Observatory"), os três painéis (status, remotes, transferências) e os overlays como anexo — não só extensões.
2. **Given** uma afirmação de capacidade, **When** confiro contra `specs/005`/`006` e o código, **Then** ela existe no produto shipped ou está marcada como gated/não verificada.

### User Story 2 - Instalar e subir o app seguindo só o README (Priority: P1)

Como usuária Linux, quero baixar o instalador certo (`.deb` amd64 ou `.rpm` x86_64) da release publicada e satisfazer os pré-requisitos obrigatórios (variável `RCLONE_CREDENTIAL_ROOT` e RC autenticado em loopback) com zero passos obrigatórios faltando, para o app abrir em vez de falhar na subida.

**Why this priority**: hoje `## Installation` é `[WIP]` e o setup ensinado (`rclone mount --rc` pelado) não satisfaz o app (research C2/D6/D11).

**Independent Test**: checklist de passos obrigatórios derivado de `main.rs:33-56` conferido item a item no texto; links de release resolvem para a página de releases.

**Acceptance Scenarios**:

1. **Given** o README novo, **When** procuro como instalar, **Then** encontro os dois formatos publicados e para quais arquiteturas, sem versão hardcoded que apodreça no próximo bump (ou com qualificação "nesta revisão").
2. **Given** o README novo, **When** procuro o que é obrigatório antes de lançar, **Then** `RCLONE_CREDENTIAL_ROOT` aparece como obrigatória (diretório com o arquivo de credencial `rclone-rc`, conteúdo `username:password` UTF-8) e o RC aparece como loopback autenticado — nunca `--rc` nu, nunca bind não-loopback, nunca `--rc-no-auth` como caminho.
3. **Given** um exemplo de comando no README, **When** inspeciono, **Then** não há valor de credencial literal, URL autenticada ou segredo — só nomes de flags/variáveis e ponteiro para a doc oficial do rclone (`rclone.org/rc`).

### User Story 3 - Saber os limites sem sobreclaim (Priority: P2)

Como leitora, quero uma seção de limitações que diga o nível real de verificação (pré-release alpha; Dolphin GUI não verificado em máquinas arbitrárias; Android/macOS/Windows fora do shipped; cenários cloud não verificados no produto), para dimensionar minha expectativa corretamente.

**Why this priority**: a lista `[NV]` vigente proíbe promover esses itens a "funciona" (research NC-3, união WT∪HEAD).

**Independent Test**: cada item da seção de limitações rastreia para a lista `[NV]` do research; nenhuma capacidade `[NV]` aparece como feature na lista de recursos.

**Acceptance Scenarios**:

1. **Given** a lista de recursos, **When** procuro pin/evict ("liberar espaço"), share por pessoa, pausa/retomada ou sync automático, **Then** nenhum aparece (FR-010 da spec 006 os exclui explicitamente).
2. **Given** a seção de limitações, **When** confiro os itens, **Then** todos estão na fronteira `[NV]` do research, redigidos em linguagem de usuário (sem jargão de evidência).

### User Story 4 - Contribuir sem cair na árvore legada (Priority: P3)

Como contribuidora, quero links íntegros para `CONTRIBUTING.md`, `LICENSE` e issues, e um aviso claro de que a árvore Python/GTK do repo é legado fora do produto suportado, para não desenvolver nem reportar contra o lugar errado.

**Why this priority**: o README atual erra o nome do arquivo de contribuição e ensina `python gui/main.py` como GUI (D7/D9).

**Independent Test**: todo link relativo do README resolve para arquivo existente; grep por `python gui/main.py` como instrução = 0 ocorrências.

**Acceptance Scenarios**:

1. **Given** o README novo, **When** clico em contribuir/licença, **Then** os alvos são `CONTRIBUTING.md` e `LICENSE` (AGPL-3.0 deste repo; MIT do upstream citado apenas como fato separado, sem conclusão de compatibilidade).
2. **Given** a árvore `gui/`, **When** o README a menciona, **Then** somente rotulada como legado não suportado, sem bloco de execução copy-paste.

## Requirements

### Functional Requirements

- **FR-001**: O README MUST identificar o produto shipped (app Tauri "VFS Observatory": painel de status por path, gestão de remotes via RC, painel de transferências) e tratar os overlays de gerenciador como componentes anexos ao app.
- **FR-002**: O README MUST conter caminho de instalação real para Linux (`.deb` amd64 e `.rpm` x86_64) apontando para a página de releases, sem `[WIP]` e sem pin de versão que envelheça sem qualificação.
- **FR-003**: O README MUST listar `RCLONE_CREDENTIAL_ROOT` como variável obrigatória, descrevendo o diretório do arquivo de credencial `rclone-rc` (conteúdo `username:password` UTF-8) sem nenhum valor literal.
- **FR-004**: O README MUST descrever o RC como loopback autenticado (default `127.0.0.1:5572` via `RCLONE_RC_ENDPOINT`) e MUST NOT instruir `--rc` nu, bind não-loopback, túnel/exposição de porta ou `--rc-no-auth` como caminho; qualquer detalhe de flags delega para `https://rclone.org/rc/`.
- **FR-005**: O README MUST NOT afirmar Selective Sync, sync/offload automático, pin, evict ("liberar espaço"), share por pessoa/senha ou pausa/retomada como capacidades do app; download sob demanda nomeado refere apenas a `DOWNLOAD_COPY` com destino escolhido dentro do app.
- **FR-006**: O README MUST NOT rodar código legado como caminho de uso: zero instruções `python gui/main.py`; a árvore Python/GTK, se mencionada, aparece apenas rotulada como legado (Tier D, ADR 0004) fora do produto suportado.
- **FR-007**: O README MUST delimitar o escopo shipped (Linux, `.deb`/`.rpm`) e apresentar macOS/Windows/Android, cenários cloud e carga de GUI do Dolphin apenas como intenção/limitação não verificada — nunca como suporte atual.
- **FR-008**: O README MUST funcionar como front door delegante: profundidade (operação do rclone, internos de contrato/overlay, desenvolvimento Gui) linkada para primárias existentes (rclone.org, specs, CONTRIBUTING) em vez de reensinada; tamanho bem abaixo do truncamento de 500 KiB do GitHub.
- **FR-009**: O README MUST ser EN-primary (default registrado no clarify; precedente do repo: AGENTS/specs em EN), com links descritivos, sem emojis como semântica e sem superlativos não falsificáveis ("best/perfect" proibidos como critério ou claim).
- **FR-010**: Todo link relativo MUST resolver para caminho existente no repo; todo link absoluto MUST ser URL pública sanitizada (sem userinfo/query de credencial).

### Key Entities

- **Leitor**: visitante de primeira leitura (usuária final Linux ou contribuidora), delimitado pelo clarify (NC-1).
- **Fronteira `[NV]`**: união conservadora WT∪HEAD do research (NC-3) — conjunto de afirmações proibidas de aparecer como verificadas.
- **Setup obrigatório**: cadeia credential-root → endpoint RC autenticado em loopback → (mount root opcional via app), derivada de `main.rs:33-56`.

## Success Criteria

- **SC-001**: Checklist de divergências D1–D11 (research) zerado contra o README final.
- **SC-002**: Zero passos obrigatórios da cadeia de subida (`main.rs:33-56`) ausentes do texto.
- **SC-003**: Zero ocorrências de padrões proibidos: `python gui/main.py` (como instrução), `--rc-no-auth` (como caminho), bind não-loopback, valores de credencial, superlativos "best/perfect" como claim.
- **SC-004**: Zero promoção de item da fronteira `[NV]` a capacidade verificada.
- **SC-005**: 100% dos links relativos resolvem; `bash scripts/ci/docs_gates.sh` verde no head exato.

## Assumptions

- **A1 (NC-1, idioma/audiência)**: EN-primary com foco primário no leitor Linux (usuário ou contribuidora); elemento PT-BR somente se o operador confirmar no specify — registrado no clarify como default, não como fato `[EV]`.
- **A2**: A cadeia de setup e os formatos de instalador ao implementar conferem com `main.rs`/`tauri.conf.json`/`release.yml` no head da implementação (rechecagem no plano, não memória do research).
- **A3**: A fronteira `[NV]` é re-lida ao implementar; se `AGENTS.md` dirty da working tree principal for reconciliado antes, vale a lista reconciliada — sempre a união conservadora até lá.
