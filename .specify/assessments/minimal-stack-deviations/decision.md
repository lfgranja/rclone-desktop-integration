# Decision: Desvios da stack padrão são mínimos e estritamente necessários?

- **Slug**: minimal-stack-deviations
- **Decided**: 2026-12-12
- **Verdict: go** — estreito: Option A (ADR curta de desvios em tiers A–D + índice em AGENTS, importando todas as exceções documentadas sem grandfather; remoção ativa rejeitada). Nenhuma remoção/reescrita está autorizada por este veredito.
- **Artifacts reviewed**: intake.md ✓ | research.md ✓ | problem.md ✓ | concept.md ✓
- **Concept**: .specify/assessments/minimal-stack-deviations/concept.md@2026-12-12 (Recommended option: A — ADR curta de desvios em tiers + índice em AGENTS)

## Resposta curta ao operador

O mínimo **já é menor do que parece**: fora de Rust+Svelte, o que é shipped (Python 524 + C++ 468 linhas) é estritamente necessário **sob condição** — os loaders GNOME/KDE não têm caminho Rust mantido hoje (recheck 2026-12-12: bindings parados em 2021–22, issue do export cxx-qt aberto). O resto não é necessidade, é conveniência aceita (glue bash/Python de gate, labs como única prova de manager real) ou legado morto por decisão registrada. Restam dívidas para **não** grandfather: 4 contradições `[MT]` (CMake nunca configurado neste host; probes "nunca no gate" rodando no CI-heavy; contagem stale 20-vs-30 na spec 004; Tailwind prescrito e não ligado) e 2 lacunas sem justificativa (necessidade dos pins exatos; proveniência do `.so` em release `[NV]`). A garantia sai como regra auditável: desvio novo só com necessidade ancorada + gatilho, escrito em ADR.

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | adequate | Pedido explícito do operador (`intake.md:14-18`) + contradições `[MT]` ativas entre prosa e árvore (MD-04/MD-06); sem demanda de usuário final alegada. |
| Evidence strength | adequate | Inventário local recontado `[EV]` high (MD-01/MD-03/MD-05) + estados externos re-fetched `[EV]` (MD-02); ausências escopadas `[EV-mirror]/[MT]` média (MD-08), nunca universais. |
| Value vs. inaction | adequate | Registrar custa um artefato curto e fecha a recorrência; não registrar mantém prosa stale como fato (MD-06) e a cláusula de ADR sem cumprimento visível (MD-07). |
| Feasibility / appetite | adequate | Option A é small (documento + índice); a alternativa de remoção ativa é large sem evidência de ganho (concept B). |
| Strategic fit | adequate | ADR por classe é o mecanismo que a própria STACK prescreve (`:42-44`) e já usado nas ADRs 0001–0006; glue bash segue o aceite de `:43`. |
| Risk posture | adequate | Nenhuma mudança de comportamento; riscos residuais nomeados — proveniência `[NV]` (MD-06), registro órfão sem consumidor (concept A) — com gatilhos. |

**Trava do `go` conferida item a item**: ① Problem validity adequate ✓ · ② Evidence strength adequate ✓ · ③ `Recommended option: A ≠ none` ✓ → trava satisfeita para o escopo estreito. Nenhum critério repousa só em `[NV]`/`[INF]`: os carregáveis são `[EV]` locais ou estados externos re-fetched; as ausências são escopadas e datadas (MD-08).

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Adotar tiers A–D como definição de desvio (NC-1) | ADOPT | A | A | A | A | Inventário cobre as 4 classes sem sobra; Node/toolchain Svelte fica inerente, legado fora da contagem viva. |
| 2. Manter Python GNOME shipped (524 linhas, embutido) | ADOPT | A | A | A | A | Condicional: único caminho por usuário documentado; recheck 2026-12-12 sem binding mantido (MD-02). |
| 3. Manter C++ Dolphin shipped (468 linhas) | ADOPT | A | A | A | A | Condicional: objeto `QObject`/factory KF; export cxx-qt segue não suportado (MD-02/MD-08). |
| 4. ADR curta de desvios + índice em AGENTS | ADAPT | A | A | M | A | Entregável do go: satisfaz a cláusula de ADR da STACK sem register central novo (MD-07). |
| 5. Importar exceções E-01..E-14 sem grandfather (NC-3) | ADOPT | A | A | A | M | Lacunas de justificativa viram dívida sinalizada (MD-06), não isenção silenciosa. |
| 6. Contar toolchain Node/Svelte como inerente | ADOPT | A | A | M | A | ADR 0001 prescreve Vitest/Playwright: é a stack Svelte funcionando, não desvio (MD-03). |
| 7. Aceitar bash/SDD-Python como glue, sem reescrita agora | ADAPT | A | A | M | A | STACK `:43` aceita glue; a linguagem dos gates não tem necessidade provada nem ganho provado (MD-03). |
| 8. Programa ativo de remoção de conveniências | REJECT | B | B | B | M | Large, sem evidência de ganho de produto e contra o aceite de glue/prova dos labs (concept B). |
| 9. Apagar a árvore legada neste ciclo | REJECT | M | A | B | B | Tier D inerte e preservada por decisão no ADR 0004; apagar é ciclo próprio, não efeito deste go. |
| 10. Resolver proveniência/build do `.so` Dolphin já | DEFER | M | M | A | M | Dívida real `[NV]` (MD-06), mas exige evidência de build própria — fora do escopo documental do go. |
| 11. Reavaliar pins exatos e Tailwind já | DEFER | M | M | M | M | Necessidade não registrada (MD-06); reavaliar com critério próprio, não por este registro. |
| 12. Reabrir necessidade shipped se gatilhos externos mudarem | DEFER | A | M | M | A | Gatilhos: gir `Nautilus-4` mantido, exemplar Rust `InfoProvider`, export cxx-qt suportado/KIO Rust. |

