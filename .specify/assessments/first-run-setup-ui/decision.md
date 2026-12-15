# Decision: UI de primeira execução para instalação e configuração facilitadas

- **Slug**: first-run-setup-ui
- **Decided**: 2026-12-15 (rodada 2 — revisita `research` da NC-1 executada a pedido do operador)
- **Verdict**: go
- **Artifacts reviewed**: intake.md (sim) | research.md (sim, incl. rodada 2 CL-12/CL-13) | problem.md (sim) | concept.md (sim)
- **Concept**: .specify/assessments/first-run-setup-ui/concept.md@2026-12-15

> **Revisão (trilha auditável)**: a rodada 1 deste mesmo dia emitiu `needs-clarification` (trava falha em problem/evidence, NC-1 `[NV]` bloqueante, perna-fórum não lida). O operador mandou rodar quantas rodadas fossem necessárias até decidir. Rodada 2 executada (fórum legível zero-com-controles + refresh/global GitHub Δ0; research.md/CL-12/CL-13). Este texto substitui o veredito anterior pelos motivos abaixo — escopo estreito, não um `go` integral para a proposta literal.

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | adequate | Para a fatia: falha silenciosa determinística `[EV]` (launch sem env morre pré-UI, CL-01) + instância real do operador-usuário (D-10 `[EV]`); volume populacional `[NV]` declarado não-portante p/ esta fatia (precedente platform-installers, F-I5) |
| Evidence strength | adequate | Primárias `[EV]` datadas e com controles (código, fórum JSON com controles não-zero, GitHub Δ0/global) sustentam mecanismo, restrições e viabilidade da fatia; `[NV]` de volume só carrega os itens DEFER, cujos gatilhos o nomeiam |
| Value vs. inaction | adequate | Inação = todo launch sem pré-condições termina sem diagnóstico `[EV]` (CL-11 modos); benefício da fatia é por-usuário determinístico, sem alegação de volume |
| Feasibility / appetite | adequate | Option A em appetite medium (budget) reutilizando padrão embarcado OverlaySetup + leitura de nomes via RC; pré-flight separado é o custo dominante e pressuposto nomeado |
| Strategic fit | adequate | Alinhada a constituição/precedentes por exclusão (sem elevação, sem parse de conf, sem escrita de credencial, fail-closed preservado); interesse do operador nomeado (porteiro) |
| Risk posture | adequate | F1–F6 nomeados; Option A exclui F1–F5 por desenho e condiciona o go a mitigar F6 (pré-flight sem comandos privilegiados); não é `strong` porque esse desenho ainda é `[NV]` |

Sem soma/média/peso — precedência da trava, abaixo.

## Trava do go (item a item, escopo da fatia)

1. Problem validity ≥ `adequate`? **Sim** (`adequate`, escopo fatia).
2. Evidence strength ≥ `adequate`? **Sim** (`adequate`, escopo fatia; volume `[NV]` não-portante declarado, ver rationale).
3. Conceito recomendado presente com `Recommended option ≠ none`? **Sim** — Option A (concept.md).

Trava satisfeita **somente** para a Option A nas condições do handoff. Nada aqui é `go` integral/pleno para a proposta literal (instalar com elevação, bootstrap com spawn, auto-fill por parse, catálogo dos 10): esses itens estão REJECT/AVOID/DEFER na matriz.

## Verdict & Rationale

O veredito é **go estreito e condicional** — exclusivamente a Option A (detectar-e-guiar read-only, inline e dispensável), nas condições do handoff. Por quê, com a rodada 2 na mesa:

- A NC-1 foi re-examinada até o limite do observável: três canais completos e datados (GitHub próprio+global Δ0, fórum indexado legível com controles, docs locais) = **0** instâncias externas independentes `[EV]` escopado (CL-08/CL-12/CL-13). Rodadas adicionais de busca não fechariam o volume populacional — ele é `[NV]` estrutural (17 downloads, sem funil), não preguiça de busca. Declarar isso e escopar o veredito é honestidade; repetir `needs-clarification` à espera de população que o produto alpha ainda não tem seria transferir ao futuro uma pergunta que a fatia não precisa responder.
- O que carrega a fatia é `[EV]`, não projeção: o modo de falha é determinístico no código (sem env ⇒ processo sai antes da UI), o operador é um usuário real que tropeçou exatamente aí (pediu como instalar no Fedora KDE 44), e o padrão de solução já está embarcado e decidido neste repo (OverlaySetup/inline/detectar; overlay-setup-ux). É o mesmo raciocínio do `go` estreito de `platform-installers` (F-I5): demanda externa `[NV]` não carrega fatia cujo benefício é correção de comportamento já observado.
- Kill integral não se sustenta (K1 não: fricção `[EV]`; K2 não: nada cobre daemon+credencial deste app, F-X1 `[INF]`; K3 não: há opção no appetite; K5 não: custo>valor é `[NV]`, não evidência). Kill **pontual** vale para os itens REJECT/AVOID abaixo, com vocabulário tipado. O resto é DEFER com gatilho — não "talvez um dia".

