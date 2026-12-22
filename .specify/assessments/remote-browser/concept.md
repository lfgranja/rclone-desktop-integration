# Concept: remote-browser

- **Slug**: remote-browser
- **Created**: 2026-12-21
- **Recommended option**: A

## Options

### Option A - Navegador de um remote com operações confirmadas (recomendada)
Painel por remote: caminho atual, listagem, e ações criar pasta / mover / apagar (confirmação em dois passos) / copiar para um destino (dispara `sync/copy` async e o job aparece no painel de transferências). Cada ação consulta `operations/fsinfo` antes de aparecer.
- Prós: usa só RC, respeita a anti-meta (rclone executa), cobre o básico do terminal, aproveita o mapa do 019 e o painel de transferências.
- Contras: UI nova razoável; delete/move exigem confirmação bem desenhada.

### Option B - Só navegação e leitura
Listar e inspecionar, sem operações.
- Prós: menor risco. Contras: não resolve a dor (o terminal continua necessário para agir).

### Option C - Sync bidirecional próprio
- Prós: nada novo a favor. Contras: viola a anti-meta do projeto; rejeitada.

## Recommendation

**A**, com escopo controlado: uma tela de navegador para o remote selecionado, operações com confirmação e gate de fsinfo, cópia assíncrona acompanhada pelo painel existente.

## Out of Scope (for the recommended option)

Motor de sync/conflitos, edição de arquivos, upload/download interativo, operações em massa sem confirmação.

## Assumptions to Validate

- O job de `sync/copy` async aparece em `core/stats` com grupo `job/N` (o painel de transferências já lê isso).
- `operations/fsinfo` cobre as features necessárias (Move, Copy, CanHaveEmptyDirectories...).
