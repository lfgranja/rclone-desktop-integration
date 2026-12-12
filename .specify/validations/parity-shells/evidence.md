# Evidence — parity-shells (ciclo 128, T001-spike/T008/T009)

Base: `origin/dev@3cbc3db` (+ reconciliação `b96259f` incorporada antes do PR).
Execução local na worktree da branch em 2026-12-12T21:33–21:48Z (antes do push;
CI reobservado ao vivo no head exato do PR).

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `cargo fmt --all` + `cargo clippy --workspace --all-targets --locked -- -D warnings` | "No issues found" | PASS | terminal (sem UI) |
| 2 | `cargo nextest run -p rclone-domain -p rclone-infra --locked` | **242 passed, 3 skipped** (incl. gating multi/raiz/pasta da rodada 2) | PASS | terminal |
| 3 | suíte Python do Nautilus | `Ran 32 tests in 0.421s OK (skipped=1)` — pin do `verify.sh` atualizado 30→32 na mesma fatia | PASS | terminal |
| 4 | Lab Nautilus (container): `nautilus_menu_validate.sh` | `PASS nautilus_menu_validate menu-shown-with-broker absent-without` (2026-12-12T21:40:07Z) | PASS | container headless, screenshots em `/tmp/opencode/nautilus-menu-lab/` (fora do git) |
| 5 | Lab Dolphin (container Fedora): `dolphin_menu_validate.sh` | `PASS dolphin_menu_validate menu-shown-with-broker absent-without` (2026-12-12T21:46:00Z) — inclui build CMake do plugin C++ alterado | PASS | container headless, screenshots em `/tmp/opencode/dolphin-menu-lab/` (fora do git) |
| 6 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS (`spec_dirs=6`), exit 0 | PASS | terminal |
| 7 | tasks do spec 006 | T001/T008/T009 `[x]`; T007/T010+ inalteradas | PASS | terminal |
| 8 | ACR independente | registrada no corpo do PR (par autor→revisor no ledger) | pendente no commit inicial | n/a |

Spike T001: ver `spike-t001.md` nesta pasta (picker no app suficiente;
chooser nativo por shell não adotado sem prova de ganho dentro do orçamento).

Drenagem prévia neste ciclo: reconciliação #489 (`main → dev`) mergeada como
`b96259f` em 2026-12-12T21:46:57Z — diff 3-dot vazio, merge-tree ≡ árvore de
`dev`, CI GREEN nos dois runs do head exato (49029016303/49029081143), ACR
`correct-with-findings` só procedimentais (evidência comentada no PR #489).

Superfície de usuário: item novo exercitado só nos labs containerizados
(venue declarada acima); sessão Wayland real segue `[NV]`. CI remoto no head
exato: `[NV]` até observação ao vivo pós-push.
