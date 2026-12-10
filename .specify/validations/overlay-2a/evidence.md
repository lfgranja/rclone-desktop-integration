# Evidence — overlay 2a (Nautilus/Nemo/Caja Python extension)

- Date: 2026-12-09
- Branch/worktree: `feature/084-overlay-nautilus-nemo-caja` / `.specify/queue/worktrees/overlay-2a-nautilus`
- Base: `origin/dev` `1c70280` (main ancestor reconciled)
- Decisions (SWE): A (Nautilus+Nemo real; Caja prepared [NV]) + A (separate family) + A (contract+install real; GUI manual/Xvfb [NV])

## Automated [EV]

| Passo | Comando/ação | Resultado |
|---|---|---|
| 1 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py' -v` | PASS (16/16, head `0f180b1`+fixes). Inclui cache/projeção (TTL, geração, normalização, oversized, JSON inválido), FIFO não bloqueia, troca de badge A→B, namespace por `/proc/self/comm`, contratos reais Nautilus 4.1 e Nemo 3.0 (`InfoProvider.update_file_info`, `add_emblem`, `invalidate_extension_info`, `OperationResult`) e wrapper que nunca lança. |
| 2 | `cargo test -p rclone-infra --lib overlay` | PASS (27 passed): inclui retenção cruzada de ícones nas duas ordens e upgrade falho preservando a instalação anterior. |
| 3 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | PASS (83+ tests): inclui regras de `XDG_DATA_HOME`, destino de instalação, payload ilegível rejeitado e round-trip dos comandos. |
| 4 | `cargo fmt --all -- --check` | PASS. |
| 5 | `cargo clippy --all-targets --locked -- -D warnings` (raiz) e `--manifest-path apps/desktop/src-tauri` | PASS nos dois workspaces. |
| 6 | `svelte-check --tsconfig ./tsconfig.json` (após `vite build` do worktree) | PASS (0 errors/0 warnings). |
| 7 | Instalação per-user real no host (cópia dos artefatos) | PASS [EV]. Presentes: `~/.local/share/nautilus-python/extensions/rclone_overlay.py`, `~/.local/share/nemo-python/extensions/rclone_overlay.py`, `~/.local/share/caja-python/extensions/rclone_overlay.py`; 6 ícones em `~/.local/share/icons/hicolor/scalable/apps/`. O instalador não escreve em `.../scalable/emblems` (a cópia em `emblems` usada na captura Xvfb foi montagem manual do sandbox, não comportamento do produto). |
| 8 | `bash verify.sh` completo no head das correções de ACR | PASS [EV] (`EXIT=0`; `verify: PASS`; 54 e2e passed em 57.6s; `secrets-hygiene: PASS (scanned 789, 0 findings)`). Histórico honesto: (a) no head `a56c86a` o gate remoto pegou `cargo fmt` do crate Tauri (workspace separado, fora do verify.sh raiz) — corrigido; (b) um design_system e2e de overflow mobile 415>321 foi corrigido com flex-wrap/min-width/overflow-wrap; (c) uma execução local falhou em `overlay_setup` “Pular” (clique perdido durante hidratação sob contenção de CPU de outra suíte) e passou 54/54 ao rerodar sozinha; o teste agora repete a ação com `toPass` mantendo a asserção. |

## GUI (Computer Use, sandboxed/virtualized) [EV parcial / NV]

- **Remoção/troca de emblema: `[NV]`.** O desenho usa `invalidate_extension_info` (a API real não expõe `delete_emblem`); o teste unitário prova a chamada e a reemissão, não o efeito visual. Passo 7b do roadmap cobre expirar/trocar e reabrir no gerenciador real.

