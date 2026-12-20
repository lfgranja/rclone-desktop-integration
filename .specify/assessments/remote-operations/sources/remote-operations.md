# Sources — eixo: operações de remote como jobs RC

- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para o app executar operações no remote com confirmação destrutiva?
- **Executado por**: subagente de pesquisa (evidência apenas; síntese no research.md), 2026-12-20.
- **Selos**: `[EV]` = docs/código/repo citados; `[NV]` = não confirmado.

## Resposta decisória

Três separadores com evidência própria:
- **`go`** quando (a) a primitiva existe e está documentada no RC, (b) o app já tem o encanamento (daemon autenticado em loopback, transporte, rastreio de job, painel, padrão de confirmação do broker) e (c) a anti-meta é respeitada por construção (o rclone executa; o app só aciona via RC). Vale para a fatia limitada (navegar + CRUD de item único + copy/sync como job observável).
- **`defer`** quando falta evidência do daemon servido (`fsinfo` no fork, `_async` de `sync/*`, campos de `job/status`, features por backend) ou pré-requisito declarado (rc-capabilities, transfer-history) ainda não entregue.
- **`kill`** quando entregar o valor exigiria violar anti-meta/constituição: motor de sync/conflito próprio, `core/command`/`backend/command`, RC fora de loopback sem auth, ou confirmação delegada ao rclone (`--interactive`).

## (1) Semântica das operações `[EV]`

Genéricos por chamada: `_async` (`{jobid, executeId}`; header `Prefer: respond-async`), `_group` (default `job/<id>`), `_config` (opções da chamada, ex. `{"DryRun": true}`), `_filter`.
- Leitura: `operations/list` (`fs`, `remote`, `opt`; formato lsjson; sem paginação; requer auth), `operations/stat` (`item: null` se não existe), `operations/fsinfo`, `operations/about`.
- Mutação de item: `mkdir`, `rmdir` (vazio; backend bucket-based muda), `rmdirs`, `deletefile`, `movefile`, `copyfile` (server-side se possível).
- Destrutivas recursivas (usar `_async`): `operations/delete` (**só `fs`**, caminho embutido), `operations/purge` (`fs`+`remote`, ignora filtros), `operations/cleanup`.
- Transferência: `sync/copy` (`srcFs`,`dstFs`, flags de relatório; não apaga extras), `sync/move` (apaga origem), `sync/sync` (**apaga no destino o que não existe na origem**).
- Controle: `job/status` (finished/success/error/output/progress/duration/startTime/endTime/executeId/id), `job/stop` (cancela e espera; "job not found"), `job/stopgroup`, `job/list`, `core/stats` (`transferring[]` com `group`), `core/transferred` (buffer 100 por grupo).
- Retenção: job finalizado consultável ~1 min (`--rc-job-expire-duration` default 1m, checagem 10 s) → o app mantém histórico app-side.

## (2) Gate por `fsinfo` e confirmação dupla `[EV]`

- `Features` = mapa capitalizado → bool; ausente/false = sem suporte.
- **Armadilha real**: o upstream devolve `"Features"`; o parser do app procura `"features"` minúsculo; fixtures locais usam minúsculo → pode ler sempre `false`. **`[NV]` até sonda.**
- `fsinfo` não substitui disponibilidade: `Purge` ausente não impede `operations/purge` (fallback delete+rmdirs, obedece dry-run); `Move` ausente cai para copy+delete; `PublicLink` é gate duro.
- `rc-capabilities` é pré-requisito declarado se #7 for escolhido.
- Confirmação dupla: resolver por `PathValidator` → preview read-only (`stat`+`list`) → 1ª confirmação com alvo e números → 2ª só para destrutivas (digitar o último componente; `sync/sync` antes com job de dry-run `combined`/`missingOnDst`) → executar `_async` (com `max_delete` como trava) → observar/parar (sempre "Parar", nunca pausar).
- Guardas: proibir raiz (ou digitar o nome), validar remote conhecido, checar sobreposição origem/destino, re-`stat` antes de executar (TOCTOU), nunca setar `Interactive` via `_config`.

## (3) Navegar sem mount (pré-requisito) `[EV]`

