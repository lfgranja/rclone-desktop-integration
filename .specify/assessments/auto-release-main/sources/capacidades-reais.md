# Capacidades reais — pipeline de release atual (auto-release-main)

- **Axis**: evidência local (somente leitura). Sem decisão, sem síntese.
- **Pergunta decisional**: como o pipeline de release atual se comporta — gatilhos, fonte de versão, responsabilidade do bump, racional do asset-gate e desfechos observados?
- **Data dos comandos**: 2026-12-13 (~00:23–00:24Z). **HEAD do worktree**: `275ca9e04340d42919dcfab4bf165a937cc9fea4` (2026-12-12, "Merge pull request #496"), branch `feature/135-auto-release` == `origin/dev`.
- **Independência (declaração)**: leituras locais são primárias (código/workflow/git). Docs do mesmo repo (`release-policy.md`, `STATE.md`, `CHANGELOG.md`, `AGENTS.md`) **não são independentes do código** — registram intenção e foram usados só como racional registrado, nunca como prova de comportamento. Dados remotos via `gh` (GitHub) = `[EV-mirror]`.

## F1. Gatilhos do `release.yml` — push em `main` + dispatch manual; nenhum bump no workflow `[EV]` (confiança alta)

- `.github/workflows/release.yml:3-6` (lido na íntegra, 166 linhas): `on.push.branches: ["main"]` + `workflow_dispatch`. Sem gatilho por tag, por PR ou por path. Todo push em `main` dispara; o workflow **não contém nenhum passo de bump/CHANGELOG/tag manual** — consome a versão já commitada.
- `permissions: contents: write` (`:8-9`), necessário ao `gh release create`.
- **Versão lida de um único arquivo** (`:26-31`): `apps/desktop/src-tauri/tauri.conf.json`, campo `version`; tag derivada = `v$VERSION`. `Cargo.toml` **não** é lido pelo workflow.

## F2. Asset-gate, ordem build-before-create e prerelease `[EV]` (alta)

- Gate (`:39-55`, com racional nos comentários `:33-38`): `gh release view $TAG --json assets`; se algum asset contém `.deb` → `needed=false`; release inexistente **ou existente sem `.deb`** → `needed=true`. Todos os passos de build/create/upload são `if: steps.check.outputs.needed == 'true'`.
- Ordem (`:60-166`): build Dolphin em container Fedora (timeout 45m) → setup Node 22/cargo/Rust/apt → **build do `.deb` antes de criar a release** (timeout 30m) → `Create release if missing` → `gh release upload --clobber`. O passo de criação sai com `exit 0` se a release já existir (recupera release asset-less reaproveitando-a).
- Prerelease (`:149-152`): `VERSION` casando `*-alpha*|*-beta*|*-rc*` → `--prerelease`. Notas da release = string fixa (`:156`), **CHANGELOG não é usado como release notes**.
- Nota de recuperação registrada no próprio workflow (`:134-136`): rerodar o run falho (mesmo SHA); push mais novo com versão inalterada anexaria seu `.deb` à release da tag antiga via `--clobber`.

## F3. Fontes de versão vivas no HEAD (parte local do NC-3) `[EV]` (alta)

No HEAD (`0.0.3-alpha` nos três arquivos):

| Arquivo | Campo | Leitura |
|---|---|---|
| `apps/desktop/src-tauri/tauri.conf.json:4` | `"version": "0.0.3-alpha"` | **Fonte do tag** — lida por `release.yml:29` |
| `apps/desktop/src-tauri/Cargo.toml:5` | `version = "0.0.3-alpha"` | Espelho manual do crate Tauri |
| `apps/desktop/src-tauri/Cargo.lock:2378-2379` | pacote `rclone-desktop` `version = "0.0.3-alpha"` | Entrada do lockfile, sincronizada nos bumps |

- Fora do conjunto sincronizado: `libs/domain/Cargo.toml:3` e `libs/infra/Cargo.toml:3` = `version = "0.1.0"` (inalterados em todos os bumps — os diffs de bump tocam só os 3 arquivos Tauri). `apps/desktop/package.json`: nenhum campo `version` encontrado (grep vazio).
- `CHANGELOG.md:3` tem heading `## [0.0.3-alpha] — 2026-12-10` (manual, não lido pelo workflow).
- Nenhum config de automação presente: `cog.toml`/`cliff.toml`/`release-pls.toml` inexistentes; grep por `cocogitto|release-pls|git-cliff` em `.github/`, `docs/governance/release-policy.md`, `Cargo.toml`, `apps/desktop/package.json` = vazio.
- Nenhum check local de sincronia de versão encontrado no escopo varrido (`.github/`, `scripts/`, `verify.sh`, `build.rs`): a única leitura de `tauri.conf.json` é `release.yml:29`; `scripts/ci/classify_changes.sh:25` só classifica paths. Sincronia é convenção manual `[INF]` (alta) a partir dessa ausência + histórico (F4).
- Menções a `0.0.3-alpha`/`0.0.4-alpha` fora dos 3 arquivos vivem só em prosa histórica (`.specify/**`, `OBJETIVO.md`, `ROADMAP.md`, `CHANGELOG.md`) — excluídas como não-vivas conforme escopo.

