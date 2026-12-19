# Release: setup-guidance (spec 011)

- **Data**: 2026-12-18 · **Status**: PROPOSTO, NÃO PUBLICADO · **SemVer proposto**: `0.0.13-alpha` `[INF]` (a última release verificada é `v0.0.12-alpha`; o bump real é decisão do SWE no PR de release e vive em `src-tauri/{Cargo.toml,tauri.conf.json,Cargo.lock}` + `apps/desktop/package.json`).
- **Âncora R1/R4**: `.specify/assessments/setup-guidance/decision.md`; `.specify/validations/setup-guidance/validate.md`.

## Changelog (FR/T)

- **Condução guiada no setup**: check `systemd` no diagnóstico (FR-001), sem ofertar subir daemon quando indisponível (US1/T007–T010), comando manual copiável (FR-002/T008) e parada honesta do daemon (FR-003/T009).
- **OAuth recuperável**: código fechado `oauth_port_unavailable` para a porta 53682 (FR-004/T012), URL de autorização copiável após `open_failed` (FR-004/T013), teardown simétrico no timeout e no fechamento (FR-005/T014/T015).
- **Pergunta de fechamento**: manter até o logout ou parar, default parar, sem `enable` e sem preferência persistida (FR-006/FR-007/T018–T020).
- **Emenda da spec 010** registrada (FR-008/T021).
- Issues: `011-setup-guidance-T001…T025` no repositório.

## Rollback

- Reverter a branch/PR; não há migração nem estado persistido novo.
- Um daemon mantido por "manter" pode ser parado pelo painel ou por `systemctl --user stop rclone-desktop-integration-rcd.service`; a unit nunca é habilitada no login.

## Comunicação

- PR didático com as seções do Anexo D; resumo no corpo do PR #684 e nos issues da spec.
- `[NV]`: publicação da release, bundles `.deb`/`.rpm`, deploy em produção (competência humana). Nada disso foi executado por agente.

- **Status (2026-12-19, SWE)**: superseded pelo release train do produto (`v0.0.x-alpha`, R7 único). Documento preservado como registro histórico; a spec 003 mantém o único R7 por spec.
