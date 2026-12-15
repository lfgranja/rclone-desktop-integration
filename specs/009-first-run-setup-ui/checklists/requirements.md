# Requirements Checklist: first-run-setup-ui

- [x] Spec em linguagem de usuário por story; detalhe técnico confinado ao `plan.md` (anti-spec do shape respeitado no `spec.md`).
- [x] User stories com prioridade e teste independente (P1 diagnóstico, P1 zero-regressão, P2 reverificar).
- [x] FRs falsificáveis e numerados (FR-001…FR-010); cada um rastreia para claim do assess (CL-01…CL-13) ou condição do go.
- [x] Critérios de sucesso mensuráveis (SC-001…SC-005): launch sem env, tabela de classes de credencial, suítes verdes, axe, grep anti-spawn/anti-handler.
- [x] Fronteira `[NV]` explícita (NC-1 volume não-portante só para a fatia; itens DEFER com gatilho no `decision.md`).
- [x] Clarify registrado (Q1 sem skip no pré-flight, Q2 sem restart em v1, Q3 newline=erro + família por os-release).
- [x] Assumptions nomeadas para revalidação na implementação (detecção sem spawn, os-release, reabrir o app).
- [x] Nenhum escopo proibido pelo assess: sem elevação, sem spawn de daemon, sem escrita de credencial, sem parse de `rclone.conf`, sem wizard bloqueante, sem catálogo OAuth.
- [x] Registro triplo do comando novo previsto no plano (handler + `build.rs` + capabilities).
