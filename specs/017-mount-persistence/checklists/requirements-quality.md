# Requirements quality: 017 mount-persistence

- [x] Todo FR é verificável por teste, contrato ou sonda (`FR-001..FR-010`).
- [x] Sem `[NEEDS CLARIFICATION]` em aberto (stale mount e autostart registrados como fora/`defer` no `converge.md`).
- [x] Casos de borda declarados (mount root não gravável, daemon offline, perfil inválido, vários remotes, stale mount, uploads pendentes).
- [x] Critérios de sucesso mensuráveis (`SC-001..SC-005`).
- [x] Reconciliação nunca desmonta (o tipo do plano não tem campo de unmount).
- [x] Nenhuma promessa de autostart nem de persistência entre logins.
