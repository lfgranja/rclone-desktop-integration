# Bug Fix: Painel de pré-flight espremido na coluna da rail

- **Slug**: preflight-setup-layout
- **Status**: applied
- **Date**: 2026-12-18
- **Assessment**: ./assessment.md (gravado retroativamente nesta sessão; o fix o precedeu)

## Changes

- `apps/desktop/src/App.svelte`
  - `.frame--setup` → `.frame.frame--setup` (especificidade vence as regras responsivas de `.frame`; comentário no CSS explica).
  - `.workspace--setup` ganhou `margin-inline: auto` (centraliza também quando o frame vira `flex-column` em ≤820px).
- `apps/desktop/tests/e2e/first_run_setup.spec.ts`
  - Novo teste "keeps the diagnostics panel out of the rail track and centered": em 1160 e 800px, `workspace--setup` com largura > 600 e margens simétricas (≤ 2px).

## Deviations from Assessment

O assessment foi registrado depois do fix, por backfill do fluxo de bug (`.specify/bugs/` não existia). Nenhuma divergência de conteúdo: a remediação proposta é exatamente a aplicada.

## Tests added or updated

- e2e: 1 teste novo no arquivo (4 no total). Sem teste unitário novo — o defeito é de cascata CSS, invisível a teste de componente.

## Verification

- `npm --prefix apps/desktop run test:e2e -- tests/e2e/first_run_setup.spec.ts` → 4 passed.
- `npm --prefix apps/desktop run check` → 0 errors, 0 warnings.
- `npm --prefix apps/desktop run test:unit` → 226 passed.
- `npm --prefix apps/desktop run test:e2e` → 65 passed (antes da inclusão do teste novo; o head de `App.svelte` era o mesmo).
