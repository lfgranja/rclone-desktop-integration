# Release — platform-installers (deb+rpm, gate por formato)

- **Slug**: `platform-installers`
- **Data**: 2026-12-13
- **Status**: **planned** — sem bump de versão neste ciclo (a versão corrente `0.0.5-alpha` segue publicada); nenhum release/tag/deploy executado. O próximo bump acompanha a promoção `dev → main` que levar esta fatia, com CHANGELOG.
- **Rollback**: reverter o workflow/config volta ao comportamento mono-`.deb` anterior; o `.rpm` defeituoso (se aparecer) pode ser reconstruído por formato via rerun no mesmo SHA, sem tocar o `.deb` já publicado.
