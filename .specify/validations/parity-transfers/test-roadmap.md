# Test roadmap — parity-transfers (ciclo 142, fatia T010 painel)

Escopo: store de transferências (single-flight, limpeza em falha, polling só
visível, stop→refresh, cotas por remote nomeado), seção de
transferências/cota no painel (`TransfersPanel`), mock `?mock=1` com handle
`window.__transfersPanel`, e o resíduo da ACR do ciclo 127 (troca de pendente
do picker sem `null` intermediário limpa o formulário). Sem labs de shell
nesta fatia (T012). Superfície de usuário: painel novo exercitável via mock
no navegador (headless via vitest/e2e da CI), nunca capturas de mock como
evidência de produto — por isso nenhum PNG é commitado.

Pré-condições: worktree própria a partir de `origin/dev`; `node_modules` via
`npm ci` na worktree.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `npm --prefix apps/desktop run check` | svelte-check 0 erros / 0 warnings | sim |
| 2 | `npm --prefix apps/desktop run test:unit` (completa) | todas as suítes verdes, incl. `transfers_store.spec.ts` (6) e `parity.spec.ts` (7) | sim |
| 3 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS, exit 0 | sim |
| 4 | Gating do store por teste: single-flight, polling silencioso, limpeza em falha, cotas por nome sem reload em conjunto igual, stop delega+refresh | PASS por asserção | sim |
| 5 | Poll do picker: erro transitório preserva o picker; expiração e troca de pendente limpam destino/checkbox/erro | PASS por leitura + suíte completa verde | sim |
| 6 | Tasks do spec 006 | T010 `[x]`; T011/T012 seguem `[ ]` | sim |
| 7 | ACR independente (§6, contexto limpo) | veredito registrado no PR | sim |

Rollback: reverter o merge do PR (painel e store somem; comandos T007 ficam dormentes como antes).
