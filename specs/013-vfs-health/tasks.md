# Tasks: 013 vfs-health

**Input**: `specs/013-vfs-health/spec.md` · `plan.md`
**Tests**: obrigatórios (TDD; proptest nas invariantes de domínio).

## Fase 1 — Domínio (puro, sem IO)

- [x] T001 Escrever testes de invariante (proptest) do mapeamento de saúde VFS: nunca número sob ambiguidade, `bytesUsed` sempre estimativa, `outOfSpace` nunca "disco cheio", payload inválido degrada. ([EV 2026-12-20: proptest em libs/domain/tests/vfs_health_proptest.rs, nextest verde])
- [x] T002 Adicionar os tipos puros em `libs/domain/src/model.rs` (`VfsCacheStats`, `DiskUsage`, `VfsHealth`). ([EV 2026-12-20: nextest verde])
- [x] T003 Adicionar `vfs_list()`, `vfs_stats(fs)` e `disk_usage(path)` à porta `RcClient` em `libs/domain/src/ports.rs`. ([EV 2026-12-20: nextest verde])
- [x] T004 Implementar `libs/domain/src/service/vfs_health.rs`: junção fs→mount e decisão de rótulos (off, ambíguo, indisponível, estimativa). ([EV 2026-12-20: nextest verde])
- [x] T005 Testes unitários do serviço (casos fixos: cache on/off, 2+ VFS, campo inválido, `core/du` falho isolado). ([EV 2026-12-20: 6 testes unitários no serviço, nextest verde])

## Fase 2 — Infra (adapter RC)

- [x] T006 Implementar `vfs_list` em `HttpRcClient` com parse defensivo de `mountPoints`/`vfses`. ([EV 2026-12-20: http_vfs_health.rs 8 testes verdes])
- [x] T007 Implementar `vfs_stats(fs)` em `HttpRcClient` (opt, diskCache, metadataCache; ausências degradam). ([EV 2026-12-20: http_vfs_health.rs 8 testes verdes])
- [x] T008 Implementar `disk_usage(path)` em `HttpRcClient` via `core/du`. ([EV 2026-12-20: http_vfs_health.rs 8 testes verdes])
- [x] T009 Implementar os três métodos no `InMemoryRcClient` (`libs/infra/src/rc/client.rs`). ([EV 2026-12-20: nextest 206 passaram])
- [x] T010 Testes de contrato/fixture para os três endpoints (payload real do fork + payload degradado). ([EV 2026-12-20: 8 contratos HTTP, nextest 206 passaram])

## Fase 3 — Ponte Tauri

- [x] T011 Criar `VfsHealthDto` em `apps/desktop/src-tauri/src/dto.rs` com validação de saída. ([EV 2026-12-20: clippy Tauri -D warnings limpo])
- [x] T012 Criar o comando `query_vfs_health` em `commands/vfs_health.rs` (+ `commands/mod.rs`). ([EV 2026-12-20: clippy Tauri -D warnings limpo])
- [x] T013 Registrar o comando nos três lugares: `main.rs`, `build.rs` e `capabilities/default.json`. ([EV 2026-12-20: clippy Tauri -D warnings limpo])

## Fase 4 — Frontend

- [x] T014 Criar `lib/api/vfs_health.ts` validando o payload do Tauri antes de confiar. ([EV 2026-12-20: vitest 6/6])
- [x] T015 Criar `lib/stores/vfs_health.svelte.ts` (getter store, single-flight por `runRefresh`). ([EV 2026-12-20: vitest 5/5])
- [x] T016 Criar `lib/components/VfsHealthPanel.svelte` (cartões por mount; rótulos honestos; 44 px, foco visível). ([EV 2026-12-20: vitest + playwright 2/2])
- [x] T017 Montar o painel no `App.svelte` e instalar o mock (`?mock=1`) com `window.__vfsHealth`. ([EV 2026-12-20: svelte-check 0 erros, playwright 2/2])
- [x] T018 Testes vitest: validador por payload + store (falha limpa estado apresentado). ([EV 2026-12-20: 11 testes vitest verdes])
- [x] T019 Teste Playwright do painel em modo mock. ([EV 2026-12-20: playwright vfs_health.spec.ts 2/2])

## Fase 5 — Evidência e fechamento

- [x] T020 Roteiro ao vivo contra o fork pinado com mount real; `evidence.md` com os valores batendo campo a campo. ([EV 2026-12-20: RCLONE_BIN=fork cargo test real_rcd_vfs_health: 1 passed])
- [ ] T021 `analyze.md` e `converge.md`; gate completo do repositório verde no head exato.
