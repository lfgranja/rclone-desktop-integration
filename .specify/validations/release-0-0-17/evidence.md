# Evidência — bump 0.0.17-alpha

Roteiro: `test-roadmap.md`.

## Local (head do branch, antes do PR)

- `grep -rn '0.0.17-alpha' apps/desktop/src-tauri/{tauri.conf.json,Cargo.toml,Cargo.lock}`: 3 sítios sincronizados.
- `python3 -c json.load(...)`: `tauri.conf ok: 0.0.17-alpha`.
- `cargo metadata --locked --no-deps`: `cargo lock consistent`.
- `grep rclone-desktop Cargo.lock` (raiz): ausente.

## Remoto

- Preenchido no PR pelo gate pesado (`verify.sh` + crate Tauri) no head exato.
