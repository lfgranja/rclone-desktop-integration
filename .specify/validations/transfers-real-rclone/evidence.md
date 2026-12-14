# Ciclo 167 — snapshot de transferências contra rclone real

**Data:** 2026-12-14 (UTC).
**Head-base:** `dev@1109c34` (merge #533).
**Escopo:** `libs/infra/src/rc/http_client.rs::core_transfer_snapshot` + testes; contrato de DTO/frontend preservado.

## 1. Defeito provado `[EV]`

Sonda live em 2026-12-14T02:57Z–03:04Z contra `rclone rcd` **v1.75.2** (fedora 44, kernel
7.3.8, loopback autenticado `127.0.0.1:5582`, credenciais descartáveis), copiando fixture
local de 8 MiB com `--bwlimit 1M`:

- `/core/stats` **omite `transferring` por completo quando ocioso**.
- `/core/stats` durante a cópia (payload capturado verbatim):
  ```json
  {"speed":1666715.3279199712,"transferring":[{"bytes":2093056,"dstFs":"/tmp/rcd/dst","eta":3,"group":"job/2","name":"big.bin","percentage":24,"size":8388608,"speed":1546640.458455357,"speedAvg":1666711.0237264812,"srcFs":"/tmp/rcd/src"}],"transfers":0}
  ```
- `/job/list` durante a mesma cópia devolveu `{"finishedIds":[1,3],"jobids":[3,4,1,2],"runningIds":[4,2]}`:
  o id `4` é **a própria chamada RC que fez o poll**, não uma transferência do usuário — toda
  chamada RC vira job no daemon, então `runningIds` sempre contém o poll e `finishedIds` acumula
  ids de RPC até o daemon expirá-los (`--rc-job-expire-duration`, 1 min por padrão).
- `/job/stop` no job `2` responde `{}` e a transferência para — logo `group: "job/N"` é o
  identificador parável correto.

O adaptador anterior lia `running`/`finished` de `/job/list` e exigia `transferring`; contra o
rclone real o painel caía sempre em `unable to list transfers`. O fixture unitário
`{"running":[7],"finished":[3,"x"]}` codificava esse contrato inventado.

**RED real:** o teste ignorado novo, executado no código antigo, falhou exatamente no snapshot
ocioso (`libs/infra/tests/real_rcd_integration.rs:255: idle snapshot on real rcd: Unavailable`;
`cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored ...`, exit 101).

## 2. Correção `[EV]`

- `core_transfer_snapshot` usa **somente** `/core/stats`:
  - `transferring` ausente ⇒ lista vazia (daemon ocioso);
  - `transferring` presente e não-array ⇒ `StatusError::Unavailable` (malformado continua erro);
  - `running_jobs` derivado de `transferring[].group`, aceitando só `job/N` (grupos custom não
    são ids de job; dedupe preserva a ordem de chegada);
  - `finished_jobs` fica vazio: histórico de conclusão exige rastreio app-side via
    `job/status` (follow-up nomeado; nenhum id fabricado).
- `/job/list` removido de todo o caminho de leitura (docs do adaptador explicam o porquê).
- DTO (`TransferSnapshotDto`), validação frontend (`lib/api/parity.ts`), store mock e
  `TransfersPanel` **inalterados** — o formato apresentado não mudou; o botão Parar passa a
  receber os ids reais (`job/N` → inteiro aceito por `/job/stop`).

## 3. Testes `[EV]`

`libs/infra/tests/http_parity_actions.rs` (fixtures de servidor loopback, sem rede externa):

| Teste | Pina |
|---|---|
| `transfer_snapshot_reads_real_stats_and_derives_running_jobs` | payload upstream capturado, 1 request só, zero `/job/list`, `running_jobs == ["2"]`, sem finished |
| `transfer_snapshot_tolerates_absent_transferring` | daemon ocioso ⇒ `TransferSnapshot::default()` |
| `transfer_snapshot_rejects_malformed_transferring` | não-array ⇒ `Unavailable` |
| `transfer_snapshot_dedupes_jobs_in_arrival_order_and_ignores_non_stop_groups` | `job/7` antes de `job/5` ⇒ `["7","5"]`; `job/5` repetido colapsa; `mygroup`, `job/`, `job/abc`, `job/0`, `job/1/2` e entrada sem grupo são ignorados |

No crate (`#[cfg(test)] mod chunked_tests`), `job_id_from_group_keeps_only_canonical_positive_ids`
pina o parser direto: só sufixo decimal positivo é id parável (`job/007` aceito como canônico,
`job/0`, `job/00`, `job/-1`, `job/ 1` recusados).

`libs/infra/tests/real_rcd_integration.rs` (ignorado no gate local; roda no CI-heavy com rclone
de apt):

`real_rcd_transfer_snapshot_tracks_only_real_transfers` — daemon com `--bwlimit 1M`; chama
`list_remotes` antes do snapshot para provar que **job de RPC não aparece** como transferência;
snapshot ocioso vazio; `copy_file` assíncrono devolve job id que aparece em `running_jobs` com o
arquivo em `transferring`; `stop_job` remove o job do snapshot.

Saídas:

```
cargo test -p rclone-infra --locked --test http_parity_actions
test result: ok. 14 passed; 0 failed

cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored
test real_rcd_config_crud_roundtrip ... ok
test real_rcd_transfer_snapshot_tracks_only_real_transfers ... ok
test real_rcd_disconnect_degrades_then_reconnect_recovers ... ok
test real_rcd_wrong_password_is_unauthorized ... ok
test result: ok. 4 passed; 0 failed
```

## 4. Gate no head `[EV]`

- `bash verify.sh` ⇒ `verify: PASS` (exit 0), incluindo `Ran 34 tests` do Nautilus, 56 e2e e
  secrets-hygiene 0 findings. Uma execução intermediária falhou só no primeiro teste de
  `remotes.spec.ts` por timeout de 30 s na instalação do handle de mock; a spec isolada passou
  13/13 e a reexecução integral fechou verde (flake de cold start, porta 4173 livre nas duas).
- Crate Tauri (workspace separado): `cargo check`, `cargo fmt -- --check`,
  `cargo clippy --all-targets --locked -- -D warnings` e `cargo test --locked` ⇒ exit 0.

## 5. Fronteira e follow-ups

- Fork do rclone (contrato `paths[]`): comportamento do painel de transferências não foi
  reexecutado neste host contra o binário do fork — `[NV]` explícito; o parser novo só consome
  `/core/stats` (endpoint comum aos dois contratos).
- Follow-up 1: botão Parar **inline por transferência** (hoje por job id listado).
- Follow-up 2: histórico de conclusão app-side (`job/status` dos ids emitidos pelo app, com
  retenção limitada) — sem isso, `finished_jobs` permanece vazio de propósito e o FR-005 fica
  adiado (registro append-only em `specs/006-max-parity-experience-rclone/converge.md`).
- Velocidade/ETA por linha existem no payload mas ficam fora do FR-006 fechado; exigiriam
  delta de spec.

## 6. ACR independente (advisory)

Veredito da rodada 1: `correct-with-findings` (sem blocker/major). Tratados no head final:

1. (minor) "cresce sem limite" era impreciso — o daemon expira jobs (`--rc-job-expire-duration`,
   1 min default); textos passaram a dizer que o poll sempre aparece em `runningIds` e que
   `finishedIds` acumula ids de RPC até expirar.
2. (minor) drift com T004/plan — registrado em `converge.md` (append-only) da spec 006.
3. (minor) FR-005 adiado explicitamente no mesmo registro (conclusão exige rastreio app-side).
4. (low) ordem do dedupe e grupos não canônicos agora pinados por teste de integração
   (`job/7` antes de `job/5`) e teste unitário direto do parser (`job/abc`, `job/0`, `job/`, `job/1/2`).
5. (low) deadlines do teste real subiram de 5 s para 10 s (job timeout externo de 10 min).
6. (low) `job_id_from_group` só aceita sufixo decimal positivo; ids que o daemon rejeitaria
   nunca são exibidos.
