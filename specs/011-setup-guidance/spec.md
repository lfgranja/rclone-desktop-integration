# Feature Specification: Condução guiada do setup e persistência opcional do daemon

**Feature Branch**: `feature/011-setup-guidance`

**Created**: 2026-12-17

**Status**: Draft

**Input**: Assessment `setup-guidance-and-daemon-lifecycle` (`Verdict: go`, `Go scope: conditional`, decisão de 2026-12-17) + diretivas do operador: "orientar/guia a configuração corretamente ao invés de falhar e sair" e "perguntar se deseja persistir ao fechar ou não".

## Clarifications

### Session 2026-12-17

- Q: A pergunta de fechamento vale em qual caminho de saída? → A: qualquer saída que dispare a parada do daemon da sessão (fechar a janela e sair pelo menu), nos modos pré-flight e pronto; no máximo um diálogo por saída.
- Q: O que acontece se um fluxo OAuth estiver ativo no momento do fechamento? → A: o cleanup OAuth roda primeiro com teto de tempo e depois vem a pergunta do daemon; se o cleanup falhar, o fechamento não é bloqueado e o resíduo é nomeado na próxima abertura.
- Q: "Manter rodando" vale até quando? → A: até o logout (o user manager encerra o serviço); o app nunca habilita o login, e parar manualmente continua disponível a qualquer momento.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Quando o systemd de usuário não existe, o app me mostra o caminho em vez de repetir a falha (Priority: P1)

Como pessoa instalando o rcloneDI num ambiente sem `systemd --user` (container, WSL, distro sem systemd, sessão mínima), quero que o app explique por que a ação de daemon não funciona aqui e me dê o caminho manual exato (copiável), em vez de continuar me oferecendo um botão que só falha de novo.

**Why this priority**: hoje a falha é nomeada mas o botão continua ofertado e o "Parar daemon" pode mentir sucesso; é o menor conserto de condução com maior frequência de beco sem saída.

**Independent Test**: com um setup fake sem systemd, abrir o painel de pré-flight, conferir que a ação de subir daemon está desabilitada/anotada com a causa, que o comando manual aparece com affordance de copiar, e que "Parar daemon" com daemon manual ativo não devolve sucesso falso.

**Acceptance Scenarios**:

1. **Given** `systemd --user` indisponível, **When** o painel de setup carrega ou uma tentativa falha com `systemd_unavailable`, **Then** a ação de subir daemon aparece desabilitada (ou não ofertada) com a causa legível, e o caminho manual é mostrado com botão de copiar.
2. **Given** `systemd --user` indisponível e um daemon manual já aceitando a porta com a credencial local, **When** o diagnóstico roda, **Then** o item do daemon aparece pronto/adotado (comportamento shipped de adoção preservado), sem tentar subir outro.
3. **Given** `systemd --user` indisponível e um daemon ativo na porta, **When** a pessoa aciona "Parar daemon", **Then** o resultado nomeia o estado real (código fechado de systemd indisponível) e nunca `ok:true, not_running`.
4. **Given** a causa desaparece (user manager volta), **When** a pessoa clica em "Verificar de novo", **Then** o diagnóstico reavalia e a ação volta a ser ofertada.

---

### User Story 2 - Recuperar de um fluxo OAuth interrompido sem lixo (Priority: P1)

Como pessoa criando um remote OAuth, quando o browser não abre, a porta está ocupada ou o fluxo estoura no tempo (ou eu fecho o app no meio), quero ver a causa nomeada com o que fazer, poder copiar a URL de autorização, e que a próxima tentativa comece limpa (sem sessão OAuth presa nem remote parcial).

**Why this priority**: o wizard já existe; o que resta é exatamente o "falhar e sair": códigos crus, URL não copiável e cleanup só no cancelamento explícito.

**Independent Test**: com um RC fake que simula `open_failed`, porta 53682 ocupada, timeout e fechamento do app no meio do fluxo, conferir a orientação exibida, a URL copiável e que `oauthstop` foi chamado e o remote parcial removido.

**Acceptance Scenarios**:

