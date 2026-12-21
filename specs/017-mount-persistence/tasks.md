# Tasks: 017 mount-persistence

- [x] T001 ADR 0009: artefato do perfil (arquivo próprio `0600`, atômico, chaves estritas, sem segredos).
- [x] T002 Modelo do domínio: `MountIntent`, `MountProfile`, `ReconcilePlan` (+ invariantes no serviço).
- [x] T003 Serviço puro: merge/consulta do perfil e plano de reconciliação (nunca unmount por construção) + 4 testes.
- [x] T004 Store de arquivo do perfil no infra (+ 3 testes: ausente, round-trip `0600`, documento inválido rejeitado inteiro).
- [x] T005 Comandos Tauri `mount_profile_get`, `mount_intent_set`, `mount_reconcile` com registros triplos e erros fixos.
- [x] T006 Validador do payload no frontend + spec.
- [x] T007 Store: reconciliação única por sessão (reivindicada no backend), intenção × realidade, intenção gravada ao montar/desmontar + testes.
- [x] T008 Painel: seção de perfil no `RemoteManager` com estado honesto.
- [x] T009 Mock e e2e do fluxo. [EV: remotes 17 passed]
- [x] T010 Mídia didática com captura real sob Xvfb.
- [x] T011 Roteiro, evidência, `validate.md` e `release.md`.
- [x] T012 `analyze.md`, `converge.md` e checklist.
- [ ] T013 Gate completo, PR com mídia, ACR, CI verde e merge em `dev`.
