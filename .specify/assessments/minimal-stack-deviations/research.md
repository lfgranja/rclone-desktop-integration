# Idea Research: Desvios mínimos e estritamente necessários da stack padrão

- **Slug**: minimal-stack-deviations
- **Created**: 2026-12-12
- **Evidence confidence (overall)**: high — inventário local recontado + recheck externo dos carregáveis; ausências de bindings escopadas (média) declaradas

## Camada por eixo (pergunta + destino dos NCs)

Pergunta decisória: **que evidência separa `go` de `kill`/`needs-clarification`?** Critério: se todo desvio vivo tem necessidade estrita ancorada (ou está marcado como conveniência/dívida com gatilho), há `go` para congelar+registrar; se houver desvio shipped sem necessidade provada ou contradição não resolvida carregando o veredito, o teto é `needs-clarification`. 3 eixos, 1 subagente cada, síntese do orquestrador. Regime dos números locais: HEAD `73fc7d3`, medidos 2026-12-11 (registry em `sources/deviation-inventory.md` §8); recheck externo datado de 2026-12-12. A data do intake (2026-12-12) é posterior ao HEAD medido — discrepância registrada, sem efeito nos counts (diff 108→HEAD = só docs do assess anterior).

| Eixo | Pergunta | NC-1 (o que é desvio?) | NC-2 (registrar ou remover?) | NC-3 (exceções entram?) |
|---|---|---|---|---|
| `deviation-inventory` | inventário completo + necessidade local | evidência p/ tiers → `define` | custo/classificação → `decide` | E-01..E-14 importáveis → `decide` |
| `necessity-recheck` | CL-02/03/05 do ciclo 108 ainda valem? | — | perna externa da necessidade → `decide` | — |
| `deviation-governance` | forma que a HQ prescreve p/ registrar | classes STACK → `define` | formas candidatas → `decide` | precedente ADR/AGENTS → `decide` |

### Registro de claims (só as carregáveis)

| ID | Afirmação carregável | Selo/confiança | Destino |
|---|---|---|---|
| MD-01 | Desvios shipped são finos e condicionais: Python GNOME 524 linhas embutido (31 assets/51.897 B → 57 instalados) e C++ Dolphin 468 linhas payload-by-path, contra 3.666 linhas Rust de overlays + 1.132 no módulo Tauri — as decisões já moram no Rust | `[EV]` high (contagens locais) | shape A: manter; B: reescrever sem ganho de decisão |
| MD-02 | Necessidade externa segue válida em 2026-12-12: `nautilus-extension` parou em 0.8.0 (2022-07-27), `nemo-extension` 0.6.1 (2021-04-15), `caja-extension` 404, sem gir `Nautilus-*`; cxx-qt #1433 aberto e PR #1442 draft não mergeado | `[EV]` high p/ estados; `[EV-mirror]/[MT]` média escopada p/ ausências | decide: shipped = estritamente necessário **condicional** |
| MD-03 | Gate: suíte Python de 30 testes é a única superfície shell dentro de `verify.sh` e guarda o desvio shipped; os 807 linhas de Python SDD/secrets e o glue bash são conveniência determinística, e Node/TS é toolchain inerente do Svelte (ADR 0001), não desvio linguístico | `[EV]` high (wiring/counts) | define: tiers B/C; shape: não reescrever linguagem do guard |
| MD-04 | Labs custam mais que os plugins: 9 labs shell = 1.887 linhas (6 containerizados/1.256 + 3 host/631, correção ao ciclo 108) + 959 de outras probes; 3 probes rodam no CI-heavy antes de `verify.sh`, contradizendo a frase de `AGENTS.md` como escrita | `[EV]` high; redação de AGENTS `[MT]` | shape A: registrar a fronteira real como dívida documental |
| MD-05 | Árvore legada Python = 3.278 linhas inerte (só `run_checks.sh`/pre-commit a referenciam; nenhum gate/CI a consome), preservada por decisão no ADR 0004 como ruído curto aceito | `[EV]` high | define: Tier D, fora da contagem viva |
| MD-06 | Há desvios **indocumentados ou contraditos**: build CMake do Dolphin nunca configurado neste host e sem build em CI/release (proveniência do `.so` `[NV]`), necessidade de pins exatos ausente, Tailwind prescrito e não ligado, contagem de testes stale em spec 004 (20 vs 30) | `[EV]`/`[MT]` high; proveniência `[NV]` | decide: importar como dívida, sem grandfather |
| MD-07 | A STACK HQ exige justificativa escrita em ADR p/ exceções (Go `:42`, Python como dívida+migração `:44`) e aceita bash só como glue (`:43`); nenhum register central é prescrito — as ADRs locais vão de 0001 a 0006 | `[EV]` high, mesma família HQ (declarado) | shape A: ADR curta + índice, não burocracia nova |
| MD-08 | Nenhum exemplar Rust de `InfoProvider` API-4 nem de plugin KIO/Dolphin apareceu nas buscas escopadas do recheck; loaders GNOME 4.1/KDE seguem os contratos C++/`.so` já `[EV]` no ciclo 108 | `[EV-mirror]/[MT]` média (escopo declarado); loaders `[EV]` | decide: teto da feasibility de troca hoje |