1. **Given** o browser não abre (`open_failed`), **When** a falha chega à UI, **Then** a URL de autorização é exibida como texto copiável junto do código e de uma orientação ("abra manualmente").
2. **Given** a porta 53682 ocupada ou bloqueada, **When** o fluxo falha, **Then** a UI mostra um código fechado próprio com orientação (liberar a porta/firewall ou usar o fallback manual nomeado), não um `transport` genérico.
3. **Given** um fluxo OAuth ativo, **When** o timeout dedicado expira ou a janela fecha, **Then** o app chama `oauthstop` e remove o remote parcial; a próxima tentativa não encontra sessão presa nem porta ocupada pelo próprio daemon.
4. **Given** o fluxo é cancelado explicitamente, **Then** o comportamento atual (oauthstop + remoção do parcial) permanece.
5. **Given** qualquer erro do fluxo, **Then** nenhum token/segredo aparece na UI, payload ou log.

---

### User Story 3 - Escolher o destino do daemon ao fechar (Priority: P2)

Como pessoa que subiu o daemon nesta sessão, ao fechar a janela quero ser perguntada se ele deve continuar rodando até o logout ou parar agora, com parar como default; se eu mantiver, a próxima abertura o adota.

**Why this priority**: diretiva explícita do operador; depende de emenda da spec 010 e de plumbing de fechamento, por isso é o item mais caro do conjunto.

**Independent Test**: com o daemon iniciado pelo app num setup fake, fechar a janela e conferir o prompt com default parar; escolher manter deixa o daemon adotável na abertura seguinte; escolher parar o encerra; com daemon adotado (não iniciado nesta sessão) não há prompt nem parada.

**Acceptance Scenarios**:

1. **Given** o daemon foi iniciado pelo app nesta sessão, **When** a janela é fechada, **Then** aparece a pergunta "manter rodando até o logout?" com default **parar** e a informação de que a unit não é habilitada no login.
2. **Given** a pergunta, **When** a pessoa escolhe **manter**, **Then** o daemon continua, o app fecha, e a próxima abertura o adota por porta; a unit **nunca** é habilitada para login.
3. **Given** a pergunta, **When** a pessoa escolhe **parar**, dispensa ou fecha sem responder, **Then** o daemon é encerrado como hoje.
4. **Given** um daemon **adotado** (já estava na porta, não foi iniciado nesta sessão), **When** a janela fecha, **Then** não há pergunta e ele nunca é morto.
5. **Given** nenhum daemon iniciado nesta sessão, **When** a janela fecha, **Then** não há pergunta.

### Edge Cases

- **Crash/SIGKILL**: não há janela de fechamento; o daemon e o envfile `0600` permanecem; a próxima abertura o adota. Limitação registrada, não silenciosa.
- **Duas instâncias do app**: só a instância que iniciou o daemon pergunta; se outra o adotou, encerrá-lo faz a outra falhar de forma honesta (sem retry silencioso em outra porta).
- **Credencial divergente de daemon manual**: adoção por porta não sonda nome; a divergência emerge como 401 honesto, nunca como "perdi a porta".
- **`systemd --user` volta durante a sessão**: a reverificação reabilita a ação; nenhuma ação é tentada automaticamente.
- **Porta 53682 ocupada por outro processo**: código fechado + orientação; **nunca** tentar porta alternativa (o rclone não a suporta).
- **Fechar durante OAuth**: o cleanup não pode bloquear o fechamento indefinidamente; melhor esforço com teto, e o estado residual é nomeado na próxima abertura (sessão `oauthstop`/remote parcial).
- **Modo pré-flight**: o daemon pode ser iniciado ali também; a pergunta de fechamento vale nos dois modos.
- **Sem `XDG_RUNTIME_DIR`**: broker/projeção ausentes não mudam esta pergunta; o daemon RC é independente.

## Requirements

### Functional Requirements

