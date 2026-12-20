# Idea Research: saúde do cache VFS e disco por mount

- **Slug**: vfs-health
- **Created**: 2026-12-20
- **Pergunta decisória**: o que separa `go` de `defer/kill` para expor `vfs/stats`/`core/du` num painel por mount?
- **Evidence confidence (overall)**: high
- **Fontes**: `sources/vfs-health.md` (evidência do subagente, com tabela de fontes e execução local).

## Users & Demand

Dores #1 (cache enche o disco) e #3 (mount preso com uploads pendentes) são as mais frequentes do eixo de dores; nenhum concorrente oferece visão de cache VFS.

## Prior Art

O rclone expõe `vfs/stats`, `vfs/queue`, `vfs/list`, `core/du`; o app já usa `mount/listmounts`, `core/stats`, `operations/about|fsinfo`, `vfs/refresh`; **não** usa `vfs/stats` nem `core/du` (`libs/infra/src/rc/http_client.rs`).

## Market & Context

Pulado: produto interno/satélite, não é um produto novo.

## Data & Constraints

- A junção mount→VFS é por `Fs == nome em vfses`; com 2+ VFS do mesmo fs o RC **não endereça** (`more than one VFS active`, `fs[0]` → `no VFS found`) `[EV]`.
- Cache off (default do app) ⇒ `vfs/stats` sem `diskCache` e `vfs/queue` = `{}` `[EV]`.
- `bytesUsed` defasa (cleaner, 60 s) e não é uso de disco; `outOfSpace` é flag transitória; `metadataCache` é O(n) `[EV]`.
- Superfície do fork pinado `[NV]` até sonda ao vivo.

## Evidence Against the Idea

Números em tempo real não são confiáveis; atribuição por mount é ambígua em cenários legítimos; `outOfSpace`/`bytesUsed` mal rotulados virariam alarme falso.

## Síntese

`go` para um painel **read-only** por mount (cartão com `bytesUsed`/`CacheMaxSize`, `files`, `uploadsQueued/InProgress`, `erroredFiles`; disco via `core/du` do `diskCache.path`), com rótulos honestos ("sem cache em disco" quando off, "ambíguo" quando 2+ VFS, `bytesUsed` como estimativa do cleaner). `defer`: atribuição por mount sob ambiguidade e números em tempo real. `kill`: `outOfSpace` como alarme de disco cheio, `bytesUsed` como uso real de disco.

## Gaps & Open Questions

- `[NV]` o binário fork pinado responde a `vfs/stats`/`core/du`? (sonda ao vivo no implement)
- `[NEEDS CLARIFICATION: onde exibir o painel (StatusTile/PathManager vs. nova seção)?]`
- `[NEEDS CLARIFICATION: polling aceitável (a cada 2 s como o resto) dado metadataCache O(n)?]`

## URL Trust Policy

Fontes públicas `https` (rclone.org, github.com, forum.rclone.org) sob pergunta de eixo registrada → classe pública permitida sob o pedido do operador (branch `confirmed-by-user`, intake); nenhuma recusada; nenhum redirect seguido por conta própria.

## Fontes

Ver `sources/vfs-health.md` §6 (rc, mnt, src, issues #5816/#4442/#6005/#8779/#1909, fork, repo, live).
