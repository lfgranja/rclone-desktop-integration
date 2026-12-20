# Converge: 013 vfs-health

Registro append-only do que a implementação convergiu além do plano original.

- 2026-12-20: o plano previa um serviço puro de classificação; a implementação convergiu para duas peças no domínio: `VfsHealth::classify` (matriz de honestidade no modelo, variantes carregando ou não números por construção) e `plan_mounts`/`assemble` (junção fs→mount e montagem a partir de mapas já buscados). Motivo: manter o domínio IO-free e testável sem mockar a porta.
- 2026-12-20: a evidência ao vivo reusa o harness `real_rcd_integration` (RCLONE_BIN) em vez de um script novo; o ramo com cache em disco não é montável pela porta atual (`vfsOpt` não exposto), então ele fica coberto por fixtures HTTP e pela sonda do fork, e o teste ao vivo cobre `vfs/list`, `vfs/stats` (off honesto) e `core/du` no fork pinado.
