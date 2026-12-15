# Tasks: Diagnóstico de primeira execução (pré-flight read-only)

**Feature**: `specs/009-first-run-setup-ui` · **Branch**: `feature/188-first-run-setup-ui`
**Input**: `spec.md` (FR-001…FR-010), `plan.md`, `clarify.md` (Q1–Q3), assess `first-run-setup-ui` (`Verdict: go` estreito/condicional)

- [ ] T001 Classificador de credencial em `libs/infra/src/rc/preflight.rs` (`CredentialCheck` + `diagnose_credential` reusando `FileAuthProvider`/`PathValidator`) com testes de unidade da tabela completa (ausente, permissão, newline, formato, não-UTF8, ok) — FR-002/FR-003, SC-002.
- [ ] T002 Sondas read-only + DTO no bridge: `commands/setup.rs` (binário no PATH sem spawn, porta loopback com timeout, família por `/etc/os-release`) e `SetupDiagnosticsDto` em `dto.rs` — FR-002/FR-004.
- [ ] T003 Startup de dois modos em `main.rs` + fonte stub em `state.rs`: caminho pronto intacto; pré-flight com handler mínimo de um comando; registro triplo de `setup_diagnostics` (`generate_handler!`, `build.rs`, `capabilities/default.json`) — FR-001/FR-005/FR-007, SC-005.
- [ ] T004 Frontend: cliente validado `lib/api/setup.ts`, mock `?setup=1` + `window.__setupPanel`, gate no `App.svelte`, componente `FirstRunSetup.svelte` (comandos por família, reverificar, estado pronto→reabrir) com testes de unidade/cliente/componente — FR-006/FR-008/FR-009.
- [ ] T005 Docs: `README.md` §Before first launch + linha de startup no `AGENTS.md` do repo descrevendo os dois modos; sem bump de versão — FR-010.
- [ ] T006 Roteiro + evidência: `.specify/validations/first-run-setup-ui/test-roadmap.md` + `evidence.md` (rodada no head exato: suítes Rust workspace + crate Tauri, vitest, e2e mock-setup com captura headless e axe, smoke de launch sem env sob display virtual, greps SC-005) + `converge.md` append-only + `validate.md` aprovado — SC-001…SC-005.
- [ ] T007 Commit com paths explícitos (nunca `git add -A`), push e PR para `dev` com corpo Anexo D (`Issues addressed by this PR` com as chaves R6 `009-first-run-setup-ui-T###`); ACR independente (revisor de contexto limpo, sem autoavaliação) e correções dos achados determinísticos dentro do teto de rounds.
- [ ] T008 Tríade no head exato (CI verde observado ao vivo + roteiro executado + ACR concluída) ⇒ merge em `dev` deliberado com recheck pré-merge; fechamento: ledger `done` com manifesto, remoção da worktree, apagar branch mergeada, nota de delta no topo do `STATE.md` em PR de fechamento separado (padrão dos ciclos anteriores).