## Matriz de disposições (camada ASSESS)

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Detecção read-only + checklist inline dispensável | ADAPT | M | M | M | A | Padrão ADOPT interno; job observado no operador-usuário (D-10); exige pré-flight separado (CL-01) |
| 2. Orientar instalação do rclone (comando externo exato, deb+rpm) | ADAPT | A | A | M | A | Única forma consistente com o precedente no-sudo (CL-03); comando por família já documentado |
| 3. Instalar com elevação embutida | REJECT | B | B | M | B | `risco/governança` — premortem F1 (root pelo clique menos cauteloso) + 3 precedentes contrários |
| 4. Bootstrap: gerar credencial `0600` + spawn/supervisionar `rcd` | DEFER | B | B | M | B | **Gatilho**: sinal de demanda externa observável (NC-1 movida) **e** ADR de ownership do daemon (filho vs `systemd --user` vs nunca); até lá F2/F3/F6 sem dono |
| 5. Auto-fill por parse direto de `rclone.conf` na UI | REJECT | B | M | M | B | `risco/governança` — constituição VII como escrita (CL-02); premortem F5; reuso legítimo é o item 6 |
| 6. Reuso do existente via RC (nomes + RemoteManager atual) | ADOPT | A | A | M | A | Já embarcado (specs 005/006); cobre quem já tem config sem parse algum (CL-04) |
| 7. Criação guiada OAuth via `authorize`/browser | DEFER | M | B | M | M | **Gatilho**: spike `[EV]` dirigindo `authorize`/`oauthstatus` via RC + decisão de escopo do `client_id` próprio do Google (CL-07) + sinal de demanda; OAuth nunca é RC-only do zero (CL-06) |
| 8. Catálogo inicial = 10 nomeados como compatíveis | REJECT | B | B | B | M | `sem-valor` como enunciado — 8/10 nativos hoje, IDrive/Sync.com sem backend (CL-05); lista corrigida de 8 com ressalvas é trabalho pós-gatilho do item 7 |
| 9. Wizard obrigatório bloqueante de first-run | AVOID | M | M | B | B | `fora-de-escopo` — precedente AVOID interno; Option A é inline/dispensável por desenho |
| 10. Persistir estado do setup em `localStorage`/store escondido | REJECT | B | A | B | B | `risco/governança` — ADR 0006/0008 não cobrem credencial/estado operacional |
| 11. Download do binário em runtime pela UI | DEFER | B | B | B | B | **Gatilho**: manifesto assinado + chave fixada + hash antes de carregar (condição já definida no precedente overlay-setup-ux); integridade externa `[NV]` |

Contagem (auditoria): 11 itens · ADAPT=2 (1,2) · ADOPT=1 (6) · DEFER=3 (4,7,11) · AVOID=1 (9) · REJECT=4 (3,5,8,10) · não-ADOPT/ADAPT = 8 — regra ≥8 cumprida com rejeições substantivas.

Destino final das NCs: NC-1 — corpus fechado `[EV]` (0 externos nos canais acessados, CL-12/CL-13), volume `[NV]` **não-portante para a fatia** e portante só nos gatilhos DEFER (carregado ao handoff, sem virar fato); NC-2 — respondida `[EV]` (deb+rpm guidance-only; elevação fora), metade-demanda `[NV]` sob o mesmo destino da NC-1; NC-3 — respondida `[EV]` (8/10, iCloud incluído via `iclouddrive`, IDrive/Sync.com fora).

## If go — Handoff to `/speckit.specify`

- **Problem**: launch sem pré-condições (daemon autenticado/credencial/env) morre antes da UI, sem diagnóstico — a pessoa não sabe qual das quatro pré-condições falta nem o comando exato para a família dela.
- **Chosen approach**: Option A do concept.md — detecção read-only + checklist inline dispensável estilo OverlaySetup + comando externo exato por família (deb/rpm); reaproveita RemoteManager/nomes via RC já existentes.
- **Conditions (condicionalidade do go)**: (1) superfície pré-flight separada, sem nenhum comando privilegiado, sem escrita de credencial, sem spawn de daemon, sem elevação — mitigação obrigatória do premortem F6; (2) diagnóstico nunca ecoa valor de segredo (só presença/ausência, permissão e formato); (3) falha de detecção degrada para o comportamento atual (sair sem janela), nunca para boot aberto; (4) o specify inclui plano mínimo de observação de demanda (leg humana cronometrada do first-run ou canal nomeado) — é ele que um dia move NC-1 e destrava os gatilhos DEFER.
- **In scope**: diagnóstico das 4 pré-condições; comandos externos exatos `.deb`/`.rpm`; painel dispensável reabrível em Settings; reuso intacto do fluxo atual com env exportada.
- **Out of scope**: itens 3,4,5,7,8,9,10,11 da matriz (REJECT/AVOID permanentes nesta fatia; DEFER só com gatilho); telemetria de produto; parse de `rclone.conf`.
- **Success metrics**: pessoa sem pré-condições recebe diagnóstico correto da(s) faltante(s) em vez de saída silenciosa; zero regressão no caminho terminal atual; zero segredo ecoado em UI/log; medição humana de conclusão do first-run registrada (baseline hoje `[NV]`).
- **Carried-forward open questions**: NC-1 volume `[NV]` (não-portante aqui; portante nos gatilhos); desenho do pré-flight separado sem afrouxar fail-closed (F6, validar no specify); confiabilidade dos sinais de detecção no launch por ícone desktop; escopos OAuth/`client_id` Google ficam nos itens DEFER, não nesta fatia.

Specify só com gatilho do operador + R1 citado neste arquivo — este decide apenas oferece; não executa specify nem implementação.
