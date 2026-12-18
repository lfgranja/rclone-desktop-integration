# Evidência do eixo `systemd-ausente`

- **Pergunta decisória**: quando `systemd --user` não está disponível, qual caminho de condução na UI é honesto sem cair em spawn silencioso não provado?
- **Responsável**: subagente de evidência (somente leitura), 2026-12-17
- **Selos**: [EV] verificado na fonte acessada · [NV] não verificado · [INF] inferência-síntese do agente

## Caminho de falha atual
1. [EV] `libs/infra/src/rc/daemon.rs:139-153`: `systemctl` ausente (NotFound) ⇒ `DaemonError::SystemdUnavailable` (`:150`); outro erro de execução ⇒ `StartFailed` (`:152`).
2. [EV] `daemon.rs:156-162,179`: `manager_reachable()` via `systemctl --user show-environment`; exit ≠ 0 ⇒ `SystemdUnavailable`, chamado antes de escrever unit/envfile.
3. [EV] `libs/domain/src/error.rs:131-134`: mensagem fixa "user systemd manager is unavailable".
4. [EV] `apps/desktop/src-tauri/src/commands/setup.rs:115-122,271-275`: vira código fechado `systemd_unavailable` em `SetupActionDto { ok:false, code }`.
5. [EV] `apps/desktop/src/lib/api/setup.ts:136-180`: `systemd_unavailable` no vocabulário fechado validado.
6. [EV] `apps/desktop/src/lib/components/FirstRunSetup.svelte:104-119,253-257`: UI "A última ação falhou: o systemd de usuário não está acessível nesta máquina."; `lib/stores/setup.svelte.ts:219-245` só grava `actionError`, sem re-sondagem automática; `FirstRunSetup.svelte:124-129`: `canStartDaemon` não sonda systemd ⇒ o botão continua ofertado e pode falhar em repetição.
7. [EV] `setup.rs:302-311` + `daemon.rs:237-243`: no stop, `is_running()` engole o erro do systemctl ⇒ host sem systemd com daemon manual ativo recebe `ok:true, "not_running"` (falso sucesso).
8. [NV] Comportamento em host real sem systemd dentro do produto (o runtime real de daemon não está provado; testes cobrem fakes/mocks).

## O que a spec 010 fixa
9. [EV] `specs/010-zero-terminal-setup/spec.md:57` (Edge): systemd --user indisponível ⇒ falha fechada com mensagem nomeada, caminho externo manual como saída; nunca spawn silencioso alternativo sem prova.
10. [EV] `spec.md:67` (FR-004): supervisão só no modelo aprovado no spike-gate; filho só com prova equivalente; segredo fora de argv e do env do filho; manual/adotado nunca morto.
11. [EV] `spec.md:71` (FR-008): cada falha com código fechado + saída honesta (inclui systemd indisponível e fallback manual nomeado).
12. [EV] `spec.md:89` + `plan.md:28,55`: sem prova no spike-gate não se shipa spawn; unit systemd --user é a primeira candidata.
13. [EV] `clarify.md:14-15`: filho via env herdaria órfão no crash e segredo em `/proc/<pid>/environ`.

## Condução hoje
14. [EV] `FirstRunSetup.svelte:36-45,62-90,248`: comandos externos são texto em `<pre><code>`; não há botão de copiar.
15. [EV] `FirstRunSetup.svelte:82-88`: bloco manual `rclone rcd … --rc-user/--rc-pass` aparece quando porta recusada + credencial/endpoint ok, mesmo sem systemd, e permanece após a falha.
16. [EV] `FirstRunSetup.svelte:154-162` ("Feche e reabra"), `:237-243` (hint de env), `:260-269` ("Verificar de novo").
17. [EV] `README.md:30,35`: procedimento manual documentado, mas o texto ainda diz que o painel "never installs anything, starts the daemon, or writes the credential" (stale pós-spec 010).

## Alternativas honestas já existentes
18. [EV] `setup.rs:176-182,250-266`: adoção por porta aceitando (`adopted`), sem systemd.
19. [EV] `setup.rs:235-248` + `main.rs:107,216`: para só o daemon subido nesta sessão.
20. [EV] `AGENTS.md` e `FirstRunSetup.svelte:79,240-242`: env vars `RCLONE_RC_ENDPOINT`, `RCLONE_CREDENTIAL_ROOT`, `RCLONE_RC_CONTRACT`.

## Testes que fixam o comportamento
21. [EV] `setup.rs:496-508` (mapeamento), `:605-623` (pré-condição antes de spawn), `:675-684` (start com `SystemdUnavailable`), `:702` (stop idle ⇒ `not_running`).
22. [EV] `setup_store.spec.ts:24-33,74-86`, `first_run_setup.spec.ts:32,93-111`, `tests/e2e/first_run_setup.spec.ts:64-79`.
23. [EV] Nenhum teste de UI/e2e simula `systemd_unavailable` (`MockSetupClient` não o produz); o Rust fixa só o mapeamento.

## Evidência contra "ajudar demais"
24. [EV] `plan.md:34`: spawn de produto travado a argv fixo de `systemctl --user`; outro spawn está fora do escopo aprovado.
25. [EV] `plan.md:28,55` + `clarify.md:15`: órfão/porta/parada/singleton e segredo em env exigem prova; o filho tem falhas herdadas.
26. [EV] `setup.rs:176-182` + `daemon.rs:10-14`: nunca disputar/matar daemon manual; segredo só no envfile `0600` da unit.
27. [EV] `converge.md:18` afirma que a unit sobrevive ao fechamento do app, contradizendo `daemon.rs:4-8`/FR-004 emendada e o hook `main.rs:107,216` (tratado no eixo `persistencia-daemon` como superseded).

## Pontos que precisam de decisão do orquestrador

- Definição de "guiar" no eixo (texto + comando copiável, ação UI, ou wizard) — NC-1.
- Sondar systemd antes de ofertar "Subir daemon" vs apenas enriquecer o erro pós-falha.
- Escopo do falso sucesso do "Parar daemon" em host sem systemd.
- Se algum spawn alternativo entra em pesquisa neste ciclo (exigiria prova spike-gate).
- Correção do texto stale de `README.md:30`.
