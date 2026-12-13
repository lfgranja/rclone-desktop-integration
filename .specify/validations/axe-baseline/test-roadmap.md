# Roteiro — auditoria axe (baseline pré-R4)

**Escopo:** decisão da entrevista SWE de 2026-12-13 (Item 1 — R4 evidence-first; Item 2 — Tailwind só depois deste baseline). Superfícies: painel principal em mock (`/?mock=1`) e rota `/design-system`, via Playwright headless (venue padrão do repo).
**Ferramenta:** `@axe-core/playwright` (pacote oficial Deque, devDependency) sobre `@playwright/test` 1.65.1 já pinado.
**Critério:** zero violações axe de qualquer impacto nas duas superfícies.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `npm run test:e2e -- tests/e2e/accessibility.spec.ts` (probe) | Lista de violações por regra/impacto/nó | Sim |
| 2 | Corrigir `label-content-name-mismatch` (nome acessível ≠ texto visível, WCAG 2.5.3) nos nós apontados | Rótulos contêm o verbo visível | Sim (manual, dirigido pela saída) |
| 3 | Reexecutar a spec | 2 passed, zero violações | Sim |
| 4 | `bash verify.sh` raiz (gate completo) | PASS | Sim |

**Rollback:** reverter o PR (remove devDep/spec e restaura os `aria-label` anteriores); nenhum dado de usuário é afetado.
