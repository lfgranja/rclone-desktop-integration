# Plan — Ações de paridade sobre primitivas reais (006)

**Spec**: `specs/006-max-parity-experience-rclone/spec.md` · **Assess**: `.specify/assessments/max-parity-experience-rclone/decision.md` (go para a Option B; matriz de 14 itens)

## Desenho

Hexagonal preservada (domínio ← adapters ← superfícies); nenhuma dependência nova de runtime — em particular, nenhum plugin de diálogo novo: o destino da cópia é escolhido num modal do painel existente (FR-003), não via `@tauri-apps/plugin-dialog`.

- `libs/domain` (`ports.rs`): estender as portas existentes sem IO, no mesmo estilo RPITIT:
  - `OverlayActionBroker`: verbo novo de cópia (`download_copy`) cujo payload do plugin continua só verbo+paths; o destino nunca entra no tipo do verbo — entra como parâmetro app-side do serviço.
  - `RcClient`: métodos novos tipados para cópia de arquivo, snapshot de trabalhos/stats, parada de trabalho e `about` — cada um retornando apenas os campos exibíveis da spec (nome/%/bytes/estado; total/usado/livre/trashed/objetos quando fornecidos) ou erro tipado do domínio. Nenhum método novo expõe endpoint, job id cru de UI além do necessário ao gesto Parar, ou parâmetro de expiração sem o gate da FR-009.
- `libs/infra`:
  - `HttpRcClient`: métodos novos sobre o transporte validado existente — cópia assíncrona com job acompanhável, `job/list`+`job/status`+`core/stats` para o snapshot, `job/stop` para o Parar, `operations/about` gated pela feature `About` de `fsinfo`; `publiclink` ganha parâmetro de expiração **somente** no caminho provado da FR-009 (a prova por backend é registrada como fixture/asserção, não como heurística). Erros viram os tipos existentes; strings fixas na borda, como hoje.
  - Capability cache app-side estendido (features por remote: cópia, jobs/stats, about, expiração provada) com a mesma disciplina da spec 005: alimentado fora do caminho de menu, TTL, cache frio = ação ausente/desabilitada.
  - Broker: verbo novo na allow-list com a mesma contenção por raiz (origem) + contenção do destino **no app** (destino sob raiz de mount rejeitado antes de qualquer RC — FR-003); serialização na thread única existente; respostas fixas sem segredo.
- `apps/desktop/src-tauri`: comandos novos somente onde a UI precisa deles (listar trabalhos/parar, cota por remote, iniciar cópia com destino já escolhido no app), cada um com os **três registros** (handler, `build.rs`, capabilities) — o verbo de gerenciador segue canal broker, não comando público novo. Picker de destino = modal do painel com campo de caminho local validado app-side (rejeita raízes de mount e exige confirmação de substituição), sem plugin de diálogo novo e sem persistir o destino.
- `apps/desktop/src` (Svelte 5 runes): store novo de transferências no padrão dos stores atuais (`create*Store` com cliente injetado, single-flight, `runRefresh(markBusy)` — polls de background nunca alternam `refreshing`, falhas limpam o apresentado, FR-006); seção de transferências e cota no painel reusando tokens/componentes existentes; mock determinístico com handle `window.__transfersPanel` só sob `?mock=1` (padrão dos painéis atuais). Nenhum hex cru, nenhuma fonte nova, nenhum rótulo de pausa/expiração fora do gate.
- `shell_integration/dolphin` + `shell_integration/nautilus`: item de menu novo ("Baixar cópia para…") somente do cache via broker (`actions()`/`get_file_items` sem rede, ≤100 ms), `sensitive` pelo sinal do servidor como na spec 005; ativação envia verbo+paths e o picker acontece no app. Nemo/Caja seguem sem itens novos. A extensão Python embutida muda no mesmo arquivo (precedência da spec 003 intocada); qualquer teste Python novo exige atualizar o pin "Ran 30 tests" do `verify.sh` no mesmo PR.
- Testes/labs: unit de domínio/infra com fake RC contadores (zero RC na montagem de menu; about sem feature ⇒ indisponível; stop ≠ pausa por fixture de rótulo), testes do broker (verbo novo na allow-list, destino sob mount rejeitado, cancelar = zero cópia), unit do store (limpeza em falha), e2e com mock para painel de transferências/cota; labs opt-in de menu de cópia nos dois managers no padrão dos labs da spec 005 (menu visível/executa com app aberto, ausente fechado, inspeção visual), sempre declarando a venue (headless/Xvfb; sessão real `[NV]`).

## Rollback

Remover os verbos novos do broker e as seções do painel devolve o produto exatamente ao comportamento da spec 005 (emblemas + refresh + link sem expiração); nenhum estado persistido novo foi criado (FR-010), então não há migração nem dado órfão. Parar o app continua desligando todas as ações de gerenciador.

## Fora de escopo

Itens DEFER/AVOID/REJECT da matriz do assess: versões/atividade/lixeira genéricas (item 7, DEFER); percentual no emblema (item 8, AVOID); pin (9), liberar espaço (10), share por pessoa/senha e expiração não provada (11), pausa/motor contínuo da GUI (12), conta/busca indexada/web (13) — todos REJECT; superfícies Explorer/Finder Sync/SAF (item 14, DEFER por venue, assess próprio por plataforma); daemon/tray novo; chooser nativo de shell além do que o spike T001 provar; cópia de diretórios (só arquivos nesta fatia).
