# Deviation Governance — como a stack HQ espera registrar desvios

- **Slug**: `minimal-stack-deviations` · **Eixo**: deviation-governance (research evidence, sem decisão)
- **Decisional question**: como a governança da stack MDMV HQ espera que desvios sejam registrados/justificados, e que forma mínima um register de desvios deve ter neste repo?
- **Data**: 2026-12-12 · **Método**: leitura local read-only com âncoras `file:line`; nenhum URL externo consultado neste eixo.

## Declaração de família de autoridade

Todas as fontes abaixo pertencem à **mesma família HQ** (STACK HQ, AGENTS HQ/portfólio, constituição/AGENTS/ADRs/specs deste satélite). Não há corroboração independente entre elas; concordância entre STACK e AGENTS HQ é coerência interna da mesma autoridade, não evidência externa. `[EV]` confiança alta (declaração de método).

## Fontes primárias lidas

1. `/home/luis/development/MDMV/STACK_TECNOLOGICA_MDMV.md` (101 linhas, lido integralmente) `[EV]`
2. `/home/luis/development/MDMV/AGENTS.md` · `/home/luis/development/MDMV/projetos/AGENTS.md` `[EV]`
3. Worktree `AGENTS.md`, `.specify/memory/constitution.md`, `docs/adr/0001`–`0006`, `specs/002`–`004`, assess `shell-plugin-languages/decision.md` + `research.md`, assess `overlay-python-delivery/decision.md`, intake deste assess `[EV]`

## 1. O que a STACK HQ prescreve (e o que ela não prescreve)

- A STACK é normativa e prevalece sobre manuais legados: "Fonte da verdade para escolhas tecnológicas" (`STACK_TECNOLOGICA_MDMV.md:4-6`). `[EV]` alta
- Princípios de justificativa reutilizáveis: YAGNI/KISS (`STACK_TECNOLOGICA_MDMV.md:14`), adaptador obrigatório — trocar tecnologia = trocar adaptador sem tocar domínio (`STACK_TECNOLOGICA_MDMV.md:16,36`), e "não reinventar a roda" com critérios FOSS/Rust-ou-Go/manutenção (`STACK_TECNOLOGICA_MDMV.md:17`). `[EV]` alta
- **Go (exceção)**: "apenas onde Rust não couber — biblioteca oficial Go-first, integração imposta por terceiro ou legado Go em transição. Toda exceção requer justificativa escrita no ADR do projeto; Go não vira padrão" (`STACK_TECNOLOGICA_MDMV.md:42`). `[EV]` alta
- **Python (ressalvas fortes)**: "só para raras exceções de prototipagem e quando não há alternativa Rust/Go razoável no prazo. Não é runtime de produção padrão, não entra em serviço crítico, ambiente isolado e versão fixada; uso registrado como dívida técnica com plano de migração no ADR do projeto" (`STACK_TECNOLOGICA_MDMV.md:44`). `[EV]` alta
- **Shell não é desvio quando é só orquestração**: "`bash` aceito para build/deploy, hooks, glue de CI e manutenção. Scripts curtos e determinísticos; lógica de negócio nunca em shell" (`STACK_TECNOLOGICA_MDMV.md:43`). `[EV]` alta
- **Persistência**: PostgreSQL único canônico; "Não adicionar SQLite… por conveniência" (`STACK_TECNOLOGICA_MDMV.md:48`); extensões condicionais com gatilho explícito — PostGIS "quando geolocalização é pilar central", pgvector "quando há embeddings" (`STACK_TECNOLOGICA_MDMV.md:50`); "SQLite: removido do padrão. Necessidade real de operação offline decide-se por ADR de projeto — nunca por padrão" (`STACK_TECNOLOGICA_MDMV.md:52`). `[EV]` alta
- Baseline deste repo na STACK: Rust padrão no domínio (`STACK_TECNOLOGICA_MDMV.md:40`), Svelte 5 Runes obrigatório + Tailwind v4 + Tauri v2 (`STACK_TECNOLOGICA_MDMV.md:73-76`). `[EV]` alta
- **Ausência**: nas 101 linhas lidas, não há seção de "register de desvios", tabela central de exceções ou formulário único para desvios; as três cláusulas de ADR acima (Go/Python/SQLite) são os únicos mecanismos nomeados. Busca textual por `justificativa escrita|ADR do projeto|dívida técnica|decide-se por ADR` retornou só essas ocorrências. `[EV-mirror]` confiança média (escopado ao arquivo e aos termos buscados; sinônimos não varridos não são provados ausentes).

