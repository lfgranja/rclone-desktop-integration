# Evidence — docs-atualizacao-178 (ciclo 178)

Base: `origin/dev` = `5e51472` (merge do PR #562, encerramento do ciclo 177).
Branch: `feature/178-docs-atualizacao`. Execução local na worktree própria,
2026-12-14 (horário UTC da sessão). Roteiro: `test-roadmap.md` ao lado.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `git apply --3way` do patch (base `797b4d9`) sobre `5e51472`; revisão do conflito ROADMAP §1 | AGENTS/OBJETIVO aplicados limpos; 1 conflito no parágrafo de atualizações — resolvido preservando segmentos 167–175 comuns + segmento 176 (este PR) + segmento 177 do #561 (AE=0, `tailwind-transfers/evidence.md`) + destino dos PRs #561/#562; `grep '^<<<<<<<'` sem hits | PASS |
| 2 | `sh scripts/ci/docs_gates.sh` | sdd-completeness PASS · work-order-dag PASS · task-id-uniqueness PASS · converge-append-only PASS | PASS |
| 3 | `bash scripts/ci/check_secrets.sh` | secrets-hygiene PASS (scanned 893, 0 findings) | PASS |
| 4 | Greps de alegações obsoletas nos 3 arquivos | nenhum hit ("none is wired", "parity umbrella, in implementation", "fusermount3", "single verified") | PASS |

Passos 5–6 (CI remoto no head exato + ACR independente) são executados sobre o
PR e registrados no corpo/comentários dele; verde local não substitui check remoto.

## ACR round 1 (independent reviewer, clean context) and fixes

Verdict: **correct-with-findings** (1 HIGH, 3 LOW, 3 advisory). All findings were
re-verified against primary sources before fixing; fixes applied in the same PR:

| # | Sev | Finding (verified) | Fix |
|---|---|---|---|
| 1 | HIGH | `AGENTS.md` said panel adoption pending, contradicting `TransfersPanel` utilities merged in #561 (cycle 177) | now: pilot on `/design-system` + `TransfersPanel` (cycle 177); other panels pending |
| 2 | LOW | `ROADMAP.md` topology row kept `main...dev = 0 42` from the 2026-12-13 read | `0 10` at the 22:53Z read (`0 12` after #562) |
| 3 | LOW | Heavy job described as staging deb/rpm: `ci.yml` builds only `--bundles deb`; rpm is built in `release.yml` (`--bundles deb,rpm`) | wording corrected |
| 4 | LOW | Fedora 44/45 install probes attributed to cycles 149/165 | 149/164 (probes ran in cycle 164, `.specify/validations/platform-installers/evidence.md`) |
| 5 | ADVISORY | Stale date labels over refreshed content | ROADMAP §1 heading and OBJETIVO §10 labels updated to 2026-12-14 |
| 6 | ADVISORY | OBJETIVO §9 block stamped a single 22:53Z while including 23:03Z facts | stamped 22:53Z–23:03Z, `origin/dev` 5e51472 with the 22:53Z value noted |
| 7 | ADVISORY | ROADMAP evidence columns cited old commands (`gh pr view 509`, `gh release view v0.0.4-alpha`) | now #557/#560 and v0.0.9-alpha |

Post-fix local re-run: `docs_gates.sh` 4/4 PASS; `check_secrets.sh` PASS (894 files, 0 findings);
no conflict markers; no stale claims by grep. Round 2 re-review runs on the new head.

## ACR round 2 (new head, clean context) and residual notes

Verdict: **correct-with-findings** (0 blocker, 0 high, 3 LOW, 2 ADVISORY) — round cap (2) reached for this
low-risk docs change. Deterministic LOWs fixed in the final commit without a further re-review round
(findings are advisory; none was a blocker):

| # | Sev | Finding (verified) | Fix |
|---|---|---|---|
| 1 | LOW | `AGENTS.md` said a rerun "builds/uploads only the missing" bundle; `release.yml` rebuilds both (`--bundles deb,rpm`) and only uploads per format | corrected |
| 2 | LOW | `gh pr view 557,560` is not a valid invocation | split into `gh pr view 557`; `gh pr view 560` |
| 3 | LOW | CHANGELOG cycle list missed `0.0.5-alpha` (cycle 157) | list now 146/157/165/169/173/176 |
| 4 | ADVISORY | Overlay-setup dismissal attributed to ADR 0008; its authority is ADR 0006 | ADR 0006 cited (0008 keeps the store-wiring exception) |
| 5 | ADVISORY | Snapshot rows carry 22:53Z values inside a 22:53–23:03Z window label | documented residual: the range label and the post-#562 note make the attribution explicit |

Residual (not fixed): advisory #5 only. No blocker or high finding remained in either round.
