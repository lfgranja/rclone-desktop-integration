# Test Roadmap — discover-visible-paths (ciclo 044)

Escopo: FR-001/FR-003 (painel monitora entradas sem `?paths=` manual), T013/T015 (parciais) — novo comando Tauri `discover_paths` + cliente TS validado + hook de montagem no `App.svelte`. Fora de escopo: recursão em subdiretórios, descoberta em modo mock, janela Tauri real.

Pré-condições: mount root temporário com arquivos/diretórios conhecidos (testes Rust); sem segredos envolvidos (leitura de nomes de entrada apenas).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked discover` | `discover_entries`: ordenado, cap respeitado, root inexistente → vazio (nunca erro) | sim |
| 2 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` (suíte Tauri completa) | verde, incluindo registro do comando nas 3 superfícies (handler, `build.rs`, capabilities) | sim |
| 3 | `npm --prefix apps/desktop run test:unit -- src/lib/api` | validador de payload de `discoverPaths` rejeita não-array/não-string e aceita lista válida | sim |
| 4 | `npm --prefix apps/desktop run check` | 0 erros (tipos do hook em `App.svelte`) | sim |
| 5 | `npm --prefix apps/desktop run test:e2e` (mock `?mock=1`) | comportamento inalterado em mock: nenhuma descoberta automática, painéis vazios continuam vazios | sim |
| 6 | `cargo nextest run --workspace --locked` + gates SDD baratos + secrets | sem regressão no workspace Rust | sim |
| 7 | CI no head do PR | GREEN observado no head exato antes do merge | sim |

Superfície: IPC Tauri + UI em modo mock (capturas existentes do e2e cobrem o painel; descoberta real é backend, provada por testes Rust — sem efeito visual novo além dos paths já renderizados).
Rollback: revert do PR; sem migração de estado (descoberta é leitura efêmera de nomes).
