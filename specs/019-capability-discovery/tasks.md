# Tasks: 019 capability-discovery

- [ ] T001 Modelo do domínio: `CapabilityMap`, `RemoteFeatures` (fail-open) + proptest.
- [ ] T002 Porta `RcClient`: `rc_list_methods`, `fs_info` com defaults honestos.
- [ ] T003 Adapter HTTP `rc/list` e `operations/fsinfo` (+ contratos com paths fixados).
- [ ] T004 DTOs e comandos Tauri `query_capabilities`, `query_remote_features` com registros triplos.
- [ ] T005 Validador do payload no frontend + spec.
- [ ] T006 Store de capacidades (uma consulta por sessão, refetch sob demanda) + testes.
- [ ] T007 Consumidores: histórico de transferências, desmontar tudo, opções do provedor, perfil de mounts.
- [ ] T008 Mock e e2e do fluxo.
- [ ] T009 Mídia didática com captura real.
- [ ] T010 Roteiro, evidência, `validate.md` e `release.md`.
- [ ] T011 `analyze.md`, `converge.md` e checklist.
- [ ] T012 Gate completo, PR com mídia, ACR, CI verde e merge em `dev`.
