# Decision: Deve o CI/CD gerar release novo a cada merge em main?

- **Slug**: auto-release-main
- **Decided**: 2026-12-13
- **Verdict: go** — estreito: Option A (manter pipeline e bump manual, registrando a política de bump por promoção com CHANGELOG obrigatório). Automação de bump (release-please/cocogitto) fica **deferida com gatilhos**; release literal a cada merge fica **rejeitado**.
- **Artifacts reviewed**: intake.md ✓ | research.md ✓ | problem.md ✓ | concept.md ✓
- **Concept**: .specify/assessments/auto-release-main/concept.md@2026-12-13 (Recommended option: A — Manter pipeline atual e registrar a política de bump (promoção com mudança releasável ⇒ bump + CHANGELOG no mesmo PR))

## Resposta curta ao operador

Não, não está assim — **e não deveria estar**: o `release.yml` roda a cada push em `main` desde o ciclo 092, mas o que ele faz é *consumir* a versão já bumpeada no código; sem bump novo ele é no-op de propósito (8/8 runs recentes de 8–18s, steps de build skipped). Quanto às ferramentas citadas: **nenhuma das duas libera a cada merge** — release-please e cocogitto filtram por commits releasáveis (`feat`/`fix`/breaking) e mesmo assim a primeira só tagueia quando um humano mergeia o Release PR. A automação que os padrões HQ exigem já existe e é esta: merge humano em `main` → publicação automática. O que falta não é automação, é **política escrita de quando bumpar** — e é isso que o `go` estreito entrega.

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | adequate | A premissa é falsa como descrição (RA-01/RA-05), mas a dor real é observável: política ausente + CHANGELOG inconsistente em 2/4 bumps (RA-04). |
| Evidence strength | adequate | Pipeline lido de código `[EV]` high + runs via `gh` `[EV-mirror]` e ferramentas em docs primárias de 2 upstreams independentes `[EV]` high; teto respeitado: layout subdir/dual-lock `[NV]` não sustenta `strong`. |
| Value vs. inaction | adequate | Registrar a política custa um parágrafo e fecha a pergunta recorrente; não registrar perpetua no-op silencioso e changelog faltante (RA-02/RA-04). |
| Feasibility / appetite | adequate | Option A é small (documento); as alternativas de automação são medium/large com spike `[NV]` (RA-06/RA-07). |
| Strategic fit | adequate | Preserva R7 (registro antes do merge) e Tier-4 (promoção humana como portão) — os dois textos normativos que mandam neste repo (RA-09). |
| Risk posture | adequate | Nenhuma mudança de comportamento; riscos residuais nomeados — tag reusada/`--clobber`, ferramenta sem registro na ADR 0007 (RA-09) — ficam fora por desenho. |

**Trava do `go` conferida item a item**: ① Problem validity adequate ✓ · ② Evidence strength adequate ✓ · ③ `Recommended option: A ≠ none` ✓ → trava satisfeita para o escopo estreito. Nenhum critério repousa só em `[NV]`/`[INF]`: os carregáveis são `[EV]` locais ou docs primárias; os `[NV]` (layout de workspace, zero-releasáveis do cog) são não-carregantes e nomeados.

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Manter `release.yml` atual (asset-gate + build-before-create) | ADOPT | A | A | A | A | Desenho deliberado do ciclo 092 com incidente real recuperado (RA-01). |
| 2. Política escrita de bump por promoção na `release-policy.md` | ADAPT | A | A | A | A | É o entregável do go: fecha a pergunta com regra citável (RA-02). |
| 3. CHANGELOG obrigatório em todo bump | ADOPT | A | A | M | A | Fecha a única inconsistência observada: 0.0.1/0.0.4 sem entrada (RA-04). |
| 4. Release automático a cada merge literal (incl. docs/reconciliação) | REJECT | B | B | B | B | Nenhuma ferramenta faz isso; conflita com R7 e com a cadência real 61×3 (RA-05/RA-09). |
| 5. Adotar release-please como bumper | DEFER | M | M | M | M | Gatilho: cadência de releases ↑ ou drift recorrente; exige spike (subdir workspace `[NV]`) + PAT/App + reconciliação R7 (RA-06/RA-08). |
| 6. Cocogitto como bumper automático | REJECT | M | B | B | M | Push-back com credenciais, hooks caseiros e falha sem rollback por um bump de 3 linhas (RA-07). |
| 7. Cocogitto só como `check` de Conventional Commits em CI | DEFER | A | A | B | M | Valor marginal: o repo já escreve CC por convenção; fricção com merge-commits é real (RA-07). |
| 8. Promoção humana continuar o portão; publicação pós-merge automática | ADOPT | A | A | A | A | É o desenho que HQ exige e o repo já cumpre (RA-09). |
| 9. Escolher versão/notas depois do merge (bump fora do head) | REJECT | B | M | B | A | Conflita com registro pré-merge do R7 e com a prática de sync pré-merge (RA-09). |
| 10. Manter fontes `{tauri.conf.json, Cargo.toml, Cargo.lock}` sincronizadas manualmente | ADOPT | A | A | M | A | Conjunto estreito e sem drift observado; automação não se paga aqui (RA-03). |

