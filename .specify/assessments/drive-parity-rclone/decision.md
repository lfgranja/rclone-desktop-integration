# Decision: Paridade OneDrive/Google Drive (Windows) para rclone no Linux

- **Slug**: drive-parity-rclone
- **Decided**: 2026-12-11
- **Verdict: needs-clarification**
- **Artifacts reviewed**: intake.md ✓ | research.md ✓ | problem.md ✓ | concept.md ✓
- **Concept**: .specify/assessments/drive-parity-rclone/concept.md@2026-12-11 (Recommended option: B — Ações lite via broker local, condicional)

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | adequate | Recorte observável existe (agir do FM sobre o que o mount suporta, sem trocar de ferramenta); a "paridade 100%" como problema único se decompõe em camadas e não é válida como um só problema (research CL-01/CL-02). |
| Evidence strength | weak | Técnica high (APIs/serviços primários), mas a alegação carregável de valor — demanda externa por ações — está não demonstrada (CL-06/NC-2); trava do go exige ≥ adequate. |
| Value vs. inaction | weak | Não fazer custa pouco: painel/CLI/rclone GUI cobrem as ações e a demanda externa provada (status) já foi atendida; substitutos cobrem usuários de conta (CL-08). |
| Feasibility / appetite | adequate | Só para a Option B (medium): canais de menu existem nos 2 shells e operações gated por backend existem no RC; pin/free/share-pessoa/sync contínuo não têm primitiva (CL-02). |
| Strategic fit | adequate | Conveniência Linux-first no gerenciador alinha com o produto-observatório **se** não virar dono da réplica; a fronteira já registrada rejeita a camada de motor/conta (CL-07). |
| Risk posture | weak | RC shell-equivalente via helper é o risco dominante, somado a semântica falsa tentadora (forget≠liberar, link≠compartilhar) e plugin in-process; mitigação (broker) nomeada, não provada. |

**Trava do `go` conferida item a item**: ① Problem validity adequate ✓ · ② Evidence strength ≥ adequate ✗ (**weak**) · ③ `Recommended option: B ≠ none` ✓ → trava falha em ② ⇒ **needs-clarification (C1)**, nunca go com NC carregante como "risco nomeado".

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Emblemas de status (existente) | ADOPT | A | A | A | A | Demanda externa provada e já entregue; manter como baseline. |
| 2. "Atualizar listagem" no FM | ADAPT | A | A | B | M | Primitiva real existe; valor depende de demanda não demonstrada. |
| 3. "Copiar link público" gated por backend | ADAPT | M | A | B | M | Só onde o backend cria link e honra expiração; senão não aparece. |
| 4. "Baixar cópia para local escolhido" | ADAPT | M | A | B | M | Operação suportada como cópia; não é pin nem presença gerida. |
| 5. Pin "sempre neste dispositivo" | REJECT | B | B | M | B | Sem primitiva de retenção a paridade seria simulada (CL-02). |
| 6. "Liberar espaço" por arquivo | REJECT | B | B | B | B | forget≠evict; emulação arrisca upload pendente e cache (P2/P3). |
| 7. Share por pessoa/permissões | REJECT | B | B | M | B | RC só tem link público; ACL por pessoa é serviço de conta (CL-02). |
| 8. Versões/atividade/lixeira na UI | DEFER | B | B | B | B | Sem list/restore uniforme no RC; reavaliar se upstream expuser. |
| 9. Motor de sync contínuo (seletivo/pausa/conflitos) | REJECT | B | B | M | B | Outro produto; repo já rejeitou sync-ownership (CL-07). |
| 10. Busca em nuvem/conta/cota/web | REJECT | B | B | B | B | Camada de serviço dos fornecedores; fora do ALVO (CL-01/CL-08). |
| 11. Percentual dentro do emblema | AVOID | A | B | B | M | Emblema é nome de ícone; painel já mostra o número. |

Legenda: V=viabilidade operacional-local · P=possibilidade/feasibility · D=desejabilidade/value (teste JTBD) · I=interesse/porteiro estratégico; notas A=alta, M=média, B=baixa.

Contagem: 11 itens — ADOPT 1, ADAPT 3, DEFER 1, AVOID 1, REJECT 5 (DEFER/AVOID/REJECT = 7).
Divergência ADAPT×veredito (justificativa única): os itens ADAPT têm suporte técnico, mas **Evidence=weak** pela demanda não demonstrada — a trava do go prevalece sobre o mapeamento-padrão.

## Verdict & Rationale

**needs-clarification (C1: evidência fina → research; secundário C4: risco mitigável nomeado → shape).** A pergunta "podemos considerar 100%?" está respondida como **não** de forma estrutural para pin/free-space/share-pessoa/sync/conta (itens 5–7 e 9–10 rejeitados por ausência de primitiva e fronteira de produto; item 8 DEFER aguardando primitiva de list/restore). Resta um subconjunto honesto e factível (Option B: refresh, link público gated, baixar cópia — itens 2–4 ADAPT) cujo valor, porém, depende de demanda externa por ações que as fontes varridas não demonstram (NC-2): 1 frase em rclone#7923, desejos genéricos de cache fora de FM Linux e o próprio operador. Sem essa evidência, especificar B seria construir para um consumidor não nomeado fora dos artefatos — exatamente o filtro que o ciclo 098 aplicou ao declarar o escopo completo. `Revisit stage: research`.

## If needs-clarification

- **Blocking questions**: [NEEDS CLARIFICATION: NC-2 — existe demanda observada por ações de gerenciador no Dolphin/Nautilus além do operador e da frase em rclone#7923? (varredura sistemática do fórum rclone e/ou entrevistas; GitHub sozinho já foi varrido)] · [NEEDS CLARIFICATION: NC-1 (escolha) — o operador confirma que o subconjunto é o lite da Option B, com pin/liberação/share-pessoa explicitamente fora, ou prefere nenhuma ação nova (Option A)?]
- **Revisit stage**: research (NC-2); confirmado o subconjunto, o risco do broker (C4) volta a shape como spike de canal seguro antes de qualquer specify (R1: nenhum specify sem `Verdict: go` neste arquivo).

## If go — Handoff to `/speckit.specify`

N/A — veredito não é `go`; nenhum specify é sugerido neste disparo (R1 exigiria `Verdict: go` neste arquivo).
