# Roteiro — release com asset deb (ciclo 092)

- **Escopo**: `release.yml` constrói o `.deb` **antes** de criar a release e só então a cria/anexa (`--clobber`); o gate é a presença do asset (release sem `.deb` ⇒ reconstrói; com `.deb` ⇒ no-op sem build). Bump `0.0.3-alpha` (tageia a correção 091).
- **Consumidor**: quem baixa a GitHub Release procurando o instalador.
- **Fora**: dispatch criando release a partir de `dev` (a release deve seguir o merge em `main`); outros assets/formatos.

| # | Passo | Esperado | Automatizável |
|---|---|---|---|
| 1 | Parse YAML + pins/apt idênticos aos do `ci.yml` provado + simulação do gate com `gh` stub (missing/empty/deb) | YAML válido; SHAs iguais; `needed=true/false` corretos nos 3 cenários; `bash -n` limpo nos run blocks | sim |
| 2 | `grep` de versão em `tauri.conf.json`/`Cargo.toml`/`Cargo.lock` | todos `0.0.3-alpha`, nenhum resíduo `0.0.2-alpha` | sim |
| 3 | `bash verify.sh` + crate Tauri (fmt/clippy/test) | PASS nos dois workspaces | sim |
| 4 | Asset `.deb` na release real | `[NV]` até o merge de promoção do SWE (dispatch pré-merge deliberadamente não usado) | não (humano) |
