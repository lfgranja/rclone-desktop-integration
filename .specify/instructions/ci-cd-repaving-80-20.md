# Instrução obrigatória — repaginada do CI/CD (próximo ciclo 80/20)

- **Origem**: assess `ci-cd-repaginacao-zero-path-aware` em `projetos/mdmv-dark-factory/.specify/assessments/ci-cd-repaginacao-zero-path-aware/decision.md`, veredito `go` faseado. Este arquivo o traz para o ALVO; o assess no HQ é a referência completa.
- **Obrigatória**: o próximo ciclo 80/20 deste repositório deve executar esta repaginada (fases A→B→C) antes de qualquer feature nova.
- **Invariante de ouro**: otimizar **sem reduzir confiabilidade**. Nunca relaxar check, nunca filtrar trigger de workflow requerido, nunca force-merge.

## Achado estrutural que a instrução incorpora

Workflow filtrado por `paths:` que não dispara **não cria status**: o contexto required fica `pending` para sempre e trava o merge (comportamento do Forgejo; o risco vale para qualquer provider). Em push, path filter já causou falso-verde de deploy neste portfólio. Portanto:

- **REJECT** (neste ciclo; a matriz do assess separa ADOPT/ADAPT/DEFER/AVOID/REJECT): `paths:` no trigger de workflow requerido; `cargo test -p` sem fecho reverso; testmon como gate sem replay; ML preditivo; Bazel; Buildkite; Earthly; workflows gêmeos inversos.
- **ADOPT como base**: disparar sempre → job `changes` determinístico decide dentro → jobs por domínio condicionais → **um único agregador `if: always()` como required**, com o nome de contexto preservado (`verify.sh (MDMV satellite gate)` neste repo) e **semântica antifalso-verde**: o agregador falha se qualquer job necessário estiver vermelho, cancelado ou inesperadamente `skipped` (nunca basta sair 0 após skips); conjunto `shared ⇒ full` versionado (lockfiles, gate/policy, workflows, toolchain); deploy só com prova de gate do mesmo SHA; full pós-merge/nightly permanente.

## Fase A (neste repo, primeiro ciclo após esta instrução)

1. Preservar o contexto required `verify.sh (MDMV satellite gate)` e o trigger sem filtros (feito no ciclo corrente: caches + concurrency já adicionados).
2. Introduzir o job `changes` (determinístico: lista de paths por domínio a partir do diff do PR; `shared` ⇒ full).
3. Migrar para o agregador único `if: always()` como required; os jobs de domínio ficam condicionais (Rust, frontend, e2e/Tauri, docs/gates).
4. **Canários obrigatórios (critério de aceite da Fase A)** antes de ativar context novo:
   - PR somente de docs ⇒ jobs pesados `skipped`, agregador verde.
   - PR tocando `Cargo.lock`/`verify.sh`/workflow/toolchain ⇒ conjunto completo.
   - PR com teste vermelho plantado ⇒ agregador vermelho (nunca falso-verde).
   - Contexto required antigo ausente ⇒ merge bloqueado (prova de que o nome foi preservado).
5. Itens `[NV]` do assess (semântica de `skipped` na versão do Forgejo/GitHub, matrix vazia, `cache.enabled`) só deixam de ser `[NV]` com canário observado.

## Fase B (após A verde)

- Sharding medido por tempo real de cada job (ex.: legs de DB/frontend em matrix); `vitest --changed`; quarentena de flaky com dono; cache persistente por pool de confiança; `gate-the-gate` (rodar o próprio verificador de gates).
- Rust affected: `cargo metadata` → fecho reverso (`rdeps()`); nunca `-p` sem fecho.
- Pesados (cobertura, Lighthouse, e2e completo) migram para pós-merge/nightly **sem baixar o nível** do que roda no PR.
- verify-once por tree-hash.

## Fase C (opcional, por medição)

- Woodpecker piloto em 1 projeto Rust; Dagger; sccache S3 se a frota for efêmera; merge queue sidecar se houver contenção medida.

## Regras de execução

- Cada fase com canários observados vira `[EV]`; o que não foi observado fica `[NV]`.
- Mudança de `ci.yml` protegido é Tier 4 por repo: exige a autorização do SWE; a autorização desta rodada está registrada no PR #316 e no C029.
- O gate autoritativo continua sendo `verify.sh`; a repaginada reorganiza onde/quando ele roda, nunca o que ele verifica.
