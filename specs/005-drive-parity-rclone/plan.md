# Plan — Ações lite no gerenciador via broker local

**Spec**: `specs/005-drive-parity-rclone/spec.md` · **Assess**: `.specify/assessments/drive-parity-rclone/decision.md` (go estreito/condicional)

## Desenho

Hexagonal preservada (domínio ← adapters ← superfícies); nenhuma dependência nova de runtime.

- `libs/domain` (`ports.rs`): porta `OverlayActionBroker` (RPITIT, sem IO) com `menu_items(paths)`, `refresh(path)`, `public_link(path)` retornando dados exibíveis (rótulos/URL) ou erro tipado do domínio; tipos de verbo/path canônico reutilizam as entidades existentes (`ManagedPath`, raízes de mount).
- `libs/infra`:
  - `HttpRcClient`: métodos novos sobre o transporte validado existente — `vfs/refresh` (upstream), `operations/fsinfo` e `operations/publiclink` (gated por feature); erros viram os tipos existentes, strings fixas na borda.
  - Capability cache app-side por remote (`PublicLink` etc.) com TTL, alimentado fora do caminho de menu; `MENU_ITEMS` responde só do cache (+ projeção).
  - Servidor do broker: listener Unix bloqueante em thread própria iniciada pelo app (`std::os::unix::net`, sem runtime async novo — infra segue sem tokio), diretório `0700` sob `XDG_RUNTIME_DIR`, dispatch por allow-list de verbos, contenção por `PathValidator`, execução serializada na thread única do servidor (coalescing por (verbo, raiz) é trabalho de T007, quando chamadas concorrentes via porta existirem).
  - Pós-`REFRESH`: requery de status + republicação da projeção com **nova geração pelo allocator compartilhado existente** (`Arc<AtomicU64>` do `AppState` — nunca um mint próprio); a thread bloqueante do broker executa a porta RPITIT via executor mínimo local do adapter, sem runtime tokio novo (mesmo espírito do `HttpRcClient` bloqueante).
- `apps/desktop/src-tauri`: `AppState` sobe/para o broker com o app; nenhuma chave de `Preference` nova; nenhum comando Tauri público novo (broker é canal local app↔plugins, não IPC de UI). Texto de disponibilidade do painel atualizado para mencionar as ações.
- `shell_integration/dolphin`: novo plugin C++ de ações (`kf6/kfileitemaction`, V2 quando disponível) ao lado do overlay; `actions()` só cache (≤100 ms), `triggered` envia verbo+paths ao socket; falha/desconexão ⇒ sem itens, nunca diálogo de erro em cascata. Entrega pela rota de payload por caminho existente (limitação declarada no FR-007).
- `shell_integration/nautilus`: `MenuProvider` na extensão existente (mesmo arquivo/bytes embutidos): `get_file_items` lê do cache via socket quando conectado, `sensitive` do sinal do servidor, `activate` envia verbo+paths; desconectado ⇒ `[]`.
- Labs/testes: unit do broker (allow-list, contenção, verbos desconhecidos, paths fora da raiz), fake RC com contadores (zero RC na montagem de menu), testes Python do MenuProvider com socket falso, probe C++ do plugin de ações; labs opt-in `nautilus_menu_validate.sh` e extensão do probe do Dolphin (menu visível/executa/ausente com app fechado, inspeção visual), no padrão dos labs de emblemas existentes.

## Rollback

Parar o app já desliga o broker (menus somem, emblemas seguem por TTL). Remover os plugins de ação devolve Dolphin/Nautilus ao comportamento atual emblem-only; reverter o merge restaura o estado anterior sem migração de dados (nenhum estado persistido novo — FR-010).

## Fora de escopo

Pin/offline retido; liberar espaço; share por pessoa; download-com-chooser (DEFER); versões/atividade/lixeira (DEFER); sync contínuo; conta/busca/cota; Windows/macOS/Android; daemon/tray; servicemenus estáticos; rótulo de expiração em link; percentual no emblema.
