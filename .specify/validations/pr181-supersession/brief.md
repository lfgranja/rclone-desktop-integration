# Brief: auditoria de supersessão da branch `pr181` (ciclo 193)

**Data**: 2026-12-15 · **Objeto**: branch local `pr181` @ `4070352` (único commit único sobre merge-base `da2154d`, PR #180) · **Tipo**: diagnóstico decisório + escalonamento ao SWE (deleção de branch não mergeada é decisão humana — §2 do ciclo 80/20)

## Veredito

**`pr181` está integralmente superseded pelo `dev` atual.** Nenhum hunk do commit único `4070352` ("exibir lifecycle por remote no painel read-only") precisa de cherry-pick: a funcionalidade foi entregue, em forma superior, pelas specs 005/006 (entradas bulk com lifecycle, mutações connect/disconnect/edit/remove, badges localizados por tom). **Recomendação ao SWE/operador: deletar a branch local `pr181`** (não existe branch remota `pr181` — `git ls-remote origin refs/heads/pr181` vazio em 2026-12-15). O commit permanece recuperável por reflog/objetos git após a deleção, dentro da janela normal de GC.

## Método

- Diff completo auditado: `git diff da2154d pr181` (6 arquivos, +89/−8) lido hunk a hunk.
- Equivalentes localizados no `origin/dev` atual (604c410 + 191/192) por arquivo/símbolo, com âncoras abaixo.
- A evidência própria do `pr181` (`validations/remote-lifecycle-panel/`) foi lida: check/unit verdes à época, e2e local bloqueado por carga (porta 4173 ocupada por outro projeto) e CI remoto pendente — ou seja, a branch nunca teve prova remota.

## Tabela hunk a hunk

| # | Hunk do `pr181` | Equivalente atual no `dev` | Estado |
|---|---|---|---|
| 1 | `App.svelte`: importa `remoteLifecycle` (singular) no cliente e passa `paths` ao `createRemotesStore` | `App.svelte` monta cliente com `lifecycles: remoteLifecycles` (bulk) + create/update/remove/connect/disconnect; store sem `paths` | **Superseded** (desenho bulk substitui query por nome+paths) |
| 2 | `RemoteManager.svelte`: nome em span próprio + badge com enum cru (`data-state`, default `Invalid`) | Entradas `{name, lifecycle}` com `lifecycleMeta` (rótulos PT `conectado`/`desconectado`/`inválido`, tons, títulos) + ações conectar/editar/remover (`RemoteManager.svelte:12-23,230-238` no head atual) | **Superseded superior** |
| 3 | Store: tipo `RemoteLifecycle`, método `remoteLifecycle(name, paths)` no cliente, `lifecycles: Record` no store, `setLifecycles` no mock | Mesmo union em `lib/api/remotes.ts:3`; `RemoteLifecycleEntry {name, lifecycle}` (`remotes.ts:5-8`); comando bulk `remote_lifecycles` registrado (`src-tauri/src/main.rs:26,167`); mock `setRemotes(entries)` | **Superseded** |
| 4 | Testes: render de lifecycle + default `Invalid` para desconhecido | `remote_manager.spec.ts` atual cobre badges/tons/ações (suíte verde no ciclo 190) + e2e `tests/e2e/remote_lifecycle.spec.ts` existente | **Superseded** |
| 5 | `validations/remote-lifecycle-panel/{test-roadmap,evidence}.md` (4 passos no roteiro, e2e `[NV]` por carga, CI pendente) | Registros das specs 005/006 em `.specify/validations/drive-parity-rclone/` e `max-parity-experience-rclone/` com prova remota | **Superseded como registro** (arquivos do `pr181` só existem naquele commit) |

## Nuances honestas

- O command Tauri singular `remote_lifecycle` que o `pr181` reutilizava **continua registrado** no `dev` atual — a supersessão é de desenho de frontend/store, não de backend. Nada no `pr181` depende de backend removido, e nada do backend atual depende do `pr181`.
- A deleção da branch não apaga o commit dos objetos git imediatamente (reflog + janela de GC); a recuperação continua possível por SHA (`4070352`) por um período — a janela exata é `[NV]` (depende de `gc.reflogExpire` do repo, não inspecionado como gate).
- Esta auditoria **não** deleta nada: registra `preserved-unmerged` no ledger com a recomendação e escala a decisão de deleção ao SWE/operador (dono da branch, segundo o ROADMAP §6: "não apagar sem decisão").

## O que resta ao SWE (passos concretos)

1. Confirmar a leitura desta tabela (diff `da2154d..pr181` vs âncoras no `dev` citadas).
2. Deletar a branch local `pr181` (`git branch -D pr181` no checkout principal) — não há branch remota correspondente.
3. Opcional: anotar no `STATE.md` a deleção executada (delta verificável posterior, não neste ciclo).

## Fontes

- `git diff da2154d pr181` (6 arquivos, +89/−8) — leitura integral no ciclo 193.
- Âncoras no `dev`: `apps/desktop/src/lib/api/remotes.ts:3,5-8`; `apps/desktop/src/lib/components/RemoteManager.svelte:12-23,230-238`; `apps/desktop/src-tauri/src/main.rs:26,167`; `apps/desktop/src/lib/stores/remotes.svelte.ts` (`setRemotes` de entradas).
- `git ls-remote origin refs/heads/pr181` vazio (2026-12-15; o glob `*pr181*` casa a branch deste PR, `feature/193-pr181-supersession`); `git log origin/dev..pr181` = só `4070352`.
