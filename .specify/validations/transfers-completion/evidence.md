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

- `operations_copy_file` registra o id **canônico** (sufixo decimal positivo,
  zeros à esquerda normalizados; o `CopyOutcome` devolve o id do daemon como
  antes) em `tracked_jobs` (teto 50, evicção FIFO). Reemitir um id já
  concluído (daemon reiniciado) limpa a conclusão retida daquele id.
- `core_transfer_snapshot` (pós `/core/stats`): para cada rastreado **fora** de
  `transferring` (orçamento de 8 sondas por snapshot, do mais antigo; o resto
  fica para o próximo), sonda `/job/status` uma vez e classifica:
  - `finished && success` ⇒ entra em `finished_jobs` (retenção **na sessão
    deste cliente**, teto 50 — não sobrevive a reiniciar o app) e sai do rastreio;
  - `finished && !success` (erro/parado) ou veredito malformado ⇒ sai do rastreio
    **sem** ser reportado;
  - ainda rodando sem linhas em `transferring` ⇒ permanece rastreado, sem concluir;
  - falha transitória da sonda (transporte, HTTP que não é "job not found") ⇒
    permanece rastreado para a próxima tentativa;
  - job desconhecido pelo daemon (HTTP 500 "job not found", ex.: expirado) ⇒
    sai do rastreio sem derrubar o snapshot.
- Nada rastreado ⇒ nenhuma sonda (snapshot do ciclo 167 intacto: 1 request).
- Fronteira honesta: só cópias emitidas por **esta instância** do cliente; o daemon expira
  jobs terminados (1 min default), então a conclusão precisa ser sondada dentro da janela —
  observada uma vez, fica retida na sessão. Nenhum id é fabricado.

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
| `transient_probe_failure_keeps_job_tracked_for_next_snapshot` | HTTP 500 "boom" (não é not-found) ⇒ retém e conclui na retentativa |
| `malformed_status_verdict_drops_job_unreported` | 200 sem `finished` booleano ⇒ sai do rastreio, sem nova sonda |
| `probe_budget_settles_oldest_tracked_jobs_first` | 10 rastreados ⇒ 1º snapshot sonda 8 (mais antigos), 2º sonda os 2 restantes |
| `leading_zero_copy_id_normalizes_and_reissue_clears_completion` | `"007"` ⇒ `"7"` (corpo da sonda pinado); reemissão do id limpa a conclusão retida |

O caso de sucesso também pina o corpo da sonda (`"jobid":2`). O RED acima é do
conjunto inicial; os casos de orçamento/transitório/malformado/normalização
entraram com a rodada de correções do ACR (ver §6).

Real-RCD (`--ignored`, roda no CI-heavy): novo `real_rcd_completed_copy_appears_as_finished`
(cópia de 4 MiB com `--bwlimit 1M` concluída entra em `finished_jobs` em ≤10 s e permanece);
o teste do ciclo 167 foi reforçado — job parado sai de `running_jobs` **e** nunca aparece
como concluído.

Saídas:

```
cargo test -p rclone-infra --locked --test http_parity_actions
test result: ok. 24 passed; 0 failed   # contagem final após os 4 casos da rodada ACR (§6)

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

## 6. ACR independente (advisory)

Veredito da rodada 1: `correct-with-findings` (sem blocker/major). Tratados no head final:

1. (minor) sondas seriadas sem teto ⇒ orçamento de 8 sondas/snapshot (mais antigos primeiro; resto retido).
2. (minor) todo erro de sonda descartava o job ⇒ sondas classificadas: "job not found" descarta, transitório retém.
3. (minor, testes) caminhos sem corpos ⇒ caso de sucesso pina `"jobid":2` no corpo da sonda.
4. (low) veredito malformado virava "rodando" para sempre ⇒ sem `finished` booleano, sai do rastreio.
5. (low) `"007"` ≠ `"7"` e reemissão após restart ⇒ normalização decimal + limpeza da conclusão ao rastrear.
6. (low) mock do frontend marcava parado como concluído ⇒ alinhado (parado sai de running, não entra em finished) com teste atualizado.
7. (low) "retida no app" exagerava ⇒ retenção é de sessão do cliente, explicitamente.
