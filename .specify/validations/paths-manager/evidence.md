# Evidence — paths-manager

- **Slug**: `paths-manager`
- **Data**: 2026-12-02
- **Head**: `feature/029-paths-manager`, base `ae39989` + correção #193.
- **CI**: #194 run 46871437502 PASS; #195 run 46872211326 PASS; `dev` = `8d5d618`.

| Passo | Comando / ação | Saída | Status |
|---|---|---|---|
| Check | `npm run check` | 237 arquivos, 0 erros, 0 warnings | PASS `[EV]` |
| Unit | `npm run test:unit` | 9 arquivos / 25 testes | PASS `[EV]` |
| E2E paths | `npx playwright test tests/e2e/paths.spec.ts` | 4/4 | PASS `[EV]` |
| E2E completo | `npx playwright test` | 16/16 em porta isolada | PASS `[EV]` |
| Mobile 320 | Chromium, `?mock=1` | `scrollWidth=320`, `innerWidth=320` | PASS `[EV]` |
| Contrato | `lib/paths.ts` + `StatusStore.setPaths` | dedupe/trim, URL sem reload, query com paths atuais | PASS `[EV]` |
| Vírgula | input `/vfs/a,b` | `role=alert`; nenhum chip nem `?paths=` | PASS `[EV]` |
| SSR | request `/?mock=1&paths=%2Fvfs%2Fa` | HTML contém `/vfs/a` | PASS `[EV]` |

## Limitações

- Descoberta automática de arquivos no mount não foi implementada; o operador informa os paths manualmente.
- Vírgula é rejeitada porque o contrato atual separa paths por `,`; paths com vírgula exigiriam params repetidos.
- Nenhuma escrita no rclone ou filesystem; RC real, Tauri real, R4/R7/deploy seguem `[NV]`.
- `verify.sh` completo não foi executado localmente por colisão na porta 4173; CI é o gate autoritativo.
