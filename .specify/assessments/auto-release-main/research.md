# Idea Research: Release automático a cada merge em main deve existir?

- **Slug**: auto-release-main
- **Created**: 2026-12-13
- **Evidence confidence (overall)**: high — pipeline atual lido de código+runs; ferramentas em docs primárias de dois upstreams independentes; `[NV]`s escopados e não-carregantes declarados

## Camada por eixo (pergunta + destino dos NCs)

Pergunta decisória: **que evidência separa `go` de `kill`/`needs-clarification`?** Critério: se o pipeline atual já publica automaticamente após o merge humano e o que falta é só política escrita, há `go` estreito para formalizar; se a evidência mostrar que automação por merge conflita com R7/Tier-4 sem caminho configurável, o veredito rejeita a automação literal. 4 eixos, 1 subagente cada, síntese do orquestrador. Regime: HEAD `275ca9e` (2026-12-13); runs amostrados de 2026-12-12/13.

| Eixo | Pergunta | NC-1 (“cada merge”?) | NC-2 (portão humano?) | NC-3 (fontes de versão?) |
|---|---|---|---|---|
| `capacidades-reais` | como o pipeline atual se comporta? | cadência real 61 merges × 3 tags → `decide` | bump humano pré-merge → `decide` | conjunto de 3 arquivos `[EV]` → `decide` |
| `release-pls-cocogitto` | o que as ferramentas fazem/configuram? | releasable-only, nunca literal → `decide` | Release PR = novo portão humano → `decide` | feasibility externa plausível/`[NV]` layout → `decide` |
| `alternativas-e-inacao` | custo das alternativas e do manual | cadência != todo merge em todas → `decide` | humano residual por alternativa → `decide` | superfície estreita fora da raiz → `decide` |
| `restricoes-governanca` | o que R7/Tier-4/SemVer exigem ou vedam? | R7 tensiona “todo merge” → `decide` | merge humano é o portão; publicação pós-merge é exigida → `decide` | sync manual triplo vigente → `decide` |

### Registro de claims (só as carregáveis)

| ID | Afirmação carregável | Selo/confiança | Destino |
|---|---|---|---|
| RA-01 | O pipeline atual **consome** versão, não a produz: push em `main` dispara `release.yml`, que lê só `tauri.conf.json`, gateia por asset `.deb` existente e só então constrói (build-before-create deliberado, ciclo 092) | `[EV]` high (local, código comentado) | shape A: manter gate; premissa “deveria gerar” é falsa como descrição |
| RA-02 | Bumps são manuais/humano-gated: 3 tags em 2026-12-05..10 contra 61 merges `dev→main`; bump puro custa 1 commit/3 arquivos; único drift observado foi 1 fix de `Cargo.lock` pré-tag | `[EV]`/`[MT]` high (git log) | shape A: custo do manual é baixo e medido |
| RA-03 | Fontes vivas de versão = `{tauri.conf.json (fonte do tag), Cargo.toml do crate Tauri, Cargo.lock}`; `libs/* 0.1.0` fora do conjunto; sincronia é convenção manual (ausência de check escopada a `.github/`, `scripts/`, `verify.sh`, `build.rs`) | `[EV]` high p/ conjunto; `[INF]` alta p/ ausência de check | NC-3 local → `decide` |
| RA-04 | `CHANGELOG.md` é inconsistente entre bumps: entradas em 0.0.2/0.0.3, ausentes em 0.0.1 e no bump puro 0.0.4 | `[EV]` high (local) | shape A: changelog obrigatório é o conserto real |
| RA-05 | release-please mantém um **Release PR**; tag/release só ao mergeá-lo; releasable = `feat`/`fix`/`deps` — `chore`/`build`/docs não geram release (lista de unidades da estratégia `rust` `[NV]`) | `[EV]` high p/ fluxo+filtro default (Family A, googleapis) decide: premissa “a cada merge” falsa nas duas ferramentas |
| RA-06 | release-please cobre as 3 fontes via estratégia `rust` (+ manifest/`cargo-workspace`) e `extra-files` GenericJson `$.version`; comportamento no workspace Tauri em subdiretório com dois lockfiles é `[NV]`; prerelease alpha exige config explícita | `[EV]` high p/ mecanismo; `[NV]` p/ layout | decide: adoção só com spike dry-run |
| RA-07 | cocogitto: `cog check`/`verify` fiscalizam Conventional Commits; `cog bump --auto` cria commit+tag locais por `fix`/`feat`/breaking, exige push-back com credenciais, version-files só via hooks caseiros, e falha de pós-hook **sem rollback** | `[EV]` high (Family B, cocogitto) | decide: bumper automático é o pior encaixe dos três |
| RA-08 | Nenhuma das duas constrói o `.deb`/payload Dolphin — o build de asset continua workflow downstream; com `GITHUB_TOKEN` padrão, tag do release-please nem dispara o `release.yml` seguinte (precisa PAT/App) | `[EV]` high (A+B) | shape: automação de bump ≠ automação de release completa |
| RA-09 | Governança vigente **exige** publicação automática disparada pelo merge humano `dev→main` (HQ `padrao-autonomia:15,35`) e **exige antes** R4 aprovado + SemVer/changelog FR/T/bug + rollback + comunicação por escopo (R7); agente não altera workflow/policy | `[EV]` high (mesma família HQ, declarado) | decide: portão humano fica; bump pós-merge conflita com registro prévio |
| RA-10 | SemVer em `0.y.z`: qualquer coisa pode mudar; `-alpha` é precedência menor e instável por definição; versão lançada não se muta nem se reutiliza | `[EV]` high (semver.org, item 9/FAQ) | define: release frequente em alpha é identidade, não estabilidade |

