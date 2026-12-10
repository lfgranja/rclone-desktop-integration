# Evidence — estado instalado da família Python (ciclo 087)

- **Date**: 2026-12-10
- **Branch/worktree**: `feature/087-python-installed-state` / `.specify/queue/worktrees/python-installed-state`
- **Base**: `dev @ 53a43fd`
- **Head do PR**: registrado no corpo do PR (sha do commit).

## Tabela

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked --lib` | `test result: ok. 19 passed` | PASS, incluindo instalado→true, parcial→false, remove→false, só-ícones (Dolphin) → false e ícones removidos após instalar → true |
| 2 | `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` | ok | PASS |
| 2b | `cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings` | `No issues found` | PASS |
| 3 | `npm --prefix apps/desktop run test:unit -- src/lib/stores/tests/overlay_setup.spec.ts src/lib/api/tests/overlay_python_setup.spec.ts` | `12 passed` | PASS (store: refresh, after install, failed action re-reads, read failure ⇒ null; API: booleano validado) |
| 4 | `npx vite build` + `svelte-check` | build ok; `0 errors / 0 warnings` | PASS |
| 5 | `npx playwright test tests/e2e/overlay_setup.spec.ts` | `4 passed` | PASS: badge `available` → `installed` → `available` com botão correspondente |
| 6 | `bash verify.sh` (raiz, worktree, após as correções do ACR) | `EXIT=0`; `verify: PASS`; 54 e2e; `secrets-hygiene: PASS` | PASS (execução registrada no PR) |
| 7 | Painel real com os três arquivos presentes/removidos | — | `[NV]` manual: o mock e os testes cobrem o contrato; a confirmação visual no host fica para o operador |

## Notas

- O predicado de "instalado" são os **três** arquivos de extensão; um parcial não é anunciado como instalado. Os ícones hicolor ficam de fora de propósito (são compartilhados com o Dolphin e só saem quando nenhuma família resta).
- A leitura falha vira `null` ("Estado desconhecido"), nunca "não instalado".
- Ação falha também relê o estado (`refreshInstalled` no `catch`), porque a remoção/instalação pode ter ficado parcial no disco.
- Nenhum estado persistido novo: a consulta é read-only e a UI deriva dela.
