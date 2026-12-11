# Tasks — Ações lite no gerenciador via broker local

- [ ] **T001**: spike de canal nos dois shells (socket owner-only sob XDG_RUNTIME_DIR, orçamento de montagem ≤100 ms só de cache, menu ausente com app fechado) registrado como evidência antes do desenho fino
- [x] **T002**: domínio — porta `OverlayActionBroker` + tipos de verbo/resposta exibível, sem IO
- [x] **T003**: infra RC — métodos `vfs/refresh`, `operations/fsinfo`, `operations/publiclink` no cliente validado existente, com erros tipados
- [x] **T004**: infra — capability cache por remote (TTL; refresh fora do caminho do menu: partida do broker, ação `REFRESH`, expiração) + derivação path→(fs/remote, diretório) a partir dos mounts conhecidos; cache frio ⇒ ação ausente/desabilitada, nunca sonda
- [x] **T005**: infra — servidor do broker (listener Unix em thread bloqueante, dir `0700`): allow-list de verbos, contenção por raiz, execução serializada na thread única do servidor (dedup/coalescing fica para T007, onde chamadas concorrentes via porta existirão), respostas fixas sem segredo
- [x] **T006**: infra — `REFRESH` republica a projeção via sessão de status existente (geração nova pelo allocator compartilhado, sem pintar stale) — pendente de T007 (ciclo de vida no Tauri); a primitiva `vfs_refresh` já está em T003/T005
- [x] **T007**: tauri — ciclo de vida do broker no `AppState` (sobe/para com o app; sem chave de `Preference` nova, sem comando público novo) + texto de disponibilidade do painel
- [ ] **T008**: Dolphin — plugin C++ de ações (`kf6/kfileitemaction`) com menu só de cache e ativação verbo+paths; entrega pela rota de payload por caminho
- [x] **T009**: Nautilus — `MenuProvider` na extensão existente (mesmo payload embutido): itens do cache, `sensitive` do servidor, ativação verbo+paths
- [ ] **T010**: testes — broker (allow-list/contenção/erros fixos), fake RC com contador (zero RC na montagem), Python do MenuProvider, probe C++ das ações
- [ ] **T011**: labs opt-in — `nautilus_menu_validate.sh` + probe do Dolphin: menu visível/executa com app aberto, ausente fechado, inspeção visual nos dois
- [ ] **T012**: gate completo (root + crate), higiene textual (zero rótulo de expiração; zero credencial nos plugins), evidência pinada no head e PR com tríade