- Venue: Xvfb virtual display (`xvfb-run -a -s "-screen 0 1280x800x24"`) + dbus privado + HOME/XDG_RUNTIME_DIR/XDG_DATA_HOME isolados em `/tmp`. Nenhuma janela/foco na sessão Wayland real do usuário.
- Sandbox: `/tmp/rclone-overlay-gui-283070` (temporário).
- Projeção ADR-0005 real: schema v1, generation 1, TTL válido, root `/tmp/.../testdir`, 3 entradas (remote/ok/syncing).
- Nemo 3.0 (`nemo --no-desktop`) renderizado no Xvfb; captura real: `/tmp/rclone-overlay-gui-283070/out/nemo-root.png` (1280x800). Análise de pixels detectou `#38BDF8` do emblema `rclone-remote` (284 px exatos; ~310 com tolerância de cor, bbox x=365..388 y=123..146). **PASS parcial [EV]**: emblema remoto renderizado no Nemo.
- [NV] Emblemas `ok`/`syncing` não confirmados por heurística de cor na mesma captura.
- [NV] Nautilus 4.1 GUI no Xvfb: não renderizou janela útil (ambiente mínimo; erros Tracker/Mutter/DBus). Contrato GI Nautilus 4.1 passou no teste automatizado.
- [NV] Caja runtime: `python3-caja` loader ausente neste host; typelib Caja-2.0 existe. Arquivo instalado apenas como preparo (sem claim).
- [NV] Captura na sessão Wayland real do compositor (não disponível por ferramenta neste ambiente).

## Risks / rollback
- Extensão lê apenas projeção local (ADR 0005), sem RC/rede/credenciais; falhas engolidas (não derruba file manager). Instalação per-user reversível.
- Rollback: remover `~/.local/share/{nautilus,nemo,caja}-python/extensions/rclone_overlay.py` e ícones `rclone-*.svg` em `hicolor/scalable/apps`; reverter PR. (`emblems` não é escrito pelo instalador.)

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
| low | `unittest discover` green with zero tests | **Fixed**: `verify.sh` asserts the current count (16 at the fix head) and final `OK`. |
| low | Roots lexical only / projection trust boundary doc overstated | **Fixed (normalization)**: `normalize_path` rejects relative paths and collapses `..`; entries stored normalized. ADR-0005 trust boundary statement updated in module docstring. |
| low | FIFO/device at projection path could block the UI thread | **Fixed (round 2)**: `O_NOFOLLOW` + `O_NONBLOCK` + `S_ISREG` + size cap via `fstat`; FIFO test asserts no block. The round‑1 claim (before `O_NONBLOCK`) was wrong and is corrected here. |
| low | mtime+size only cache invalidation | **Fixed**: key extended with inode and ctime. |
| low | One `os.stat` per file per repaint | **Recorded as follow-up** (perf; needs a throttle knob and a benchmark). |
| low | Icon files duplicate the Dolphin set; no README for the Python family | **Recorded as follow-up** (packaging will ship a single payload; README lands with the packaging change). |
| low | IPC wrapper/e2e coverage gap | **Fixed**: `overlay_python_setup.spec.ts` (4 unit tests) + e2e Python install/remove (9 files, separate family). |
| low | `aria-controls` on removed node, `aria-busy` only Dolphin | **Fixed**: `aria-controls` only when expanded; `aria-busy` covers both stores. Recorded (low): the Python group still sits inside the `overlay_support` success branch, so a support IPC error hides its controls. |
| low | Mock returned 7 files for the Python family | **Fixed**: mock takes `fileCount` (9 for Python). |

## ACR round 2 (head 0f180b1) — disposition

Verdict: `correct-with-findings`; round‑1 high verified fixed with a revert-mutation test. New findings from the delta:

| Severity | Finding | Disposition |
|---|---|---|
| medium | FIFO opened before `fstat` could still block; evidence claimed fixed | **Fixed**: `O_NONBLOCK` in the open flags; FIFO test added; evidence row corrected. |
| medium | Dolphin install moved to XDG data home while Qt/detection only scan `$HOME/.local/share` | **Fixed**: Dolphin commands use `for_home`/`HOME` again (README/detection unchanged); only the GTK/Python family follows `XDG_DATA_HOME`. |
| medium | Emblem removal/swap only proven against a fake | **Recorded `[NV]`**: roadmap step 7b (expire/swap and reopen in the real manager). A→B unit test added. |
| medium | Reverse uninstall order not pinned | **Fixed**: symmetric test (`uninstall_dolphin_first_keeps_icons_for_the_python_family`). |
| medium | Evidence/roadmap stale at the fix head | **Fixed**: rows refreshed with the counts and the final gate run at this head. |
| low | `verify.sh` hid unittest failure output | **Fixed**: capture inside `if ! ...; then printf; exit 1; fi`. |
| low | `data_home_from_env` required `HOME` even with absolute XDG | **Fixed**: absolute `XDG_DATA_HOME` suffices. |
| low | Vacuous exception test | **Fixed**: `apply_update` wrapper is exercised and asserted. |
| low | Dead/inaccurate bits (`EMBLEM_NAMES`, docstrings) | **Fixed**: constant removed; uninstall docstrings now say the icons are conditional. |
| low | System-wide Dolphin plugin invisible to the icon guard | **Recorded**: user-level only; system icon themes normally cover the glyphs. |

