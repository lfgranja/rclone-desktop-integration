# Tasks: 017 mount-persistence

- [ ] T001 ADR 0009: artefato do perfil (arquivo próprio `0600`, atômico, chaves estritas, sem segredos).
- [ ] T002 Modelo do domínio: `MountIntent`, `MountProfile`, `ReconcilePlan` (+ proptest das invariantes).
- [ ] T003 Serviço puro: merge/consulta do perfil e plano de reconciliação (desejado ∧ ausente ∧ remote existente; nunca unmount) (+ testes).
- [ ] T004 Store de arquivo do perfil no infra (dir temporário nos testes; perfil inválido rejeitado inteiro).
- [ ] T005 Comandos Tauri `mount_profile_get`, `mount_intent_set`, `mount_reconcile` com registros triplos e erros fixos.
- [ ] T006 Validador do payload no frontend + spec.
- [ ] T007 Store: reconciliação única na abertura, intenção × realidade, atualização ao montar/desmontar + testes.
- [ ] T008 Painel: seção de perfil no `RemoteManager` com estado honesto + testes de componente.
- [ ] T009 Mock e e2e do fluxo.
- [ ] T010 Mídia didática com captura real.
- [ ] T011 Roteiro, evidência, `validate.md` e `release.md`.
- [ ] T012 `analyze.md`, `converge.md` e checklist.
- [ ] T013 Gate completo, PR com mídia, ACR, CI verde e merge em `dev`.
