# Concept: limitador de banda

- **Slug**: bwlimit
- **Created**: 2026-12-20
- **Recommended option**: C

## Options

### Option A — Controle no header do TransfersPanel
Presets (off/1M/5M/10M) + custom `up:down`, consulta ao abrir e após aplicar.
- Prós: baixo esforço, perto das transferências. Contras: confunde com a cota no mesmo painel.

### Option B — Chip global na StatusBar com popover
Limite atual visível + edição em popover.
- Prós: escopo global evidente, visível fora das transferências. Contras: primeira superfície de popover/settings.

### Option C — Somente leitura primeiro (recomendada como fatia mínima)
Rodapé "Limite do daemon: off/1Mi", sem escrita; depois A/B.
- Prós: valida a sonda do fork e a comunicação de escopo sem risco de throttling acidental. Contras: não ajusta ainda.

### Option D — Seção "Rede" numa futura tela de Preferências
- Prós: casa para crescer. Contras: a tela não existe.

### Option E (rejeitada) — Controle por mount
- Contras: o rclone não tem limite por mount; induziria a erro.

## Recommendation

**C + A** (leitura primeiro, depois presets/custom no header), runtime-only; **B** se o escopo global precisar de mais evidência visual; **D** quando houver tela de settings.

## Out of Scope (for the recommended option)

Persistência, timetable, limite por mount/job.

## Assumptions to Validate

- `core/bwlimit` existe no fork (sonda).
- O usuário entende "global" com o rótulo.
