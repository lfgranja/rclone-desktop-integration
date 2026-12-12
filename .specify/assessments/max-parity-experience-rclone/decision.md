# Decision: Paridade máxima honesta com OneDrive/Google Drive/Dropbox sobre o rclone

- **Slug**: max-parity-experience-rclone
- **Decided**: 2026-12-12
- **Verdict**: go
- **Artifacts reviewed**: intake.md ✓ | research.md ✓ | problem.md ✓ | concept.md ✓
- **Concept**: .specify/assessments/max-parity-experience-rclone/concept.md @ 2026-12-12 (Recommended option: Option B — Paridade máxima honesta sobre primitivas reais, em fases Linux → plataformas)

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | adequate | Workarounds executados e arriscados sobre o cache são `[EV]` (CL-01); demanda Linux de usuário final pelo expandido é zero no escopo varrido (CL-02) — não sustenta `strong`. |
| Evidence strength | adequate | Primitivas, restrições e prior-art repousam em primárias datadas `[EV]` (CL-03..CL-08, acesso 2026-12-12); frequência de demanda segue `[NV]` (NC-2) e não sustenta o score sozinha. |
| Value vs. inaction | adequate | Inação mantém fricção nomeada + risco sobre o cache onde já há primitiva segura (CL-01, A-01..A-04); magnitude em tempo/R$ `[NV]`. |
| Feasibility / appetite | adequate | A Option B é faseável em fatias dentro do budget large declarado; a Option C (integral) seria `weak` e não é a recomendada. |
| Strategic fit | adequate | A Option B respeita VII/anti-metas (sem conta, sem motor próprio, sem daemon); itens REJECT exigiriam emenda e estão fora do escopo aprovado (CL-06). |
| Risk posture | adequate | PM-01..PM-08 nomeados com sinal precoce e mitigação por gating de primitiva provada; riscos residuais são de venue, tratados por faseamento (CL-04/CL-07). |

**Trava do `go` conferida item a item**: ① Problem validity `adequate` ✓ · ② Evidence strength `adequate` ✓ · ③ `Recommended option: Option B ≠ none` ✓. Nenhum critério repousa só em `[NV]`/`[INF]`: a premissa do operador (declaração de decisão já tomada) está registrada como `[TRANS]` no intake/research e **não** sustenta nenhum score — eles repousam em fontes `[EV]` citadas. A transferência de demanda do job (observado fora do Linux) para a superfície Linux segue `[INF]` declarado, não fato.

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Emblemas de status por arquivo (Linux) | ADOPT | A | A | A | A | Baseline entregue nos 4 gerenciadores; demanda externa provada no assess anterior — manter. |
| 2. "Atualizar listagem" no gerenciador | ADAPT | A | A | M | A | Primitiva real + canal shipped; entregue na spec 005. |
| 3. Link público gated (expiração só onde provada) | ADAPT | A | A | M | A | Entregue sem promessa de expiração; extensão com expire só com prova por backend via fsinfo. |
| 4. Baixar cópia para local escolhido | ADAPT | M | A | M | A | `operations/copyfile` real e não fiado; chooser por shell exige spike antes do UX. |
| 5. Painel de transferências/jobs/stats (sem pausa) | ADAPT | A | A | M | A | `core/stats`+`job/*` reais; parar rotulado como parar, nunca como pausar. |
| 6. Cota/uso do remote (about gated) | ADAPT | A | M | B | A | `operations/about` real condicionado à feature `About` do backend. |
| 7. Versões/atividade/lixeira na UI | DEFER | M | B | M | M | Sem list/restore uniforme no RC; reabrir por backend com primitiva provada (cleanup/untrash gated). |
| 8. Percentual dentro do emblema | AVOID | A | B | B | M | Emblema é nome de ícone e % por arquivo upstream não existe; número já está no painel. |
| 9. Pin "sempre neste dispositivo" | REJECT | B | B | M | A | Sem primitiva de retenção por arquivo; simular via cache é paridade falsa (CL-04, PM-01). |
| 10. "Liberar espaço" por arquivo | REJECT | B | B | M | A | `vfs/forget` é só directory-cache; purge manual arrisca upload pendente (CL-04, PM-02). |
| 11. Share por pessoa/senha; expiração garantida | REJECT | B | B | M | A | RC só tem link público; ACL por pessoa é serviço de conta; expire não provado por backend (CL-04, PM-03). |
| 12. Pausa/retomada e motor de sync contínuo da GUI | REJECT | B | B | M | A | Pausa não consta (só `job/stop`); contínuo documentado é Cron/bisync do rclone, não daemon da GUI. |
| 13. Conta, busca indexada em nuvem, web/colaboração | REJECT | B | B | B | A | Camada de serviço dos fornecedores; fora do ALVO por constituição/anti-metas (CL-06). |
| 14. Superfícies Explorer/Finder Sync/SAF | DEFER | B | B | M | A | Desenho cabível, mas venue/toolchain/distribuição ausentes neste host (CL-07); assess próprio por plataforma. |

