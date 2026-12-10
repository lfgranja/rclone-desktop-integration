# Evidence — overlay 2a (Nautilus/Nemo/Caja Python extension)

- Date: 2026-12-09
- Branch/worktree: `feature/084-overlay-nautilus-nemo-caja` / `.specify/queue/worktrees/overlay-2a-nautilus`
- Base: `origin/dev` `1c70280` (main ancestor reconciled)
- Decisions (SWE): A (Nautilus+Nemo real; Caja prepared [NV]) + A (separate family) + A (contract+install real; GUI manual/Xvfb [NV])

## Automated [EV]

| Passo | Comando/ação | Resultado |
|---|---|---|
| 1 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py' -v` | PASS (9/9). Inclui contratos Nautilus 4.1 e Nemo 3.0 (`InfoProvider` + `FileInfo.add_emblem`) + cache/projeção + fake FileInfo add/delete emblem + limpeza/noop/exception-safe. |
| 2 | `cargo test -p rclone-infra --lib overlay` | PASS (24 passed). |
| 3 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --lib` | PASS (14 passed). |
| 4 | `cargo fmt --all -- --check` | PASS. |
| 5 | `cargo clippy --all-targets --locked -- -D warnings` | PASS. |
| 6 | `svelte-check --tsconfig ./tsconfig.json` (após `vite build` do worktree) | PASS (0 errors/0 warnings). |
| 7 | Instalação per-user real no host (cópia dos artefatos) | PASS [EV]. Presentes: `~/.local/share/nautilus-python/extensions/rclone_overlay.py`, `~/.local/share/nemo-python/extensions/rclone_overlay.py`, `~/.local/share/caja-python/extensions/rclone_overlay.py`; 6 ícones em `~/.local/share/icons/hicolor/scalable/apps/` e `.../scalable/emblems/`. |
| 8 | `bash verify.sh` completo (rerun após correção CSS overflow mobile) | PASS [EV] (verify: PASS; 53 e2e passed; secrets-hygiene PASS scanned 788). Falha inicial: design_system mobile overflow 415>321 causada pelo novo bloco Python no OverlaySetup; corrigido com flex-wrap/min-width/overflow-wrap; rerun verde. |

## GUI (Computer Use, sandboxed/virtualized) [EV parcial / NV]

- Venue: Xvfb virtual display (`xvfb-run -a -s "-screen 0 1280x800x24"`) + dbus privado + HOME/XDG_RUNTIME_DIR/XDG_DATA_HOME isolados em `/tmp`. Nenhuma janela/foco na sessão Wayland real do usuário.
- Sandbox: `/tmp/rclone-overlay-gui-283070` (temporário).
- Projeção ADR-0005 real: schema v1, generation 1, TTL válido, root `/tmp/.../testdir`, 3 entradas (remote/ok/syncing).
- Nemo 3.0 (`nemo --no-desktop`) renderizado no Xvfb; captura real: `/tmp/rclone-overlay-gui-283070/out/nemo-root.png` (1280x800). Análise de pixels detectou cor `#38BDF8` do emblema `rclone-remote` (310 px, bbox x=365..388 y=123..146). **PASS parcial [EV]**: emblema remoto renderizado no Nemo.
- [NV] Emblemas `ok`/`syncing` não confirmados por heurística de cor na mesma captura.
- [NV] Nautilus 4.1 GUI no Xvfb: não renderizou janela útil (ambiente mínimo; erros Tracker/Mutter/DBus). Contrato GI Nautilus 4.1 passou no teste automatizado.
- [NV] Caja runtime: `python3-caja` loader ausente neste host; typelib Caja-2.0 existe. Arquivo instalado apenas como preparo (sem claim).
- [NV] Captura na sessão Wayland real do compositor (não disponível por ferramenta neste ambiente).

## Risks / rollback
- Extensão lê apenas projeção local (ADR 0005), sem RC/rede/credenciais; falhas engolidas (não derruba file manager). Instalação per-user reversível.
- Rollback: remover `~/.local/share/{nautilus,nemo,caja}-python/extensions/rclone_overlay.py` e ícones `rclone-*.svg` em hicolor apps/emblems; reverter PR.
