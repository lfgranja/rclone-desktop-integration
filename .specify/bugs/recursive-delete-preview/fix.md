# Bug Fix: recursive-delete-preview

- **Data**: 2026-12-23
- **Branch**: `fix/recursive-delete-preview` (base `dev` = `0620fc7`)

## O que mudou

- `apps/desktop/src/lib/stores/remotes.svelte.ts`
  - `deleteEntry` mede o alvo (`measurePath`, existente) no primeiro clique,
    mantém `browserBusy` durante a medição e só arma se a medição concluir.
    Falha de medição → `browserError` e **sem** armamento (fail closed).
  - Novo `armedMeasure` exposto; o getter devolve `null` quando nada está
    armado, para nunca exibir uma medição obsoleta.
- `apps/desktop/src/lib/components/RemoteManager.svelte`
  - Linha de preview na confirmação: `N itens · X` (+ `sem tamanho` quando o
    backend não reporta tamanho), com `formatBytes` local.
- `apps/desktop/src/lib/stores/tests/remotes_store.spec.ts`
  - O teste de dois cliques agora assere a medição armada e o preview limpo
    após a execução.
  - Novo teste: medição que falha não arma nem apaga.

## Comandos e saídas

```text
npm --prefix apps/desktop run check
  → svelte-check found 0 errors and 0 warnings

npm --prefix apps/desktop run test:unit -- src/lib/stores/tests/remotes_store.spec.ts src/lib/components/tests/remote_manager.spec.ts
  → Test Files 2 passed (2) · Tests 64 passed (64)

npm --prefix apps/desktop run test:e2e -- tests/e2e/remotes.spec.ts
  → 19 passed, 1 failed (timeout de hidratação no teste de OAuth, não tocado)
    rerun do teste isolado: 1 passed
```
