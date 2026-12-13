# Tasks — Ações de paridade sobre primitivas reais (006)

- [x] **T001**: spike (antes de qualquer UX de cópia) — provar no lab o caminho do destino: picker no app vs. chooser nativo por shell dentro do orçamento de menu (≤100 ms só de cache, zero RC na montagem), com evidência registrada; sem essa prova, vale o picker do app da FR-003
- [x] **T002**: EXPECT RED domínio — tipos/portas novos (cópia app-side, snapshot de trabalhos, cota gated) sem IO, falhando antes do adaptador
- [x] **T003**: infra RC — cópia assíncrona de arquivo no transporte validado, com job acompanhável e erros tipados/fixos
- [x] **T004**: infra RC — snapshot de trabalhos/stats (`job/list|status` + `core/stats`) + parar trabalho, sem nenhum campo de pausa
- [x] **T005**: infra RC — `operations/about` gated pela feature em `fsinfo` (cache app-side) + registro de prova de expiração no cliente (FR-009): helper dormente recusa sem prova registrada; a prova por backend ao vivo entra com o serviço do broker (T006)
- [x] **T006**: infra broker — verbo de cópia na allow-list: origem contida por raiz, destino só app-side (rejeita destino sob mount), cancelar = zero RC, respostas fixas sem segredo
- [x] **T007**: tauri — comandos de transferências/cota/cópia com os três registros (handler, `build.rs`, capabilities) + modal-picker de destino no painel (sem plugin de diálogo novo, sem persistir destino)
- [x] **T008**: Dolphin — item "Baixar cópia para…" no plugin de ações existente, só de cache, ativação verbo+paths; entrega pela rota de payload por caminho
- [x] **T009**: Nautilus — mesmo item no `MenuProvider` existente (mesmo payload embutido, mesmo namespace); atualizar o pin de contagem do `verify.sh` se a suíte Python crescer
- [x] **T010**: EXPECT RED frontend — store de transferências (single-flight, limpeza em falha, polling só visível) + seção de transferências/cota no painel, com mock `?mock=1`
- [x] **T011**: testes — broker/infra/painel (contadores RC zero na montagem; about sem feature ⇒ indisponível; parar ≠ pausa; zero rótulo de expiração sem prova) + grep de higiene (zero credencial nos plugins)
- [x] **T012**: labs opt-in de cópia nos dois managers + gate completo (root + crate) + evidência pinada no head e PR com tríade
