# Evidence — superfícies do Nautilus (ciclo 097)

- **Date**: 2026-12-11
- **Branch/worktree**: `feature/097-nautilus-surfaces` / `.specify/queue/worktrees/nautilus-surfaces`
- **Base**: `dev @ 26715fb`
- **Head**: commit que anexa este registro (gate local completo nessa árvore; CI do head no PR)
- **Notas de execução**: pacote correto do tema é `yaru-theme-icon` (não `-gtk`); a prontidão por histograma IM6 falhava com captura `.tmp1` (PostScript) e com `-crop` (`no images defined`) — substituída por contagem PIL com arquivo `.png` + estágio warmup para o Tracker a frio. A view Yaru roda em grid isolado (dconf removido antes do estágio; a persistência de view entre launches foi observada na 1ª corrida verde)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `bash scripts/ci/nautilus_overlay_validate.sh` (3 estágios) | PASS 2026-12-11T14:05:26Z (rerun com a guarda grid≠list do ACR; diff amostrado 2268/64000): grid/list/yaru = 54/62/50 px cada; sonda `THEME Yaru`; capturas inspecionadas visualmente (lista com emblemas por linha; grid Yaru com emblemas) e anexadas (`grid.png`, `list.png`, `yaru.png` + recortes) | PASS |
| 2 | `bash verify.sh` na árvore do worktree | `verify: PASS EXIT=0` (54 e2e; secrets 740/0) | PASS |
