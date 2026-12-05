# Roteiro de testes — linha de remote em painel estreito (ciclo 039)

Âncora: `origin/dev` @ `255d7d7` · FR-011 (`RemotesPanel` lista remotes com estado) ·
superfície: UI web real (Svelte 5 + mock `?mock=1`), sem backend.

## Escopo

O item de remote (`.remotes__item`) empacota cinco filhos num único contêiner
`display:flex; flex-wrap:wrap`. Em larguras de painel estreitas o nome do remote
(`flex:1`, `overflow:hidden`) colapsava para ~1 px — na captura de 320 px, `alpha`
renderizava como um traço de 1,3 px — e os botões quebravam em linhas arbitrárias
(`Editar` em uma linha, `X` sozinho em outra).

O ciclo fixa:

1. `min-width: 6ch` + base `flex: 1 1 4ch` no nome: o nome nunca colapsa abaixo de
   ~6 caracteres e passa a truncar com reticências de forma legível.
2. Um contêiner `.remotes__actions` agrupando `Editar` + `Remover`, com
   `margin-left:auto`, de modo que os dois botões quebram juntos e alinhados à direita.
3. `.remotes__item > .ds-badge { flex: none }` para o badge não encolher.

## Pré-condições

- `apps/desktop` com `npm ci` executado.
- Nenhum backend necessário: `?mock=1` injeta `window.__remotesPanel`.

## Passos

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `npm --prefix apps/desktop run check` | 0 erros, 0 avisos | sim |
| 2 | `npm --prefix apps/desktop run test:unit` | 74 testes verdes (13 arquivos) | sim |
| 3 | `npm --prefix apps/desktop run test:e2e -- remotes.spec.ts` | 10 testes verdes, incluindo o novo teste de 320 px | sim |
| 4 | Abrir `/?mock=1` em viewport 320×900, remotes `alpha` (Connected) e `s3` (Disconnected) | Nome `alpha` legível (≥ 40 px de caixa); badge na mesma linha do nome; `Editar` e `X` juntos, alinhados à direita, na linha seguinte | sim |
| 5 | Repetir o passo 4 em 768×900 e 1440×900 | Mesma estrutura; sem overflow horizontal | sim |
| 6 | Regressão: viewport 1440, lista vazia e formulário de criação | Formulário e estado vazio inalterados | sim |

## Capturas

- Antes: `docs/screenshots/remotes-039-before-{320,768,1440}.png`
- Depois: `docs/screenshots/remotes-039-after-{320,768,1440}.png`

## Rollback

Reverter o commit. A mudança é restrita a
`apps/desktop/src/lib/components/RemoteManager.svelte` e ao teste e2e; nenhum
contrato de IPC, store ou backend foi tocado.
