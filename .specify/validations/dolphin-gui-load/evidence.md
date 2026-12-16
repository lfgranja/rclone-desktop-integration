# Evidência — dolphin-gui-load

- **Data**: 2026-12-16 (execução ~12:30Z)
- **Comando**: `bash scripts/ci/dolphin_overlay_validate.sh --gui`
- **Head**: checkout local `dev = 753a3d3`; `git diff dev origin/dev -- shell_integration/dolphin scripts/ci/dolphin_overlay_validate.sh` = **vazio**, então o código exercitado é idêntico ao de `origin/dev`.
- **Ambiente**: Fedora 44 (Forty Four); Dolphin `26.12.0-1.fc44`; `kf6-kio 6.33.0-1.fc44`; Qt `6.11.3`; KF6 dev headers presentes; `xvfb-run`, `dbus-run-session`, ImageMagick (`import`/`compare`).
- **Venue**: display virtual via `xvfb-run` (1280×800×24), Dolphin em HOME falso; a sessão Dolphin do operador em `DISPLAY=:0` não foi tocada.
- **Log íntegro**: `run-log.md` neste diretório (cópia do log original de `/tmp/opencode/dolphin-gui-2026-12-16.log`), 1562 B, SHA-256 `543438328f80e641dfe19f53f3a24c2c61ebee690d3baa946ad1c79278e596a4`.

## Saída observada (íntegra)

```text
== build (plugin + probe) from /home/luis/development/MDMV/projetos/rclone-desktop-integration
PASS build
== fresh projection mapping (incl. outside-root path)
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/a-local.txt -> [rclone-ok] (expected [rclone-ok])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/b-syncing.txt -> [rclone-syncing] (expected [rclone-syncing])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/c-error.txt -> [rclone-error] (expected [rclone-error])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/e-no-badge.txt -> [] (expected [])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/subdir/d-remote.txt -> [rclone-remote] (expected [rclone-remote])
PASS /tmp/rclone-dolphin-validate.ToDwqs/outside.txt -> [] (expected [])
PROBE: PASS (0 failures)
== expired projection paints nothing (entries still present)
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/a-local.txt -> [] (expected [])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/b-syncing.txt -> [] (expected [])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/c-error.txt -> [] (expected [])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/e-no-badge.txt -> [] (expected [])
PASS /tmp/rclone-dolphin-validate.ToDwqs/demo/subdir/d-remote.txt -> [] (expected [])
PASS /tmp/rclone-dolphin-validate.ToDwqs/outside.txt -> [] (expected [])
PROBE (expired): PASS (0 failures)
== constant-time benchmark (4 vs 10k entries)
PASS median 0.63 us/call (4 entries) vs 0.69 us/call (10k entries)
gui control diff: 0 | expired diff: 487.661
PASS Dolphin paints badges and clears them on expiry
DOLPHIN_VALIDATE: PASS
```

## Resultado

| Passo | Saída observada | Veredito |
|---|---|---|
| 1 build | `PASS build` | PASS |
| 2 mapeamento fresco | 6/6, incluindo fora da raiz sem emblema | PASS |
| 3 expirada | 6/6 sem emblema | PASS |
| 4 benchmark | 0,63 µs/call (4) vs 0,69 µs/call (10k) | PASS |
| 5–7 GUI real | `control diff: 0` / `expired diff: 487.661` | PASS |

## Leitura e limites

- **Converte para `[EV]`**: carga do plugin de overlay em janela Dolphin real neste host (Fedora 44, Dolphin 26.12, KF6 6.33, Qt 6.11.3), com pintura de emblemas e limpeza por expiração.
- **Continua `[NV]`**: máquinas com outras combinações Qt/KF/distro; temas não-Adwaita; list view; a instalação no HOME real do usuário (o teste usa HOME falso); o plugin de ações no menu (roteiro separado, `scripts/ci/dolphin_menu_validate.sh`, dependente de Docker).
