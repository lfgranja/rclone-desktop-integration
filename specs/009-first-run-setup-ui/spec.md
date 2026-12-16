# Feature Specification: Diagnóstico de primeira execução (pré-flight read-only)

**Feature Branch**: `feature/188-first-run-setup-ui`
**Created**: 2026-12-15
**Status**: Draft
**Input**: assess `first-run-setup-ui` (`Verdict: go` estreito/condicional — Option A), `problem.md`, `concept.md`, `research.md` (rodada 1 + rodada 2)

## User Stories & Testing

### User Story 1 - Entender por que o app não abre (Priority: P1)

Como pessoa que instalou o pacote (`.deb`/`.rpm`) e clicou no ícone sem o daemon/credencial prontos, quero ver na própria janela o que está faltando e o comando exato para corrigir, em vez de o processo morrer sem janela nenhuma.

**Why this priority**: hoje o startup exige `RCLONE_CREDENTIAL_ROOT` válido antes do Builder (`main.rs:38-47`) e o processo retorna erro sem UI — o primeiro contato do usuário fora do terminal é uma saída silenciosa (assess CL-01 `[EV]`).

**Independent Test**: lançar o binário construído sem a env de credencial (e sob display virtual/smoke existente) e conferir que uma janela abre com o painel de diagnóstico; via UI em browser (`?mock=1&setup=1`), conferir cada item do checklist e o comando exibido por família.

**Acceptance Scenarios**:

1. **Given** `RCLONE_CREDENTIAL_ROOT` ausente, **When** o app abre, **Then** abre a janela em modo pré-flight mostrando o item de credencial como faltando, com o procedimento externo completo (exportar a env, criar o arquivo `0600` sem newline, subir o daemon autenticado em loopback) — e não o painel principal.
2. **Given** arquivo de credencial com newline final, **When** o diagnóstico roda, **Then** o item correspondente é classificado como formato inválido por newline final, sem que nenhum byte do arquivo apareça na tela, no payload ou em log.
3. **Given** arquivo legível por grupo/outros, **When** o diagnóstico roda, **Then** o item é classificado como permissão inválida com o comando `chmod 600` correspondente.
4. **Given** binário `rclone` ausente do `PATH`, **When** o diagnóstico roda em modo pré-flight, **Then** o item é classificado como ausente com o comando de instalação exato da família detectada (`sudo dnf install rclone` no Fedora/RHEL, `sudo apt install rclone` no Debian/Ubuntu; família desconhecida mostra os dois rotulados).
5. **Given** nenhuma porta escutando no endpoint configurado, **When** o diagnóstico roda, **Then** o item do daemon é classificado como inalcançável; se algo escuta, o texto diz apenas que a porta aceita conexão (não afirma que é o rclone).

### User Story 2 - Abrir o app como hoje quando está tudo pronto (Priority: P1)

Como pessoa que já sobe o daemon pelo terminal e exportou a env no mesmo shell, quero que o app abra exatamente como antes, sem painel intermediário e sem regressão.

**Why this priority**: o caminho atual é o único modo de uso suportado e tem testes/e2e consolidados; a fatia não pode degradá-lo (condição do go no assess).

**Independent Test**: suíte existente verde (unit/e2e do painel principal) + smoke de launch com credencial válida em fixture temporária.

**Acceptance Scenarios**:

1. **Given** env presente e arquivo válido, **When** o app abre, **Then** o diagnóstico marca pronto e o painel principal aparece sem o checklist de pré-flight.
2. **Given** daemon fora do ar mas credencial válida, **When** o app abre, **Then** abre o painel principal como hoje (estados desconectado/indisponível), sem ser sequestrado pelo pré-flight.

### User Story 3 - Corrigir no terminal e reverificar sem reinstalar nada (Priority: P2)

Como pessoa diagnosticada, quero corrigir a pré-condição no terminal e clicar em reverificar para ver o diagnóstico atualizar na mesma janela.

**Why this priority**: o conserto é externo por desenho (sem elevação/spawn/escrita no app); sem reverificação, cada tentativa exige fechar/reabrir às cegas.

**Independent Test**: e2e em modo mock-setup: painel mostra faltantes → mock passa a responder pronto → "Verificar de novo" atualiza para sucesso com orientação de reabrir o app.

**Acceptance Scenarios**:

1. **Given** painel pré-flight aberto, **When** a pessoa clica em verificar de novo, **Then** todos os itens são recalculados ao vivo.
2. **Given** diagnóstico agora pronto após reverificação, **When** o painel atualiza, **Then** mostra sucesso e instrui fechar e reabrir o app (o cliente RC só é construído no launch).

### Edge Cases

- Endpoint (`RCLONE_RC_ENDPOINT`) inválido: modo pré-flight abre com item de endpoint inválido, sem tentar conexão alguma (validação antes de socket, como hoje no adapter).
- Arquivo de credencial é diretório, symlink que escapa da raiz, ou raiz inexistente: classificado como indisponível/inseguro pelo mesmo `PathValidator` do adapter, nunca lido por fora da contenção.
- Reajuste: material não-UTF-8, sem `:`, usuário ou senha vazios → formato inválido (código distinto de newline quando distinguível sem vazar conteúdo).
- Falha de leitura em qualquer sonda (permissão do processo, `/proc` ausente, etc.): o item vira "não foi possível verificar", o painel abre mesmo assim, e nada degrada para o app principal aberto.
- Overlay/broker/remotes em modo pré-flight: nenhum comando mutante é alcançável (handler mínimo) — instalar integração, criar remote ou confirmar cópia exigem o modo pronto.

## Requirements

### Functional Requirements

