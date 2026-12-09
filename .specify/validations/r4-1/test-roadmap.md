# Roteiro de consolidação — R4-1 (ciclo 080)

- **Slug**: `r4-1`
- **Decisão de origem**: D1 do SWE em 2026-12-09 — R4 por estágio; R4-1 = painel + remotes no desktop Linux.
- **Escopo**: `.specify/validations/rclone-desktop-integration/validate.md` e este diretório.
- **Natureza**: `validate` do SDD, com veredito **proposto** ao SWE. Nenhum agente aprova a própria saída.
- **Pré-condições**: evidência datada já capturada nos ciclos 038–079.
- **Superfícies**: documental; nenhuma UI nova.
- **Rollback**: `git revert` do merge; nenhum estado operacional muda.

| # | Ação | Resultado esperado | Automatizável? |
|---|------|--------------------|----------------|
| 1 | Reunir evidências `[EV]` dos SCs | cada critério do R4-1 com comando/saída/data | sim (ledger + runs) |
| 2 | Declarar fronteira explícita | SC-002/003, P4, upstream, axe/FUSE/release marcados como fora ou `[NV]` | sim |
| 3 | Registrar veredito proposto | status `proposto ao SWE`, sem `Aprovado` forjado | sim |
| 4 | Preservar histórico | acréscito no `validate.md`, sem reescrever linhas antigas | sim |
| 5 | Gate completo do PR | `verify_heavy` verde | sim (remoto) |

**Nota sobre o gate `[EV]`**: a mudança inclui `.specify/memory/STATE.md`, que `is_shared()`
classifica como `full`; o classificador executado nos quatro paths confirma `full`. Portanto
`verify_heavy` é obrigatório, não o caminho leve.
