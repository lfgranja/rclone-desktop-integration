# Evidence — overlay-setup-polish (ciclo 061)

- **Data**: 2026-12-07
- **Âncora**: branch `feature/061-overlay-setup-polish` @ `origin/dev` (`403cc5f`)
- **Capturas**: e2e determinístico de DOM (a captura do estado instalado já existe em `overlay-setup-ui`).

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | `npm run check` | `svelte-check found 0 errors and 0 warnings` | PASS |
| 2 | `npx vitest run src/lib/stores/tests/overlay_setup.spec.ts` | suíte do store verde | PASS |
| 3 | `npx playwright test tests/e2e/overlay_setup.spec.ts` | `3 passed (12.8s)` — instalar/remover com paridade de mock, Pular/reabrir + estado vazio, falha como alerta | PASS |
| 4 | CI remota `verify.sh` + ACR | observadas no PR | ver PR |

## Notas

- O mock de setup agora atualiza o mock de suporte via hooks; o e2e deixou de inverter a capacidade à mão.
- Sem persistência de “dispensado”: “Pular” vale a sessão e a lista reabre pelo botão ou no próximo launch (assess: memória exigiria ADR).

## Correções da ACR rodada 1

Sete lows corrigidos em commit subsequente: interface morta removida do e2e; asserção de estado após remover; estado vazio e “Pular” condicionados a `available` (não a `badge`); texto “instalada” em vez de “ativa”; “Pular” desabilitado durante ação; mock de suporte preserva as demais flags; `aria-expanded`/`aria-controls` no botão de reabrir. Reexecução: `svelte-check` 0/0; Vitest do store ok; Playwright `overlay_setup.spec.ts` 3/3 (34,5 s).
