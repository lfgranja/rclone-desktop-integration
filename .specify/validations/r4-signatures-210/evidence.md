# Evidence — registro das assinaturas R4 do SWE (ciclo 210)

**Decisão do SWE**: 2026-12-17, entrevista de clarify (item D8), opção A: R4 emitido para
002/004/005/006/007 e formalização da 010, com ressalvas nomeadas; a 001 permanece no R4-1.
**Head dos registros em `validate.md`**: `7ef2886`; a mídia e este arquivo vêm no commit seguinte.
**Ambiente**: worktree `.specify/queue/worktrees/r4-210` (branch `docs/210-r4-signatures`), git CLI +
CI GitHub. Sem superfície de UI de produto.

| ID | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| S1 | `grep -l 'Aprovação R4 (SWE) — 2026-12-17' .specify/validations/*/validate.md` | 6 arquivos: design-system, nautilus-emblem-rendering, drive-parity-rclone, max-parity-experience-rclone, platform-installers, zero-terminal-setup | PASS |
| S2 | `grep -c 'Aprovação R4 (SWE)' .specify/validations/rclone-desktop-integration/validate.md` | `0` (001 intocada; R4-1 preservado) | PASS |
| S3 | Leitura dos blocos anexados | Nenhum `[NV]` é declarado resolvido; cada bloco nomeia as ressalvas espelhando o texto do próprio arquivo e diz que nada além do R4 é inferido (a nota do Dolphin cita evidência já registrada no `AGENTS.md`) | PASS |
| S4 | `sh scripts/ci/docs_gates.sh` | sdd-completeness PASS (10 specs, 0 gaps); work-order-dag PASS; task-id-uniqueness PASS; converge-append-only PASS | PASS |
| S5 | CI remoto no head final | docs-only path — verificado no PR antes do merge | no PR |
| S6 | `node docs/media/render.mjs docs/media/r4-signatures <node_modules>` | `rendered 01-r4-matrix.png (1400x900)` | PASS |

**Mídia**: `docs/media/r4-signatures/01-r4-matrix.html` (fonte editável) + `01-r4-matrix.png`
(render determinístico 1400x900, identidade MDMV: logo branco oficial, cores `#0077B6`/`#38BDF8`/`#F77F00`).
**Rollback**: reverter o merge; os `validate.md` voltam ao estado anterior (nenhum código muda).