## 2. Como HQ/AGENTS registram exceções na prática (precedentes de forma)

- Ordem de autoridade HQ: constituição HQ → STACK → estratégia → design → `projetos/AGENTS.md` → AGENTS do subrepo; constituição **ratificada** de subrepo supera seu AGENTS, rascunho não (`/home/luis/development/MDMV/AGENTS.md:18`). `[EV]` alta
- **Exceção nomeada inline em AGENTS**: "Persistence is SQLx + PostgreSQL, no ORM; SQLite only via ADR. Named exception: `projetos/aroeira-ce` uses SeaORM 2.0.0-rc.38 + SQLite (`projetos/aroeira-ce/Cargo.toml`) — a documented deviation, not a license to add ORM elsewhere" (`/home/luis/development/MDMV/AGENTS.md:123`); repetida como índice em `:40` e `:99`. Nenhuma ADR é citada para essa exceção nos trechos lidos. `[EV]` alta
- **Exceção escopada em código**: `crsdd-fabro` usa `#![expect(unsafe_code, reason = "T011 requires POSIX signal(2) handlers…")]` sobre o forbid, "because std has no safe signal binding and only async-signal-safe calls are allowed inside the handler" (`/home/luis/development/MDMV/AGENTS.md:120`). `[EV]` alta
- **Híbrido one-line + ADR**: stack de IA congelada — mudanças são "one line in `stack.md` plus an ADR" (`/home/luis/development/MDMV/AGENTS.md:103,165`); `projetos/AGENTS.md:7` registra que a exceção documentada em `MDMV-AI-Stack/stack.md` "não substitui a stack tecnológica de produto". `[EV]` alta
- **Hazard inline, sem registro formal**: Bun só no CI da flora registrado como "Exception hazard" em Runtime/Tooling Preferences, com os dois lockfiles rastreados (`/home/luis/development/MDMV/AGENTS.md:163`). `[EV]` alta
- `projetos/AGENTS.md:45-47` permite regra local mais estrita e registra layout intencional `crates/` (não Aroeira) como regra operacional; `:69` veda reescrever layout legado sem tarefa explícita de migração. `[EV]` alta
- `[INF]` confiança média: a prática HQ observada é **distribuída** — cláusula na STACK manda ADR por tecnologia (Go/Python/SQLite), AGENTS HQ/portfólio carrega exceções nomeadas inline com âncora de pin/escopo, e cada repo pode endurecer no seu AGENTS/constituição. Não foi encontrado um "deviation register" central no portfólio lido. `[MT]` confiança baixa para a afirmação portfólio-inteiro (só os arquivos acima foram lidos).

## 3. Registros já existentes neste repo

### AGENTS.md (prosa inline, sem ADR citado)

- Árvore legada Python/GTK ignorada e fora de `verify.sh`; `shell_integration/` C++/Qt/CMake "active but also outside the gate — build it only with its own CMake, never expect verify.sh coverage" (`AGENTS.md:5`). `[EV]` alta
- Tailwind v4 "normative in the stack but not wired — don't add it casually" (`AGENTS.md:47`): desvio registrado como proibição, sem gatilho de revisão. `[EV]` alta
- `verify.sh` não cobre o crate Tauri (workspace separado; comandos próprios listados) (`AGENTS.md:59-66`); pins exatos Rust/Tauri/CI "must stay in sync… Don't bump pins casually" (`AGENTS.md:79`); npm-only (`AGENTS.md:80`); scripts lab opt-in "never part of the default gate" (`AGENTS.md:81`). `[EV]` alta
- Exceção única escopada em código: manifest check em `build.rs` é exceção à proibição de `.unwrap()/.expect()` (`AGENTS.md:85`) — espelha o precedente `crsdd-fabro` do §2. `[EV]` alta

### Constituição (autoridade acima de AGENTS)

