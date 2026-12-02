# Evidence — design-system (VFS Observatory)

- **Slug**: `design-system`
- **Data**: 2026-12-01/02
- **Branch**: `feature/028-design-system`
- **Base**: `origin/dev @ 5a21627`
- **Veredito local**: PASS nos componentes executados; gate agregado e R4 pendentes no CI

| Passo | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `npm --prefix apps/desktop run check` | 231 arquivos, 0 erros, 0 warnings | PASS |
| 2 | `npm --prefix apps/desktop run test:unit` | 8 arquivos, 21/21 testes (inclui estados, painel e guia) | PASS |
| 3 | `npm --prefix apps/desktop run test:e2e` | 11/11 testes em porta isolada 4183 (filtros, tema + reload, guia, stale e overflow 320 px) | PASS |
| 4 | `bash verify.sh` | pendente de execução no CI; componentes locais acima | `[NV]` até CI |
| 5 | Captura desktop escuro | `docs/design-system/observatory-dark.webp` (1440 px) | PASS `[EV]` |
| 6 | Captura desktop claro | `docs/design-system/observatory-light.webp` (1440 px) | PASS `[EV]` |
| 7 | Captura mobile | `docs/design-system/observatory-mobile.webp` (390 px) | PASS `[EV]` |
| 8 | Captura do guia vivo | `docs/design-system/living-guide.webp` (`/design-system`) | PASS `[EV]` |
| 9 | Inspeção visual | sem overflow horizontal no mobile (`scrollWidth = innerWidth`), skip link oculto fora de foco, dois temas legíveis | PASS `[EV]` |
| 10 | Teclado/contraste/reduced-motion | muted dark `#7F8EA3` (5.3–6.1) e light `#52627A` (5.6–6.3); badges usam `color-mix(tone 70%, text)`; foco visível e alvos implementados; auditoria axe/leitor de tela completa ainda `[NV]` | PARCIAL `[EV]` para pares calculados |

## Notas

- As capturas foram feitas com o Chromium headless via browser tool, viewport 1440×1000 e 390×844, usando o mock determinístico `?mock=1`; não são prova de RC real.
- A janela Tauri real não foi recapturada neste ciclo; a superfície Svelte é a mesma carregada pelo webview.
- Nenhum segredo, token ou path de credencial aparece nas capturas.
