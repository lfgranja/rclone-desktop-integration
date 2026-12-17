# Test roadmap — contrato fork real via daemon montado (ciclo 209)

**Escopo**: provar o caminho real do produto (`HttpRcClient` → `/vfs/file-status`) contra um
daemon do fork do rclone com um mount FUSE de verdade, e deixar isso como teste permanente
`#[ignore]` (opt-in por `RCLONE_BIN`).
**Requisitos**: FR-001/FR-008/FR-009; SC-004.
**Pré-condições**: Linux com FUSE; `RCLONE_BIN` apontando para um binário do fork que exponha
`vfs/file-status` (o release do fork do ciclo 208 está publicado em
https://github.com/lfgranja/rclone/releases/tag/v1.76.0-beta.10544.45a804510.001-vfs-file-status).
**Superfícies**: CLI/cargo + FUSE. Sem UI.
**Rollback**: reverter o merge; o teste é `#[ignore]`, não altera o gate padrão.

| ID | Passo (ação) | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | `supports_file_status` com stock rclone | retorna falso (método inexistente) | sim |
| S2 | `supports_file_status` com `RCLONE_BIN=<fork>` | retorna verdadeiro | sim |
| S3 | `RCLONE_BIN=<fork> cargo test -p rclone-infra --locked --test real_fork_file_status -- --ignored --nocapture` | 1 teste PASSA | sim |
| S4 | Mesmo teste com stock rclone | PASSA por skip impresso (não falha) | sim |
| S5 | `RCLONE_BIN=<fork> cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored` | suíte real existente PASSA contra o fork | sim |
| S6 | `cargo fmt --all -- --check` + `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings` | verdes | sim |
| S7 | CI remoto no head exato do PR | contexto obrigatório verde | sim |

**Evidência**: `.specify/validations/real-fork-status-209/evidence.md`.
**ACR**: revisor independente em contexto limpo, sem a autoavaliação do autor.