Não-carregantes (risco nomeado): existência de binding gir fora das fontes varridas derrubaria só o item de revisão futura; proveniência do `.so` em release cairia como fato se um build fosse encontrado — hoje é `[NV]` e dívida separada, não argumento de troca de linguagem.

## Users & Demand

- A demanda nomeável é a do operador/mantenedor (pergunta explícita no intake, logo após o ciclo 108) — não há ticket, pesquisa ou métrica de usuário final fundamentando isto; tratar como demanda de governança, não de produto — `[source: intake.md:14-18]` (confidence: medium).
- O comportamento observável que sustenta a dor é local: exceções dispersas em ADRs, AGENTS e specs, com pelo menos 3 contradições `[MT]` entre prosa e árvore (MD-04/MD-06) obrigando qualquer leitor a re-derivar o estado — `[source: deviation-inventory §7]` (confidence: high).

## Prior Art

- Interno: o ciclo 108 (`shell-plugin-languages`) já decidiu `go` estreito para registrar o racional Python/C++ com gatilhos, mas esse artefato nunca virou ADR/register neste repo (ADRs param em 0006; entrega `[NV]` no eixo de governança) — `[source: deviation-governance §3]` (confidence: high p/ ausência de ADR; medium p/ entrega).
- Interno: specs 003/004/005 registraram necessidades pontuais (embutido, PNGs sized, broker) sem um inventário comum; ADR 0004 preservou o legado, ADR 0002/0005/0006 exerceram decisões por ADR — precedente de forma já pago — `[source: deviation-inventory §4 (E-02..E-05, E-09)]` (confidence: high).
- Externo (recheck): os ecossistemas GNOME/KDE não mudaram os contratos de loader desde o ciclo 108; bindings Rust seguem parados em 2021–22 e o export genérico do cxx-qt segue aberto — `[source: necessity-recheck §1–§4]` (confidence: high p/ estados; medium p/ ausências escopadas).

## Market & Context

- Não há mercado aqui: o "alternativo" é a própria stack padrão. O custo de não fazer nada é decisório — a cada ciclo de shell a pergunta reabre e prosa stale (CMake, "nunca no gate", contagem de testes) é repetida como fato.
- A STACK HQ aceita explicitamente bash como glue e exige ADR só para classes nomeadas (Go/Python/SQLite); ampliar o conceito de desvio para todo tooling colidiria com `STACK_TECNOLOGICA_MDMV.md:43` — `[source: deviation-governance §1]` (confidence: high, mesma família HQ).

