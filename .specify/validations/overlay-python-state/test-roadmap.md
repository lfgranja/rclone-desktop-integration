# Roteiro — estado instalado da família Python (ciclo 087)

- **Escopo**: consulta read-only `python_overlay_installed` (três arquivos de extensão), estado no store (`installed: boolean | null`) e UI com badge/botão alternados; fecha o follow-up do ACR do ciclo 084.
- **Consumidor**: usuário que ativa/desativa a família Python no painel; e2e mock.
- **Fora**: ícones no critério de instalado (compartilhados com Dolphin); download/embed do payload (assess #366, specify pendente).

| # | Passo | Esperado | Automatizável |
|---|---|---|---|
| 1 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked --lib` | PASS, incluindo `python_installed_reports_the_three_extension_files` (instalado → true; um arquivo removido → false) | sim |
| 2 | `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` | PASS | sim |
| 2b | `cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings` | PASS | sim |
| 3 | `npm --prefix apps/desktop run test:unit` | PASS, incluindo store (refresh, after install, leitura falha ⇒ `null`) e API (booleano validado) | sim |
| 4 | `npm --prefix apps/desktop run check` | 0 erros/0 avisos | sim |
| 5 | `npm --prefix apps/desktop run test:e2e -- tests/e2e/overlay_setup.spec.ts` | badge `available` → `installed` → `available` com os botões corretos | sim |
| 6 | `bash verify.sh` (raiz) | PASS (inclui o gate Tauri da CI apenas no remoto; aqui rodar também os comandos do crate) | sim |
| 7 | Instalação real no host + abrir o painel | badge “Instalada” quando os três arquivos existem; “Não ativada” após remover | **não** (manual/[NV]; o mock cobre o contrato) |

**Rollback**: reverter o PR; nenhum estado persistido novo (a consulta é read-only e não grava nada).