## Ciclo 085 — ciclo de vida do emblema no Nemo real (2026-12-10)

- **Branch/worktree**: `feature/085-overlay-emblem-lifecycle` / `.specify/queue/worktrees/overlay-emblem-lifecycle`
- **Base**: `dev @ f2538d1`
- **Artefato**: `scripts/ci/nemo_overlay_validate.sh` (lab, opt-in; o `verify.sh` não roda porque a CI não instala Nemo/Pillow/Xvfb). Sandbox próprio de `HOME`/`XDG_DATA_HOME`/`XDG_RUNTIME_DIR`, extensão e ícones reais do repo, projeções ADR 0005 reais, Nemo em Xvfb com dbus privado, screenshots e contagem de pixels exata das seis cores.

| Passo | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | projeção fresca com `remote`, `ok`, `syncing` | `remote=284 ok=337 syncing=282` | PASS: os três emblemas pintados |
| 2 | gerente **reiniciado** com as mesmas entradas e TTL no passado | `remote=0 ok=0 syncing=0` | PASS: um gerente iniciado com projeção expirada não pinta nada |
| 3 | gerente **reiniciado** após `remote→ok` no **mesmo arquivo** (`a-remote.txt`), com a projeção contendo só essa entrada | `remote=0 ok=337` | PASS: o verde só pode vir do arquivo trocado; sem resíduo azul |
| 4 | Nemo sem a extensão instalada | `0` emblemas, sem traceback, gerente vivo no momento da captura | PASS: degrada sem o artefato |
| 5 | mutação `ONLY_STAGE=expired MUTATE_DIE=1` (mata o Nemo antes da captura de um estágio **negativo**) | `FAIL: expired: Nemo died before the final capture` (`EXIT=1`) | PASS da mutação: gerente morto não passa no estágio negativo |
| 6 | repaint ao vivo em um único processo: projeção realmente trocada para `a-remote.txt → ok` e arquivo tocado (`--live`) | `before=remote=284…`, `after=remote=284…` (idêntico) | `[NV]`/limitação: o Nemo não reavaliou o arquivo em 6 s; o emblema azul **permaneceu** até reload. Política do shell, não do adapter (o cache é revalidado quando o shell chama o provider) |

- `NEMO_OVERLAY_VALIDATE: PASS` (`EXIT=0`) na execução normal e na `--live`; a mutação de estágio negativo terminou `EXIT=1` como esperado.
- Seletor `ONLY_STAGE` validado por `case` (valor desconhecido falha, não vira verde sem estágios).
- Gate local: `bash verify.sh` → `EXIT=0`, `verify: PASS`, 54 e2e, `secrets-hygiene: PASS` (692 entradas). CI remoto do PR: `[NV]` até o push.
- Liveness: cada estágio importa um baseline do root antes de abrir o Nemo, espera até 45 s por uma janela viva e um screenshot diferente do baseline, e falha se o processo morrer antes/depois da captura (`NEMO_DIED`/`NEMO_DIED_BEFORE_CAPTURE`).
- Crash/loop: `[EV]` limitado a "gerente vivo na captura; sem traceback Python e sem segfault no log do Xvfb"; um loop de carregamento de longa duração **não** é provado (`[NV]`).
- Filtro de `roots` no GUI: removido do escopo deste script (o caminho fora dos roots não é exibido na janela); a garantia continua coberta pelo teste unitário `test_outside_root_or_unknown_badge_rejected`.

### Condição 2a do `decide.md`

- **Coberto agora `[EV]`**: expiração e troca de emblema após reinício do gerenciador real (Nemo/Xvfb), degradação sem a extensão (sem emblema, sem crash na captura), ausência de traceback/segfault nos logs.
- **Ainda `[NV]`**: repaint ao vivo sem reload (o teste de processo único não observou troca), Nautilus e Caja reais, sessão Wayland do operador, loader `nemo-python`/`nautilus-python` realmente ausente do sistema (o sandbox só omite a nossa extensão).
