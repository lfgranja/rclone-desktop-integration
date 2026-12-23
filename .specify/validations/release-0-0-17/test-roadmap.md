# Roteiro — bump 0.0.17-alpha

**Escopo**: sincronizar a versão nos três sítios vivos e registrar o CHANGELOG do que a promoção libera.
Fora de escopo: tag, release e deploy (Tier 4, no merge em `main` pelo SWE).

**Pré-condições**: `dev` contém a onda 013–023 + portabilidade; última release publicada `v0.0.16-alpha`.

| # | Passo | Superfície | Esperado | Automatizado |
|---|---|---|---|---|
| 1 | `grep -rn '0\.0\.17-alpha'` nos três sítios | versão | 3 ocorrências (tauri.conf, Cargo.toml, Cargo.lock) | sim |
| 2 | `python3 -c 'json.load(tauri.conf.json)'` | JSON | versão lida = `0.0.17-alpha` | sim |
| 3 | `cargo metadata --manifest-path apps/desktop/src-tauri/Cargo.toml --locked --no-deps` | lockfile | consistente (sem erro) | sim |
| 4 | Gate remoto do PR | `verify.sh` + crate Tauri | verde no head | sim |
| 5 | Conferir que o `Cargo.lock` raiz não tem `rclone-desktop` | raiz | ausente | sim |

**Rollback**: reverter o merge em `dev`; nenhuma tag é criada por este PR.
