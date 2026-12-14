# Evidence: readme-rewrite (008)

**Head**: worktree `feature/179-readme-rewrite` (base `origin/dev`, 2026-12-14) · **Roteiro**: `test-roadmap.md` (8 passos) · `N/A — sem superfície de usuário do produto` (artefato é prosa; sem captura).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `grep -nE 'python gui/main\.py\|gui/main\|--rc-no-auth\|\[WIP\]\|perfect\|Selective Sync\|offload' README.md` | 1 ocorrência: L38 `--rc-no-auth` em contexto de proibição ("is **not** a supported way"); `python gui/main`, `[WIP]`, `perfect`, `Selective Sync`, `offload` = 0 | PASS |
| 1b | `grep -ni sync README.md` | L17 apenas negações ("does **not sync folders automatically**… not a sync engine") | PASS |
| 2 | resolver links relativos `](…)` (script) | 2 relativos (`CONTRIBUTING.md`, `LICENSE`), 0 quebrados; âncoras internas `#development`, `#help-and-contributing` batem com os headings | PASS |
| 3 | grep das envs obrigatórias/opcionais | `RCLONE_CREDENTIAL_ROOT` (obrigatória, com erro sem ela), `RCLONE_RC_ENDPOINT`, `RCLONE_DESKTOP_MOUNT_ROOT`, `RCLONE_RC_CONTRACT`, `XDG_RUNTIME_DIR` — todas presentes | PASS |
| 4 | checklist D1–D11 (research) vs texto | D1 identidade ✓, D2 famílias ✓, D3 sem "real-time" ✓, D4 sem offload ✓, D5 sem selective-sync ✓, D6 instaladores ✓, D7 sem `gui/main.py` ✓, D8 RC autenticado ✓, D9 `CONTRIBUTING.md` ✓, D10 AGPL-3.0 ✓, D11 omissões (env/assets/gates) ✓ | PASS |
| 5 | grep `android\|macos\|windows\|dolphin\|cloud` | ocorrências apenas em limitações/qualificações (L65–67) ou escopo de pacote (L58); nenhuma como capacidade verificada | PASS |
| 6 | scan anti-segredo (`sk-`/`ghp_`/`token=`/`password=`/valor em `RC_PASS=`) | clean (só placeholders `$RC_USER`/`$RC_PASS` e o formato `username:password` sem valor) | PASS |
| 7 | `bash scripts/ci/docs_gates.sh` | pré-T003: FAIL único `008-readme-rewrite: release` (esperado); pós-T003: PASS (reexecutado no fechamento) | PASS (após T003) |
| 8 | `wc -c -l README.md` | 98 linhas, 7.809 bytes (≪ 500 KiB de truncamento do GitHub) | PASS |

**Não executado**: `verify.sh` completo localmente — mudança docs-only; o gate autoritativo roda no CI do PR (heavy/light paths do ALVO). Fresh-reader walk (assumption do concept) fica como verificação manual do operador/revisor, registrada como `[NV]` residual no validate.