`operations/list|stat` exigem remote configurado e RC autenticado, não mount. Sem paginação → um diretório por vez (`dirsOnly`, depois `filesOnly`), breadcrumb, `noModTime`/`noMimeType`, hash sob demanda. `stat` é existência/tipo antes de mutar. Cache de capacidades TTL 300 s. Fatia read-only entrega valor e prova resolução `fs`/`remote`, parse e caminhos.
**Armadilha de caminho**: broker usa `"."` para a raiz; no RC a raiz é o caminho vazio; `[NV]` o que o daemon aceita.

## (4) Integrar sync/copy ao painel `[EV]`

Já existe: snapshot 2 s por `core/stats`; `transferring[]` com `group`; Parar por entrada e por job; concluídos/falhados só ids; `job/status` só para jobs emitidos pelo app (cap 8/snapshot, 50 retidos); `job/list` nunca no loop.
Proposta: novo método `start_sync_job` (`sync/copy` `_async`) registrando o `jobid` em `tracked_jobs`; transferências aparecem em `transferring`; **não** usar `_group` custom; corrigir o rótulo (Parar em linha para o job inteiro); conclusão = `finished && success`; erro nunca exibido; histórico app-side obrigatório; parear `(executeId, jobid)` após reinício `[NV]`; `_async` é requisito (timeout 5 s).

## (5) Opções

A kill/observar · B navegador read-only (agora) · C B + CRUD de item único (seguida) · D C + copy/sync como job (dry-run obrigatório para `sync/sync`, `max_delete`) · E paridade completa (deferida).

## (6) Riscos `[EV]`

**Apagar dados**: `sync/sync` apaga destino, `sync/move` origem, `purge`/`delete` irreversíveis; rclone é destrutivo por padrão, #1574 fechada por inatividade, `--interactive` é opt-in/terminal; parar não desfaz.
**Caminho errado**: `delete` só `fs` vs `purge` `fs`+`remote`; raiz `"."` vs vazio `[NV]`; nomes não-UTF8 lossy; TOCTOU; sobreposição.
**Jobs**: expiração ~1 min; reuso de id (`executeId`); "job not found".
**Segurança**: RC = shell access, auth all-or-nothing; advisories críticas de execução de comando no RC (corrigidas em 1.73.5/1.74.3) e a base do fork é `[NV]`; invariante loopback.
**Anti-metas**: vedado motor de sync próprio, `core/command`/`backend/command`, RC exposto; permitido acionar via RC. `_config` em whitelist.

## (7) Fontes

Docs: [S1] https://rclone.org/rc/ · [S2] https://rclone.org/docs/ · [S3] https://rclone.org/commands/rclone_sync/ · [S4] https://rclone.org/commands/rclone_delete/ · [S5] https://rclone.org/commands/rclone_purge/ · [S6] https://rclone.org/commands/rclone_lsjson/ · [S7] https://rclone.org/commands/rclone_rcd/ (acesso 2026-12-20)
Código master: [S8] rc.md · [S9] fs/operations/rc.go · [S10] fs/operations/operations.go · [S11] fs/rc/jobs/job.go (https://raw.githubusercontent.com/rclone/rclone/master/...)
Segurança/comunidade: [S12] GHSA-qw24-gh76-8rvv (Crítica, ≤1.74.2, corrigida 1.74.3; 2026-06-05) · [S13] GHSA-25qr-6mpr-f7qx (Crítica, ≤1.73.4, corrigida 1.73.5; 2026-04-19) · [S14] issue #1574 (2017, fechada 2021-11-19) · [S15] fórum rmdirs 22746 (2021-03-09) · [S16] fórum segurança 25335 (2021-07-14)
Repo (read-only): [L1] `http_client.rs` · [L2] `broker.rs` · [L3] `TransfersPanel.svelte`/`transfers.svelte.ts` · [L4] `specs/006-.../spec.md` · [L5] assessments/STATE · [L6] `OBJETIVO.md` §4/§7 · [L7] `libs/infra/tests/real_rcd_integration.rs` (não cobre fsinfo/sync/purge)

**`[NV]` antes de fechar `go`**: fsinfo no fork; `_async`/`job/status`/`job/stop`; `sync/copy` e `purge|delete|list|stat`; base do fork ≥ 1.74.3; raiz `""` vs `"."`; `core/transferred` no fork.
