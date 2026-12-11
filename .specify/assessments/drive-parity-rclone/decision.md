# Decision: Paridade OneDrive/Google Drive (Windows) para rclone no Linux

- **Slug**: drive-parity-rclone
- **Decided**: 2026-12-11 (iteração 2, ciclo 101 — revisita o `needs-clarification` da iteração 1, ciclo 100)
- **Verdict: go** — estreito e condicional: somente a Option B revisada (ações lite refresh + link público gated, canal in-process plugin→app). Integral (paridade 100%) está fora; pin/free-space/share-pessoa/sync/conta seguem rejeitados/deferidos por item.
- **Artifacts reviewed**: intake.md ✓ | research.md ✓ (incl. iteração 2) | problem.md ✓ | concept.md ✓ (incl. iteração 2)
- **Concept**: .specify/assessments/drive-parity-rclone/concept.md@2026-12-11 (Recommended option: B — Ações lite via broker local, canal in-process plugin→app, estreita)

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | adequate | Recorte observável mantido: agir do FM sobre o que o mount suporta, sem trocar de ferramenta e sem prometer semântica inexistente (problem.md). |
| Evidence strength | adequate | Duas varreduras sistemáticas com escopo declarado: job de presença/cache observado externamente em outras superfícies (13 usuários + 4 builders) e adjacências Linux (status/offline/refresh) `[EV]`; pedido explícito Linux de menu = 0 escopado `[MT]` — transferência tratada como `[INF]` nomeado, não como fato (CL-09/CL-10). |
| Value vs. inaction | adequate | Não fazer mantém workarounds manuais observados (wipe de cache, `cp` recursivo, scripts) exatamente para o job demonstrado; o gesto no FM é o comportamento que builders já entregam em Win/macOS — transferência ao Linux `[INF]` declarado (CL-10). |
| Feasibility / appetite | adequate | Broker sem credencial no plugin é padrão shipped nos dois shells (socket local, verbo+paths, gating no app — CL-11); sem daemon, o menu vive com o app aberto, pré-condição que os emblemas já têm (CL-12). |
| Strategic fit | adequate | Linux-first no gerenciador preserva a fronteira read-only (sem sync-ownership, sem conta); contra-evidência do mantenedor upstream ("shell integrations fiddly", melhor no GUI) registrada e pesada — não muda a fronteira, muda o tamanho do escopo. |
| Risk posture | adequate | Riscos nomeados com mitigação precedente: allow-list de verbos + contenção por raiz app-side, gating por cache (orçamento de menu 50–100 ms shipped), link **sem promessa de expiração** (CL-13), fail-silent quando o app está fechado. |

**Trava do `go` conferida item a item**: ① Problem validity adequate ✓ · ② Evidence strength adequate ✓ · ③ `Recommended option: B ≠ none` ✓ → trava satisfeita para o escopo estreito. Nenhum critério repousa só em `[NV]`/`[INF]`: a transferência Linux é `[INF]` declarado, mas o suporte vem de comportamento observado (CL-09) + precedente de canal (CL-11) + issues declarados do operador (insider — desejo declarado, fora da contagem externa).

## Matriz de disposições

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Emblemas de status (existente) | ADOPT | A | A | A | A | Demanda externa provada e já entregue; manter como baseline. |
| 2. "Atualizar listagem" no FM | ADAPT | A | A | M | A | Primitiva real + canal shipped; entra no go estreito. |
| 3. "Copiar link público" gated, sem promessa de expiração | ADAPT | M | A | M | A | Só onde o backend suporta; expiry não provado ⇒ não rotular (CL-13). |
| 4. "Baixar cópia para local escolhido" | DEFER | M | M | M | M | Chooser por shell é rabbit hole próprio; reavaliar em assess/spike dedicado. |
| 5. Pin "sempre neste dispositivo" | REJECT | B | B | M | B | Sem primitiva de retenção a paridade seria simulada (CL-02). |
| 6. "Liberar espaço" por arquivo | REJECT | B | B | B | B | forget≠evict; emulação arrisca upload pendente e cache (P2/P3). |
| 7. Share por pessoa/permissões | REJECT | B | B | M | B | RC só tem link público; ACL por pessoa é serviço de conta (CL-02). |
| 8. Versões/atividade/lixeira na UI | DEFER | B | B | B | B | Sem list/restore uniforme no RC; reabrir se upstream expuser. |
| 9. Motor de sync contínuo (seletivo/pausa/conflitos) | REJECT | B | B | M | B | Outro produto; repo já rejeitou sync-ownership (CL-07). |
| 10. Busca em nuvem/conta/cota/web | REJECT | B | B | B | B | Camada de serviço dos fornecedores; fora do ALVO (CL-01/CL-08). |
| 11. Percentual dentro do emblema | AVOID | A | B | B | M | Emblema é nome de ícone; painel já mostra o número. |

