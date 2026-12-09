# Roteiro — registro da aprovação R4-1 (SWE)

- **Escopo**: registrar append-only a confirmação do SWE para R4-1 em `validate.md`; sem mudança de código.
- **Consumidor**: decisão de release R4/R7 do SWE.

| Passo | Ação | Esperado | Automatizável |
|---|---|---|---|
| 1 | Confirmar que o diff altera só `.specify/validations/rclone-desktop-integration/validate.md` (+ este roteiro/evidência) | sem código produto | sim |
| 2 | Confirmar que o texto registra a ressalva literal confirmada pelo SWE e mantém R4 completo pendente | cabeçalho + seção append-only presentes | sim |
| 3 | Gate remoto `verify.sh` verde no head do PR | CI SUCCESS | sim |
