# Test roadmap — provisionar o fork pinado (ciclo 211)

**Escopo**: trocar o pin do provisionamento per-user do rclone oficial 1.76.1 pelo build do fork
MDMV que expõe `vfs/file-status` (release do ciclo 208). Consumidor: setup zero-terminal (spec 010).
**Requisitos**: FR-001..FR-008 da spec 010 (provisionamento pinado, checksum, instalação atômica).
**Pré-condições**: `origin/dev = 8995947`; release pública
https://github.com/lfgranja/rclone/releases/tag/v1.76.0-beta.10544.45a804510.001-vfs-file-status com o asset
`rclone-v1.76.0-beta.10544.45a804510.001-vfs-file-status-linux-amd64.zip` (SHA-256
`7248173a06fc5bd455168f003f884f0fc64ae6e318c984069d8ae19c612358c9`, verificado por download no ciclo 211).
O release `v1.76.0-beta.10453.0bc433564.fork-208` é de um commit stub e está `[SUPERSEDED]`.
**Superfícies**: Rust/CLI + download HTTP. Sem UI.
**Rollback**: reverter o merge; o pin volta ao rclone oficial 1.76.1.

| ID | Passo (ação) | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | `cargo test -p rclone-infra --locked provision` | unitários novos e existentes PASS (inclui consistência URL↔versão) | sim |
| S2 | `grep -n downloads.rclone.org libs/infra/src/rc/provision.rs` | nenhuma ocorrência (pin trocado) | sim |
| S3 | `curl -fL <DOWNLOAD_URL> \| sha256sum` | hash = `PINNED_SHA256` | sim |
| S4 | `unzip -p <zip> '*/rclone' \| head -c4 \| od -c` | ELF (binário executável) | sim |
| S5 | `cargo fmt --all -- --check`; `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings` | verdes | sim |
| S6 | CI remoto no head exato do PR | contexto obrigatório verde | sim |

**Evidência**: `.specify/validations/fork-provision-pin-211/evidence.md`.
**ACR**: revisor independente em contexto limpo, sem a autoavaliação do autor.
