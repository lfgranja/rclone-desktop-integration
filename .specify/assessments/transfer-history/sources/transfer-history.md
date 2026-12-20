# Sources — eixo: histórico de transferências + jobs

- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para um histórico persistente e um painel de jobs?
- **Executado por**: subagente de pesquisa (evidência apenas; síntese no research.md), 2026-12-20.
- **Selos**: `[EV]` = docs/código citados; `[NV]` = não confirmado.

## Crivo

`go` só para o que o daemon já oferece sem prometer o que ele não garante: ler `core/transferred` na sessão, manter o rastreio app-side existente e um painel de jobs sob demanda. `defer/kill` para histórico persistente entre reinícios ou semântica "desde o último poll": o rclone não tem cursor, o buffer é volátil e limitado, e persistir no app colide com a ADR 0008 / constituição VII.

## (1) `core/transferred` `[EV]`

- Retorna transferências concluídas (copiadas, checadas, deletadas, movidas…), inclusive falhas, de todos os stats groups sem `group`.
- Campos reais (`TransferSnapshot`, `fs/accounting/transfer.go`): `name`, `size`, `bytes`, `checked`, `what`, `started_at`, `completed_at`, `error`, `group`, `srcFs`/`dstFs` opcionais.
- **Doc × código**: rclone.org/rc documenta `timestamp`/`jobid`; o código serializa `started_at`/`completed_at`/`group`; fóruns de 2020/2023 mostram o payload real ([INF] doc desatualizada).
- Retenção: ring buffer em memória, `MaxCompletedTransfers = 100` por grupo (`PruneTransfers`); checagens expulsam transferências reais ([#10087](https://github.com/rclone/rclone/issues/10087), 2026-10-14); `--max-stats-groups` (default 1000); `core/stats-reset` limpa counters/erros/transferências do grupo; reinício zera; sem cursor ([fórum 30996](https://forum.rclone.org/t/transfers-suggested-change-in-rc-api/30996), 2022-05-28).
- Relato de triplicatas em `move` ([fórum 15081](https://forum.rclone.org/t/core-transferred-reports-duplicate-triplicate-records-for-move-operations/15081), 2020-03-22) é fonte única; `[NV]` hoje.

## (2) `job/list` e o teste de zero-poll `[EV]`

- Devolve `executeId`, `jobids`, `runningIds`, `finishedIds`; `job/status` expõe id/executeId/group/startTime/endTime/error/finished/success/duration/output; `job/stopgroup`.
- Toda chamada RC vira job (o próprio poll aparece em `runningIds`); jobs expiram em `--rc-job-expire-duration` (60 s, checados a cada 10 s); ids reiniciam em 1 a cada reinício.
- O snapshot usa só `/core/stats` e deriva jobs de `transferring[].group == "job/N"` (`http_client.rs`); o teste `transfer_snapshot_reads_real_stats_and_derives_running_jobs` (`libs/infra/tests/http_parity_actions.rs:173`) pina `requests.len() == 1` ("no /job/list request may be issued"); histórico em `specs/006-max-parity-experience-rclone/converge.md` (ciclos 167/168).

## (3) Painel hoje `[EV]`

Em curso (nome, %, bytes, velocidade, ETA, Parar por linha), jobs em execução (ids crus), Concluídos/Falharam (só ids, sem nome/data/tamanho/erro), cota por remote. Sem histórico: rastreio em memória do processo, cap 50 id por lista, só para cópias emitidas pelo próprio client; reset sem timestamps.

## (4) Onde persistir `[EV]`

Do rclone na sessão; persistência no app = defer. Constituição VII: jobs/remotes/uploads ficam só no rclone/RC; `StateStore` só `Preference`; sem banco local. ADR 0008: só tema e dispensa em `localStorage`; fiar o `FileStateStore` é ciclo próprio. Se decidido: via `FileStateStore` fiado por comandos (não `localStorage`) ou exportação sob demanda para arquivo do usuário.

## (5) Opções

A kill (manter) · B go mínimo (ler `core/transferred`, mesclar com app-side, dedupe por `(group,name,completed_at,what)`, nome/tamanho/tempos, erro como "falhou") · C B + exportação via diálogo salvar/clipboard · D painel de jobs one-shot (só sob ação do usuário) · E defer (cursor upstream #10087/30996 ou decisão de persistência). Reset só com gesto explícito e escopado a `group`.

## (6) Riscos `[EV]`

Perda silenciosa (checks), contrato instável (campos divergem), duplicatas (dedupe obrigatório), volatilidade (rotular "desta sessão do rclone"), ids não globais (executeId), vazamento (error pode conter caminhos; o app nunca mostra texto de erro do daemon), persistência (estado operacional duplicado), fork `[NV]`.

## (7) Fontes

- RC docs: https://rclone.org/rc/ (consultado 2026-12-20)
- Flags (`--max-stats-groups`, `--rc-job-expire-*`): https://rclone.org/flags/ (consultado 2026-12-20)
- Código master: `fs/accounting/{stats,stats_groups,transfer}.go`, `fs/rc/jobs/job.go`, `fs/rc/rcserver/rcserver.go` — https://github.com/rclone/rclone (2026-12-20)
- Issue #10087: https://github.com/rclone/rclone/issues/10087 (2026-10-14)
- Fórum 30996: https://forum.rclone.org/t/transfers-suggested-change-in-rc-api/30996 (2022-05-28)
- Fórum 15081: https://forum.rclone.org/t/core-transferred-reports-duplicate-triplicate-records-for-move-operations/15081 (2020-03-22)
- Fórum 39054: https://forum.rclone.org/t/rcd-rc-sync-logging/39054 (2023-06-15)
- Repo (read-only): `libs/infra/src/rc/http_client.rs`, `libs/infra/tests/http_parity_actions.rs`, `TransfersPanel.svelte`, `transfers.svelte.ts`, `App.svelte`, `docs/adr/0008-preference-nao-fiado.md`, `.specify/memory/constitution.md` (VII), `specs/006-.../converge.md`.
