# Idea Research: condução guiada do setup e ciclo de vida do daemon no rcloneDI

- **Slug**: setup-guidance-and-daemon-lifecycle
- **Created**: 2026-12-17
- **Evidence confidence (overall)**: medium

  (Código/specs locais: high, tudo `[EV]`; runtime real de daemon/systemd e login OAuth real: `[NV]`; demanda do usuário: só voz do operador, sem telemetria nem tickets.)

## Camada por eixo (pergunta · responsável · NCs · destino)

| Eixo | Pergunta decisória | Responsável | NCs | Destino/classe |
|---|---|---|---|---|
| `persistencia-daemon` | Se o daemon sobrevive ao fechamento, o que quebra e o que melhora? | subagente · `sources/persistencia-daemon.md` | NC-2 | respondida com fonte; a semântica (perguntar/lembrar/habilitar) é decisão de shape (C2) |
| `systemd-ausente` | Qual condução é honesta sem spawn não provado? | subagente · `sources/systemd-ausente.md` | NC-1 | respondida com fonte; o nível de condução é decisão de shape (C2) |
| `oauth-guiado` | O que falta para OAuth sem terminal nem segredo colado? | subagente · `sources/oauth-guiado.md` | NC-3 | respondida com fonte: wizard já shipped; residual = estados/cleanup; login real `[NV]` não-carregante (vira condição) |
| `restricoes-e-premortem` | O que derruba as três mudanças? | subagente · `sources/restricoes-e-premortem.md` | NC-1..3 (transversal) | respondida com fonte |

Selos usados: `[EV]` verificado na fonte · `[EV-mirror]` republicação da mesma origem · `[NV]` não verificado · `[INF]` inferência-síntese.

## Users & Demand

