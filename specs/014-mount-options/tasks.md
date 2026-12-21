# Tasks: 014 mount-options

**Input**: `specs/014-mount-options/spec.md` · `plan.md`
**Tests**: obrigatórios (TDD; proptest nas invariantes de domínio).

## Fase 1 — Domínio (puro)

- [ ] T001 Proptest das invariantes: só FieldName no aninhado; proibidas/sensitive nunca expostas; valor inválido nunca entra no draft.
- [ ] T002 Tipos em `model.rs`: `MountOption`, `OptionsSchema`, `MountOptionsDraft` (só campos alterados).
- [ ] T003 Métodos novos em `ports.rs`: schema de opções e mount com opções.
- [ ] T004 `service/mount_options.rs`: validação por tipo, allowlist, guarda-corpos (allow-other/read-only/cache), montagem do payload por bloco.
- [ ] T005 Testes unitários do serviço (tipos válidos/inválidos, proibidas, sensitive, default omitido).

## Fase 2 — Infra

- [ ] T006 `options/info` no `HttpRcClient` com parse defensivo dos blocos.
- [ ] T007 `mount/mount` com `vfsOpt`/`mountOpt` (só chaves escolhidas).
- [ ] T008 `InMemoryRcClient` implementa os novos métodos.
- [ ] T009 Contratos HTTP: payload real do fork, bloco vazio, item malformado, erro 404.

## Fase 3 — Tauri

- [ ] T010 DTOs (`MountOptionDto`, `OptionsSchemaDto`, update de mount).
- [ ] T011 Comando `query_mount_options` e `mount_remote` com opções.
- [ ] T012 Registros triplos (handler, build.rs, capability) + `ErasedRcClient`.

## Fase 4 — Frontend

- [ ] T013 Client validador do schema e do draft.
- [ ] T014 Campos tipados no diálogo de mount do `RemoteManager` (advanced oculto, sensitive nunca).
- [ ] T015 Guarda-corpos visíveis (allow-other indisponível, read-only explicado, limites de cache).
- [ ] T016 Mock (`?mock=1`) e wiring.
- [ ] T017 Vitest do validador e do fluxo de erro.
- [ ] T018 Playwright do diálogo em mock.

## Fase 5 — Evidência e fechamento

- [ ] T019 Roteiro ao vivo: mount real com `CacheMode=writes` pelo app contra o fork; `vfs/stats` confirma.
- [ ] T020 `evidence.md`, `validate.md`, `release.md`; gate completo verde no head exato.
