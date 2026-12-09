# Roteiro de testes — payload de overlay legível (ciclo 077)

- **Slug**: `overlay-payload-readable`
- **Origem**: info restante da ACR do ciclo 075 (`payload_is_complete` prova existência, não leitura).
- **Escopo**: `libs/infra/src/overlays/setup.rs` (`payload_is_complete` + `is_readable_file`) e
  `apps/desktop/src-tauri/src/commands/overlay.rs` (teste).
- **Pré-condições**: usuário não-root (o teste se auto-ignora se rodar como root/ACL).
- **Superfícies**: crate Tauri (unit). UI do botão Ativar não observável sem Dolphin real → `[NV]`.
- **Rollback**: `git revert` do merge; nenhum estado persistido.

| # | Ação | Resultado esperado | Automatizável? |
|---|------|--------------------|----------------|
| 1 | Payload completo porém com plugin `chmod 000` antes de um payload saudável | resolve para o saudável, nunca para o ilegível | sim (Unix, local) |
| 2 | Payload saudável sozinho | continua resolvendo | sim (local) |
| 3 | Execução como root/ACL (leitura possível apesar de `000`) | teste retorna cedo, sem falso negativo | sim (local) |
| 4 | Suíte completa do crate Tauri | 73 passed, 13 suítes | sim (local) |
| 5 | Workspace + clippy + fmt | 194 passed/3 skipped; limpo | sim (local) |
| 6 | Gate completo do PR | `verify_heavy` verde | sim (remoto) |
