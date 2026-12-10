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
| 7 | Instalação per-user real no host (cópia dos artefatos) | PASS [EV]. Presentes: `~/.local/share/nautilus-python/extensions/rclone_overlay.py`, `~/.local/share/nemo-python/extensions/rclone_overlay.py`, `~/.local/share/caja-python/extensions/rclone_overlay.py`; 6 ícones em `~/.local/share/icons/hicolor/scalable/apps/`. O instalador não escreve em `.../scalable/emblems` (a cópia em `emblems` usada na captura Xvfb foi montagem manual do sandbox, não comportamento do produto). |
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

## ACR round 1 (independent review, head 8634fcc) and fixes

Verdict at review: `needs-changes`. Findings and disposition (fix-or-record):

| Severity | Finding | Disposition |
|---|---|---|
| high | Python uninstall deletes the six hicolor icons shared with Dolphin (and vice versa), breaking the other family | **Fixed**: both uninstalls keep the shared icons while `family_assets_present` (Dolphin plugin or any Python extension file) is true; cross-family regression test added (`uninstall_keeps_shared_icons_while_the_other_family_is_installed`). |
| medium | `PythonOverlayInstallPaths` ignored `XDG_DATA_HOME` | **Fixed**: `for_data_home` + `resolve_data_home` (absolute XDG only, per spec) used by both commands; tests for XDG rules and install destination added. |
| medium | Namespace chosen from `realpath(__file__)` breaks on symlinked dirs | **Fixed**: `/proc/self/comm` (authoritative importer) → install path → typelib probe; `namespace_from_comm` unit-tested. |
| medium | `python_payload_is_complete` used `.is_file()` (unreadable payload shadows healthy one) | **Fixed**: shared `is_readable_file` (exported from infra) + unreadable-extension test. |
| medium | Contract test swallowed assertion failures as skips | **Fixed**: import probe inside `try`, assertions outside; now asserts `InfoProvider.update_file_info`, `FileInfo.add_emblem`, `invalidate_extension_info`, `get_uri_scheme`, `OperationResult`. |
| medium | Copy implied Nautilus/Nemo runtime validated; decide.md crash/loop gate absent | **Partially fixed/recorded**: panel copy now says contract verified, emblem visibly confirmed only in Nemo (Xvfb), Nautilus real session and Caja `[NV]`. Crash/loop + degradation without host package remains **`[NV]`** (needs a real desktop session; not automatable here). |
| medium | No read-only installed-state query for the Python family | **Recorded as follow-up** (PR #360 non-blocking): Dolphin has `overlay_support`; Python row shows static state. Tracked in this evidence file for the next cycle. |
| medium | Rollback deleted files that a previous working install owned | **Fixed**: install tracks "created by this call" and rolls back only those; failed-upgrade test added (`failed_upgrade_keeps_the_previous_python_install`). Applied to both families. |
| low | Evidence claimed icons in `emblems` (installer doesn't write there) | **Fixed** (row 7 above). |
| low | `unittest discover` green with zero tests | **Fixed**: `verify.sh` asserts `Ran 14 tests` and final `OK`. |
| low | Roots lexical only / projection trust boundary doc overstated | **Fixed (normalization)**: `normalize_path` rejects relative paths and collapses `..`; entries stored normalized. ADR-0005 trust boundary statement updated in module docstring. |
| low | FIFO/device at projection path could block the UI thread | **Fixed**: `O_NOFOLLOW` + `S_ISREG` + size cap via `fstat` before reading. |
| low | mtime+size only cache invalidation | **Fixed**: key extended with inode and ctime. |
| low | One `os.stat` per file per repaint | **Recorded as follow-up** (perf; needs a throttle knob and a benchmark). |
| low | Icon files duplicate the Dolphin set; no README for the Python family | **Recorded as follow-up** (packaging will ship a single payload; README lands with the packaging change). |
| low | IPC wrapper/e2e coverage gap | **Fixed**: `overlay_python_setup.spec.ts` (4 unit tests) + e2e Python install/remove (9 files, separate family). |
| low | `aria-controls` on removed node, `aria-busy` only Dolphin | **Fixed**: `aria-controls` only when expanded; `aria-busy` covers both stores. |
| low | Mock returned 7 files for the Python family | **Fixed**: mock takes `fileCount` (9 for Python). |
