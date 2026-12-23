# Evidência — portabilidade do workspace raiz (Windows/macOS)

Roteiro: `test-roadmap.md`. Venue: probe opt-in `platform-probe.yml` (runners gratuitos, repo público).

## Resultado final

- **Run 51203554668** (`fix/workspace-portability` @ `cb96746`, 2026-12-22): `workspace probe (windows-latest)` => **success**; `workspace probe (macos-latest)` => **success** (`cargo test --workspace --locked`).

## Histórico de iterações (mesma branch)

| Run | Resultado | Causa / correção |
|---|---|---|
| 51187834593 (`d66ab17`) | Windows falha (não compilava), macOS falha 1 teste | ponto de partida do ciclo |
| 51189520073 (`ccf24cd`) | Windows 35 falhas, macOS cancelado em fila | suítes Unix-only sem escopo; job macOS cancelado sem runner |
| 51192598829 (`5d7ffa6`) | Windows 1 falha (`preference_proptest`) | proptests de preferência usam escrita segura |
| 51201744989 (`fa304c2`) | Windows **verde**; macOS 1 falha (`http_capabilities`) | socket aceito herdava non-blocking no macOS |
| 51203554668 (`cb96746`) | **ambos verdes** | modo bloqueante restaurado em 14 arquivos de teste |

## Verificação local (Linux, head `cb96746`)

- `cargo check --workspace --all-targets --target x86_64-pc-windows-msvc --locked`: 0 erros.
- `cargo check --workspace --all-targets --target x86_64-apple-darwin --locked`: 0 erros.
- `cargo nextest run --workspace --locked`: 408 passed, 8 skipped.
- `cargo fmt --all -- --check` e `cargo clippy --workspace --all-targets --locked -- -D warnings`: limpos.

## Limites

- Cobertura de comportamento no Windows é menor por desenho: módulos de broker/projeção são `cfg(unix)` (recurso de shell Linux) e os testes de modo/credencial são Unix-only.
- Contenção de paths no Windows segue `[NV]` (teste `accepts_path_inside_root` marcado `ignore`).
- Dois runs intermediários tiveram o job macOS cancelado após 15 min em fila, sem steps (runner indisponível) `[INF]`; reexecuções posteriores rodaram normalmente.
