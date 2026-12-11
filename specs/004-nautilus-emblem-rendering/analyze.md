# Analyze — 004 (read-only)

- R1: assess `.specify/assessments/nautilus-emblem-rendering/decision.md` = **Verdict: go** ✓
- FR-001..008 × tasks: T001→FR-001; T002/T003→FR-002/003; T004→FR-004; T006→FR-005; FR-006 é decisão de não-mudança coberta por T005/T006 (testes existentes do predicado seguem); T003/T004→FR-007 (Dolphin fora dos paths tocados — conferir no diff); T007→FR-008; T008→SC-001..005.
- Riscos mapeados: contagens afirmadas de arquivos instalados (9→57: 3 extensões + 6 SVG + 48 PNG) em infra/crate/labs; validação por conjunto exato deve rejeitar PNG desconhecido/vazio/incompleto; rollback com falha em diretório sized deve remover só criados; remoção não pode apagar diretório com arquivo alheio (`remove_dir` só tem sucesso se vazio).
- Nenhuma contradição com o spec 003 (precedência e erros fixos preservados; completude do override estendida por FR-003).
