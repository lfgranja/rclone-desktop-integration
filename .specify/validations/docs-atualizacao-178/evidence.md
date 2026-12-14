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
