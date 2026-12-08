# Evidence — overlay-availability (ciclo 065)

- **Data**: 2026-12-08
- **Âncora**: branch `feature/065-overlay-availability` @ `origin/dev` (`74f8d4b`)
- **Capturas**: dispensadas — sem UI nova; prova unitária.

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo nextest run -p rclone-infra --locked` | `98 tests run: 98 passed, 3 skipped` (inclui: probe vazio → nada instalado; Dolphin sem QT_PLUGIN_PATH → needs-configuration com motivo; plugin detectado → available; família GNOME sem loader → needs-host-package, com Flatpak → sandboxed; Thunar/PCManFM → no-mechanism) | PASS |
| 2 | `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings` + fmt | limpo | PASS |
| 3 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked --lib` | `9 passed` (inclui availability_reports_every_host_once) | PASS |
| 4 | CI remota + ACR | observadas no PR | ver PR |

## Notas

- Sinais injetados via `HostProbe` (binários, loaders, dirs Qt, QT_PLUGIN_PATH, Flatpak); `from_env` é heurística best-effort documentada (ausência = não encontrado, nunca 'não existe').
- Disponibilidade descreve o **mecanismo**, não prova de plugin carregado.

## Correção (CI)

O CI reprovou o binário: faltava `overlay_availability` no `use commands::overlay::{...}` do `main.rs` (o `cargo test --lib` local não compila o binário). Corrigido com o import; `cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` passa. Lição registrada: ao tocar registrações Tauri, rodar `cargo check` do crate, não só `--lib`.

## Correções da ACR rodada 1

- **Médio (Flatpak global)**: a sonda passou a registrar marcadores **por gerenciador** (`~/.var/app/<app>` cujo nome contém o binário), não um booleano global; teste cobre “Flatpak de outro gerenciador não afeta”.
- **Médio (loader só em dirs de usuário)**: `from_env` também procura `/usr/share/<fm>-python`.
- **Lows**: bit de execução exigido no PATH (Unix); testes tabelados para Nautilus/Nemo/Caja com motivos; mapeamento host→binário unificado; motivo “(or empty)” para `QT_PLUGIN_PATH` vazio.
- Reexecução: `rclone-infra` 98 passed/3 skipped; clippy pedantic limpo.
