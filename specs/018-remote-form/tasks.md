# Tasks: 018 remote-form

- [ ] T001 Modelo do domínio: `ProviderOption`, `ProviderOptionKind`, `ProviderSchema` (+ proptest da montagem do payload).
- [ ] T002 Serviço puro: mapeamento de tipo e `parameter_map` (só anunciados, trim, sem vazios) + testes.
- [ ] T003 Porta `RcClient::config_providers` com default honesto.
- [ ] T004 Adapter HTTP `config/providers` (+ contrato com servidor fake, path fixado).
- [ ] T005 DTO e comando Tauri `query_provider_options` com registros triplos.
- [ ] T006 Validador do payload no frontend + spec.
- [ ] T007 Store: schema por provedor, valores por campo, reset ao trocar de provedor + testes.
- [ ] T008 Formulário no `RemoteManager`: campos tipados, obrigatórios, avançadas, busca, segredo mascarado, fallback livre + testes de componente.
- [ ] T009 Mock e e2e do fluxo.
- [ ] T010 Mídia didática com captura real.
- [ ] T011 Roteiro, evidência, `validate.md` e `release.md`.
- [ ] T012 `analyze.md`, `converge.md` e checklist.
- [ ] T013 Gate completo, PR com mídia, ACR, CI verde e merge em `dev`.
