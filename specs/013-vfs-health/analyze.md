# Analyze: 013 vfs-health

**Modo**: read-only (só `.specify/`). **Data**: 2026-12-20.
**Escopo**: `spec.md` ↔ `plan.md` ↔ `tasks.md` ↔ código produzido.

## Cobertura requisito → tarefa

| Requisito | Tarefas | Estado |
|---|---|---|
| FR-001 (enumerar mounts por `vfs/list` + `mount/listmounts`) | T003, T004, T006 | coberto |
| FR-002 (`vfs/stats` por fs) | T003, T004, T007 | coberto |
| FR-003 (disco só com cache; off ⇒ sem consulta) | T004, T008 | coberto |
| FR-004 (ambíguo sem números) | T001, T004 | coberto |
| FR-005 (payload validado no cliente) | T001, T005, T014, T018 | coberto |
| FR-006 (estimativa; `outOfSpace` ≠ disco cheio) | T001, T002, T016 | coberto |
| FR-007 (read-only) | T003 (só leitura na porta), T012 | coberto |
| FR-008 (sem estado novo no app) | T004, T015 | coberto |
| FR-009 (falha por mount isolada) | T005, T012 | coberto |

## Invariantes da constituição

- II (proptest): `libs/domain/tests/vfs_health_proptest.rs` cobre ambiguidade, ausência, cache off e disco medido.
- VI (porta/adaptador): três métodos novos na porta `RcClient`; adapter `HttpRcClient`; nenhum IO no domínio (o serviço recebe mapas já buscados).
- VII (estado no rclone): nada persistido; o painel só lê.

## Achados

- **AMB-1 (resolvido por decisão)**: "onde exibir" era questão aberta → decidido: painel próprio na tela principal, após transfers.
- **AMB-2 (resolvido por decisão)**: polling → o refresh de 2 s existente, silencioso.
- **GAP-1 (registrado)**: as opções de mount (`vfsOpt`) não são expostas pela porta; o teste ao vivo monta sem cache. A evidência do ramo com cache vem de fixtures + sonda do fork (raw RC). Consumidor futuro: assessment mount-options.
- **DUPL-1**: nenhum requisito duplicado entre histórias e FRs.

## Veredito

Consistente e completo para o escopo; único limite declarado é GAP-1, já coberto por evidência alternativa e por um assessment futuro.