- **FR-001**: Quando a credencial exigida pelo startup estiver ausente ou inválida (env, arquivo, permissão, formato UTF-8/`usuario:senha`/sem newline final) ou o endpoint for inválido, o app deve abrir em modo pré-flight com a janela de diagnóstico, em vez de sair sem UI.
- **FR-002**: O diagnóstico deve classificar independentemente: binário `rclone` no `PATH`, env de credencial presente, arquivo de credencial (existe/legível/contido/permissão/formato), endpoint válido e porta do endpoint aceitando conexão — cada item com código de estado, nunca com conteúdo.
- **FR-003**: Nenhum byte de material de credencial, parâmetro de remote ou token pode aparecer em payload de IPC, UI, `Debug` ou erro. A classificação de formato (incl. newline final) acontece só no processo Rust e sai como código.
- **FR-004**: O modo pré-flight não pode executar, instalar ou escrever nada: sem spawn de processos (a detecção do binário é por existência no `PATH`, a do daemon por conexão TCP ao endpoint loopback já validado), sem elevação, sem escrita de credencial, sem leitura de `rclone.conf`, sem prompt de segredos de nuvem.
- **FR-005**: Em modo pré-flight, o handler IPC expõe somente o comando de diagnóstico; comandos de status/remotes/overlay/transfers continuam falhando fechados ou inexistentes, e nenhum comando mutante é invocável.
- **FR-006**: O painel pré-flight é a superfície inteira da janela nesse modo (sem "pular" para o app principal), mostra o comando externo exato por item faltante — com a família de distro detectada de `/etc/os-release` (`fedora`→dnf, `debian`/`ubuntu`→apt, demais→ambos rotulados) — e oferece reabrir a janela mostrando sucesso + orientação de reabrir quando tudo ficar pronto.
- **FR-007**: Com credencial válida, o comportamento de startup e de todos os comandos/painéis existentes permanece o atual; a única adição no modo pronto é o comando de diagnóstico responder `ready`.
- **FR-008**: O cliente de diagnóstico no frontend valida o payload não-confiável (forma, códigos conhecidos, sem campos extras de segredo) antes de renderizar, seguindo o padrão dos demais clientes `lib/api/*.ts`; payload inválido degrada para estado de erro legível, nunca para o painel principal.
- **FR-009**: O modo mock determinístico ganha variante de setup (`?mock=1&setup=1`) com diagnóstico não-pronto controlável, para testes de componente/e2e/acessibilidade da superfície pré-flight sem daemon real; produção nunca cai para mock (invariante atual).
- **FR-010**: A documentação do produto (`README.md` "Before first launch" e o aviso de startup no `AGENTS.md`) passa a descrever o painel de diagnóstico como primeiro contato quando a credencial falta, mantendo o procedimento manual como conserto exibido.

### Key Entities

- **Diagnóstico de setup (payload sanitizado)**: `{ ready, family, checks[] }` — `ready` derivado apenas de endpoint+credencial; `family` ∈ `fedora|debian|unknown`; cada check = `{ id, status }` com ids `rclone_binary|credential_env|credential_file|endpoint|daemon_port` e status em vocabulário fechado; nenhum campo livre com conteúdo de arquivo/env além da presença.
- **Modo pré-flight**: estado do processo em que existe janela e diagnóstico, mas não cliente RC, broker, projeção de overlay nem comandos mutantes.

## Success Criteria

- **SC-001**: Lançar sem `RCLONE_CREDENTIAL_ROOT` abre a janela com o item correspondente faltando e o conserto completo visível (verificável no smoke com display virtual e no e2e mock-setup).
- **SC-002**: Cada classe de falha de credencial (ausente, permissão, newline final, formato) é classificada corretamente nos testes de unidade do classificador, sem nenhum segredo nos valores de retorno.
- **SC-003**: Com credencial válida, suítes existentes (Rust workspace + crate Tauri, vitest, Playwright do painel principal) seguem verdes sem alteração de comportamento observável.
- **SC-004**: Superfície pré-flight passa no axe (0 violações) no e2e mock-setup, com alvos ≥44px e foco visível nos padrões do DS.
- **SC-005**: Grep de regressão: nenhum `Command::new`/spawn, escrita de credencial ou leitura de `rclone.conf` introduzido no modo pré-flight; handler pré-flight contém exatamente um comando.

## Assumptions

- O `go` do assess é estreito: esta spec cobre só os itens 1, 2 e 6 da matriz (ADAPT/ADOPT); bootstrap com spawn/escrita (item 4), OAuth guiado (item 7) e download em runtime (item 11) ficam DEFER com gatilhos nomeados no `decision.md`.
- Detecção do binário por existência executável no `PATH` (sem executar `--version`) é suficiente para o diagnóstico; versão do rclone continua fora de escopo.
- `/etc/os-release` é leitura segura e suficiente para escolher o comando de instalação exibido; sem ele, ambos os comandos são mostrados.
- A reabertura do app após o conserto é aceitável como UX desta fatia (sem comando de restart próprio em v1) — registrado como decisão de clarify.
- Volume de demanda segue desconhecido (NC-1 `[NV]` estrutural); o specify inclui a observação humana como item de roteiro/validação, não como métrica de aceite desta fatia.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

- **Appetite**: medium (budget do assess, não estimativa) — o custo dominante é a reestrutura de startup em dois modos com garantias de segurança, não o painel.
- **Fora de escopo desta spec**: itens DEFER/REJECT/AVOID do `decision.md` `first-run-setup-ui`; qualquer mutação via RC; persistência nova em `localStorage`/store; telemetria.
- **R1**: executado sob `Verdict: go` (estreito/condicional) em `.specify/assessments/first-run-setup-ui/decision.md`.
