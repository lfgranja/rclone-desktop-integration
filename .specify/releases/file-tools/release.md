# Release: file-tools (spec 021)

**Data**: 2026-12-22 · **Trem de release**: `v0.0.x-alpha` (o bump é decisão do SWE).

## SemVer

- Nova capacidade (ferramentas read-only + revogar link) sem quebra de contrato → **minor** no trem: `v0.0.23-alpha` (ou o número que o SWE decidir).

## Changelog

- Verificar origem × destino com relatório real de divergências e faltantes.
- Hashear um caminho com o tipo anunciado e medir objetos/bytes de um caminho.
- Revogar o link público criado pelo app (com confirmação).
- Ações desabilitadas quando o backend não anuncia suporte; caminho validado antes de qualquer chamada.

Fecha: FR-001..FR-009 do `specs/021-file-tools/spec.md`; o gate por `fsinfo` (FR-005) cobre o tipo de hash e `PublicLink` no painel, com fail-open quando o fsinfo não responde.

## Rollback

Reverter os commits da branch; nada é persistido.

## Comunicação

- PR didático com mídia e evidência.
- Notas do trem de release quando o SWE publicar.