- Hierarquia: constituição → STACK → `spec.md`/`plan.md` → ADRs → `AGENTS.md`; "a exceção de egui depende de ADR e não autoriza substituir a GUI principal" (`constitution.md:80`). `[EV]` alta
- Workspace adaptado lista egui confinado "conforme ADR 0003", provider Kotlin e ausência de backend (`constitution.md:71`); VII veda banco local/SQLite/Postgres/ORM/IdP neste cliente (`constitution.md:48`). `[EV]` alta
- Emendas exigem PR, SemVer, changelog e revisão de conformidade; violação MUST ajusta artefatos, nunca dilui a regra (`constitution.md:82`). `[EV]` alta

### ADRs 0001–0006 (forma pesada já estabelecida)

Template repetido Contexto/Decisão/Consequências/Alternativas rejeitadas/Evidência/Data-Status em todos (`docs/adr/0001-stack-tecnologica.md:1-60`, `docs/adr/0002-persistencia-e-identidade.md:1-63`, `docs/adr/0003-status-bar-egui.md:1-63`).

- egui é "exceção documentada por ADR", restrita a status bar (ADR 0001 `:7-9`); justificativas numeradas e confinamento na Decisão (ADR 0001 `:19`); fronteiras e risco "spike virar produto… mitigado… por esta ADR" (ADR 0003 `:13-19,33`). `[EV]` alta
- ADR 0002 exerce a cláusula da STACK §4 e declara: "exerce a cláusula de decisão por projeto da §4 e delimita o que conta como 'estado de aplicação' neste cliente" (ADR 0002 `:13`); Zitadel só com nova ADR se surgir gestão remota (`:21`); SQLite/ORM rejeitados por conveniência (`:46-47`). `[EV]` alta
- ADR 0005 "registra a exceção controlada que torna a projeção legítima" contra leitura literal de VII/ADR 0002 (`docs/adr/0005-projecao-efemera-de-overlay.md:7`); daemon residente "exigiria nova ADR" (`:16`). ADR 0006: memória entre launches "exigiria um segundo store local, adiado até uma ADR" (`docs/adr/0006-memoria-de-dispensa-de-integracoes.md:5`). `[EV]` alta
- `[INF]` confiança alta: neste repo, desvio que **contraria** constituição/STACK exige ADR; desvio que só **delimita escopo** também foi registrado em ADR 0002/0005/0006, não em prosa solta.

### Specs 003/004 e spec 002 (precedente de registro sem ADR novo)

- Spec 003 implementa o `go` de assess com authority citada na spec e no plano (`specs/003-overlay-python-delivery/spec.md:9,99`; `plan.md:5`); regra de precedência "decided by the operator" registrada em Phase 0 do plano (`plan.md:61-64`). `[EV]` alta
- Spec 004: FR-006 mantém o predicado e declara "registrar esta decisão é parte do requisito" (`specs/004-nautilus-emblem-rendering/spec.md:48`); clarify dispensada porque "a única decisão em aberto… foi resolvida no FR-006 com justificativa; o escopo vem do assess `go`" (`:69`). `[EV]` alta
- Spec 002 (Tailwind): divergência pré-existente registrada como `RESSALVA ACEITA` no Constitution Check (`specs/002-design-system/plan.md:46`), risco R-01 com mitigação "Registrar como dívida pré-existente… reavaliar em ciclo próprio com ADR" (`plan.md:187`), e "Tabela de complexidade vazia por design" (`plan.md:200`); converge mantém "dívida de conformidade Tailwind (R-01/F004) sem ciclo próprio" como pendência aberta (`specs/002-design-system/converge.md:15`). `[EV]` alta

### Assess-mãe `shell-plugin-languages` (precedente mais próximo de um register)

