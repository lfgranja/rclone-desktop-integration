# Test roadmap — agents-correction (ciclo 119)

Escopo: correção de prosa stale em `AGENTS.md` (GOVERNANÇA, §F). Sem superfície de
usuário — nenhum passo de UI, nenhuma captura (Anexo B: `N/A — sem superfície de
usuário`). IAUTOMATIZÁVEL = sim em todos os passos.

Pré-condições: worktree própria a partir de `origin/dev`; nenhum path alheio.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `sh scripts/ci/docs_gates.sh` no head da branch | 4 gates PASS, exit 0 | sim |
| 2 | Sonda de claims: pin `Ran 30 tests` em `verify.sh` | linha presente | sim |
| 3 | Sonda: `FileStateStore` referenciado em `apps/desktop/src-tauri/src` | nenhuma referência (store não fiado no app) | sim |
| 4 | Sonda: chave `vfs-observatory-theme` em `apps/desktop/src` | presente em `+layout.svelte` e `ThemeToggle.svelte` | sim |
| 5 | Sonda: `HttpRcClient` rejeita não-loopback | `is_loopback` guard presente em `http_client.rs` (a rejeição em si é confirmada por leitura no passo 9 — a sonda só prova a presença do guard) | sim |
| 6 | Sonda: handles `window.__*Panel` em `App.svelte` | 5 handles (`__statusPanel`, `__remotesPanel`, `__overlayPanel`, `__overlaySetupPanel`, `__overlayAvailabilityPanel`) | sim |
| 7 | Sonda: contagens de tasks `[x]` em specs 003/004/005 | 7 / 8 / 12 | sim |
| 8 | Sonda: payload embutido via `include_bytes!` em `commands/overlay.rs` | ocorrências ≥ 20 | sim |
| 9 | ACR independente (§6, contexto limpo, sem autoavaliação do autor) | veredito registrado; blocker determinístico ⇒ corrigir e reexecutar 1–8 | sim |

Rollback: reverter o commit do PR (docs-only, sem código de produto).