- **Voz do operador (diretiva, não telemetria)**: "orientar/guia a configuração corretamente ao invés de falhar e sair" e "perguntar se deseja persistir ao fechar ou não" — [source: intake.md, voz `operador`] (confidence: medium; desejo declarado, não comportamento observado).
- **Quem toca cada beco**: pessoa sem `systemd --user` (container, WSL, distro sem systemd, sessão mínima), pessoa criando remote OAuth fora dos 5 provedores hardcoded, e qualquer pessoa que fecha o app e não sabe se o daemon continua ou morre — [source: sources/systemd-ausente.md, sources/oauth-guiado.md] combinado com `[INF]` sobre frequência (confidence: high para o comportamento, low para a frequência; nenhuma telemetria existe).
- **Systemd**: hoje a falha tem código fechado e mensagem nomeada (`systemd_unavailable`), o comando manual aparece em texto, não há botão de copiar, o botão "Subir daemon" continua ofertado mesmo quando systemd não existe, e "Parar daemon" pode reportar `not_running` como falso sucesso — [source: sources/systemd-ausente.md §1,3] (confidence: high).
- **OAuth**: o wizard já foi entregue (PR #623; `STATE.md:42,45`; T009–T011 `[x]`), mas a UI mostra código cru sem orientação, a `authUrl` não é copiável quando o browser falha, e porta 53682 ocupada cai em `transport` genérico — [source: sources/oauth-guiado.md §1,5] (confidence: high).
- **Daemon**: fechar o app encerra silenciosamente o daemon que o app subiu nesta sessão; não há pergunta nem teste do hook de fechamento — [source: sources/persistencia-daemon.md §1-2] (confidence: high).
- **Correção de captura**: "wizard OAuth ainda não entregue" (intake) está desatualizado; o repositório atual o tem shipped. `T008` segue `[ ]` e o cabeçalho da spec diz "Draft", ambos bookkeeping stale, não estado real.

## Prior Art

- **A própria spec 010** nasceu do assess `zero-terminal-setup-ui` (go estreito/condicional) e entregou binário+credencial+daemon+wizard; a tranche 2 foi fechada no ciclo 197 (PR #623) com validação PASS-mock/fake+spike e login real `[NV]` — [source: .specify/assessments/zero-terminal-setup-ui/decision.md; specs/010-zero-terminal-setup/converge.md:40-45; .specify/validations/zero-terminal-setup/validate.md:15] (confidence: high).
- **A decisão de parar ao fechar é deliberada e foi endurecida**: emenda pós-ACR PR #621 B1 fixou `start` sem `enable`, hook de fechamento e adoção sem matar daemon manual; `converge.md:18` chegou a registrar "sobrevive ao fechamento" e `converge.md:34` a declarou superseded — [source: specs/010-zero-terminal-setup/spec.md:67; converge.md:18,34] (confidence: high).
- **No ecossistema rclone**, `rcd` é tipicamente um serviço persistente e GUIs são clientes; o servidor OAuth local sempre usa `127.0.0.1:53682` sem porta alternativa — [source: https://rclone.org/commands/rclone_rcd/; https://raw.githubusercontent.com/rclone/rclone/master/lib/oauthutil/oauthutil.go] (confidence: high).
- **Assess anterior já tinha eixo `oauth-guiado`**: as peças do RC (`config/create` com `opt`, `config/providers`, `oauthstatus`) já eram conhecidas; o que faltava era orquestração E2E no produto, agora entregue na borda mock/fake — [source: .specify/assessments/zero-terminal-setup-ui/sources/oauth-guiado.md] (confidence: high).

## Market & Context

- **Alternativas de quem fica sem systemd**: terminal com `rclone rcd --rc-user/--rc-pass` + arquivo de credencial, ou adotar um daemon já rodando na porta. O app já documenta isso (README) e já adota por porta. `[EV]`
- **Custo de não fazer**: a pessoa sai do app para o terminal exatamente no caso que a spec 010 queria eliminar, ou para o app achando que o daemon sobrevive e ele morre. Nenhum dado de frequência existe. `[NV]` frequência.
- **Exposição**: RC equivale a execução de código como o usuário do rclone (`core/command`, `config/dump`, escrita de arquivos) — quanto mais tempo o daemon fica de pé, maior a janela; a credencial em claro fica num envfile `0600` enquanto o daemon existe. [source: https://rclone.org/rc/ §Security; sources/persistencia-daemon.md §4] `[EV]` + `[INF]`.

## Data & Constraints

- **FR-004/SC-002 da spec 010 proíbem persistência**: daemon da sessão para no fechamento; unit nunca `enable`; adotado nunca é morto — [source: spec.md:22,67,82] `[EV]` ⇒ a diretiva "perguntar ao fechar" exige emenda da spec antes de implementar.
- **Constituição VII + ADR 0008**: `Preference` tem 6 chaves; nova chave exige emenda; o app Tauri nem usa `FileStateStore`; `localStorage` só para tema e dispensa (exceção controlada) — [source: .specify/memory/constitution.md:48; docs/adr/0008-...:7,13-16; libs/domain/src/model.rs:311-319; libs/infra/src/storage/file_state_store.rs:19-26] `[EV]` ⇒ "lembrar a escolha" é caro; "perguntar sem lembrar" não exige chave.
- **Duas instâncias e posse**: não há single-instance; a flag "subi nesta sessão" é process-local e a unit é global — [source: sources/persistencia-daemon.md §3] `[INF]`.
- **Hook de fechamento**: hoje síncrono e silencioso; um diálogo exigiria `CloseRequested` + `prevent_close`, UI nova e testes nos dois modos — [source: sources/persistencia-daemon.md §5] `[INF]`.
- **Sem systemd**: a spec fixa falha fechada com mensagem nomeada + caminho manual; spawn alternativo exige prova do spike-gate (órfão, porta, parada, singleton, segredo fora de argv/env) — [source: spec.md:57,67,89; plan.md:28,55; clarify.md:14-15] `[EV]`.
- **Tauri e modos**: três registrações obrigatórias; pré-flight expõe só diagnóstico + 4 ações; guardião de paridade de handlers; o crate Tauri fica fora do `verify.sh` — [source: sources/restricoes-e-premortem.md §3b,5] `[EV]`.
- **Segredos**: credencial `0600`, nunca em payload/UI/log/argv/env do filho; envfile da unit; redação de `auth_url`/token em DTO e UI — [source: constitution.md:62-63; daemon.rs:11-12,184-188; model.rs:350-359] `[EV]`.
- **OAuth**: sessão singleton; `continue` bloqueante; timeout dedicado 600s vs IO 5s; porta 53682 fixa; spike contra rclone 1.75.2 stock enquanto o binário pinado é o fork 1.76.0-beta — [source: sources/oauth-guiado.md §4,6] `[EV]` + `[NV]` versão-alvo.
- **Runtime real segue não provado**: supervisão systemd real, download ponta-a-ponta, WebKitGTK real — [source: .specify/memory/STATE.md bloco atual; AGENTS.md "Known [NV]"] `[NV]`.

## Evidence Against the Idea

- **Persistência contradiz critério de sucesso escrito** (SC-002) e a emenda B1 pós-ACR: mudá-la é emenda de spec, não polish. Riscos concretos: daemon órfão após crash/SIGKILL com envfile de segredo em claro; ambiguidade entre "sobrevive ao fechar" e "sobrevive ao logout" (sem `[Install]`/linger não há restart de login, então prometer persistência sem habilitar a unit pode enganar); duas instâncias do app disputando posse; diálogo de fechamento adiciona modal complexity a um hook hoje silencioso e testado só por código. [sources/persistencia-daemon.md; sources/restricoes-e-premortem.md §6]
- **Guiar systemd "demais"**: a spec já fixa o caminho manual como saída honesta; alternativa de spawn é REJECT sem prova; o ganho real pode ser só enriquecer texto e corrigir falso sucesso. [sources/systemd-ausente.md §6]
- **OAuth**: o pedido principal ("wizard") já está entregue; o residual pode ser pequeno (authUrl copiável, código para 53682, cleanup no timeout/fechamento). Formulários por provedor e login real são escopo maior; o spike de OAuth foi contra versão diferente do binário pinado. [sources/oauth-guiado.md §6]
- **Preferência lembrada** exigiria emenda constitucional (VII) ou fiação do `FileStateStore` em ciclo próprio — custo desproporcional a um prompt de fechamento. [sources/restricoes-e-premortem.md §1-3]

## Gaps & Open Questions

- [NEEDS CLARIFICATION: NC-1 — nível de condução quando `systemd --user` falta (texto enriquecido + copiar vs ação executável)]. Fatos respondidos; a escolha é de shape.
- [NEEDS CLARIFICATION: NC-2 — semântica da persistência (perguntar sempre vs lembrar; só app vs login)]. Fatos respondidos; a escolha é de shape.
- [NEEDS CLARIFICATION: NC-3 — escopo OAuth residual (estados/cleanup vs formulários por provedor)]. Fatos respondidos; a escolha é de shape.
- `[NV]` runtime real de systemd e do daemon no produto (STATE.md) — não-carregante para a decisão, vira condição de validação.
- `[NV]` login real de OAuth com provedor (exige conta/cliente do operador) — não-carregante, vira condição/fora de escopo.
- `[NV]` frequência de hosts sem `systemd --user` — assumption.
- `[NV]` re-spike do wizard contra o fork 1.76 pinado.
- Bookkeeping stale: `T008 [ ]`, cabeçalho "Draft" da spec 010, README:30 ("never installs anything…"), `converge.md:18` superseded.

## Disposição provisória (formato do decide; será revalidada no shape/decide)

V=viabilidade operacional-local · P=possibilidade/feasibility · D=desejabilidade (teste JTBD) · I=interesse estratégico. A=alta, M=média, B=baixa.

| # | Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|---|
| 1 | OAuth: exibir `authUrl` copiável quando o browser falha | ADAPT | A | A | A | M | `open_failed` hoje só tem botão; texto copiável é barato e honesto. |
| 2 | OAuth: código fechado + orientação para 53682 ocupada/bloqueada | ADAPT | A | A | M | M | FR-008 pede código fechado; hoje cai em `transport` genérico. |
| 3 | OAuth: `oauthstop` + limpeza do remote parcial no timeout e no fechamento | ADAPT | A | M | M | M | Timeout de 600s deixa sessão e remote parcial para trás (cleanup só no cancel). |
| 4 | OAuth: formulários dinâmicos por provedor via `config/providers` | DEFER | M | A | M | M | FR-007 parcial; escopo maior, sem bloqueio do núcleo. |
| 5 | OAuth: teste de login real com provedor no gate | DEFER | B | M | M | B | Exige conta/cliente do operador; validação ambientada, não gate local. |
| 6 | Systemd: sondar antes de ofertar o botão + corrigir falso sucesso do stop | ADOPT | A | A | A | M | Botão ofertado sem systemd repete a falha; stop mente `not_running`. |
| 7 | Systemd: comandos copiáveis + explicação por causa na UI | ADAPT | A | A | M | M | Texto `<pre>` sem copiar é o residual de condução. |
| 8 | Systemd: spawn alternativo supervisionado | REJECT | B | B | B | B | Derruba FR-004 sem prova do spike-gate; caminho manual já é a saída honesta. |
| 9 | Daemon: perguntar ao fechar "manter rodando?" (sessão, default parar) | ADAPT | A | M | M | M | Atende a diretiva sem nova chave; exige emenda da spec 010. |
| 10 | Daemon: lembrar a escolha numa 7ª `Preference` | DEFER | M | M | M | B | Exige emenda VII + fiação do FileStateStore; não é pré-requisito de 9. |
| 11 | Daemon: habilitar a unit no login (`enable`/linger) | REJECT | M | A | B | B | Contraria SC-002; "persistir ao fechar" ≠ "persistir ao logout" e a UI não pode enganar. |

## Sources

Locais (lidos pelos subagentes de evidência em 2026-12-17):
- `.specify/assessments/setup-guidance-and-daemon-lifecycle/sources/{persistencia-daemon,systemd-ausente,oauth-guiado,restricoes-e-premortem}.md`
- `specs/010-zero-terminal-setup/{spec,plan,tasks,converge,analyze,clarify}.md`; `.specify/validations/zero-terminal-setup/validate.md`
- `.specify/assessments/zero-terminal-setup-ui/{decision.md,sources/oauth-guiado.md}`
- `libs/infra/src/rc/{daemon.rs,http_client.rs,provision.rs}`; `libs/domain/src/{model.rs,error.rs,ports.rs}`; `libs/infra/src/storage/file_state_store.rs`
- `apps/desktop/src-tauri/src/{main.rs,state.rs,commands/setup.rs,commands/remotes.rs,commands/oauth.rs,build.rs}`; `apps/desktop/src/lib/{api,stores,components,tests}`
- `.specify/memory/{constitution.md,STATE.md}`; `docs/adr/0006-…,0007-…,0008-…`; `AGENTS.md`; `README.md`; `CHANGELOG.md`

Externas (host público https necessário à pergunta de eixo; ramo `necessary`):
- `https://rclone.org/rc/` (host: rclone.org, policy: necessary)
- `https://rclone.org/commands/rclone_rcd/` (host: rclone.org, policy: necessary)
- `https://rclone.org/commands/rclone_config_create/` (host: rclone.org, policy: necessary)
- `https://rclone.org/drive/` (host: rclone.org, policy: necessary)
- `https://raw.githubusercontent.com/rclone/rclone/master/lib/oauthutil/oauthutil.go` (host: raw.githubusercontent.com, policy: necessary; mesma origem do projeto rclone)
