# Decision: Python/C++ nos plugins de shell são obrigatórios?

- **Slug**: shell-plugin-languages
- **Decided**: 2026-12-12
- **Verdict: go** — estreito: Option A (manter Python no GNOME e C++ no Dolphin e registrar o racional por superfície com gatilhos de revisão). Unificar em Rust hoje está rejeitado pela evidência.
- **Artifacts reviewed**: intake.md ✓ | research.md ✓ | problem.md ✓ | concept.md ✓
- **Concept**: .specify/assessments/shell-plugin-languages/concept.md@2026-12-12 (Recommended option: A — Manter as linguagens por loader e registrar o racional)

## Resposta curta ao operador

Python **não é o único** caminho no GNOME (existe loader C nativo), mas é o único **por usuário documentado** mantido hoje; Rust exigiria FFI manual ×3 sem binding. C++ no Dolphin é obrigatório **na prática**: o objeto plugin é uma subclasse C++ de `QObject` e o export genérico de plugin Qt via cxx-qt está declarado não suportado pelo mantenedor. Svelte não roda dentro de manager nenhum — a stack padrão já é dona de tudo que é decisão; os plugins são cascas finas nos loaders de cada ecossistema.

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | adequate | A dúvida é real e recorrente (pergunta do operador); o custo observável é de decisão/manutenção de labs+contratos, não de runtime (research CL-07). |
| Evidence strength | adequate | Contratos de loader/ABI primários nas duas famílias (2+ upstreams independentes) + inventário local repetível; negativos de binding escopados e declarados (CL-01..CL-06). |
| Value vs. inaction | adequate | Não registrar perpetua a pergunta a cada ciclo de shell (intake:14); registrar custa um artefato curto — custo do split medido em CL-07 (labs/contratos, não runtime). |
| Feasibility / appetite | adequate | Option A é small (documento); as alternativas de troca são large sem caminho suportado (CL-02/CL-05). |
| Strategic fit | adequate | Honestidade de stack: Rust+Svelte onde a plataforma permite decisão própria; linguagens nativas só na borda imposta pelo host (CL-01/CL-04) — sem tocar a fronteira read-only. |
| Risk posture | adequate | Manter o status quo validado em labs reais é o menor risco; proveniência do `.so` Dolphin segue `[NV]` nomeada (CL-08); bindings futuros são o gatilho do item 10. |

**Trava do `go` conferida item a item**: ① Problem validity adequate ✓ · ② Evidence strength adequate ✓ · ③ `Recommended option: A ≠ none` ✓ → trava satisfeita para o escopo estreito. Nenhum critério repousa só em `[NV]`/`[INF]`: os negativos de binding são `[EV]`/`[MT]` escopados com fontes e data.

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Manter Python (Nautilus/Nemo/Caja) | ADOPT | A | A | A | A | Único caminho por usuário; 1 arquivo p/ 3 managers, 30 testes no gate. |
| 2. Manter C++ (Dolphin overlay+ações) | ADOPT | A | A | A | A | Contrato Qt/KF é objeto C++; lab verde nos dois plugins. |
| 3. Registrar o racional por superfície (+gatilhos) | ADAPT | A | A | M | A | É o entregável do go: fecha a pergunta com evidência e data de revisão. |
| 4. Rust nativo GNOME (cdylib×3) | REJECT | B | B | M | B | Sem binding mantido p/ API atual; `InfoProvider` sem exemplar; install só em dir de sistema. |
| 5. Rust Dolphin via cxx-qt | REJECT | B | B | M | B | Export genérico não suportado pelo mantenedor (#1433 QML; extrapolação KIO `[INF]`) + construtores KF `[NV]`. |
| 6. Servicemenus substituindo o plugin Dolphin | REJECT | A | B | B | M | Ações fixas sem gating e zero emblemas — regressão contra a spec 005 entregue. |
| 7. Scripts Nautilus substituindo providers | REJECT | A | B | B | M | Sem emblemas; sem parâmetros em pastas remotas; status vivo `[NV]`. |
| 8. Migrar GNOME p/ C nativo | REJECT | B | M | B | B | Troca Python por C e continua multi-linguagem, com instalação privilegiada. |
| 9. Helper Rust via `Exec` atrás de servicemenus | DEFER | M | M | B | M | Só faria sentido se o plugin saísse — servicemenus já foram rejeitados como substitutos. |
| 10. Revisitar se bindings amadurecerem | DEFER | A | M | A | M | Gatilhos nomeados: gir Nautilus-4 mantido, export cxx-qt suportado, exemplar `InfoProvider` Rust. |

Legenda: V=viabilidade operacional-local · P=possibilidade/feasibility · D=desejabilidade/value (teste JTBD) · I=interesse/porteiro estratégico; notas A=alta, M=média, B=baixa.

Contagem: 10 itens — ADOPT 2, ADAPT 1, DEFER 2, REJECT 5 (DEFER/AVOID/REJECT = 7).
Divergência DEFER×go (justificativa única): os itens DEFER ficam fora do escopo do go (registrar+manter) e não bloqueiam o handoff.

## Verdict & Rationale

**go estreito e condicional** para a Option A. A pergunta pressupunha talvez imposição preguiçosa; a evidência mostra imposição de ecossistema nas duas bordas: GNOME carrega por usuário só via loader Python (o nativo é `.so` em dir de sistema, e Rust nele exigiria FFI próprio ×3 sem binding), e Dolphin só carrega objeto C++ `QObject` via factory KF (cxx-qt gera a subclasse, mas o export de plugin está quebrado/não suportado pelo mantenedor). O núcleo decisório já é Rust+Svelte; Python/C++ somam ~1k linhas de casca validada em labs reais. O entregável é o racional escrito com gatilhos — não uma reescrita. NC-2 (objetivo) resolve-se aqui: sem evidência de dor de manutenção além da pergunta, o compromisso é documentar, não migrar.

## If needs-clarification

N/A — NC-1/NC-3 respondidas com fonte; NC-2 resolvida pela escolha do escopo acima.

## If go — Handoff to `/speckit.specify` (R1: exige `Verdict: go` neste arquivo + gatilho do operador)

- **Problem**: três linguagens sem racional registrado; a pergunta reabre a cada ciclo de shell.
- **Chosen approach**: Option A — manter Python (GNOME) e C++ (Dolphin) e registrar o racional por superfície (loader → linguagem → alternativa rejeitada → gatilhos de revisão).
- **In scope**: artefato curto no repo (nota/ADR em `shell_integration/` ou AGENTS) cobrindo as duas famílias, o custo medido do split e os gatilhos da matriz item 10.
- **Out of scope**: qualquer reescrita de plugin, mudança de entrega (embutido/payload), servicemenus/scripts como substitutos, exceção nova a `unsafe_code`.
- **Success metrics**: leitor encontra em ≤1 artefato a resposta por superfície com as fontes do research; nenhum comportamento muda.
- **Carried-forward open questions**: proveniência/build do `.so` Dolphin em release (`[NV]` herdado, dívida separada); rota PyO3 não investigada (`[NV]`); bindings futuros (item 10 dispara reavaliação, não ação automática).