- `go` estreito Option A: manter Python/C++ "e registrar o racional por superfície com gatilhos de revisão" (`.specify/assessments/shell-plugin-languages/decision.md:5`). `[EV]` alta
- Item 3 da matriz: registrar o racional é ADAPT — "É o entregável do go: fecha a pergunta com evidência e data de revisão" (`decision.md:32`); item 10 DEFER com gatilhos nomeados: "gir Nautilus-4 mantido, export cxx-qt suportado, exemplar `InfoProvider` Rust" (`decision.md:39`). `[EV]` alta
- Handoff define a forma: "artefato curto no repo (nota/ADR em `shell_integration/` ou AGENTS) cobrindo as duas famílias, o custo medido do split e os gatilhos da matriz item 10" e sucesso mensurável: "leitor encontra em ≤1 artefato a resposta por superfície com as fontes do research; nenhum comportamento muda" (`decision.md:58-60`). A forma proposta é `loader → linguagem → alternativa rejeitada → gatilhos de revisão` (`decision.md:57`). `[EV]` alta
- Custo de não registrar: "a pergunta recorrente continua sem resposta escrita no repo; cada leitor paga o custo de re-derivá-la" (`.specify/assessments/shell-plugin-languages/research.md:46`); consumidor nomeável é mantenedor/operador e futuros contribuidores (`research.md:35`, confiança medium na fonte). `[EV]` média
- `[NV]` confiança média: busca por termos-gatilho (`cxx-qt|gir Nautilus|InfoProvider` como racional, "gatilho", "review trigger") em `shell_integration/` retornou só usos de API, sem o artefato de racional; a entrega desse artefato **não** foi provada nem refutada neste eixo (READMEs não lidos integralmente).

## 4. NC-1 — escopo de "desvio" (só com destinos sugeridos, sem decisão)

Fontes definem classes distintas que hoje coexistem sem rótulo comum; a decisão deve nomeá-las antes de inventariar:

| Classe sugerida p/ decide | Âncora | Tratamento já prescrito |
|---|---|---|
| Linguagem de runtime de produto fora de Rust+Svelte (Python GNOME, C++ Dolphin, Kotlin SAF) | STACK §3 `:42-44`; constituição `:71` | ADR por tecnologia/cláusula; Python exige plano de migração no ADR |
| Persistência/identidade fora do padrão (SQLite/ORM/IdP/Postgres local) | STACK §4 `:48-52`; constituição `:48` | ADR de projeto; neste repo ADR 0002 já delimitou |
| Camada padrão condicional com gatilho (PostGIS/pgvector na STACK; adapters trocáveis) | STACK `:36,50` | Não é desvio enquanto gatilho/porta forem respeitados `[INF]` média |
| Orquestração shell/build/CI (bash, scripts `scripts/ci/*probe*.sh`, Python de gate SDD) | STACK `:43`; `AGENTS.md:81` | Aceito como glue; exceção só se virar lógica de negócio `[INF]` alta |
| Exceções operacionais de gate/escopo (crate Tauri fora de `verify.sh`, `shell_integration` fora do gate, pins exatos, Tailwind não ligado) | `AGENTS.md:5,47,59-66,79` | Hoje só prosa inline; nenhuma cláusula STACK nomeia o formulário |

- Destinos sugeridos para a definição de escopo (escolha é do decide, não deste eixo): (a) matriz de disposições do `decision.md` deste assess; (b) se virar regra permanente, ADR nova em `docs/adr/` (precedente ADR 0002 `:13`) ou emenda à constituição (`constitution.md:82`, com PR/SemVer/changelog). `[INF]` média
- `[MT]`: o termo "tentativas" do brief do operador não corresponde a nenhum registro de exceção por linguagem/ferramenta encontrado em `AGENTS.md` (busca retornou só "nova tentativa" de UI em specs); significado pretendido segue `[NV]` neste eixo. `[EV-mirror]` média para a ausência em AGENTS.

## 5. NC-2 — forma-objetivo (só com destinos sugeridos, sem decisão)

| Forma candidata | Precedente direto | Destino sugerido |
|---|---|---|
| **Register mínimo 1 artefato** (tabela desvio→superfície→justificativa estrita→gatilho de revisão) | `shell-plugin-languages/decision.md:57-60`: forma `loader→linguagem→alternativa rejeitada→gatilhos`, sucesso "≤1 artefato" | Nota/ADR curto em `shell_integration/` **ou** seção em `AGENTS.md` — ambas opções já autorizadas no handoff (`decision.md:58`) |
| **ADR por desvio** (template completo) | STACK `:42,44,52`; ADR 0001/0002/0003/0005/0006; constituição `:80` | `docs/adr/0007-…` (numeração sequencial existente) |
| **Consolidação inline em AGENTS** (juntar bullets esparsos numa seção) | HQ AGENTS `:120,123,163`; repo `AGENTS.md:5,47,79,81,85` | `AGENTS.md` § Conventions & governance (`:83-89`) |
| **Híbrido tabela-índice + ADR só p/ classes STACK** | HQ `stack.md` one-line + ADR (`/home/luis/development/MDMV/AGENTS.md:165`); spec 002 R-01 aponta "ciclo próprio com ADR" (`plan.md:187`) | Índice em AGENTS/nota apontando ADR por classe Go/Python/SQLite-equivalente |

