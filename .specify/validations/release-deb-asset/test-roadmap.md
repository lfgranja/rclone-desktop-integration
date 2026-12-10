# Roteiro — release com asset deb (ciclo 092)

- **Escopo**: `release.yml` constrói o `.deb` e o anexa somente quando cria uma release nova; bump `0.0.3-alpha` (tageia a correção 091). Tag existente continua no-op sem build.
- **Consumidor**: quem baixa a GitHub Release procurando o instalador.
- **Fora**: dispatch criando release a partir de `dev` (a release deve seguir o merge em `main`); outros assets/formatos.

| # | Passo | Esperado | Automatizável |
|---|---|---|---|
| 1 | Parse YAML + pins/apt idênticos aos do `ci.yml` provado | YAML válido; SHAs de `setup-node`/`dtolnay` e lista apt iguais | sim |
| 2 | `grep` de versão em `tauri.conf.json`/`Cargo.toml`/`Cargo.lock` | todos `0.0.3-alpha`, nenhum resíduo `0.0.2-alpha` | sim |
| 3 | `bash verify.sh` + crate Tauri (fmt/clippy/test) | PASS nos dois workspaces | sim |
| 4 | Asset `.deb` na release real | `[NV]` até o merge de promoção do SWE (dispatch pré-merge deliberadamente não usado) | não (humano) |
