# Evidência — alternativas de cadência/bump e custo da inação (manter manual)

- **Slug**: `auto-release-main` · **Eixo**: `alternativas-e-inacao`
- **Papel**: coletor de evidência; sem veredito, sem recomendação de adoção.
- **Pergunta decisional**: quais são as alternativas críveis de cadência/bump de release (incluindo manter o padrão manual atual) e o que cada uma custa neste repo?
- **Captura**: sessão de 2026-12-12. `intake.md` desta slug lido como dado. Refs git locais do worktree (`feature/135-auto-release` em `275ca9e`); estado remoto além do snapshot local = `[NV]`.
- **Selos**: `[EV]` lido na primária/código · `[EV-mirror]` síntese/espelho do mesmo primário · `[MT]` medição local reproduzível pelo comando registrado · `[INF]` inferência declarada · `[NV]` não verificado. Confiança (alta/média/baixa) por achado.
- **URLs**: sanitizadas (sem query string/token). Fetch direto em 2026-12-12.

## A. Histórico local de bumps manuais

Comandos (regime: refs locais do worktree, 2026-12-12):

```bash
git tag -l --sort=v:refname --format='%(refname:short)|%(creatordate:iso)|%(objectname:short)'
git show --stat <commit>            # por commit de bump/promocao
git log origin/main --first-parent --since=2026-12-05 --until=2026-12-13 --format='%h %ad %s' --date=short
git show <ref>:apps/desktop/src-tauri/tauri.conf.json   # + Cargo.toml/Cargo.lock, por tag
```

### A-01 — Linha do tempo: 3 tags em 2026-12-05..10 + 1 bump não-promovido em 2026-12-12 `[MT, alta]`

