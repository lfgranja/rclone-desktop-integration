# Release: android-write (spec 012)

- **Data**: 2026-12-19 · **Status**: PLANEJADO, NÃO PUBLICADO · **SemVer proposto**: `0.0.15-alpha` `[INF]` (a última release verificada é `v0.0.14-alpha`; o bump real é decisão do SWE no PR de promoção e vive em `src-tauri/{Cargo.toml,tauri.conf.json,Cargo.lock}` + `CHANGELOG.md`).
- **Âncora R1/R4**: `.specify/assessments/android-write/decision.md`; `.specify/validations/android-write/validate.md`.

## Changelog (FR/T) — proposto, preenchido na implementação

- Escrita SAF no provider Android (FR-001…FR-012; T007–T017).
- Estado de upload honesto nas colunas canônicas (FR-008; T015–T017).

## Rollback

- O provider é um módulo Android separado dos bundles desktop: rollback = reverter o PR de implementação em `dev`; a release anterior do app permanece. O provider instalado volta na próxima instalação do APK.

## Comunicação

- Nota no `CHANGELOG.md` na promoção; nenhum anúncio externo (envio externo é Tier 4).
