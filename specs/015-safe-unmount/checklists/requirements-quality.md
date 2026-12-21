# Requirements quality: 015 safe-unmount

- [x] Todo FR é verificável por teste, contrato ou sonda (`FR-001..FR-010`).
- [x] Sem `[NEEDS CLARIFICATION]` em aberto (timeout resolvido por assunção de 30 s renovável; separação do gate do daemon registrada no `converge.md`).
- [x] Casos de borda declarados (fila indisponível, erro permanente, corrida final, fila que não diminui, múltiplos mounts, remote sem mount).
- [x] Critérios de sucesso mensuráveis (`SC-001..SC-005`).
- [x] Sem promessa de dreno atômico nem de garantia de sincronização (não-goals do assessment preservados).
- [x] O comportamento nativo é preservado no escape (`FR-008`).
