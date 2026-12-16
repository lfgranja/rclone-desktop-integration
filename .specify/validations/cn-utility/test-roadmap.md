# Test Roadmap: fiação do cn() de $lib/utils (ciclo 192)

**Escopo/IDs**: `cn()` em `apps/desktop/src/lib/utils.ts` (clsx + tailwind-merge), testes em `utils.spec.ts`, decisão `@source` registrada na ADR 0007 (dívida 4 parcial: `cn()` ligado; componentes shadcn-svelte seguem não ligados com gatilho). Backlog: ROADMAP §5.3.

## Pré-condições

- Worktree `cn-192` @ `feature/192-cn-utility`, base `origin/dev` (604c410 + fechamento 191).

## Passos

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `npm install clsx tailwind-merge` em `apps/desktop` | deps pinadas no lockfile; nenhum outro pacote muda | sim |
| 2 | `utils.ts` com `cn()` + `utils.spec.ts` (falsy ignorados, objetos condicionais, conflito TW resolvido pelo último, preservação de não-conflitantes) | testes verdes | sim |
| 3 | `npm run check` + `test:unit` completo | verdes | sim |
| 4 | `npm run build` + grep no CSS gerado: utility usada só em `src/` presente sem nenhum `@source` no projeto | detecção automática v4 provada para o escopo atual (decisão `@source` registrada) | sim |
| 5 | `bash verify.sh` | PASS (incl. audit/deny do lockfile novo) | sim |
| 6 | ACR independente | sem blocker/high | via subagente |
| 7 | PR para `dev` + tríade no head exato ⇒ merge | CI verde ao vivo + roteiro + ACR | sim |

## Rollback

Reverter o merge remove o utilitário e as deps; nenhum call site existente depende de `cn()` (adoção futura é opt-in por sítio).

## Notas

- Não há hoje nenhum sítio de composição condicional de classes no frontend (busca por `class={` e joins = 0): forçar um uso seria cerimônia sem ganho. O primeiro sítio condicional real adota `cn()`; o gatilho fica registrado na ADR 0007.
- Superfície de usuário: **nenhuma mudança visual** — sem capturas antes/depois (o build do passo 4 é a prova de detecção, não screenshot).
