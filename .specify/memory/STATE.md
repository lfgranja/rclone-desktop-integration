## 2026-11-28 — adoção do repositório

- **session_title**: `rclone-desktop-integration - integração desktop multiplataforma para rclone`.
- **Alvo/worktree**: `/home/luis/development/MDMV/projetos/rclone-desktop-integration`; branch de adoção `feature/001-sdd-adoption`; `origin` = `https://github.com/lfgranja/rclone-desktop-integration.git` (GitHub — provedor mantido, sem migração para Forgejo).
- **Base**: `dev` em `bc9995d54fe34170425974e7c9378219000025f2` (`bc9995d`).
- **FONTE_FACTORY (referência, nunca modificada)**: `/tmp/factory-b1deab1`, HEAD `b1deab1`.
- **Backup do legado**: branch `legacy/python-2026-11-28` (aponta para `bc9995d` nesta data), preservando a árvore Python/GTK (`gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `pyproject.toml`, `uv.lock`) e o CI Python original.
- **Gate autoritativo**: `bash verify.sh` no checkout. No GitHub Actions, `.github/workflows/ci.yml` executa `bash verify.sh` em push e pull_request para `dev`/`main`, com `actions/checkout@v4`, `actions/setup-python@v5` (3.12), toolchain lida de `rust-toolchain.toml`, `cargo-nextest` e `actions/setup-node@v4` (Node 22, cache npm). Resultado local nesta wave: **[NV]** — nenhuma execução observada.
- **Constituição**: `.specify/memory/constitution.md` v1.3.0 — rascunho de 28/11/2026 com ratificação humana via PR pendente; base v1.2.0 ratificada em 23/11/2026.
- **Escopo desta adoção**: governança e CI (gate local, workflow GitHub Actions, ADR 0004, fatos de `AGENTS.md`, roadmap append-only), sem implementação de produto. T001–T039 permanecem pendentes; os 16 passos em `.specify/validations/rclone-desktop-integration/evidence.md` permanecem `[NV]`.
- **Exceção egui**: confinada à tarefa de sistema T018 (painel de diagnóstico em `apps/status-bar/`, ADR 0003); não substitui a GUI principal Tauri v2 + Svelte 5 (ADR 0001).
- **Remote [NV]**: checks do GitHub Actions, ACR, aprovação de revisor distinto, PR, merge em `dev`, proteções de branch e publicação não foram executados nem observados ao vivo; nenhum auto-merge foi configurado. Nenhum desses resultados é inferido de execução local ou de contagens documentais.
