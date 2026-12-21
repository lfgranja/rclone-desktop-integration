# Analyze: 014 mount-options

**Modo**: read-only (só `.specify/`). **Data**: 2026-12-20.
**Escopo**: `spec.md` ↔ `plan.md` ↔ `tasks.md` ↔ código produzido.

## Cobertura requisito → tarefa

| Requisito | Tarefas | Estado |
|---|---|---|
| FR-001 (schema de `options/info` por abertura) | T003, T006, T011 | coberto |
| FR-002 (tipagem/default/ajuda) | T002, T004, T009 | coberto |
| FR-003 (validação no cliente antes do mount) | T001, T004, T012 | coberto |
| FR-004 (FieldName no aninhado; default não enviado) | T001, T004, T007, T009 | coberto |
| FR-005 (allow-other/read-only/cache) | T001, T004, T015 | coberto (allow-other com guarda de fuse.conf; read-only e limites via help/default do daemon) |
| FR-006 (nunca passthrough/daemon/debug_fuse) | T001, T004, T009 | coberto |
| FR-007 (sem persistência/read-back) | T002, T015 | coberto |
| FR-008 (schema indisponível ⇒ defaults + aviso) | T013, T014 | coberto |
| FR-009 (efeito observável no `vfs/stats`) | T019 | coberto |

## Invariantes da constituição

- II (proptest): fica a cargo das invariantes de tipo/allowlist nos testes de domínio; o proptest dedicado do 014 é o T001.
- VI (porta/adaptador): dois métodos novos na porta `RcClient`; adapter `HttpRcClient`; domínio puro.
- VII (estado no rclone): schema só em memória do diálogo; nada persistido.

## Achados

- **AMB-1 (resolvido)**: posição do diálogo → painel inline por remote no `RemoteManager` (sem rota nova).
- **AMB-2 (resolvido)**: fallback do schema → aviso + mount com defaults.
- **GAP-1 (registrado)**: o valor de opções enum vai como string do exemplo (provado ao vivo: `vfsOpt {"CacheMode":"writes"}` aplica); a UI não mostra a ajuda por opção além do `title`.
- **DUPL-1**: nenhum requisito duplicado.

## Veredito

Consistente e completo para o escopo A; limites declarados acima.
