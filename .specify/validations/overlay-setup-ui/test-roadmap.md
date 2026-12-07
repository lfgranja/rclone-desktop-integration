# Test Roadmap — overlay-setup-ui (ciclo 059)

- **Slug**: overlay-setup-ui
- **Tipo**: IMPLEMENTAÇÃO (T026/FR-007; segunda metade do assess `overlay-setup-ux`)
- **Âncora**: branch `feature/059-overlay-setup-ui` @ `origin/dev` (`e5b3a3d`)
- **Superfície**: UI real (painel Svelte em modo mock via Playwright) + API Tauri existente.

## Passos

1. **Store (Vitest)** — instalar reporta a contagem e pede re-leitura do suporte (`onChanged`); remover reporta a contagem; falha vira `error` sem notificar; segunda ação durante uma em voo é ignorada.
2. **e2e (Playwright, mock)** — estado inicial “Não ativada” → “Ativar” mostra a mensagem de 7 arquivos; suporte mockado vira ativo → estado “Ativa” (captura `overlay-setup-installed.png`); “Desativar” mostra 7 removidos. Falha da ponte aparece com `role="alert"`.
3. **svelte-check** 0 erros/0 warnings.
4. **CI remota** + ACR antes do merge.

## Rollback

Reverter o PR remove a seção; nenhum estado persistido é afetado.

## Automatizável?

Sim; captura via screenshot do e2e (artefato local, não binário no git).
