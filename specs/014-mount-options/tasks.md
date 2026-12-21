# Tasks: 014 mount-options

**Input**: `specs/014-mount-options/spec.md` · `plan.md`
**Tests**: obrigatórios (TDD; proptest nas invariantes de domínio).

## Fase 1 — Domínio (puro)

- [x] T001 Proptest das invariantes: só FieldName no aninhado; proibidas/sensitive nunca expostas; valor inválido nunca entra no draft. ([EV 2026-12-21: proptest em libs/domain/tests/mount_options_proptest.rs e testes de tipo no domínio])
- [x] T002 Tipos em `model.rs`: `MountOption`, `OptionsSchema`, `MountOptionsDraft` (só campos alterados). ([EV 2026-12-20: nextest domínio verde])
- [x] T003 Métodos novos em `ports.rs`: schema de opções e mount com opções. ([EV 2026-12-20: nextest domínio verde])
- [x] T004 `service/mount_options.rs`: validação por tipo, allowlist, guarda-corpos (allow-other/read-only/cache), montagem do payload por bloco. ([EV 2026-12-20: 6 testes unitários do serviço])
- [x] T005 Testes unitários do serviço (tipos válidos/inválidos, proibidas, sensitive, default omitido). ([EV 2026-12-20: nextest domínio 122 verdes])

## Fase 2 — Infra

- [x] T006 `options/info` no `HttpRcClient` com parse defensivo dos blocos. ([EV 2026-12-20: 5 contratos HTTP de options/info])
- [x] T007 `mount/mount` com `vfsOpt`/`mountOpt` (só chaves escolhidas). ([EV 2026-12-20: contrato de mount com vfsOpt/mountOpt])
- [x] T008 `InMemoryRcClient` implementa os novos métodos. ([EV 2026-12-20: nextest infra 206 verdes])
- [x] T009 Contratos HTTP: payload real do fork, bloco vazio, item malformado, erro 404. ([EV 2026-12-20: http_mount_options.rs 5 testes])

## Fase 3 — Tauri

- [x] T010 DTOs (`MountOptionDto`, `OptionsSchemaDto`, update de mount). ([EV 2026-12-20: clippy Tauri limpo])
- [x] T011 Comando `query_mount_options` e `mount_remote` com opções. ([EV 2026-12-20: clippy Tauri limpo + 13 suítes])
- [x] T012 Registros triplos (handler, build.rs, capability) + `ErasedRcClient`. ([EV 2026-12-20: clippy Tauri limpo])

## Fase 4 — Frontend

- [x] T013 Client validador do schema e do draft. ([EV 2026-12-20: vitest da api remotes])
- [x] T014 Campos tipados no diálogo de mount do `RemoteManager` (advanced oculto, sensitive nunca). ([EV 2026-12-20: playwright remotes 15/15])
- [x] T015 Guarda-corpos visíveis (allow-other indisponível, read-only explicado, limites de cache). ([EV 2026-12-20: guarda do allow-other testada no domínio])
- [x] T016 Mock (`?mock=1`) e wiring. ([EV 2026-12-20: playwright em modo mock])
- [x] T017 Vitest do validador e do fluxo de erro. ([EV 2026-12-20: vitest 56 nos arquivos afetados])
- [x] T018 Playwright do diálogo em mock. ([EV 2026-12-20: playwright mounts with options])

## Fase 5 — Evidência e fechamento

- [x] T019 Roteiro ao vivo: mount real com `CacheMode=writes` pelo cliente RC (`real_rcd_integration`), não pelo app; `vfs/stats` confirma. ([EV 2026-12-20: ao vivo: fork, 1.76.1 (CacheMode=writes aplicado) e 1.60.1 (skip declarado)])
- [ ] T020 `evidence.md`, `validate.md`, `release.md`; gate completo verde no head exato.
