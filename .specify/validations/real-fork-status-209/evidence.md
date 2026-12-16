# Evidence — contrato fork real (ciclo 209)

**Head executado**: `58e0931f1f863bd92268e69d3cc208da8e3fbcdd` (código + roteiro)
**Ambiente**: Linux/FUSE; binário do fork `v1.76.0-beta.10544.45a804510.001-vfs-file-status`
(release: https://github.com/lfgranja/rclone/releases/tag/v1.76.0-beta.10544.45a804510.001-vfs-file-status);
`RCLONE_BIN` aponta para `/home/luis/development/rclone/rclone`; stock do host = `/usr/bin/rclone` 1.76.1.
**Este arquivo é carregado no commit seguinte**; o CI do head final é verificado no PR.

## Causa raiz encontrada

O daemon do fork devolve `{"statuses":[{path, local, upload, bytes, error?}]}`
(`vfs/rc.go`, contrato documentado no próprio handler). O parser do produto só aceitava o shape
legado `{"paths":[{..., "statuses":{flags booleanas}}]}` e degradava a resposta real para
`StatusError::Unavailable`. O teste real é o que expôs a divergência.

## Correção

`parse_fork` agora aceita os dois shapes (legado `paths[]` e atual `statuses[]`), com o mapeamento
do vocabulário atual:

| Fork (`upload`) | Fork (`local`) | Estado canônico |
|---|---|---|
| `uploading` | qualquer | `Uploading` (progresso por `bytes.total_held/total_size`) |
| `awaiting_upload` | qualquer | `PendingUpload` |
| `upload_failed` | qualquer | `Error` |
| demais | `fully_held` | `LocalAvailable` |
| demais | `partly_held` | `Partial` |
| demais | `download_failed` | `Error` |
| demais | `not_held` + `total_size > 0` | `RemoteOnly` |
| demais | `not_held` sem tamanho / `underivable` / `not_regular_file` | `Unavailable` |
| `error.code = outside_any_mount` | — | `Unmanaged` |
| `error` (outro código) | — | `Unavailable` |

## Passos

| ID | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| S1 | `supports_file_status` com stock | `skipping: /usr/bin/rclone has no vfs/file-status` | PASS (skip) |
| S2 | `supports_file_status` com o fork | verdadeiro (S3 executou) | PASS |
| S3 | `RCLONE_BIN=<fork> cargo test -p rclone-infra --locked --test real_fork_file_status -- --ignored` | `cargo test: 1 passed` | PASS |
| S4 | mesmo teste com stock | `1 passed` (skip impresso, não falha) | PASS |
| S5 | `RCLONE_BIN=<fork> cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored` | `cargo test: 6 passed` | PASS |
| S6 | `cargo fmt --all -- --check`; `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings`; `cargo test -p rclone-infra --locked --lib` | fmt OK; clippy exit 0; `103 passed` | PASS |
| S7 | CI remoto no head final | verificado no PR #639 | no PR |

## Nota de correção do artefato (D6)

O primeiro release do fork (tag `v1.76.0-beta.10453.0bc433564.fork-208`) foi construído de
`0bc433564`, cujo handler `vfs/file-status` é um stub (sempre `outside_any_mount`). Ele foi
marcado **SUPERSEDED** e o correto foi publicado a partir de `45a804510` (spec completa), com
SHA-256 `7248173a06fc5bd455168f003f884f0fc64ae6e318c984069d8ae19c612358c9`, provado contra um
mount local real.

**ACR**: revisor independente em contexto limpo, sem a autoavaliação do autor; resultado no PR.
**Rollback**: reverter o merge; o teste é `#[ignore]` e não altera o gate padrão.