- **FR-001**: O diagnóstico de setup DEVE reportar a disponibilidade do `systemd --user` e a UI DEVE refletir isso **antes** de oferecer a ação de subir daemon (desabilitada com causa), reavaliando na reverificação.
- **FR-002**: Quando `systemd --user` não existir, a UI DEVE apresentar o caminho manual existente com comando copiável (sem segredo) e NÃO DEVE introduzir spawn alternativo do daemon.
- **FR-003**: A ação "Parar daemon" NUNCA DEVE retornar sucesso quando o `systemctl` não estiver acessível e houver daemon ativo; DEVE usar código fechado de systemd indisponível em vez de `not_running`.
- **FR-004**: Todo código de erro OAuth apresentado na UI DEVE ter orientação correspondente (o que aconteceu + o que fazer), incluindo `open_failed` com URL de autorização copiável e código fechado próprio para porta 53682 ocupada/bloqueada.
- **FR-005**: No timeout do fluxo OAuth e no fechamento da janela com fluxo ativo, o app DEVE chamar `oauthstop` e remover o remote parcial, de forma idempotente e sem eco de segredo; falhas são nomeadas, nunca silenciadas.
- **FR-006**: Ao fechar a janela com daemon iniciado nesta sessão, o app DEVE perguntar **manter até o logout** vs **parar**, com default parar; "manter" deixa o daemon rodando para adoção na próxima abertura; a unit NUNCA é habilitada no login; daemon adotado/não iniciado nesta sessão nunca é perguntado nem morto.
- **FR-007**: A escolha do fechamento NÃO DEVE ser persistida (nenhuma chave nova em `Preference`, nenhum `localStorage`); é uma decisão por sessão.
- **FR-008**: Esta spec EMENDA a spec 010 (FR-004/SC-002) apenas na cláusula "sempre parar no fechamento": a parada passa a ser o default de uma escolha explícita; `enable`/login continua proibido.
- **FR-009**: Todas as ações mutantes DEVEM manter strings fixas secret-free em falha; nenhum segredo em UI, payload IPC, log, argv ou env de processo filho.
- **FR-010**: Os cenários novos DEVEM ter testes determinísticos (Rust para sonda/mapeamento/decisão de fechamento, vitest para store, e2e mock para UI), e o crate Tauri DEVE ser verificado no roteiro (4 checks manuais), já que fica fora do `verify.sh`.

### Key Entities

- **Posse do daemon na sessão**: `started-this-session` (flag process-local) vs `adopted` (porta aceitando) vs `absent`.
- **Decisão de fechamento**: `keep-until-logout` | `stop`; default `stop`; não persistida.
- **Resultado de ação de setup**: `{ ok, code }` com vocabulário fechado e orientação associada na UI.
- **Fluxo OAuth ativo**: estado da sessão, URL de autorização, nome do remote parcial, porta fixa 53682.

## Success Criteria *(mandatory)*

- **SC-001**: Com `systemd --user` indisponível, nenhuma combinação de cliques produz a mesma falha duas vezes seguidas (a ação não é ofertada como se pudesse funcionar), verificado em e2e mock.
- **SC-002**: "Parar daemon" com systemd indisponível e daemon ativo nunca retorna `ok:true` (teste Rust com fake).
- **SC-003**: 100% dos códigos OAuth exibidos têm orientação (teste unitário enumerando o vocabulário fechado).
- **SC-004**: Fechar/timed-out com fluxo OAuth ativo não deixa sessão OAuth rodando nem remote parcial (fake test), e `oauthstop` é idempotente.
- **SC-005**: A pergunta de fechamento aparece somente com daemon iniciado nesta sessão; "manter" sobrevive ao fechamento e é adotado na abertura seguinte; "parar"/default encerra (fake tests).
- **SC-006**: Nenhuma chave nova persistida (`Preference` continua com 6; nenhum `localStorage` novo), suítes existentes verdes sem regressão, e axe 0 violações nas superfícies alteradas.

## Assumptions

- A emenda da spec 010 (FR-004/SC-002 → FR-008 acima) é acondicionada no R1 deste ciclo; sem ela, a US3 vira apenas texto.
- O diálogo de fechamento cabe nos dois modos (pré-flight e pronto) sem quebrar o hook atual nem os testes de `not_running`.
- `oauthstop` no timeout/fechamento não afeta um daemon manual/adotado nem fluxo de outra instância.
- O crate Tauri continua fora do `verify.sh`; o roteiro cobre os 4 checks manuais.

## Out of Scope

- `enable`/linger da unit; persistência após logout.
- Spawn alternativo do daemon sem prova do spike-gate.
- Lembrar a escolha entre sessões (nova `Preference`).
- Formulários dinâmicos por provedor (`config/providers`) e lista dinâmica de provedores.
- Login real com provedor OAuth e runtime real de systemd (seguem `[NV]`; validação em ambiente do operador).
- Mudar a semântica de adoção por porta.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

- **Appetite**: small (Option A do concept; budget, não estimativa).
- **R1**: `.specify/assessments/setup-guidance-and-daemon-lifecycle/decision.md` (`Verdict: go`, `Go scope: conditional`, 7 condições).
- **R4/R7**: ao fim do ciclo, `validate.md` e `release.md` próprios.