## Data & Constraints

- Escala medida (HEAD `73fc7d3`, 2026-12-11): Rust 16.098 linhas e Svelte/TS 6.807 são a stack; fora dela vivem 524 (Python prod) + 468 (C++ prod) + 807 (Python SDD/secrets) + 3.827 (`scripts/ci/` total) + 3.278 (legado inerte) — `[source: deviation-inventory §8]` (confidence: high).
- Restrições que mandam no desenho: justificativa em ADR para Python (`STACK:44`), bash só glue (`STACK:43`), `forbid(unsafe_code)` nas crate roots, predicados/contratos pinados das specs 003/004/005, e a decisão registrada no ADR 0004 de preservar o legado — `[source: deviation-governance §1/§3]` (confidence: high, mesma família HQ).
- Hierarquia deste repo: constituição → STACK → specs → ADRs → AGENTS; um register só em AGENTS não satisfaz a cláusula de ADR para a classe Python — `[source: deviation-governance §5]` (confidence: medium, `[INF]` declarada).

## Evidence Against the Idea

- **Minimizar ativamente pode custar mais que a pergunta**: os desvios shipped somam ~1k linhas finas; a massa real são labs (1.887) e gates que provam comportamento de manager real que nenhum unitário no repo prova — remover conveniência sem substituir a prova é regressão de evidência, não pureza — `[source: deviation-inventory §7]` (confidence: high).
- **Register sem consumidor vira dívida congelada**: Tailwind foi registrado como R-01/F004 e segue "sem ciclo próprio" aberto; um registro novo sem índice/gatilho repete esse destino — `[source: deviation-governance §6]` (confidence: high).
- **A STACK não prescreve register central** e já aceita o glue: tratar bash/Python de gate como "desvio a eliminar" contraria `:43` e criaria segunda fonte divergente das ADRs 0001–0006 — `[source: deviation-governance §1/§6]` (confidence: high/medium).
- **Strict-necessity tem teto de evidência**: as ausências Rust são escopadas (`[EV-mirror]/[MT]` média, MD-02/MD-08); a proveniência do `.so` do Dolphin é `[NV]` — um programa de remoção baseado em "não precisa" hoje seria especulação nas duas direções.

## Gaps & Open Questions

- NC-1 segue ao `define` com a taxonomia em tiers do inventário (A shipped / B gate / C opt-in-CI / D legado; Node = inerente) — destino único.
- NC-2 e NC-3 seguem ao `decide` (registrar+congelar vs remover; exceções documentadas dentro da auditoria) — destino único, herdadas no `problem.md`.
- `[NV]` não-carregantes: intenção dos 3 probes promovidos ao CI-heavy e dos pins exatos (se falsos, cai só a redação da dívida); busca exaustiva autenticada em GitHub; conteúdo de `.deb` construído; recheck de loaders Nemo/Caja (carregado do mesmo dia no ciclo 108).

## Sources

- Locais (worktree `minimal-stack-deviations`): `intake.md`; `sources/deviation-inventory.md` (§§0–9, registry §8); `sources/necessity-recheck.md`; `sources/deviation-governance.md`; assess-mãe `shell-plugin-languages/{research,decision}.md` + `sources/` (policy: local).
- HQ (mesma família, declarado): `STACK_TECNOLOGICA_MDMV.md:42-44,73-76`; `AGENTS.md`/`projetos/AGENTS.md`; `docs/adr/0001`–`0006` deste repo; `AGENTS.md:5,47,79,81,85` (host: local, policy: allowlisted).
- Externos do recheck (policy: confirmed-by-user): crates.io API (`nautilus-extension`, `nemo-extension`, `caja-extension`), docs.rs, `gtk-rs/gir-files`, KDAB/cxx-qt issues/PR, `gnome.pages.gitlab.gnome.org`, `api.kde.org` — URLs completas em `sources/necessity-recheck.md` §Sources.