Legenda: V=viabilidade operacional-local · P=possibilidade/feasibility · D=desejabilidade/value (teste JTBD) · I=interesse/porteiro estratégico; notas A=alta, M=média, B=baixa; D=M nos itens 2–3 inclui a transferência Linux `[INF]` (CL-10).

Contagem: 11 itens — ADOPT 1, ADAPT 2, DEFER 2, AVOID 1, REJECT 5 (DEFER/AVOID/REJECT = 8).
Divergência DEFER×go (justificativa única): os itens DEFER (4 e 8) ficam **fora** do escopo do go estreito e não bloqueiam o handoff; o veredito vale só para os itens ADAPT 2–3 nas condições abaixo.

## Verdict & Rationale

**go estreito e condicional.** A iteração 1 parou em `needs-clarification` por demanda não demonstrada; o revisit mandatado pelo operador varreu fórum+GitHub e encontrou o job demonstrado fora do Linux (comportamentos observados, não só desejos), adjacências reais no Linux e um canal broker shipped que resolve a credencial sem daemon novo. Isso sustenta `adequate` — com a honestidade de registrar que pedido explícito de menu em Dolphin/Nautilus é **zero nas fontes varridas**: o go é para o job, com transferência à superfície Linux declarada como `[INF]` e validável **pós-release**; o specify (R1) registra o aceite do operador como premissa declarada, não como evidência de demanda externa. Integral continua impossível como afirmação: pin retenção, "liberar espaço", share por pessoa, motor contínuo e serviços de conta não têm primitiva nem cabem no produto — itens REJECT/DEFER acima, com gatilhos de reabertura nomeados. Condições do go: (i) canal in-process plugin→app (nada de credencial no FM); (ii) gating por cache de capacidades, nunca sonda na montagem do menu; (iii) link público **sempre sem promessa de expiração neste go** (prova por backend só reabriria o tema em item futuro, fora do escopo); (iv) sem app aberto, sem menu — nunca daemon/tray para sustentar a ação.

## If needs-clarification

N/A nesta iteração — NC-2 e NC-4 foram respondidas com fonte escopada (ver research, iteração 2); NC-1 resolvida pela escolha do escopo estreito acima.

## If go — Handoff to `/speckit.specify` (R1: exige `Verdict: go` neste arquivo + gatilho do operador)

- **Problem**: usuário de mount rclone no Dolphin/Nautilus só enxerga status; agir sobre o arquivo exige trocar de ferramenta, e ações familiares do OneDrive/Drive não têm primitiva correspondente.
- **Chosen approach**: Option B estreita — menu in-process nos dois shells falando verbo+paths com o app aberto; ações "atualizar listagem" e "copiar link público" gated por backend, via cache de capacidades.
- **In scope**: as duas ações acima, nos dois shells Linux, com o app como broker (allow-list de verbos, contenção por raiz do mount, credencial só no app); menu ausente com app fechado.
- **Out of scope**: pin, liberar espaço, share por pessoa, download-com-chooser (DEFER), versões/atividade (DEFER), sync contínuo, conta/busca/cota, Windows/macOS/Android, daemon/tray novo, promessa de expiração em link.
- **Success metrics**: ações provadas em sandbox por manager com inspeção visual; zero credencial fora do app; gating por backend observável (item ausente/desabilitado ≠ erro silencioso); estado pós-ação convergindo com o painel.
- **Carried-forward open questions**: runtime Wayland dos menus `[NV]`; mode owner-only do socket no Linux `[NV]`; janela stale pós-ação `[NV]`; probe upstream de "honra expire" por backend `[NV]`; demanda Linux direta de menu = 0 escopado (`[INF]` de transferência a validar pós-release); entrevistas/fórum amplo além das queries `[NV]`.
