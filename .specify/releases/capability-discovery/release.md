# Release: capability-discovery (spec 019)

**Data**: 2026-12-21 · **Trem de release**: `v0.0.x-alpha` (o bump é decisão do SWE).

## SemVer

- Nova capacidade (mapa de capacidades do daemon/remotes na UI) sem quebra de contrato → **minor** no trem: `v0.0.21-alpha` (ou o número que o SWE decidir).

## Changelog

- O app consulta o que o daemon anuncia (`rc/list`) e as features de cada fs (`operations/fsinfo`).
- Ações que o daemon não suporta deixam de aparecer (histórico de transferências, desmontar tudo, opções do provedor, perfil de mounts).
- Descoberta indisponível mantém o comportamento atual (fail-open), nunca esconde por ignorância.
- Nada é persistido: o mapa vale a sessão.

Fecha: FR-001..FR-008 do `specs/019-capability-discovery/spec.md`.

## Rollback

Reverter os commits da branch; nada persiste.

## Comunicação

- PR didático com mídia e evidência.
- Notas do trem de release quando o SWE publicar.
