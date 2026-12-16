# ADR 0007 — Desvios da stack padrão: registro em tiers, sem grandfather

## Contexto

A stack padrão MDMV é Rust + Svelte (Tauri v2), e este repo já usa Python e C++ além dela. A STACK HQ exige justificativa escrita em ADR para exceções por classe — Go só onde Rust não couber, Python só em exceções raras quando não há alternativa Rust/Go razoável no prazo — nunca runtime padrão ou serviço crítico — registrado como dívida técnica com plano de migração, bash aceito apenas como glue de orquestração — mas não prescreve um registro central. Até aqui, cada exceção vivia dispersa: ADRs 0001–0006, bullets do `AGENTS.md` e FRs das specs 003/004/005, com pelo menos quatro contradições ativas entre prosa e árvore.

Dois assesses responderam a pergunta do operador ("são mínimos e estritamente necessários?"): `shell-plugin-languages` (ciclo 108) provou que as linguagens shipped são impostas pelos loaders de cada ecossistema, e `minimal-stack-deviations` (ciclo 109) inventariou **todos** os desvios do repo. Ambos decidiram `go` estreito para registrar o racional com gatilhos de revisão. Esta ADR é esse artefato único.

## Decisão

1. **Definição em tiers.** "Desvio" conta-se em quatro classes:
   - **Tier A (shipped)** — código fora de Rust+Svelte entregue/instalado pelo produto ao usuário.
   - **Tier B (gate)** — tooling sem o qual `verify.sh` não roda.
   - **Tier C (opt-in/CI-heavy)** — labs e probes fora do gate local, ou promovidos ao job CI.
   - **Tier D (legado inerte)** — presente na árvore, referenciado por nenhum caminho vivo; listado, mas fora da contagem de desvios vivos.

   A toolchain Node/TypeScript do próprio Svelte (npm/Vite/Vitest/svelte-check/Playwright, ADR 0001) é **inerente à stack**, não desvio. Formatos declarativos (TOML/YAML/JSON) também não são desvio linguístico.
