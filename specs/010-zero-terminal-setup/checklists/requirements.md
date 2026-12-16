# Requirements Checklist: zero-terminal-setup

- [x] Spec em linguagem de usuário por story; detalhe técnico confinado ao `plan.md` (anti-spec do shape respeitado no `spec.md`).
- [x] User stories com prioridade e teste independente (P1 núcleo GUI-only, P1 reaproveitar existente, P2 OAuth tranche 2).
- [x] FRs falsificáveis e numerados (FR-001…FR-008; FR-007/SC-005 explicitamente tranche 2); cada um rastreia para item da matriz do assess ou condição do go.
- [x] Critérios de sucesso mensuráveis (SC-001…SC-005): first-run sem terminal em fixture limpa, falhas nomeadas testadas, zero segredo em payload/argv/env, suítes verdes + axe.
- [x] Fronteira `[NV]` explícita (ownership até o spike, skew de contrato do binário stock, demanda populacional) como condições nomeadas, não notas de rodapé.
- [x] Clarify registrado (Q1 raiz efetiva, Q2 spike-gate de ownership com `systemd --user` primeiro, Q3 pin+checksum sem canal latest).
- [x] Assumptions nomeadas para revalidação na implementação (spike, contrato derivado da versão pinada, raiz única, tranche 2 sob a mesma spec).
- [x] Nenhum escopo REJECT/AVOID do assess violado (sem elevação, sem binário embutido, sem parse/dump de config, sem token-colado primário, sem wizard bloqueante, sem segredo em env/argv/localStorage).
- [x] Registro triplo de todos os comandos novos previsto no plano (handlers dos dois modos + `build.rs` + capabilities).