Não-carregantes (risco nomeado): o comportamento do release-please no workspace em subdiretório com dois lockfiles (`[NV]`) — se falso, cai só o item de spike futuro, não o veredito; comportamento `cog bump --auto` com zero commits releasáveis (`[NV]`) idem.

## Users & Demand

- A demanda nomeável é a do operador/SWE (pergunta explícita: “deveria estar configurado assim? Não está?”) — não é demanda de usuário final do produto; tratar como governança de release, não como feature — `[source: intake.md]` (confidence: medium).
- O comportamento observável que sustenta a pergunta é local: 61 merges em `main` numa semana produziram 3 tags, e 8/8 runs recentes do `release.yml` foram no-op de 8–18s com steps de build skipped — `[source: capacidades-reais F6]` (confidence: high). Quem lê “release automático a cada merge” espera tag nova por merge; o pipeline entrega no-op silencioso.

## Prior Art

- Interno: o desenho atual é decisão registrada, não omissão — o asset-gate de presença de `.deb` e o build-before-create nasceram do incidente do ciclo 092 (releases `v0.0.1/v0.0.2-alpha` sem asset), e a política (`docs/governance/release-policy.md`) já declara deploy = release disparada pelo merge humano com bump prévio no código. Os bumps 0.0.2/0.0.3 vieram embutidos em commits de feature; o 0.0.4 (ciclo 133, decisão SWE em entrevista) foi o primeiro bump puro dedicado — `[source: capacidades-reais F2/F4]` (confidence: high).
- Externo: release-please é a ferramenta dominante do fluxo “Release PR” no GitHub (adapter oficial Google) e o cocogitto é o bumper local-commitado do ecossistema Conventional Commits; semantic-release é o terceiro nome usual, mas assume ecossistema npm (plugins default incompatíveis com este repo sem troca de plugin) — `[source: release-pls-cocogitto §1/§5, alternativas-e-inacao B-01..B-05]` (confidence: high).

## Market & Context

- Não há mercado de produto aqui; o “mercado” é de ferramentas de release: duas primárias independentes (googleapis/release-please e cocogitto) convergem no mesmo ponto que desmente a premissa — **nenhuma publica a cada merge**; ambas filtram por commits releasáveis (`feat`/`fix`, breaking) e nenhuma constrói o asset `.deb` — `[source: release-pls-cocogitto §2/§6/§8]` (confidence: high).
- Custo de não fazer nada: a cada promoção sem bump, um no-op de ~10s e nenhuma release — barato. O custo real observado não é o no-op: é a **inconsistência de CHANGELOG** (2 de 4 bumps sem entrada) e a ausência de política escrita de *quando* bumpar, que reabre a pergunta a cada ciclo.

## Data & Constraints

