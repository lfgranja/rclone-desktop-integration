# Evidência — payload de overlay legível (ciclo 077)

- **Roteiro**: [test-roadmap.md](test-roadmap.md)
- **Base**: `origin/dev` (`438b2ed`) · **Branch**: `feature/077-overlay-payload-readable`

| Passo | Comando/ação | Saída observada | PASS/FAIL | Captura |
|-------|--------------|-----------------|-----------|---------|
| 1 | `payload_resolution_skips_unreadable_candidates` | resolve para o diretório saudável quando o primeiro é ilegível | PASS | terminal |
| 2 | mesma suíte, payload saudável sozinho | aceito | PASS | terminal |
| 3 | chmod 000 + abertura possível (root/ACL) | retorno antecipado documentado no teste | PASS (N/A aqui, usuário não-root) | terminal |
| 4 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | `cargo test: 73 passed (13 suites)` | PASS | terminal |
| 5 | workspace nextest / clippy / fmt | `194 tests run: 194 passed, 3 skipped`; clippy sem achados; fmt OK | PASS | terminal |
| 6 | Gate completo do PR | pendente | pendente | `gh pr checks` |

## ACR (independente, contexto limpo)

- Rodada 1: `correct-with-findings`, sem blocker/high/medium. Confirmou que o teste falha no código antigo
  (`is_file` continua true com modo 000) e que nenhum chamador depende da semântica anterior.
- Low corrigido: a linha "Copies the payload into the per-user destinations." foi devolvida ao doc de
  `install_overlay_payload`, em vez de ficar sobre `is_readable_file`.
- Skip do teste como root/ACL agora imprime aviso em vez de silenciar.
- Infos aceitos: corrida stat→open de FIFO (processo same-UID já está fora do modelo de ameaça),
  override verbatim mantém o erro genérico, symlinks seguidos de forma consistente, limpeza não panic-safe.
