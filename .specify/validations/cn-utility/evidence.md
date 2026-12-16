# Evidence: fiação do cn() de $lib/utils (ciclo 192)

**Head**: `feature/192-cn-utility` @ 6abd7ac (código) · **Roteiro**: `test-roadmap.md` · **Data**: 2026-12-15

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `npm install clsx tailwind-merge` (em `apps/desktop`) | `clsx ^2.1.1`, `tailwind-merge ^3.7.3` no `package.json` + lockfile atualizado; nenhum outro pacote alterado | PASS | — |
| 2 | `utils.ts` (`cn` = `twMerge(clsx(...))`) + `utils.spec.ts` (6 testes: join simples, falsy ignorados, objetos condicionais, conflitos resolvidos pelo último, não-conflitantes/arbitrários preservados, dedupe) | 6/6 verdes | PASS | — |
| 3 | `npm run check` + `test:unit` completo | svelte-check 0/0; suíte completa verde na rodada do verify | PASS | — |
| 4 | Decisão `@source`: `grep -rn "@source" src/` = nenhum; `npm run build` + grep no CSS gerado | build exit 0; `.text-center` (ocorrência única em `src/`: string de teste em `utils.spec.ts`) presente no CSS emitido, além de `.min-w-0` — a detecção automática do Tailwind v4 gera utilities de qualquer arquivo sob `src/**` (inclusive specs) sem nenhum `@source` no projeto | PASS | log da sessão |
| 5 | `bash verify.sh` | **VERIFY_EXIT=0**: fmt/clippy/nextest/deny/audit (lockfile novo limpo)/Python 34/docs_gates/npm ci/svelte-check/vitest/playwright 58/secrets 1073 PASS | PASS | log da sessão |
| 6 | ACR independente (2 rounds, mesmo revisor de contexto limpo) | r1 PASS com 2 advisory documentais (probe `@source`; mapa do décimo painel) → corrigidos; r2 **PASS 0/0** com build fresco e grep do CSS gerado | PASS | comentários de review no PR #604 |
| 7 | PR + tríade | PR #604 mergeado como `4717dff` (recheck no head exato `eb30732`); CI heavy verde run 49649210560 | PASS | PR #604 |

## Notas

- **Nenhuma mudança visual**: nenhum call site existente usa `cn()` ainda (busca por composição condicional de classes = 0 no frontend atual — classes são estáticas por disciplina). Por isso não há capturas antes/depois: não há superfície alterada para fotografar. O primeiro sítio condicional real adota `cn()` (gatilho registrado na ADR 0007).
- Componentes shadcn-svelte: decisão registrada de **não ligar** neste ciclo (sem superfície que precise de componente copiado hoje; o design system vigente é `ds-*`). Gatilho: primeira necessidade concreta em `lib/components/ui/`.
- Janela Tauri real segue `[NV]` (registro do repo) — irrelevante aqui: nenhum código de UI muda de comportamento.
