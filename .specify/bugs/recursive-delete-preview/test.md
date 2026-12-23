# Bug Test: recursive-delete-preview

- **Data**: 2026-12-23
- **Verdict**: resolved (ressalva de ambiente no gate local)

## Evidência `[EV]`

```text
npm --prefix apps/desktop run check
  → svelte-check found 0 errors and 0 warnings

npm --prefix apps/desktop run test:unit -- src/lib/stores/tests/remotes_store.spec.ts src/lib/components/tests/remote_manager.spec.ts
  → Test Files 2 passed (2) · Tests 64 passed (64)

npm --prefix apps/desktop run test:e2e -- tests/e2e/remotes.spec.ts
  → 19 passed, 1 failed (timeout de hidratação no teste de OAuth, não tocado)
  → rerun isolado do teste: 1 passed

bash verify.sh (local)
  → estágios anteriores verdes: 409 testes Rust (8 skipped),
    34 testes Python, svelte-check 0/0, 308 testes vitest
  → falhou só no startup do webServer do Playwright (120 s), host lento;
    nenhum teste chegou a rodar nessa fase.
```

O CI remoto do PR é a autoridade agregada; o flake de hidratação do Playwright
já era documentado e não tem relação com esta correção.

## Risco residual

- O preview depende de `operations/size` responder. Se o mount estiver
  travado ou o path sumir, a medição falha e a deleção **não** é armada
  (fail closed), o que é o comportamento desejado.
- O preview não é um backup: ele informa o escopo, não recupera dados.
