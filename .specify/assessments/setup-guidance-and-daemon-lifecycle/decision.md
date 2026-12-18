# Decision: condução guiada do setup e pergunta de persistência do daemon

- **Slug**: setup-guidance-and-daemon-lifecycle
- **Decided**: 2026-12-17
- **Verdict**: go
- **Go scope**: conditional
- **Artifacts reviewed**: intake.md | research.md | problem.md | concept.md
- **Concept**: `.specify/assessments/setup-guidance-and-daemon-lifecycle/concept.md@2026-12-17`

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | adequate | Becos reais ancorados em código (`systemd_unavailable` repetível, códigos OAuth crus, cleanup só no cancel); a persistência é diretiva declarada do operador e contraria SC-002 escrito, exigindo emenda. |
| Evidence strength | adequate | Toda afirmação carregante está `[EV]` em fonte local; runtime real de systemd/daemon e login OAuth real são `[NV]` nomeados como condições, nunca fatos. |
| Value vs. inaction | adequate | Corrige becos óbvios a custo pequeno; manter o daemon tem trade-off de janela de exposição RC, por isso o default é parar. |
| Feasibility / appetite | strong | Option A é small: texto guiado, sonda, código fechado, cleanup, diálogo de fechamento — sem spawn, sem `enable`, sem chave nova. |
| Strategic fit | adequate | Alinha com a direção zero-terminal e com a diretiva; a parte de persistência exige emenda deliberada da spec 010 e respeita VII ao não criar chave. |
| Risk posture | adequate | Riscos nomeados (órfão, envfile de segredo, duas instâncias, plumbing do fechamento, crate Tauri fora do gate, OAuth singleton) e mitigáveis por condições verificáveis. |

## Verdict & Rationale

`go` condicional: a trava do go está satisfeita item a item (Problem validity `adequate`; Evidence strength `adequate`; conceito recomendado presente, `Recommended option ≠ none`) e o risco residual é mitigável por condições verificáveis no specify, com mudança reversível. O funil mostrou que o wizard OAuth **já está shipped** (a captura que o dava como pendente estava desatualizada) e que a persistência do daemon **contraria de frente** FR-004/SC-002 da spec 010: por isso o escopo recomendado é a condução honesta (OAuth residual, systemd, falso sucesso) mais a pergunta de fechamento com default parar, mediante emenda da spec. Lembrar a preferência e formulários por provedor ficam `DEFER`; habilitar a unit no login e spawn alternativo ficam `REJECT`.

## Conditions (para Go scope conditional)

1. **Emenda da spec 010** (FR-004/SC-002) aprovada antes de implementar a pergunta de persistência; default "parar"; "manter" limitado a até o logout; unit nunca `enable`.
2. **Nenhuma chave nova** em `Preference` ou `localStorage` para lembrar a escolha (a pergunta é por sessão); se o operador quiser lembrar, exige emenda VII + fiação do `FileStateStore` em ciclo próprio.
3. **OAuth**: código fechado próprio para porta 53682 ocupada; `authUrl` copiável quando abrir o browser falhar; `oauthstop` + limpeza do remote parcial no timeout e no fechamento; testes cobrindo esses caminhos.
4. **Systemd**: sondar disponibilidade antes de ofertar "Subir daemon"; corrigir o falso sucesso do "Parar daemon"; comandos manuais copiáveis.
5. **Nenhum spawn alternativo** do daemon sem prova do spike-gate (`REJECT` mantido).
6. **Crate Tauri** verificado no roteiro (4 checks manuais) e guardião de paridade de modos preservado.
7. **Login real de OAuth e runtime systemd real** seguem `[NV]`: validação em ambiente do operador; não bloqueiam este go.

## Disposition Matrix

V=viabilidade operacional-local · P=possibilidade/feasibility · D=desejabilidade (teste JTBD) · I=interesse estratégico. A=alta, M=média, B=baixa.

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1 OAuth: `authUrl` copiável quando o browser falha | ADAPT | A | A | A | M | `open_failed` hoje só tem botão; texto copiável é barato e honesto. |
| 2 OAuth: código fechado + orientação para 53682 ocupada/bloqueada | ADAPT | A | A | M | M | FR-008 pede código fechado; hoje cai em `transport` genérico. |
| 3 OAuth: `oauthstop` + limpeza do remote parcial no timeout e no fechamento | ADAPT | A | M | M | M | Timeout de 600s deixa sessão e remote parcial para trás (cleanup só no cancel). |
| 4 OAuth: formulários dinâmicos por provedor via `config/providers` | DEFER | M | A | M | M | FR-007 parcial; escopo maior, sem bloqueio do núcleo. |
| 5 OAuth: teste de login real com provedor no gate | DEFER | B | M | M | B | Exige conta/cliente do operador; validação ambientada, não gate local. |
| 6 Systemd: sondar antes de ofertar o botão + corrigir falso sucesso do stop | ADOPT | A | A | A | M | Botão ofertado sem systemd repete a falha; stop mente `not_running`. |
| 7 Systemd: comandos copiáveis + explicação por causa na UI | ADAPT | A | A | M | M | Texto `<pre>` sem copiar é o residual de condução. |
| 8 Systemd: spawn alternativo supervisionado | REJECT | B | B | B | B | Derruba FR-004 sem prova do spike-gate; caminho manual já é a saída honesta. |
| 9 Daemon: perguntar ao fechar "manter rodando?" (sessão, default parar) | ADAPT | A | M | M | M | Atende a diretiva sem nova chave; exige emenda da spec 010. |
| 10 Daemon: lembrar a escolha numa 7ª `Preference` | DEFER | M | M | M | B | Exige emenda VII + fiação do FileStateStore; não é pré-requisito de 9. |
| 11 Daemon: habilitar a unit no login (`enable`/linger) | REJECT | M | A | B | B | Contraria SC-002; "persistir ao fechar" ≠ "persistir ao logout" e a UI não pode enganar. |

Contagem: DEFER 3 · AVOID 0 · REJECT 2 · ADAPT/ADOPT selecionados 6. A disposição geral (`go`) segue o mapeamento-padrão porque os itens selecionados são ADAPT/ADOPT; nenhum DEFER/AVOID/REJECT é selecionado.

## If go — Handoff to `/speckit.specify`

- **Problem**: becos sem saída no setup (systemd ausente, OAuth interrompido) e destino incerto do daemon ao fechar.
- **Chosen approach**: Option A — condução honesta + pergunta ao fechar (sessão, default parar, sem lembrar, sem `enable`).
- **In scope / out of scope**: dentro = itens 1,2,3,6,7,9 com as 7 condições; fora = 4,5,8,10,11 (DEFER/REJECT acima).
- **Success metrics**: orientação para todo código exposto; pergunta no fechamento com adoção na próxima abertura; sem falso sucesso no stop; cleanup de OAuth interrompido; testes e crate Tauri no roteiro; nenhum segredo novo.
- **Carried-forward open questions**: mapeamento exato do 53682 para código fechado; desenho do diálogo de fechamento nos dois modos; texto da emenda FR-004/SC-002; re-spike da versão-alvo do OAuth (fork pinado) como validação.
