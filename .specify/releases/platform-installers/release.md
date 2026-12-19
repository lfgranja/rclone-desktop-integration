# Release — platform-installers (deb+rpm, gate por formato)

- **Slug**: `platform-installers`
- **Data**: 2026-12-13
- **Status (ciclo 164)**: **planned** — sem bump de versão naquele ciclo (a versão então corrente `0.0.5-alpha` seguia publicada); nenhum release/tag/deploy executado. O bump anunciado aqui foi executado no ciclo 165 — ver a seção de execução abaixo.
- **Rollback**: reverter o workflow/config volta ao comportamento mono-`.deb` anterior; o `.rpm` defeituoso (se aparecer) pode ser reconstruído por formato via rerun no mesmo SHA, sem tocar o `.deb` já publicado.

## Execução do bump — `0.0.6-alpha` (ciclo 165)

- **Status**: bump aplicado na branch `feature/165-release-006-alpha` sobre `d0c50a8`; a promoção `dev → main` é aberta após o merge desta fatia e a URL é registrada no bloco de STATE do ciclo. **Nenhuma release foi executada por este ciclo**: a tag `v0.0.6-alpha` e os assets `.deb`+`.rpm` só passam a existir quando o SWE mesclar a promoção em `main` (o `release.yml` deriva tag e nomes de asset do `tauri.conf.json`). Este arquivo não declara release publicada.
- **Promoção**: PR #530 — https://github.com/lfgranja/rclone-desktop-integration/pull/530 (`dev` `e178c83` → `main` `84bd91b`), aberta em 2026-12-14; CI em babysitter; o merge é ato do SWE e dispara a release.
- **Superfície**: `apps/desktop/src-tauri/tauri.conf.json`, `apps/desktop/src-tauri/Cargo.toml` e a entrada `rclone-desktop` do `Cargo.lock` sincronizados em `0.0.6-alpha`; `CHANGELOG.md` com a entrada `[0.0.6-alpha]` ligando FR-001..FR-003/T001–T006 e o achado `Qt_6.12` do ciclo 149. Roadmap e evidência dos gates em `.specify/validations/platform-installers/{test-roadmap-bump-006.md,evidence.md}`.
- **Comunicação**: entrada de CHANGELOG + corpo do PR de promoção (assets esperados, riscos e rollback). Sem anúncio externo.
- **Rollback**: reverter o bump devolve `0.0.5-alpha` e nada é tagueado/anexado por ele; se a release `v0.0.6-alpha` já existir e um formato falhar, rerun no mesmo SHA reconstrói e anexa só o ausente (gate por formato), sem tocar o asset já publicado.

- **Status (2026-12-19, SWE)**: superseded pelo release train do produto (`v0.0.x-alpha`, R7 único). Documento preservado como registro histórico; a spec 003 mantém o único R7 por spec.