Legenda: V=viabilidade operacional-local · P=possibilidade/feasibility · D=desejabilidade/value (comportamento observado) · I=interesse/porteiro estratégico; A=alta, M=média, B=baixa.

Contagem: 14 itens — ADOPT 1, ADAPT 5, DEFER 2, AVOID 1, REJECT 5 (DEFER/AVOID/REJECT = 8).
Divergência DEFER/REJECT×go (justificativa única): os itens DEFER/AVOID/REJECT ficam **fora** do escopo da Option B aprovada (fases futuras condicionadas a venue/primitiva, ou fronteira de produto), não bloqueiam o handoff Linux; o veredito vale só para o escopo B.

## Verdict & Rationale

**Verdict: go** — para a **Option B** (paridade máxima honesta sobre primitivas reais, faseada Linux → plataformas), não para paridade integral como produto de sincronização. A trava está satisfeita com evidência `[EV]` primária e datada: o problema é real nos workarounds executados (CL-01), as primitivas que separam o entregável do simulado estão enumeradas item a item (CL-03/CL-04), e as restrições que fecham os itens REJECT são texto vigente, não preferência (CL-06). Registro honesto de divergência com a declaração do operador: a integralidade ("100%") **não** é afirmada aprovável — pin, liberar-espaço, share por pessoa, pausa e motor contínuo próprio seguem REJECT por ausência de primitiva e por fronteira constitucional, e só reentram por emenda própria; o que o go aprova é o teto honesto dentro do backend, com cada plataforma nova como fase/assess próprio condicionado a venue. Demandas Linux além do lite seguem `[NV]` de frequência (NC-2): o go não as afirma, e a specify deve medi-las por sinais públicos pós-release, nunca por telemetria (vedada).

## If go — Handoff to `/speckit.specify`

- **Problem**: agir sobre o mount a partir do gerenciador/painel exige sair da superfície e executar workarounds manuais sobre o cache, enquanto parte do vocabulário familiar de OneDrive/Drive não tem primitiva honesta no rclone.
- **Chosen approach**: Option B — expandir apenas onde há primitiva real provada (Linux primeiro: cópia para local via broker com spike de chooser, painel de jobs/stats sem pausa, cota gated, lixeira gated por feature, expiração só provada), com gating por cache de capacidades e zero simulação; plataformas novas como fases/assesses próprios com venue.
- **In scope**: itens 1–6 da matriz no Linux, com prova por backend/daemon-alvo antes de qualquer rótulo novo.
- **Out of scope**: itens 7–14 conforme disposições (DEFER condicionados a primitiva/venue em assess próprio; AVOID permanente de desenho; REJECT só por emenda constitucional própria, nunca por acúmulo).
- **Success metrics**: lab por manager com inspeção visual e contador RC zero na montagem do menu; zero rótulos simulados (grep de expiração/pin/pausa); CI-heavy verde no head exato de cada incremento; `[NV]` explícito onde a venue não alcança.
- **Carried-forward open questions**: NC-2 residual (frequência/demanda Linux, `[NV]`); matriz de features por backend além do Drive; spike do chooser por shell; comportamento dos endpoints novos no daemon-alvo do produto; venue/distribuição Win/mac/Android; contrato upstream #8779; Wayland/Qt-KF variado.

## Auditoria lexical (§7 do prompt do ciclo)

- `Verdict:` presente e uniforme (`go`, EN canônico) ✓ · contagem DEFER/AVOID/REJECT registrada (2/1/5) ✓
- Trava do go conferida item a item: problem `adequate` ✓ · evidence `adequate` ✓ · `Recommended option ≠ none` ✓
- Nenhum `[NV]`/`[INF]` sustenta `strong` (nenhum `strong` emitido); nenhum critério só-`[NV]`/`[INF]` acima de NC ✓
- `Recommended option` presente em `concept.md` ✓ · `Concept:` declarado ✓ · `Artifacts reviewed:` completo ✓
- Menções a specify com R1 ao lado: este arquivo é o `decision.md` com `Verdict: go`; executar o specify exige gatilho do operador nomeando este assess (R1) — **não executado neste disparo (parada dura no decide)** ✓
