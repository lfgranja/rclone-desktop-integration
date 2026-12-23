# Roteiro — portabilidade do workspace raiz (Windows/macOS)

**Escopo**: `libs/domain` + `libs/infra` (workspace raiz) compilam e testam em Windows e macOS.
Fora de escopo: app Tauri, `apps/android` e `shell_integration/` (não exercitados pelo probe).

**Pré-condições**: Rust 1.100.0; alvos `x86_64-pc-windows-msvc` e `x86_64-apple-darwin` instalados
para cross-check local; runners `windows-latest`/`macos-latest` (workflow opt-in `platform-probe.yml`).

| # | Passo | Superfície | Esperado | Automatizado |
|---|---|---|---|---|
| 1 | `bash verify.sh` no Linux | gate do ALVO completo | PASS | sim |
| 2 | `cargo check --workspace --all-targets --target x86_64-pc-windows-msvc --locked` | compilação Windows (lib + testes) | 0 erros | sim |
| 3 | `cargo check --workspace --all-targets --target x86_64-apple-darwin --locked` | compilação macOS | 0 erros | sim |
| 4 | `gh workflow run platform-probe.yml --ref fix/workspace-portability` | `cargo test --workspace` nos dois runners | 2 jobs verdes | sim |
| 5 | Ler os logs por job | falhas residuais | nenhuma; ignorados nomeados (`accepts_path_inside_root` no Windows, `[NV]`) | leitura |

**Rollback**: reverter o merge em `dev`; nenhuma mudança de comportamento Linux (as alterações são `cfg` e testes).
