# Evidence — discover-depth (ciclo 050, 2026-12-06)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked discover` | `discover_entries_are_sorted_and_capped ... ok`, `discover_entries_missing_root_is_empty ... ok` (profundidade 1 incluída; profundidade 2 ausente; vírgula/espaço excluídos em ambos os níveis) | PASS |
| 2 | `cargo test` crate Tauri completo + fmt/clippy `-D warnings` | 51 passed (12 suites); clippy limpo após `is_ok_and` (pedantic `map_unwrap_or`) | PASS |
| 3 | `npm --prefix apps/desktop run check` + `test:unit` | svelte-check 0/0; Vitest 82/82 (nenhuma mudança TS) | PASS |
| 4 | `SMOKE_OUT=/tmp/opencode/smoke050 bash scripts/ci/tauri_real_smoke.sh` + inspeção visual | PASS tokens completos; screenshot 110315B mean=4978 mostra **4 monitorados** incluindo `/tmp/opencode/smoke050/mount/subdir/gamma.txt` (profundidade 1 via IPC na janela real) | PASS |
| 5 | Gates SDD baratos + secrets | a registrar no fechamento | `[NV]` até o run |
| 6 | CI no head do PR (inclui smoke + instalação limpa) | a observar no head exato antes do merge | `[NV]` até o run |
| ACR | revisão independente em sessão distinta | rodada 1 `correct-with-findings` (zero blockers): médio de enumeração sem limite antes do cap corrigido com coleta limitada documentada (8×cap); lows fechados com testes de symlink (unix), edge-space no nível 2, cap cruzando níveis e vetor completo ordenado; textos de capability/comentário atualizados | PASS |

Symlinks de diretório não são seguidos (`file_type().is_dir()` é falso para links; só diretórios reais descem um nível) — a classificação de escape continua sendo do domínio, como no ciclo 044.
