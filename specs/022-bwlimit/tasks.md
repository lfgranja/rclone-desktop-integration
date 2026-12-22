# Tasks: 022 bwlimit

- [ ] T001 Modelo do domínio: `BandwidthState` + `parse_bandwidth_rate` (binário, UP:DOWN, off) (+ proptest).
- [ ] T002 Porta `RcClient`: `bandwidth_state`, `set_bandwidth` com defaults honestos.
- [ ] T003 Adapter HTTP `core/bwlimit` (consulta e aplicação) + contrato com path e corpo fixados.
- [ ] T004 DTOs e comandos Tauri `query_bandwidth`, `set_bandwidth` com registros triplos.
- [ ] T005 Validador do payload no frontend + spec.
- [ ] T006 Store: consulta ao abrir, aplicar com validação, sem polling + testes.
- [ ] T007 Painel: controle rotulado global, aviso de runtime, gate por capacidades + teste de componente.
- [ ] T008 Mock e e2e do fluxo.
- [ ] T009 Mídia didática com captura real.
- [ ] T010 Roteiro, evidência, `validate.md` e `release.md`.
- [ ] T011 `analyze.md`, `converge.md` e checklist.
- [ ] T012 Gate completo, PR com mídia, ACR, CI verde e merge em `dev`.