- Fontes de versão (HEAD): `tauri.conf.json:4` (fonte do tag, lida por `release.yml:29`), `Cargo.toml:5` do crate Tauri, `Cargo.lock:2379` — todos `0.0.3-alpha` no `dev` (0.0.4 em PR #497); `libs/*` em `0.1.0` fora do conjunto; sem `version` em `package.json` — `[source: capacidades-reais F3]` (confidence: high).
- Restrições que mandam no desenho: R7 exige R4 aprovado **antes** de release, com SemVer + changelog FR/T/bug + rollback + comunicação por escopo (`.specify/memory/constitution.md:32,34`); merge `dev→main` é Tier-4 humano e a publicação automática pós-merge é o desenho HQ exigido (`padrao-autonomia-merge-dev.md:15,35`); agente não altera workflow/policy (`:16,26`); item 3 do SemVer proíbe mutar/reusar versão lançada — `[source: restricoes-governanca §§1–7]` (confidence: high, mesma família HQ declarada).
- Toolchain observada: o repo já escreve Conventional Commits por convenção (histórico `feat/fix/docs/chore` + merges `Merge pull request #N`), mas merge-commits não são convencionais — fricção documentada para `cog check` (precisa `ignore_merge_commits`/escopo `--from-latest-tag`) e para o override do release-please (não funciona com plain merges) — `[source: release-pls-cocogitto §8]` (confidence: high).

## Evidence Against the Idea

- **A premissa está factualmente errada nas duas ferramentas**: “release novo a cada merge” não é o que release-please nem cocogitto fazem — ambos filtram `feat`/`fix`(/breaking) e ignoram `chore`/`build`/docs por padrão; merges de reconciliação/docs (obrigatórios neste repo) jamais gerariam release neles — `[source: release-pls-cocogitto §2/§6, alternativas-e-inacao A-03]` (confidence: high).
- **Automatizar o bump não remove nenhum gate humano que importe**: release-please apenas desloca o ato manual para “mergear o Release PR” (um segundo caminho de merge em `main`, fora da promoção `dev→main`); cocogitto mantém o bump manual-comando e adiciona push-back com credenciais de escrita e falha de pós-hook sem rollback — `[source: alternativas-e-inacao §C, release-pls-cocogitto §5/§10]` (confidence: high).
- **O custo alegado do manual é ~zero na evidência**: bump puro = 3 linhas em 1 commit; zero drift `tauri.conf`≠`Cargo.toml` em 11 commits tocados; único incidente foi 1 fix de lock no mesmo dia, pré-tag — `[source: alternativas-e-inacao A-01/A-02]` (confidence: high).
- **R7 colide com publicar primeiro, registrar depois**: release automática por merge publicaria escopos sem R4 emitido (002/004/005/006 hoje) e sem registro por escopo — o desenho vigente (bump+registro no head que o humano mescla) é o que a portaria descreve — `[source: restricoes-governanca §§1–2/§9]` (confidence: high).
- **O token padrão quebra a cadeia**: tag criada pelo release-please com `GITHUB_TOKEN` não dispara o `release.yml` seguinte; seria preciso PAT/App — permissão nova, rotação e superfície de credencial novas por um problema de 3 linhas — `[source: release-pls-cocogitto §4]` (confidence: high).

## Gaps & Open Questions

- NC-1, NC-2 e NC-3 seguem ao `decide` com destino único: NC-1 (definição de “releasável” = promoção com mudança `feat`/`fix` desde a última tag, não merge literal); NC-2 (promoção humana continua o portão; versão/notas continuam pré-merge); NC-3 (conjunto de 3 fontes respondido localmente; cobertura por ferramenta só com spike, deferido).
- `[NV]` não-carregantes: comportamento do release-please no workspace Tauri em subdiretório com dois lockfiles; `cog bump --auto` com zero releasáveis; termos/permissões da instalação do App do release-please; duração em minutos do trabalho manual por bump (nenhuma fonte mede).

## Sources

- Locais (worktree `auto-release-main`): `intake.md`; `sources/capacidades-reais.md`; `sources/alternativas-e-inacao.md`; `sources/restricoes-governanca.md`; `.github/workflows/release.yml`; `docs/governance/release-policy.md`; `.specify/memory/constitution.md`; `.specify/releases/*/release.md` (policy: local).
- Externas (policy: confirmed-by-user): googleapis/release-please + release-please-action (README/customizing/manifest-releaser/troubleshooting), cocogitto docs (guide bump/check/verify/monorepo/recipes, ci_cd action/bot, config reference), conventionalcommits.org v1.0.0, semver.org/lang/pt-BR, semantic-release.org (configuration/plugins) — URLs completas nos arquivos de fonte.
