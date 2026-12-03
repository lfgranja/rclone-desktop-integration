# Test Roadmap — cycle-028-final-state

- **Slug**: `cycle-028-final-state`
- **Data**: 2026-12-02
- **Alvo**: correção documental e de acessibilidade pós-promoção do design system.

## Passos

1. `npm run check` em `apps/desktop`.
2. `npm run test:unit` em `apps/desktop`.
3. `npx playwright test tests/e2e/design_system.spec.ts` com o skip link novo.
4. `npx playwright test` completo em porta isolada.
5. Gates SDD: `check_sdd_completeness.py`, `check_work_order_dag.py`, `check_task_id_uniqueness.py`, `check_converge_append_only.py`, `check_secrets_hygiene.py`.
6. Confirmação documental: `STATE`, `ROADMAP`, `validate`, `release` e `converge` sem âncoras antigas (`fd649d6`, `a5e4cd8`, `5a21627`) e sem `design system 100%`.

## Critério de aceite

- Check 0 erros/0 warnings; Vitest 21/21; Playwright 12/12.
- Skip link focável e leva ao `#guide-main`.
- Tema claro persiste após reload sem depender do `onMount`.
- Gates SDD/secrets PASS.