**NC-3 (parte local) — destino sugerido (sem decidir)**: registrar no NC-3 que o conjunto local a configurar (ou a refatorar para fonte única) é exatamente `{tauri.conf.json (fonte do tag), Cargo.toml, Cargo.lock (rclone-desktop)}` + `CHANGELOG.md` manual fora do workflow; `libs/* 0.1.0` fora do conjunto. Se cocogitto/release-pls cobrem edição multi-arquivo sincronizada é questão do axis externo `[NV]` aqui.

## F4. Histórico de bumps — manual, humano, agrupado em ciclos `[EV]` (alta)

Autor de todos os commits abaixo: `Luís Felipe Mesquita Granja <730643+lfgranja@users.noreply.github.com>` (campo `Author` do git; bot não envolvido no registro local).

| De→Para | Commit (data) | Título | Arquivos do bump |
|---|---|---|---|
| 0.1.0→0.0.1-alpha | `67d571e` 2026-12-05 (+ fix `adbae71` mesmo dia) | `chore(release): adotar SemVer e workflow de release no main` | `tauri.conf.json`+`Cargo.toml` (+cria `release.yml`/`release-policy.md`); lock esquecido, corrigido em `adbae71` ("sincronizar Cargo.lock…") |
| 0.0.1→0.0.2-alpha | `527bed9` 2026-12-10 | `feat(validation): real-host evidence, Nautilus decision and 0.0.2-alpha release` | 3 arquivos + entrada no `CHANGELOG.md` — bump **embutido** em commit de feature |
| 0.0.2→0.0.3-alpha | `6de217e` 2026-12-10 | `feat(release): attach the deb asset to newly created releases` (ciclo 092, branch `feature/092-release-deb-asset`, PR #392) | 3 arquivos + entrada no `CHANGELOG.md` — bump **embutido** |
| 0.0.3→0.0.4-alpha | `db2e36b` 2026-12-12 | `chore(release): bump version to 0.0.4-alpha (cycle 133)` | **Só os 3 arquivos** (3+/3−), **sem `CHANGELOG.md`** |

- `db2e36b` **não está no HEAD** (`git merge-base --is-ancestor db2e36b HEAD` → NÃO; contido só em `feature/133-bump-004` e `origin/feature/133-bump-004`). PR #497 `[EV-mirror]` (`gh pr view 497`, 2026-12-13): OPEN, base `dev`, head `feature/133-bump-004`, autor `lfgranja` (`is_bot=false`), criado `2026-12-13T00:20:00Z`, sem merge. Como o gatilho é push em `main` (F1), merge em `dev` sozinho não releasa `[INF]` (alta).
- **Tags** (`git tag --sort=creatordate` + `ls-remote`): `v0.0.1-alpha` 2026-12-05 → `e3fead3` (Merge PR #238); `v0.0.2-alpha` 2026-12-10 → `973ee63` (Merge PR #387); `v0.0.3-alpha` 2026-12-10 → `c8ca800` (Merge PR #393). Todas lightweight (`objecttype=commit`, sem tagger). Padrão: bump entra em `dev`, merge de promoção `dev→main` vira alvo da tag. `[INF]` (alta): criação via `gh release create` do workflow (não há passo `git tag` no YAML e as tags são lightweight nos merge commits).
- Ancestralidade confirmada: `527bed9` ⊆ `973ee63`; `6de217e` ⊆ `c8ca800`.

## F5. `CHANGELOG.md` — formato e cobertura `[EV]`/`[MT]` (alta)

- Formato: heading `## [<versão>] — <data>`, parágrafo de prosa; `0.0.2-alpha` acrescenta subseção `### Changed` com bullets. Sem seção `[Unreleased]`. A seção `[1.3.0]` (2026-11-29) é legado de constituição, não release de produto.
- Bumps **com** entrada: 0.0.2 (`527bed9`), 0.0.3 (`6de217e`, depois editado em `3e70f14` sem novo bump). Bumps **sem** entrada `[MT]`: 0.0.1-alpha (ausente do arquivo) e 0.0.4-alpha em `db2e36b` (diff não toca o CHANGELOG).

## F6. Desfechos observados — `gh run list --workflow release.yml` `[EV-mirror]` (alta)

8 runs recentes (todos `push` em `main`, 2026-12-12, `success`; durações = `updatedAt−createdAt`):

| Run id | Criado (Z) | Duração | Head (`displayTitle`) |
|---|---|---|---|
| 49040556250 | 23:30:59 | 8s | `3bfa46f` Merge PR #493 |
| 49029016301 | 21:33:28 | 16s | `618130e` Merge PR #488 |
| 49021885332 | 20:23:00 | 8s | `ee3fa02` Merge PR #485 |
| 49014953577 | 19:15:14 | 9s | `f9ac998` Merge PR #482 |
| 49010551826 | 18:32:19 | 9s | `5c13ade` Merge PR #480 |
| 49005173880 | 17:40:16 | 10s | `d1b4ac7` Merge PR #465 |
| 48997948926 | 16:30:31 | 11s | `c28966d` Merge PR #462 |
| 48978917234 | 13:18:28 | 18s | `50becca` Merge PR #459 |

- Nos 8, `gh run view` confirma passo a passo: 8 steps `success` (setup/checkout/python/read-version/check) e **9 `skipped`** (todos os de build/create/upload) — no-op pelo asset-gate, não falha. `[EV-mirror]` por run.
- **Run real de build**: `48669684487` (head `c8ca800`, Merge PR #393) 2026-12-10T23:10:01Z→23:13:49Z (3m48s), 18 success/0 skipped, step "Build deb bundle" executado. Release `v0.0.3-alpha` `[EV-mirror]`: `isPrerelease=true`, publicada 23:13:44, asset `rclone-desktop-integration_0.0.3-alpha_amd64.deb` (3.500.854 B, sha256 `47211b56…f247f`), `targetCommitish=c8ca800…`.
- **Pré-092 asset-less confirmado remoto**: run `48642651818` (`973ee63`, PR #387) levou 10s/6 steps sem step de build → `v0.0.2-alpha` com `assets=[]`; `v0.0.1-alpha` também `assets=[]` (ambos `isPrerelease=true`) `[EV-mirror]`.
- Contexto: `git rev-list --count c8ca800..origin/main` = **170 commits** após a tag, e `origin/main:tauri.conf.json` segue `0.0.3-alpha` `[EV]` — merges em `main` sem bump disparam o workflow e caem no no-op por desenho do gate.

## Evidence Against the Idea (comportamento atual como desenho, não omissão)

1. **O asset-gate é recuperação deliberada, com ocorrência real** `[EV]`+`[EV-mirror]` (alta): os comentários (`release.yml:33-38`) descrevem exatamente o estado observado nas releases `v0.0.1/v0.0.2-alpha` sem `.deb` (F6). Sem o gate, rerun sobre release asset-less viraria no-op permanente; com ele, reconstrói. Build-before-create existe para falha de build nunca deixar release vazia.
2. **Promoção humana registrada como política** (mesmo-repo, não-independente — `docs/governance/release-policy.md:5,21-23,25-33`): deploy = release; merge em `main` é decisão humana (SWE), agentes não mesclam `main`; gates mínimos (CI verde no head exato, evidência, ACR) antes de promover; rollback = reverter + nova release incremental, **nunca reutilizar tag**. Fonte canônica declarada = `tauri.conf.json` com `Cargo.toml` espelhando (`:16-17`) — coerente com o código do workflow, divergente da ideia de bump automático por merge.
3. **O no-op observado é o comportamento projetado, não quebra** `[INF]` (alta): 8/8 runs recentes com steps de build `skipped` em 8–18s porque `v0.0.3-alpha` já tem `.deb` (F2+F6). O gatilho por merge **existe e roda**; o que não existe é bump — a automação presente é de consumo de versão, não de produção de versão.
4. **Cadência histórica é por ciclo/promocão, não por merge** `[EV]` (alta): 3 releases em 2026-12-05→10, cada uma amarrada a ciclo de validação/release (089/090, 091/092) e a merge de promoção `dev→main`; faixa de versões registrada é incremental gradual `0.0.1-alpha..0.99.99-rc99` (`release-policy.md:10`, mesmo-repo).
5. **Rota deliberadamente não usada registrada em prosa do repo** (mesmo-repo, não-independente): `.specify/memory/STATE.md:125` registra que dispatch a partir de `dev` foi deliberadamente não usado para o ciclo 092 — o asset real só seria `[EV]` após o merge de promoção. Contraponto factual: o run 48669684487 mostra que, pós-merge, o build **acontece** de fato `[EV-mirror]`.

## `[NV]` / limites desta evidência

- `[NV]`: desfecho do PR #497 (merge futuro) e qualquer release `0.0.4-alpha`; run id do `v0.0.1-alpha` (2026-12-05) não inspecionado individualmente — só o objeto da release (`assets=[]`).
- `[NV]` (fora deste axis): suporte de cocogitto/release-pls a multi-arquivo SemVer — parte externa do NC-3.
- Identidade de quem clicou merge além dos campos `Author`/autor do PR (`git log` mostra autor humano nos merge commits; committer físico não distinguido) `[NV]`.
