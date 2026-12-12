# Clarificações — 006 (R3: máx. 3, resolvidas a partir do assess)

Fonte única das respostas: condições e matriz do `go` em `.specify/assessments/max-parity-experience-rclone/decision.md` (Option B) + `research.md` com destino de NC-1/NC-2/NC-3. Nenhuma pergunta nova foi ao operador neste specify.

1. **O destino da cópia é escolhido no shell (chooser nativo por gerenciador) ou no aplicativo?**
   No aplicativo, por desenho (FR-003): o plugin envia só verbo+paths e o orçamento de montagem não comporta diálogo/diálogo-de-sistema por shell sem provar custo. Chooser nativo do shell só entra se o spike T001 o provar dentro do orçamento (≤100 ms, zero RC na montagem); sem essa prova, o picker do app é o comportamento especificado — nunca improvisar chooser por shell no implement.
2. **O painel de transferências atualiza em background contínuo?**
   Não — somente com a superfície visível, no padrão single-flight dos stores atuais (FR-006). Parar é o único verbo de escrita da superfície; polling é leitura e nunca executa mutação, como nos stores de status/remotes.
3. **A validade do link pode ser pedida/rotulada quando o usuário pede prazo?**
   Só com prova registrada por backend de que a expiração é honrada (FR-009). Sem essa prova, vale o comportamento shipped da spec 005: nenhuma expiração pedida, nenhum rótulo de validade — mesmo que o usuário peça prazo na UI.
