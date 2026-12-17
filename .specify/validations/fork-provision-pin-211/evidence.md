# Evidence — provisionar o fork pinado (ciclo 211)

**Head executado**: `1fb5679d71da25032f8de96d2d2fe030f3dba258` (código + roteiro + mídia)
**Ambiente**: worktree `.specify/queue/worktrees/d1-fork-pin-211` (branch `feat/211-fork-provision`),
Fedora, Rust 1.100.0, Go não envolvido. Sem UI de produto.
**Este arquivo é carregado no commit seguinte**; o CI do head final é verificado no PR.

## Achado que o roteiro pegou

A primeira versão do pin apontava para o release `v1.76.0-beta.10453.0bc433564.fork-208` — o build do
commit cujo handler é **stub**. O passo S3 (download + hash) reprovou: o asset baixado tem
SHA-256 `d6cb6b3e…`, não o `7248173a…` esperado. O pin foi corrigido para o release da spec completa
`v1.76.0-beta.10544.45a804510.001-vfs-file-status`, cujo asset casa com o hash. É exatamente o falso
verde que o roteiro determinístico impede.

## Passos

| ID | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| S1 | `cargo test -p rclone-infra --locked provision` | `cargo test: 5 passed, 198 filtered out` (inclui `download_url_matches_the_pinned_version`) | PASS |
| S2 | `grep -n downloads.rclone.org libs/infra/src/rc/provision.rs` | nenhuma ocorrência (exit 1) | PASS |
| S3 | `curl -fsSL <DOWNLOAD_URL> \| sha256sum` | `7248173a06fc5bd455168f003f884f0fc64ae6e318c984069d8ae19c612358c9` = `PINNED_SHA256` | PASS |
| S4 | `unzip -p <zip> '*/rclone' \| head -c4 \| od -An -c` | `177 E L F` | PASS |
| S5 | `cargo fmt --all -- --check`; `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings` | fmt OK; `No issues found` | PASS |
| S6 | CI remoto no head final | verificado no PR antes do merge | no PR |

## Mudança

`libs/infra/src/rc/provision.rs`: `PINNED_VERSION`, `PINNED_SHA256` e `DOWNLOAD_URL` passam do rclone
oficial 1.76.1 para o release público do fork MDMV (`vfs/file-status`). O fluxo de instalação
(verificação de checksum antes da extração, temp `0600` + rename atômico, `0755`) fica inalterado.
Novo teste de consistência garante que a URL e a versão pinadas não divirjam.

**Mídia**: `docs/media/fork-provision/01-flow.png` (1400x900, render determinístico, identidade MDMV).
**Rollback**: reverter o merge; o pin volta ao rclone oficial 1.76.1.
