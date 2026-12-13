# Test roadmap — parity-tests (ciclo 143, fatia T011 testes/higiene)

Escopo (SC-002..SC-006 da spec 006, issue #477): contador zero-RC na
montagem do menu do broker; `about` sem herança entre remotes; componente
`TransfersPanel` (fixture, **Parar**, concluídos, cota/indisponível, erro
limpa, zero pausa/expiração na superfície); polling sem alternar
`refreshing` (asserção que o ciclo 142 não tinha); higiene textual dos
payloads shell (zero literal de credencial/endpoint e zero rótulo de
pausa/retomada) com pin da suíte Python 32→34. Sem mudança de comportamento
de produção: só testes, pin e duas correções de texto factual (contagem no
`AGENTS.md`, frase do evidence do ciclo 142). Labs de manager são T012.

Pré-condições: worktree própria a partir de `origin/dev@3a1c5f5`.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo nextest run -p rclone-infra --locked broker` (filtro menu) | novo teste `menu_items_never_calls_rc` PASS: zero conexões aceitas no listener após `menu_items_sync` com cache primado | sim |
| 2 | `cargo nextest run -p rclone-infra --locked --test http_parity_actions` | novo `about_feature_does_not_leak_across_remotes` PASS: remote sem feature ⇒ `None` e nenhum POST about para ele, mesmo após sucesso anterior a outro remote | sim |
| 3 | `npm --prefix apps/desktop run test:unit -- transfers` | `transfers_panel.spec.ts` (superfície) + `transfers_store.spec.ts` com asserção de polling silencioso PASS | sim |
| 4 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py'` | **Ran 34 tests** OK (2 novos de higiene sobre py+cpp) | sim |
| 5 | `bash verify.sh` local (exceto estágios já cobertos?) — gate completo do repo | exit 0; pin `Ran 34 tests` confere | sim |
| 6 | Tasks do spec 006 | T011 `[x]`; T012 segue `[ ]` | sim |
| 7 | ACR independente (§6, contexto limpo) | veredito registrado no PR | sim |

Rollback: reverter o merge do PR (só testes/pin somem; nenhum comportamento muda).
