# Concept: histórico de transferências + jobs

- **Slug**: transfer-history
- **Created**: 2026-12-20
- **Recommended option**: B

## Options

### Option A — Kill (manter como está)
Ids de conclusão/falha da sessão apenas.
- Prós: zero esforço. Contras: não resolve a dor #7.

### Option B — Histórico da sessão + painel de jobs one-shot (recomendada)
Ler `core/transferred` no refresh, mesclar com o rastreio app-side, deduplicar por `(group,name,completed_at,what)`, exibir nome/tamanho/o quê/tempos, erro como "falhou", rótulo "desta sessão do rclone", reset escopado a `group`; `job/status` só sob ação do usuário.
- Prós: usa a fonte real, sem persistência, sem violar o teste de zero poll; cobre o caso comum.
- Contras: volátil por natureza (limite 100, checagens expulsam itens).

### Option C — B + exportação
B mais "exportar histórico" via clipboard/JSON salvo pelo usuário.
- Prós: dá durabilidade sem persistência silenciosa. Contras: mais superfície; pode ficar para depois.

### Option D (complementar) — Painel de jobs one-shot
`job/list` + `job/status` só quando o usuário pedir.

## Recommendation

**B + D** agora; **C** depois se houver pedido. A é kill, C é incremental.

## Out of Scope (for the recommended option)

Persistência entre reinícios, `finishedIds`, reset global, exportação.

## Assumptions to Validate

- O fork responde `core/transferred` com o payload do upstream (sonda).
- O refresh de 2 s não fica caro lendo o buffer (tamanho limitado).
- O painel comporta as colunas novas sem virar poluição.
