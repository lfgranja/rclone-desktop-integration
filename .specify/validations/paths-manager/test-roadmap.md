# Test Roadmap — paths-manager

- **Slug**: `paths-manager`
- **Data**: 2026-12-02
- **Alvo**: escolha manual de paths monitorados no painel VFS Observatory.

## Passos

1. `npm run check` em `apps/desktop`.
2. `npm run test:unit`; inclui contrato de `lib/paths.ts` e `StatusStore.setPaths`.
3. `npx playwright test tests/e2e/paths.spec.ts`: adicionar, persistir após reload, remover, rejeitar duplicata, rejeitar vírgula e SSR com `?paths=`.
4. `npx playwright test` completo.
5. Viewport 320 px: `document.documentElement.scrollWidth <= innerWidth + 1`.
6. Gates SDD/secrets.

## Critério de aceite

- Path adicionado aparece como chip, altera `?paths=` e é reconsultado sem reload.
- Reload restaura os paths da URL; remover limpa chip e parâmetro.
- Duplicata e vírgula exibem `role=alert` sem chip; SSR renderiza paths do request.
- 320 px sem overflow horizontal; nenhuma escrita em rclone/FS.
