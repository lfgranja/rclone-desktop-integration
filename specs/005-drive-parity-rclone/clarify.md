# Clarificações — 005 (R3: máx. 3, resolvidas a partir do assess)

Fonte única das respostas: condições do `go` estreito em `.specify/assessments/drive-parity-rclone/decision.md` (iteração 2). Nenhuma pergunta nova foi ao operador neste specify.

1. **Expiração do link pode ser rotulada quando o usuário pede prazo?**
   Não — nunca neste escopo. Nenhum sinal `fsinfo` prova que o backend honra `expire` (CL-13); rotular seria fabricar semântica. FR-006.
2. **As ações devem funcionar com o app fechado (daemon/tray)?**
   Não — o canal é in-process com o app aberto; fechado, o menu some como os emblemas somem por TTL. Nenhum daemon/tray novo. FR-001/FR-009.
3. **"Baixar cópia para local escolhido" entra junto?**
   Não — sai da Option B revisada (chooser por shell = rabbit hole próprio) e vira DEFER com assess/spike dedicado. Fora de escopo do plan.