- `[INF]` confiança média: a tabela do register do brief (desvio, superfície, por que estritamente necessário, gatilho de revisão) mapeia quase 1:1 para a forma já aprovada no assess-mãe (`decision.md:57`) e para o critério de justificativa da STACK §3 (imposição de terceiro / sem alternativa razoável / gatilho explícito).
- `[INF]` confiança média: AGENTS está **abaixo** de ADR na hierarquia deste repo (`constitution.md:80`); um register só em AGENTS não satisfaz, por si, a cláusula "justificativa escrita no ADR do projeto" da STACK para desvios classe-Go/Python/SQLite, mas satisfaz o precedente operacional HQ para exceções nomeadas (§2).

## 6. Evidence Against the Idea (por que um register novo pode virar burocracia)

- A STACK manda ADR por tecnologia específica, não register central (§1; ausência `[EV-mirror]`); um register por cima das ADRs 0001–0006 cria **segunda fonte** que pode divergir das ADRs e dos bullets de AGENTS — risco análogo ao registrado para guia/SSOT em spec 002 (`specs/002-design-system/plan.md:191`, R-05). `[INF]` média
- Os desvios autodeclarados já estão acháveis, só que dispersos: ADRs 0001–0006, `AGENTS.md:5,47,59-81,85`, spec 002 R-01/F004, matriz do assess-mãe. Sem link a partir de AGENTS/constituição, o register repete o destino de registros órfãos (§4 `[MT]`). `[EV]` alta para a dispersão; `[INF]` média para o prognóstico.
- Registrar não resolve: Tailwind foi registrado como R-01/F004 e permaneceu "pendência aberta… sem ciclo próprio" (`specs/002-design-system/converge.md:15,33`) — evidência de que entrada em tabela sem gatilho acionado vira dívida congelada, não conformidade. `[EV]` alta
- Consumidor/gatilho de enforcement não demonstrados: o assess-mãe nomeia mantenedor/futuros contribuidores como leitores (`research.md:35`) e sucesso "≤1 artefato" (`decision.md:60`), mas neste eixo não foi verificado nenhum gate/script que consuma ou confira frescor de um register; ampliar o escopo para tooling (bash/Python de CI) colidiria com o aceite explícito da STACK `:43`. `[NV]` confiança média
- Custo-alvo já medido é baixo: o split Python/C++ soma ~1k linhas contra 3.666 de Rust decisório em overlays (`research.md:46,59`), e o custo real são labs/contratos — trocar linguagem não os elimina; um register que só recataloga pode custar mais que a pergunta que fecha se não poupar re-derivação futura. `[EV]` média (contagens herdadas do assess-mãe, não recontadas aqui)

## 7. Lacunas carregadas

- `[MT]` inventário completo de linguagens/ferramentas fora de Rust+Svelte e necessidade de cada uma — pertence a outros eixos; este eixo só fixa forma/governança.
- `[NV]` artefato de racional do assess-mãe entregue ou não (§3, último bullet).
- `[NV]` se existe consumidor automático (gate/check) para um register neste repo; não verificado em `verify.sh` neste eixo.
- `[MT]` significado de "tentativas" como categoria de exceção (§4).

## Resumo selado

A STACK HQ exige ADR de projeto com justificativa escrita (Go), dívida+migração (Python) e decisão por ADR (SQLite), e aceita shell só como glue; nunca prescreve register central. `[EV]` alta · HQ e este repo já registram desvios em três formas coexistentes — ADR completo, bullet inline em AGENTS e risco/FR em spec — e o assess-mãe aprovou uma quarta, tabela curta por superfície com gatilhos em ≤1 artefato. `[EV]` alta · NC-1/NC-2 seguem para o decide com destinos sugeridos em §4–§5; nenhuma decisão tomada aqui.