Legenda: V=viabilidade operacional-local · P=possibilidade/feasibility · D=desejabilidade/value (teste JTBD) · I=interesse/porteiro estratégico; notas A=alta, M=média, B=baixa.

Contagem: 12 itens — ADOPT 5, ADAPT 2, DEFER 3, REJECT 2 (DEFER/AVOID/REJECT = 5).
Divergência DEFER×go (justificativa única): os itens DEFER são dívidas/gatilhos fora do escopo estreito (documentar+congelar) e não bloqueiam o handoff.

## Verdict & Rationale

**go estreito e condicional** para a Option A. A pergunta pressupunha desvios por inércia; o inventário mostra o contrário no que é shipped (necessidade condicional ancorada em 2026-12-12, MD-02) e conveniência tolerada no resto — com a ressalva honesta de que contradições e lacunas vivem hoje sem justificativa válida (MD-04/MD-06), incluindo um artefato shipped sem proveniência demonstrável. "Mínimo e estritamente necessário" não se cumpre apagando glue e labs sem substituto de prova; cumpre-se congelando a fronteira em ADR, importando as exceções sem grandfather e exigindo necessidade+gatilho para qualquer desvio novo. NC-1 resolve-se pelos tiers (item 1), NC-2 pela escolha registrar-agora/remover-depois-com-evidência (itens 4/7/8), NC-3 pela importação total com lacunas sinalizadas (item 5).

## If needs-clarification

N/A — NC-1 adotada nos tiers; NC-2/NC-3 resolvidas por esta decisão nos termos acima.

## If go — Handoff to `/speckit.specify` (R1: exige `Verdict: go` neste arquivo + gatilho do operador)

- **Problem**: desvios fora de Rust+Svelte sem fronteira única entre necessário, conveniência, dívida e legado; afirmações de minimalidade inverificáveis.
- **Chosen approach**: Option A — ADR curta (próximo número livre em `docs/adr/`) classificando D-01..D-17/E-01..E-14 em tiers A–D com necessidade, gatilho ou dívida sinalizada, + ponteiro em `AGENTS.md`; nenhum comportamento muda.
- **In scope**: o artefato de registro e o índice; importar as contradições conhecidas como dívidas nomeadas (sem repeti-las como fato); fixar dono da revisão e cadência/gatilho de cada dívida.
- **Out of scope**: remover/reescrever plugins, gates ou labs; apagar legado; build/proveniência do `.so`; pins exatos; Tailwind; novo checker automático sem consumidor definido na specify.
- **Success metrics**: leitor encontra em ≤1 artefato a classe, a âncora e o gatilho de cada item; zero desvio shipped sem âncora datada; zero contradição `[MT]` fora da lista de dívidas, cada uma com dono nomeado e gatilho.
- **Carried-forward open questions**: proveniência/build do `.so` Dolphin (`[NV]`); intenção dos 3 probes no CI-heavy e dos pins exatos (`[NV]`); busca exaustiva de exemplares Rust (`[NV]`, ausências seguem escopadas); recheck Nemo/Caja se algum gatilho disparar.
