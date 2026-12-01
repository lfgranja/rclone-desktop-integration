# Roteiro de testes — tauri-list-remotes

## Escopo
- Expor `list_remotes` (nomes de remotes) via comando Tauri read-only e API frontend tipada. Sem mutação RC, sem credencial/endpoint em erro IPC.

## Passos
| # | Ação | Resultado esperado | Automatizável |
|---|---|---|---|
| 1 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked --test list_remotes_command` | 3 testes PASS (lista nomes, rejeita endpoint inválido antes de listar, erro fixo sem leak) | sim |
| 2 | `npm --prefix apps/desktop run test:unit -- src/lib/api/tests/remotes.spec.ts src/lib/api/tests/tauri_client.spec.ts` | 6 testes PASS | sim |
| 3 | `bash verify.sh` na raiz do worktree | `verify: PASS` | sim |
| 4 | Check remoto no PR | `verify.sh (MDMV satellite gate)` GREEN no head exato | sim |
