# Concept: ferramentas de arquivo

- **Slug**: file-tools
- **Created**: 2026-12-20
- **Recommended option**: 1

## Options

### Option 1 — Painel mínimo read-only (recomendada)
`size` + `hashsumfile` (depois `hashsum`/`check`) num "Ferramentas" do aside, 1 caminho, relatório inline com rótulos honestos.
- Prós: menor superfície, sem risco destrutivo, prova o pipeline async/relatório. Contras: ainda não cobre check entre dois lados.

### Option 2 — Job-cêntrico no TransfersPanel
Cada execução vira card de job expansível; reusa `job/stop`.
- Prós: reuso do tracking. Contras: exige lista própria de jobs de ferramenta (check não aparece em `core/stats.transferring`).

### Option 3 — Diálogo não-modal por ferramenta (padrão copy-picker)
- Prós: foco por ferramenta. Contras: relatório precisa de store de sessão.

### Option 4 — Workspace "Ferramentas" com abas
- Prós: melhores tabelas grandes. Contras: pior descoberta.

## Recommendation

**1 agora** (size → hashsum → check), com `_async` obrigatório, captura do output antes dos 60 s e teto de relatório. **copyurl** só com política de URL estrita (defer) e **cleanup** fora.

## Out of Scope (for the recommended option)

copyurl, cleanup, navegador de arquivos completo, filtros arbitrários.

## Assumptions to Validate

- O fork expõe os endpoints (sonda).
- O teto de relatório é suficiente.
- `hashType` disponível por backend (fsinfo).
