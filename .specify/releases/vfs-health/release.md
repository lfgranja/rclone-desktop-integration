# Release: vfs-health (spec 013)

**Data**: 2026-12-20 · **Trem de release**: `v0.0.x-alpha` (o bump de versão é decisão do SWE; esta nota descreve o incremento).

## SemVer

- Mudança: nova capacidade read-only (painel de saúde do VFS) sem quebra de contrato existente → **minor** no trem atual: `v0.0.17-alpha` (o bump efetivo é feito pelo trem de release, em `src-tauri/tauri.conf.json`).

## Changelog

- Painel read-only por mount: uso do cache VFS vs limite, arquivos, erros, uploads, cache de metadados e disco do diretório de cache (`vfs/list`, `vfs/stats`, `core/du`).
- Rótulos honestos: "sem cache em disco" (cache off), "ambíguo" (2+ VFS no mesmo fs), "indisponível" (falha), `bytesUsed` como estimativa do cleaner e `outOfSpace` como aviso do cache (nunca "disco cheio").
- Nada é persistido no app: cada leitura vem do rclone.

Fecha: FR-001..FR-009 do `specs/013-vfs-health/spec.md`.

## Rollback

Reverter os commits da branch `feature/013-vfs-health`; o painel é read-only e não deixa estado.

## Comunicação

- PR didático no forge com mídia visual e evidência.
- Notas de release do trem `v0.0.17-alpha` quando o SWE publicar.
