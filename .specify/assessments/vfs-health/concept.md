# Concept: saúde do cache VFS e disco por mount

- **Slug**: vfs-health
- **Created**: 2026-12-20
- **Recommended option**: A

## Options

### Option A — Painel read-only por mount
Cartão por mount com `bytesUsed`/`CacheMaxSize`, `files`, `erroredFiles`, `uploadsQueued/InProgress`, `metadataCache` e disco via `core/du` do `diskCache.path`; rótulos honestos para cache off e ambiguidade.
- Prós: usa API existente (`vfs/stats`, `core/du`, `mount/listmounts`), sem risco de escrita, testável por payloads.
- Contras: só mostra (não resolve o cache cheio sozinho).

### Option B — Painel + ações
A + `vfs/forget`, `queue-set-expiry` e o gate de unmount seguro.
- Prós: resolve as dores de fato.
- Contras: depende de #3 (opções de mount) e #2 (unmount), mais risco e mais wire.

### Option C — Do nothing
- Prós: zero risco. Contras: dor alta segue invisível; não satisfaz o goal.

## Recommendation

**A agora**; **B depois** de #3/#2, reusando este painel. A é o menor incremento com consumidor real (painel) e evidência completa.

## Out of Scope (for the recommended option)

Ações sobre o cache, tempo real, atribuição sob ambiguidade, plataformas não-Linux.

## Assumptions to Validate

- O fork pinado expõe `vfs/stats` e `core/du` (sonda ao vivo).
- O payload tem os campos do v1.76.0 (validar por parse defensivo).
- `mount/listmounts` + `vfs/list` bastam para a junção Fs.
