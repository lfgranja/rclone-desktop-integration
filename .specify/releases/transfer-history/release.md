# Release: transfer-history (spec 016)

**Data**: 2026-12-21 · **Trem de release**: `v0.0.x-alpha` (o bump é decisão do SWE).

## SemVer

- Nova capacidade (histórico, reset e desmontar tudo) sem quebra de contrato → **minor** no trem: `v0.0.18-alpha` (ou o número que o SWE decidir).

## Changelog

- Painel de transferências ganha o histórico de concluídas do daemon (`core/transferred`), com nome, bytes e desfecho.
- "Zerar contadores" (`core/stats-reset`) e "Desmontar tudo" (`mount/unmountall`) com confirmação em dois passos.
- Endpoint indisponível degrada honestamente: histórico vazio, nunca inventado.

Fecha: FR-001..FR-006, FR-008, FR-009 do `specs/016-transfer-history/spec.md` (FR-007, jobs, separado no `converge.md`).

## Rollback

Reverter os commits da branch; nada é persistido.

## Comunicação

- PR didático com mídia e evidência.
- Notas do trem de release quando o SWE publicar.