2. **Tier A é estritamente necessário sob condição** (recheck externo de 2026-12-12, sem caminho Rust mantido):
   - **GNOME (Nautilus/Nemo/Caja) — Python**, 1 arquivo/524 linhas embutido no binário. Loader → linguagem: só o loader Python instala por usuário (`XDG_DATA_HOME`); o loader nativo é `.so` C++ em diretório de sistema, em três ABIs distintas. Alternativa Rust rejeitada: exigiria FFI manual ×3 sem binding mantido para a API atual (crates parados em 2021–22, sem gir `Nautilus-4.0`, sem crate Caja) e nenhum exemplar Rust de `InfoProvider` foi encontrado nas buscas escopadas. Gatilho de revisão: binding gir `Nautilus-4` mantido **e** exemplar Rust de `InfoProvider` API-4 provado com load real.
   - **Dolphin (KDE) — C++**, 2 plugins/468 linhas via payload. Loader → linguagem: o objeto plugin é uma subclasse C++ de `QObject` construída por factory KF; é o contrato que o loader Qt carrega. Alternativa Rust rejeitada: o cxx-qt gera a subclasse, mas o export de plugin Qt genérico segue declarado não suportado pelo mantenedor (issue #1433 aberto; PR #1442 draft não mergeado) e nenhum exemplar Rust de plugin KIO foi encontrado nas buscas escopadas. Gatilho de revisão: export de plugin Qt/KF suportado no cxx-qt com exemplar KIO publicado.
   - As decisões continuam no Rust: projeção, broker e instalador somam 3.666 linhas em `libs/infra/src/overlays/` (+1.132 no módulo Tauri); Python/C++ são consumidores finos do mesmo contrato.
3. **Tier B é conveniência aceita, não necessidade de linguagem.** A suíte Python de 30 testes é a guarda do Tier A dentro de `verify.sh` (contagem pinada — removê-la sem substituto deixaria o shipped sem cobertura); as 807 linhas de Python SDD/secrets e o glue bash são determinísticos e baratos, e a STACK aceita shell como orquestração. Nenhuma evidência local prova que a *linguagem* deles seja necessária — nem que reescrevê-los ganhe algo.
4. **Tier C é prova, não ornamento.** Os 9 labs shell (1.887 linhas: 6 containerizados, 3 host/rootless) provam comportamento em manager real que nenhum unitário do repo prova; o mecanismo (container vs host) é conveniência. Os 3 probes promovidos ao CI-heavy (`tauri_real_smoke`, `clean_install_probe`, `latency_probe`) são parte do que o CI prova hoje, embora a frase em `AGENTS.md` dissesse o contrário (corrigida no ciclo 112; ver Dívidas).
5. **Tier D não é desvio vivo.** A árvore legada Python/GTK (3.278 linhas) é referenciada só pelo seu próprio tooling (`run_checks.sh`, pre-commit) e foi preservada por decisão no ADR 0004 até a remoção planejada pelas tarefas de implementação. Apagá-la é ciclo próprio; até lá, não infla a contagem.
6. **Sem grandfather.** Toda exceção já documentada (E-01..E-14 do inventário do ciclo 109) entra neste registro com sua justificativa — ou com a lacuna dela sinalizada nas Dívidas abaixo. Os itens agregados por tier (ex.: árvores SVG duplicadas D-04, scaffolding `.specify` D-16) e os contratos pinados das specs 003/004/005 (ex.: PNGs sized E-03, assimetria de `MenuProvider` E-05) seguem autoritativos em suas fontes; a enumeração completa mora no inventário citado em Evidência. Registrar é pré-condição para um desvio novo existir: **nenhum item fora da stack entra sem necessidade ancorada em fonte datada + gatilho de revisão escritos aqui** (emenda a esta ADR, não prosa solta).
7. **Dono e cadência.** Dono da revisão: mantenedor do ALVO. Revisar esta ADR (e recontar o inventário) a cada ciclo que altere `shell_integration/`, `scripts/ci/` ou `verify.sh`, e sempre que um gatilho do item 2 disparar. Ausência de dono em qualquer mudança futura degrada este registro a dívida congelada — o precedente a não repetir é o R-01 do Tailwind.

## Dívidas sinalizadas (não grandfathered)

| # | Dívida | Classe | Gatilho de resolução |
|---|---|---|---|
| 1 | `AGENTS.md` manda construir o Dolphin "only with its own CMake", mas o README local registra que o CMake **nunca foi configurado neste host** (só `moc`+`g++` manual foi verificado) | `[MT]` prosa vs árvore | **Resolvido no ciclo 112**: frase do `AGENTS.md` corrigida p/ a verdade do README (nunca configurado neste host; build manual/host via `moc`+`g++` direto, lab containerizado via CMake) |
| 2 | `AGENTS.md` diz que os probes "never part of the default gate", mas 3 rodam no CI-heavy antes de `verify.sh` | `[MT]` | **Resolvido no ciclo 112**: `AGENTS.md` distingue `verify.sh` do job CI-heavy e nomeia os 3 probes executados |
| 3 | Spec 004 afirma 20 testes Python; a suíte roda e o gate asserta 30 | `[MT]` stale | **Resolvido no ciclo 112**: SC-005 corrigido p/ 30 testes (errata factual, sem reabrir o escopo da spec) |
| 4 | ADR 0001 prescreve Tailwind v4 + shadcn-svelte/lucide/`cn()`; Tailwind ligado (ciclos 152–153/177) e lucide ligado (ciclo 181, base `Icon.svelte`); `cn()` ligado no ciclo 192 (`$lib/utils`, clsx+tailwind-merge, testes em `utils.spec.ts`); componentes shadcn-svelte seguem não ligados por decisão registrada (sem superfície que precise de componente copiado hoje — o design system vigente é o `ds-*`) | `[MT]` prescrição vs árvore | componentes shadcn: primeira necessidade concreta de componente copiado em `lib/components/ui/`; `@source`: a detecção automática do Tailwind v4 cobre `src/**` (provado no build, utilities geradas sem nenhum `@source` no projeto) — revisitar só se utilitário passar a ser usado fora de `src/`; `cn()`: adoção no primeiro sítio de composição condicional real (hoje não há nenhum — classes são estáticas por disciplina) |
| 5 | Necessidade dos pins exatos (`=`) do Tauri não está registrada — só a disciplina de sincronia | lacuna | Registrar a evidência ou trocar para caret em ciclo de toolchain |
| 6 | Build/proveniência do `.so` do Dolphin entregue por payload: proveniência resolvida pelo build hasheado (ciclos 114/116); compatibilidade em máquinas variadas `[NV]` | resolvida (passos 1–2); compat. Qt/KF `[NV]` | **Passos 1–2 (ciclos 114/116)**: build CMake em CI (container Fedora, artefato hasheado) + bundle carrega os `.so` em `resources/overlay-payload/` e o instalador os usa como último fallback após override/XDG; proveniência do payload entregue resolvida. Compatibilidade Qt/KF do `.so` embarcado em máquinas variadas segue `[NV]` até lab em alvo |

## Consequências

**Positivas**: a pergunta "por que Python/C++?" e "o que mais escapa da stack?" passam a ter resposta única, datada e auditável por item; desvio novo vira ato deliberado; as contradições conhecidas ficam nomeadas em vez de repetidas como fato.

**Negativas / custos aceitos**: conveniências e dívidas continuam existindo — agora nomeadas, não removidas; este registro pode apodrecer se o item 7 for ignorado (mitigação: dono + cadência atrelada a quem toca as superfícies). A necessidade do Tier A tem teto de evidência: as ausências de bindings são escopadas às buscas de 2026-12-12, e os gatilhos do item 2 são a forma honesta de reabrir.

## Alternativas rejeitadas

- **Minimização ativa** (reescrever gates/labs na stack, apagar o legado, trazer o build do Dolphin ao CI de uma vez): large, sem evidência de ganho de produto, contra o aceite de glue da STACK e a preservação decidida no ADR 0004 — e destruiria a única prova de manager real (labs) sem substituto.
- **Só o racional shipped, resto grandfathered**: fecha metade da pergunta e cristaliza as contradições 1–4 acima como se fossem o estado aprovado.
- **Não fazer nada**: perpetua a pergunta a cada ciclo e deixa a cláusula de ADR da classe Python sem cumprimento visível.
- **Servicemenus/scripts substituindo os plugins**: ações fixas pós-clique, sem emblemas e sem gating por estado — regressão direta das specs 004/005 entregues.

## Evidência

- `[EV]` inventário completo recontado no HEAD `73fc7d3` (2026-12-11): `.specify/assessments/minimal-stack-deviations/sources/deviation-inventory.md` (registry §8, classificações D-01..D-17, exceções E-01..E-14).
- `[EV]` recheck externo de 2026-12-12: `.specify/assessments/minimal-stack-deviations/sources/necessity-recheck.md` (crates.io/docs.rs, issue/PR cxx-qt, contratos GNOME/KDE).
- `[EV]` decisão `go` estreito: `.specify/assessments/shell-plugin-languages/decision.md` e `.specify/assessments/minimal-stack-deviations/decision.md` (matriz de 12 itens; handoff desta ADR).
- `[EV]` cláusulas da STACK HQ (`STACK_TECNOLOGICA_MDMV.md:42-44`) e precedente de forma nas ADRs 0001–0006 deste repo.
- `[NV]` intenção dos 3 probes no CI-heavy e dos pins exatos, busca exaustiva de exemplares Rust, staging do payload num release build real no GitHub (exercitado só localmente no ciclo 116) e compatibilidade Qt/KF do `.so` embarcado — nomeados acima, não afirmados. A perna de loaders Nemo/Caja foi carregada do ciclo 108 (mesmo dia) sem re-fetch no recheck, e a rota PyO3 dentro do loader Python não foi investigada.

## Data/Status

**Data:** 2026-12-12 · **Status:** Aceita · **Revisão:** a cada ciclo que toque `shell_integration/`, `scripts/ci/` ou `verify.sh`, ou quando um gatilho do item 2 disparar — dono: mantenedor do ALVO.
