# Release: mount-options (spec 014)

**Data**: 2026-12-20 · **Trem de release**: `v0.0.x-alpha` (o bump é decisão do SWE).

## SemVer

- Nova capacidade (opções de mount no diálogo) sem quebra de contrato → **minor** no trem: `v0.0.17-alpha` (ou o número que o SWE decidir).

## Changelog

- Diálogo de mount com as opções que o daemon anuncia (`options/info` para `vfs` e `mount`), tipadas, com default e ajuda.
- Validação no cliente por tipo e por enum anunciado; `allow-other` só com `user_allow_other` no fuse.conf; proibidos passthrough, `daemon*`, `debug_fuse` e sensitive.
- Envio por `vfsOpt`/`mountOpt` com FieldName Go, só das opções alteradas.

Fecha: FR-001..FR-009 do `specs/014-mount-options/spec.md`.

## Rollback

Reverter os commits da branch; nada é persistido.

## Comunicação

- PR didático com mídia e evidência.
- Notas do trem de release quando o SWE publicar.
