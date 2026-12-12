# Evidence — agents-correction (ciclo 119)

Base: `origin/dev@9e9dbd8`. Execução local na worktree da branch em
2026-12-12T12:13Z (antes do push; CI reobservado ao vivo no head exato do PR).

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS (`spec_dirs=5`, `tasks=40 edges=62`, `tasks_files=5`, `files=5 baselined=5`), exit 0 | PASS | terminal (sem UI) |
| 2 | `grep -q "Ran 30 tests" verify.sh` | presente | PASS | terminal |
| 3 | `grep -rq FileStateStore apps/desktop/src-tauri/src` | nenhuma referência | PASS | terminal |
| 4 | `grep -rl vfs-observatory-theme apps/desktop/src` | `ThemeToggle.svelte`, `routes/+layout.svelte` | PASS | terminal |
| 5 | `grep -q is_loopback libs/infra/src/rc/http_client.rs` | presente | PASS | terminal |
| 6 | handles `window.__*Panel` em `App.svelte` | 5 handles únicos | PASS | terminal |
| 7 | contagens `[x]` specs 003/004/005 | 7 / 8 / 12 | PASS | terminal |
| 8 | `grep -c include_bytes! commands/overlay.rs` | 31 | PASS | terminal |
| 9 | ACR independente | registrada no corpo do PR (par autor→revisor no ledger) | pendente no commit inicial | n/a |

Superfície de usuário: nenhuma — `N/A — sem superfície de usuário`, sem capturas
(Anexo B). CI remoto no head exato: `[NV]` até observação ao vivo pós-push.

Alcance da evidência: os passos 2–8 são sondas pontuais (grep) das afirmações
citadas; afirmações mais amplas do `AGENTS.md` (broker/projection/TTL, precedência
do payload, tríplice registro, pins, fronteira light/heavy) repousam na leitura de
código do passo 9 (ACR), não nestas sondas. Este evidence não afirma `verify.sh`
completo nem CI verde.
