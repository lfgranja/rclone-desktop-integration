# Ciclo 168 — conclusão de cópias rastreada no app (FR-005)

**Data:** 2026-12-14 (UTC).
**Head-base:** `dev@045b5aa` (merge #535).
**Escopo:** `libs/infra/src/rc/http_client.rs` (rastreio app-side + `/job/status`) + testes; DTO, domínio e frontend intocados.

## 1. Semântica real de `/job/status` `[EV]`

Sonda live em 2026-12-14T06:39-04:00 contra `rclone rcd` **v1.75.2** (fedora 44, loopback
autenticado `127.0.0.1:5583`, `--bwlimit 1M`, fixtures locais):

- Cópia async em curso (job 2): `{"finished":false,"success":false,"error":"","group":"job/2","id":2,...}`.
- Job desconhecido (`9999`): HTTP 500 `{"error":"job not found","path":"job/status","status":500}`.
- Job parado via `/job/stop`: `{"finished":true,"success":false,"error":"context canceled",...}`.
- Cópia concluída naturalmente (job 7): `{"finished":true,"success":true,"error":"",...}`.

## 2. Desenho `[EV]`

- `operations_copy_file` registra o id **canônico** (sufixo decimal positivo; o
  `CopyOutcome` devolve o id do daemon como antes) em `tracked_jobs` (teto 50, evicção FIFO).
- `core_transfer_snapshot` (pós `/core/stats`): para cada rastreado **fora** de
  `transferring`, sonda `/job/status` uma vez:
  - `finished && success` ⇒ entra em `finished_jobs` (retenção local, teto 50) e sai do rastreio;
  - `finished && !success` (erro/parado) ⇒ sai do rastreio **sem** ser reportado;
  - ainda rodando sem linhas em `transferring` ⇒ permanece rastreado, sem concluir;
  - erro de sonda (ex.: daemon expirou o job) ⇒ sai do rastreio sem derrubar o snapshot.
- Nada rastreado ⇒ nenhuma sonda (snapshot do ciclo 167 intacto: 1 request).
- Fronteira honesta: só cópias emitidas por **esta instância** do cliente; o daemon expira
  jobs terminados (1 min default), então a conclusão precisa ser sondada dentro da janela —
  observada uma vez, fica retida no app. Nenhum id é fabricado.

## 3. RED → GREEN `[EV]`

RED primeiro nos testes novos do servidor fake (código antigo): `16 passed; 4 failed` — os
casos de rastreio falhavam por ausência total de `/job/status` e de `finished_jobs` populado.

Testes novos em `libs/infra/tests/http_parity_actions.rs` (paths de request pinados):

| Teste | Pina |
|---|---|
| `tracked_copy_completion_appears_finished_and_is_retained_locally` | sucesso ⇒ `finished_jobs == ["2"]`; 2º snapshot retém sem nova sonda (`copyfile, stats, status, stats`) |
| `tracked_copy_still_running_is_not_finished` | `finished:false` ⇒ nada reportado |
| `tracked_copy_finished_with_error_leaves_tracking_unreported` | parado/erro ⇒ não reporta e não sonda de novo |
| `tracked_copy_unknown_to_daemon_is_dropped_without_failing_snapshot` | HTTP 500 ⇒ snapshot OK, job descartado |
| `running_tracked_copy_is_not_polled_for_completion` | visível em `transferring` ⇒ nenhuma sonda |
| `non_canonical_copy_job_id_is_not_tracked` | `jobid:"abc"` ⇒ outcome ecoa, rastreio ignora |

Real-RCD (`--ignored`, roda no CI-heavy): novo `real_rcd_completed_copy_appears_as_finished`
(cópia de 4 MiB com `--bwlimit 1M` concluída entra em `finished_jobs` em ≤10 s e permanece);
o teste do ciclo 167 foi reforçado — job parado sai de `running_jobs` **e** nunca aparece
como concluído.

Saídas:

```
cargo test -p rclone-infra --locked --test http_parity_actions
test result: ok. 20 passed; 0 failed

cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored
test real_rcd_completed_copy_appears_as_finished ... ok
test result: ok. 5 passed; 0 failed
```

## 4. Registro de convergência

O adiamento do FR-005 feito no ciclo 167 está resolvido: linha append-only em
`specs/006-max-parity-experience-rclone/converge.md`. A seção "Concluídos" do painel
(`TransfersPanel.svelte`) passa a ser alcançável contra o daemon real sem mudança de frontend.

## 5. Fronteira

- Fork do rclone: `[NV]` neste caminho (o desenho consome primitivas `/job/status` e
  `/core/stats` comuns; não reexecutado contra o binário do fork).
- Cópias iniciadas por outros clientes/processos não são rastreadas — por desenho (FR-005 é
  sobre a cópia executada app-side).
- Erro de cópia assíncrona continua sem superfície própria (o id sai do rastreio; detalhar o
  erro exigiria campo novo no DTO, fora do FR-006 fechado).