Legenda: V=viabilidade operacional-local · P=possibilidade/feasibility · D=desejabilidade/value (teste JTBD) · I=interesse/porteiro estratégico; notas A=alta, M=média, B=baixa.

Contagem: 10 itens — ADOPT 4, ADAPT 1, DEFER 2, REJECT 3 (DEFER/AVOID/REJECT = 5).
Divergência DEFER×go (justificativa única): os itens DEFER são adoção de ferramenta com gatilhos nomeados, fora do escopo estreito (formalizar o manual) e não bloqueiam o handoff.

## Verdict & Rationale

**go estreito e condicional** para a Option A. A pergunta pressupunha uma automação faltante por omissão; a evidência mostra um desenho deliberado e correto no essencial — gatilho por push em `main`, asset-gate que recupera releases vazias, publicação após o merge humano que os padrões HQ exigem — ao qual falta apenas a **política de quando bumpar** e o **registro obrigatório** a cada bump. NC-1 resolve-se adotando a definição das próprias ferramentas (releasável = `feat`/`fix`/breaking desde a última tag; merge literal está fora), NC-2 mantém a promoção humana como portão com versão decidida no head mesclado, e NC-3 fica respondida no escopo local (`RA-03`), com a cobertura por ferramenta externa deferida a spike se o gatilho disparar. Adotar release-please ou cocogitto hoje pagaria setup, credenciais e risco de estado por um custo manual medido de 3 linhas e zero drift de versão.

## If needs-clarification

N/A — NC-1/NC-2/NC-3 resolvidas com fonte ou adotadas por esta decisão nos termos acima.

## If go — Handoff to `/speckit.specify` (R1: exige `Verdict: go` neste arquivo + gatilho do operador)

- **Problem**: pipeline que consome versão sem política escrita de quando produzi-la; bump sem regra datada e CHANGELOG inconsistente.
- **Chosen approach**: Option A — formalizar na `release-policy.md` que promoção com mudança releasável desde a última tag carrega bump sincronizado (3 arquivos) + entrada de CHANGELOG no mesmo PR; promoção sem mudança releasável não bumpeia (no-op é o comportamento correto).
- **In scope**: o texto da política (definição de releasável, conjunto de arquivos, CHANGELOG obrigatório, nunca reusar tag); nenhum workflow muda de comportamento.
- **Out of scope**: automação de bump (release-please/cocogitto/semantic-release), release a cada merge literal, segundo caminho de merge em `main`, qualquer mudança no asset-gate ou no gatilho push-em-`main`.
- **Success metrics**: leitor encontra em ≤1 artefato quando bumpar e com quais arquivos/registro; zero bump futuro sem entrada de CHANGELOG; zero divergência entre os 3 arquivos no head de promoção.
- **Carried-forward open questions**: spike dry-run de release-please/cocogitto no layout real (subdir workspace + dois lockfiles) `[NV]` — só se o gatilho do item 5 disparar; comportamento `cog bump --auto` com zero releasáveis `[NV]`; termos da instalação do App do release-please `[NV]`.
