# Requirements Checklist: 024 mount liveness watchdog

Qualidade dos requisitos (não é prova de implementação).

- [x] Histórias priorizadas e testáveis de forma independente (P1 detecta, P2 age, P3 avisa).
- [x] Cada FR é observável/testável; nenhum FR depende de detalhe interno não exposto.
- [x] Cada SC tem métrica (tempo, falso positivo, responsividade, venue real).
- [x] Edge cases nomeados (suspensão, mount ocioso, múltiplos mounts, daemon desconectado, fila de uploads).
- [x] Anti-metas respeitadas: sem tray/daemon, sem banco operacional, sem pin/evict, sem sync.
- [x] Sem detalhe de implementação prescrito na spec (portas, DTOs e UI ficam no plan).
- [x] Ações destrutivas exigem confirmação e preservam fila de uploads/opções.
- [ ] `[NV]` declarado: mount real paralisado só vira `[EV]` no lab com `SIGSTOP`.
- [ ] `[NEEDS CLARIFICATION]`: teto do probe (15 s do SC-001) a validar com o SWE no clarify.
