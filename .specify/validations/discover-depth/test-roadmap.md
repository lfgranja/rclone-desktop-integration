# Test Roadmap — discover-depth (ciclo 050)

Escopo: FR-001/FR-003 (descoberta automática) — `discover_entries` passa a incluir um nível dentro dos subdiretórios top-level, com os mesmos filtros do ciclo 044 (UTF-8 estrito, sem vírgula, sem espaço de borda), ordenação global e cap total 200. Fora de escopo: recursão mais profunda, seguir symlinks de diretório, mock.

Pré-condições: fixture temporária com arquivos top-level, subdir com filhos, subdir profundo com neto, e nomes inválidos (vírgula/espaço).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked discover` | ordenação+cap; profundidade 1 incluída; profundidade 2 ausente; inválidos excluídos; root ausente → vazio | sim |
| 2 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` + fmt/clippy `-D warnings` | suíte Tauri verde sob pedantic (helper `*_impl` mantido) | sim |
| 3 | `npm --prefix apps/desktop run check` + `test:unit` | 0 erros; 82/82 (nenhuma mudança TS necessária) | sim |
| 4 | Smoke da janela (`scripts/ci/tauri_real_smoke.sh` local) | painel mostra entradas top-level **e** de um nível (fixture do smoke tem `subdir/gamma.txt`) | sim |
| 5 | CI no head do PR (inclui smoke real + instalação limpa) | GREEN no head exato; screenshot do smoke exibe entradas de profundidade 1 | sim |

Superfície: IPC `discover_paths` + painel real no smoke.
Rollback: revert; a descoberta volta a ser só top-level (comportamento do ciclo 044).
