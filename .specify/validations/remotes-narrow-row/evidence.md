# Evidência — linha de remote em painel estreito (ciclo 039)

Data: 2026-12-04 (America/Sao_Paulo)
Worktree: `.specify/queue/worktrees/ui-narrow` · branch `feature/039-remotes-row-layout`
Base: `origin/dev` @ `255d7d7` · Node 22 (`CI uses 22`) · Playwright 1.65.1 · Vite 6.4.6

## RED — defeito reproduzido antes da correção

O teste novo falha contra o componente original; a caixa do nome mede 1,29 px.

```
$ git checkout -- apps/desktop/src/lib/components/RemoteManager.svelte
$ npm --prefix apps/desktop run test:e2e -- --grep "narrow width"
  Error: expect(received).toBeGreaterThanOrEqual(expected)
  Expected: >= 40
  Received:    1.296875
  1 failed
    tests/e2e/remotes.spec.ts:233:3 › remotes panel (mock client) › keeps the remote name
    readable and the actions grouped at a narrow width
```

Captura do defeito: `docs/screenshots/remotes-039-before-320.png` (nome `alpha`
renderizado como um traço; `Editar` e `X` em linhas separadas).

## GREEN — após a correção

| # | Comando / ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `npm --prefix apps/desktop run check` | `COMPLETED 246 FILES 0 ERRORS 0 WARNINGS` | PASS | — |
| 2 | `npm --prefix apps/desktop run test:unit` | `Test Files 13 passed (13)` / `Tests 74 passed (74)` | PASS | — |
| 3 | `npm --prefix apps/desktop run test:e2e -- remotes.spec.ts` | `Running 10 tests using 1 worker` / `10 passed (19.0s)` | PASS | — |
| 4 | `/?mock=1` em 320×900, `alpha` + `s3` | Nome `alpha` legível; badge na linha do nome; botões juntos à direita | PASS | `docs/screenshots/remotes-039-after-320.png` |
| 5 | `/?mock=1` em 768×900 e 1440×900 | Mesma estrutura, sem overflow | PASS | `...-after-768.png`, `...-after-1440.png` |
| 6 | Lista vazia e formulário de criação em 1440 | Formulário e estado vazio inalterados | PASS | `remotes-039-after-1440.png` |

Capturas "antes" e "depois" no mesmo estado de dados (dois remotes, um Connected,
um Disconnected), mesmas larguras (320/768/1440), coleta determinística via
Playwright + `?mock=1`.

## O que a correção faz

`apps/desktop/src/lib/components/RemoteManager.svelte`:

- Envolve `Editar` + `Remover` em `.remotes__actions` (`display:flex; margin-left:auto;
  gap: var(--ds-space-1)`), garantindo que quebrem juntos e alinhados à direita.
- `.remotes__name`: `min-width: 6ch; flex: 1 1 4ch` — nunca colapsa abaixo de ~6ch;
  com base pequena, o nome só cede espaço quando realmente não há largura.
- `.remotes__item > .ds-badge { flex: none }` — o badge não encolhe.

Nenhuma mudança de store, IPC ou backend.

## Limitações / [NV]

- Não houve execução em WebView do Tauri neste ciclo; o layout foi verificado em
  Chromium/Playwright, que é a mesma engine usada pelo e2e do projeto. O
  comportamento em WebKitGTK (empacotado) permanece **[NV]**.
- ACR bloqueada por quota do provedor de agentes (ver relatório do ciclo).
