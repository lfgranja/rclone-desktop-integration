# Evidência — bump 0.0.17-alpha

Roteiro: `test-roadmap.md`.

## Local (head do branch, antes do PR)

- `grep -rn '0.0.17-alpha' apps/desktop/src-tauri/{tauri.conf.json,Cargo.toml,Cargo.lock}`: 3 sítios sincronizados.
- `python3 -c json.load(...)`: `tauri.conf ok: 0.0.17-alpha`.
- `cargo metadata --locked --no-deps`: `cargo lock consistent`.
- `grep rclone-desktop Cargo.lock` (raiz): ausente.

## Portabilidade citada no CHANGELOG

- Probe `platform-probe.yml` no head de código `408516c` (base do bump): `windows-latest` e `macos-latest` verdes (run 51210339477); a leitura anterior em `cb96746` foi o run 51203554668.

## Remoto

- Gate pesado (`verify.sh` + crate Tauri) do PR #787: registrado no corpo do PR com o run id no head exato (o merge só ocorre com ele verde).