| Versão | Commit(s) do bump | Data | Arquivos do commit | CHANGELOG | Tag |
|---|---|---|---|---|---|
| `0.0.1-alpha` | `67d571e` `chore(release): adotar SemVer e workflow de release no main` + fix `adbae71` | 2026-12-05 | `67d571e`: 4 arquivos (include `release.yml`+`release-policy.md`; versão em 2: `tauri.conf.json`, `Cargo.toml`). `adbae71`: 1 arquivo (`Cargo.lock`) | **sem entrada** — nunca ganhou seção; topo do `CHANGELOG.md` atual é `0.0.3-alpha` | `v0.0.1-alpha` em `e3fead3` (merge PR #238 `dev`), 2026-12-05 |
| `0.0.2-alpha` | `527bed9` `feat(validation): … and 0.0.2-alpha release` (bump **embutido** em feature) | 2026-12-10 | 15 arquivos no total; versão em 3 (`tauri.conf.json`+`Cargo.toml`+`Cargo.lock`), `CHANGELOG.md` +9 linhas | entrada `## [0.0.2-alpha] — 2026-12-10` criada no mesmo commit | `v0.0.2-alpha` em `973ee63` (merge PR #387), 2026-12-10 |
| `0.0.3-alpha` | `6de217e` `feat(release): attach the deb asset…` (bump **embutido** em feature de workflow) + follow-up `3e70f14` (sem versão; só wording do CHANGELOG/workflow) | 2026-12-10 | `6de217e`: 8 arquivos; versão em 3, `CHANGELOG.md` +4. `3e70f14`: 3 arquivos | entrada `## [0.0.3-alpha] — 2026-12-10` criada em `6de217e`, reescrita em `3e70f14` | `v0.0.3-alpha` em `c8ca800` (merge PR #393), 2026-12-10 |
| `0.0.4-alpha` | `db2e36b` `chore(release): bump version to 0.0.4-alpha (cycle 133)` — **puro** | 2026-12-12 | **1 commit, 3 arquivos, 3+/3−** (só os 3 de versão) | **sem entrada** — `CHANGELOG.md@db2e36b` topo segue `0.0.3-alpha` | **nenhuma tag local**; commit só em `feature/133-bump-004`/`origin/feature/133-bump-004`, fora de `HEAD` (`275ca9e`, PR #496), `origin/main` e `origin/dev` (todos em `0.0.3-alpha`). Estado do PR #497 no remoto: `[NV]` neste snapshot |

Fontes: `git show --stat`/`git show <c> -- <arquivos de versão>` dos commits acima; `git tag -l`; leitura de `CHANGELOG.md` e `docs/governance/release-policy.md` no worktree — 2026-12-12 `[EV, alta]`.

Nota de escopo `[MT, alta]`: a tag legada `v0.1.0` (2025-09-15, `b13877d`) é anterior à adoção SemVer/Tauri deste ciclo e não entra na contagem; antes de `67d571e` os arquivos Tauri estavam em `0.1.0` (desde `cd61030`, 2026-11-29).

### A-02 — Drift: zero `tauri.conf.json` ≠ `Cargo.toml`; um drift de `Cargo.lock` pré-tag `[MT, alta]`

- Varredura nos 11 commits de `HEAD` que tocaram `tauri.conf.json`/`Cargo.toml`: **0** com versões divergentes entre os dois; nas 3 tags, os três arquivos (`tauri.conf.json`, `Cargo.toml`, `Cargo.lock` do crate Tauri) concordam `[MT, alta]` (comando em A).
- Único incidente: na árvore de `67d571e` (2026-12-05), `tauri.conf.json`+`Cargo.toml` já eram `0.0.1-alpha` mas `Cargo.lock` seguia `0.1.0`; corrigido no commit seguinte `adbae71` no mesmo dia (`fix(release): sincronizar Cargo.lock do Tauri com versão 0.0.1-alpha`, 1 arquivo), antes da promoção/tag `[EV, alta]`. Custo observado: **1 commit de fix no mesmo dia, nenhum tag afetado**.
- `[NV]`: se existe check determinístico de sincronia em `verify.sh`/CI (não lido por este eixo) ou se o drift foi pego por leitura humana.

### A-03 — Cadência: merges em `main` são ~20× mais frequentes que tags `[MT, alta]`

- Regime: `git log origin/main --first-parent --since=2026-12-05 --until=2026-12-13` = **61 commits first-parent**, todos `Merge pull request #N from lfgranja/dev` (promoções `dev→main`), em 2026-12-05..12 `[MT, alta]`.
- Tags no mesmo regime: **3** (`v0.0.1-alpha` 12-05, `v0.0.2-alpha` e `v0.0.3-alpha` 12-10) + 1 bump pendente (`db2e36b`, 12-12, sem tag local). Ou seja, mesmo sem automação, a cadência *de fato* não é "a cada merge": é "a cada promoção marcada por bump prévio".
- Coerência com o desenho atual `[EV, alta]`: `.github/workflows/release.yml` roda em todo `push` em `main`, lê `version` de `tauri.conf.json`, e é **idempotente por gate de asset** — release existente com `.deb` ⇒ `needed=false`, sem build (linhas 39–55). Merge sem bump = no-op barato por desenho, não release nova.

### A-04 — Tratamento de CHANGELOG é inconsistente entre bumps `[EV, alta]`

- `0.0.1`: nenhuma entrada (criada depois? não — topo atual `[0.0.3]`/`[0.0.2]`/`[1.3.0]`, `CHANGELOG.md` linhas 3–16) `[EV, alta]`.
- `0.0.2`/`0.0.3`: entrada datada + parágrafo, no mesmo commit do bump `[EV, alta]`.
- `0.0.4`: bump puro **sem** entrada `[EV, alta]` (A-01). É a única assimetria de conteúdo observada quando o bump é isolado.

### A-05 — Superfície de versão é estreita e fora da raiz `[EV, alta]`

- Só o crate Tauri carrega a versão de produto: `apps/desktop/src-tauri/Cargo.toml` (`0.0.3-alpha` em `HEAD`/`origin/main`/`origin/dev`) + `tauri.conf.json` + `Cargo.lock` ao lado dele `[EV, alta]`.
- `libs/domain/Cargo.toml` e `libs/infra/Cargo.toml` estão em `0.1.0` (versão própria, não a de produto) `[MT, alta]`; `apps/desktop/package.json` **não tem campo `version`** e **não há `package.json` na raiz** `[MT, alta]` (leitura direta em 2026-12-12).
- O Tauri é workspace Cargo separado (`[workspace]` em `apps/desktop/src-tauri/Cargo.toml`, conforme `AGENTS.md` do repo) `[EV-mirror, alta]` — qualquer ferramenta deve mirar um subdiretorio não-raiz com 3 arquivos, não a raiz.

## B. Alternativas (primárias, fetch 2026-12-12)

### B-01 — Manter o manual atual: bump humano + `release.yml` em `push main` (inação)

- **Mecanismo já vigente** `[EV, alta]`: `.github/workflows/release.yml` (push `main` + `workflow_dispatch`) lê `tauri.conf.json`, faz gate por asset `.deb`, constrói Dolphin+deb só se faltar asset, cria tag `v<version>` (prerelease se `-alpha/-beta/-rc`) e sobe o `.deb` com `--clobber`. em `docs/governance/release-policy.md`, `main` é decisão humana (SWE); promoção exige PR `dev→main` com CI verde no head exato.
- **Custo real observado** (de A): bump puro = 1 commit/3 arquivos/3+/3− (`db2e36b`); bumps embutidos em feature custam os 3 arquivos dentro de um commit que já existiria (`527bed9`, `6de217e`); incidente único = 1 fix de `Cargo.lock` pré-tag. Nenhuma fonte local quantifica minutos — `[NV]` para tempo.
- **Humano residual: tudo** — decidir bump, editar 3 arquivos (+ CHANGELOG, inconsistente, A-04), promover `dev→main`, rerun em falha de build (nota no próprio `release.yml` linhas 134–136: rerun do *mesmo* SHA; push novo com versão inalterada sobrescreveria o asset da tag antiga via `--clobber`).
- **Squash vs merge**: neutro — histórico local é merge-commit (`Merge pull request #N…`) e o bump entra como commit normal ou dentro do PR; nada no fluxo atual exige linearidade `[INF, alta]` sobre A-01/A-03.

### B-02 — Tag-triggered: humano bumpeia e empurra a tag; workflow responde à tag

- **Primária** `[EV, alta]`: GitHub Actions documenta filtro `on.push.tags` com globs (`v1.*` etc.); definir só `tags` faz o workflow **não** rodar para branches, e vice-versa — https://docs.github.com/en/actions/using-workflows/triggering-a-workflow
- **Diferença de custo vs B-01** `[INF, média]`: elimina a corrida push-main-no-op (A-03) e o `--clobber` sobre tag antiga quando versão não muda, porque o artefato nasce *da* tag; em troca, exige que alguém crie/empurre `vX.Y.Z` como ato explícito (passo humano novo ou o mesmo commit de bump virar tag).
- **Humano residual**: bump dos 3 arquivos + CHANGELOG + push da tag + promoção `dev→main` (se a tag for em `main`). Publicação do `.deb` continua no workflow existente, só muda o gatilho.
- **Squash vs merge**: neutro — tag é sobre um SHA, independente do estilo de merge `[INF, alta]`.

### B-03 — release-please (Action)

- **Primária** `[EV, alta]`: "automates CHANGELOG generation, the creation of GitHub releases, and version bumps… by parsing git history, looking for Conventional Commit messages, and creating release PRs"; ao mergear o Release PR, atualiza changelog/arquivos de versão, tagueia e cria a GitHub Release — https://github.com/googleapis/release-please
- **Fit Rust** `[EV, alta]`: estratégia `rust` = "A Rust repository, with a Cargo.toml (either as a crate or workspace…) and a CHANGELOG.md"; workspace exige manifest-driven + plugin `cargo-workspace` (mesma URL). `[NV, média]` neste eixo: se a estratégia `rust` padrão atualiza também `tauri.conf.json` e o `Cargo.lock` do workspace Tauri separado (A-05) sem `extra-files`/config — não demonstrado na primária lida; é o ponto que um spike precisaria provar.
- **Cadência != todo merge** `[EV, alta]`: só cria Release PR quando há "releasable units" (`feat`/`fix`/`deps`; `chore`/`build` não contam) desde a última tag. Aplicado a A-03 (61 promoções, muitas `docs`/`chore`), release-please *não* publicaria a cada merge — publicaria por acumulação até um humano mergear o Release PR.
- **Humano residual**: mergear o Release PR (ato de release) + promoção `dev→main` se o alvo for `main`; escrever commits convencionais `feat/fix!` corretos. Sem merge do Release PR, não há tag — o gate humano muda de lugar, não desaparece.
- **Squash vs merge** `[EV, alta]`: primária — "Both squash-merge and merge commits work with Release PRs", mas "**highly** recommend squash" (histórico linear, changelog limpo, bisect); `BEGIN_COMMIT_OVERRIDE` **não funciona com plain merge**. O repo hoje é merge-commit em tudo (A-03: 61/61 promoções são merge commits; padrão idem em `feature→dev`) `[MT, alta]` — adotar release-please com squash implicaria trocar o estilo de merge do repo, ou conviver sem override e com changelog potencialmente ruidoso por commits intermediários de PR.
- **Custo de setup nomeado na primária do Action** `[EV, alta]`: workflow com `permissions: contents/issues/pull-requests: write` + (org) "Allow GitHub Actions to create and approve pull requests"; com `GITHUB_TOKEN` padrão, recursos criados não disparam workflows seguintes — ação recomenda PAT próprio se CI deve rodar nos Release PRs — https://github.com/googleapis/release-please-action `[EV-mirror, alta]` para a regra em si: https://docs.github.com/en/actions/using-workflows/triggering-a-workflow (eventos de `GITHUB_TOKEN` não criam runs, exceto `pull_request` opened/synchronize/reopened em estado approval-required).

### B-04 — release-please (GitHub App) — só onde o custo muda `[EV, média]`

- A primária distingue usuários do GitHub App em dois pontos operacionais `[EV, alta]`: (i) rerun = label `release-please:force-run` no PR mergeado (Action: retry da invocação do workflow); (ii) App não cria Release PR novo se já houver PR com label `autorelease: pending` — https://github.com/googleapis/release-please
- Leitura de custo `[INF, média]`: App troca "workflow+token no repo" por "instalação do App no repo/org" e dispensa o PAT rotação-manual do B-03; em contrapartida, o comportamento de PR pendente vira bloqueio até limpeza manual do label. Termos/ preço/ permissões exatas da instalação: `[NV]` (doc de instalação não capturada neste eixo).

### B-05 — semantic-release

- **Primária** `[EV, alta]`: determina próxima versão, gera release notes e publica automaticamente a cada build bem-sucedido na release branch; extensível via plugins ("Support any package manager and language via plugins") — https://semantic-release.org/
- **Assunções npm-ecossistema** `[EV, alta]` (https://semantic-release.org/usage/configuration/): config via `.releaserc`/`release.config.*`/`release` em `package.json`; `repositoryUrl` default = campo `repository` do `package.json` ou origin git; **plugins default = `commit-analyzer`, `release-notes-generator`, `@semantic-release/npm`, `@semantic-release/github`**. Neste repo não há `package.json` na raiz nem `version` em `apps/desktop/package.json` (A-05) `[MT, alta]` — o default npm precisa ser removido/substituído, não apenas configurado.
- **Fit Rust/Tauri** `[EV, média]`: a lista oficial inclui `@semantic-release/git`, `@semantic-release/changelog`, `@semantic-release/exec` e, como *community*, `semantic-release-cargo` (hooks `verifyConditions/prepare/publish`) e `semantic-release-replace-plugin` (`prepare`) — https://semantic-release.org/extending/plugins-list/ `[EV, alta]` quanto à existência/hook; manutenção/compatibilidade desses plugins com workspace Tauri separado + `tauri.conf.json` + `Cargo.lock`: `[NV]` (páginas dos plugins não capturadas). `[INF, média]`: editar os 3 arquivos de A-05 no `prepare` e commitar de volta (`git`/`exec`) é trabalho de config próprio — o caminho "oficial" não cobre esses arquivos.
- **Cadência e humano residual** `[EV, alta]`: roda na branch de release (`main` default) quando há commits `feat/fix/BREAKING` desde a última tag; "any user with permission to push commits on [release] branches will be able to publish a release" (recomenda proteger branches) — mesma URL de configuração. Não há Release PR nem aprovação de release no modelo: o gate humano restante é só a promoção `dev→main` (Tier 4 do repo); merge de commit releasável em `main` ⇒ tag+release sem passo humano intermediário.
- **Squash vs merge**: primária lida não declara incompatibilidade com merge commits — o analyzer consome os commits individuais, preservados no histórico merge local `[INF, média]`; squash exigiria que o subject do squash carregasse o tipo convencional (não demonstrado em primária neste eixo) ⇒ `[NV]` quanto a receita oficial para este repo.

### B-06 — `cocogitto` / `release-pls` (citados no intake)

- `[NV]` neste eixo: não estavam na lista de fetch mandatada e nenhuma primária foi capturada; qualquer afirmação sobre eles exigiria leitura própria antes de pesar como alternativa. Registrado como lacuna, não como evidência de fit ou de custo.

## C. Quem continua humano, por alternativa `[EV/INF, alta]`

| Alternativa | Bump/versão | Aprovar release | Promover `dev→main` | Squash exigido? |
|---|---|---|---|---|
| B-01 manual atual | humano (3 arquivos) | humano implícito (promoção) | **humano (Tier 4)** | não |
| B-02 tag-triggered | humano (3 arquivos) + push da tag | humano (push da tag) | **humano (Tier 4)** | não |
| B-03 release-please Action | autom. no Release PR | **humano mergeia Release PR** | humano, se alvo=`main` | recomendado, não exigido; override não funciona em plain merge |
| B-04 release-please App | idem B-03 | idem B-03 | idem B-03 | idem B-03 |
| B-05 semantic-release | autom. na branch de release | **ninguém** (push releasável publica) | humano, se release branch=`main` | não declarado na primária |

## Evidência contra a ideia (o manual já é proporcional)

- **Raridade por desenho, não acidente**: 61 promoções `dev→main` vs 3 tags em 2026-12-05..12 (A-03) `[MT, alta]`. O workflow atual já transforma merge-sem-bump em no-op; o "custo" do manual não escala com merges, escala com releases — e releases foram **4 em 8 dias** de janela, com o único bump puro custando 3 linhas em 3 arquivos (`db2e36b`) `[MT, alta]`.
- **Falha observada é pequena e pré-tag**: 1 drift de `Cargo.lock` em 4 bumps, corrigido no mesmo dia com 1 commit de 1 arquivo, sem tag afetada; 0 drift `tauri≠Cargo` (A-02) `[MT, alta]`. A automação teria de custar menos que ~1 commit ocasional para vencer só neste eixo — hipótese não demonstrada `[NV]` sem spike.
- **Automação não remove o gate caro**: em B-03/B-04 o humano continua mergeando Release PR **e** promovendo `main`; em B-05 sobra a promoção mas some a aprovação de release (tensão Tier-4 a decidir no eixo próprio). O trabalho eliminado é só a edição de 3 arquivos+CHANGELOG — exatamente a parte que a história mostra embutida em commits de feature já existentes (`527bed9`, `6de217e`) `[EV, alta]`.
- **Custo de config é concentrado e não-trivial neste repo**: 3 arquivos num subdiretório de workspace separado, `package.json` sem versão, libs em `0.1.0` fora do produto (A-05) — B-05 exige trocar o plugin npm default e provar plugin Cargo/comunidade `[NV]`; B-03 exige provar que a estratégia `rust` alcança `tauri.conf.json`/`Cargo.lock` `[NV]`. Setup+spike é, em ordens de grandeza, maior que 1 commit de bump `[INF, média]`.
- **A inconsistência real é de CHANGELOG, não de versão**: `0.0.1` sem entrada e `0.0.4` sem entrada vs `0.0.2`/`0.0.3` com parágrafo (A-04) `[EV, alta]`. Release-please/semantic-release gerariam notas de commits, mas o histórico local mostra changelog escrito à mão como registro de validação R7 — se esse texto é evidência obrigatória, automação de notas não o substitui; se não é, a primária de nenhum dos dois foi lida afirmando equivalência `[NV]`.

## Gaps

- Tempo humano por bump/promocao (minutos) e custo de runner/CI por no-op: `[NV]` — nenhuma fonte lida mede.
- Estado remoto do PR #497 e de `v0.0.4-alpha`: `[NV]` no snapshot local (commit só em `feature/133-bump-004`).
- Se a estratégia `rust` do release-please atualiza `tauri.conf.json`+`Cargo.lock` do workspace Tauri separado sem config extra, e manutenção/compat do `semantic-release-cargo`: `[NV]` (ver B-03/B-05).
- Termos/permissões/preço da instalação do release-please App: `[NV]` (B-04).
- `cocogitto`/`release-pls`: `[NV]` neste eixo (B-06).
- Existência de gate determinístico anti-drift de versão em CI/`verify.sh`: `[NV]` (A-02).
