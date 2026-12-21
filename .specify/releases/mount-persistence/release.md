# Release: mount-persistence (spec 017)

**Data**: 2026-12-21 · **Trem de release**: `v0.0.x-alpha` (o bump é decisão do SWE).

## SemVer

- Nova capacidade (perfil de mounts + reconciliação na abertura) sem quebra de contrato → **minor** no trem: `v0.0.19-alpha` (ou o número que o SWE decidir).

## Changelog

- O app lembra os mounts desejados (`mounts.json` `0600`, ADR 0009) e, ao abrir, remonta o que falta.
- Desmontar pelo app desliga a intenção; a reconciliação nunca desmonta e nunca remonta na mesma sessão.
- O painel mostra intenção × realidade e órfãos, sem afirmar sucesso que não houve.
- Sem autostart no login e sem `enable` da unit nesta fatia.

Fecha: FR-001..FR-006, FR-008..FR-010 do `specs/017-mount-persistence/spec.md`.

## Rollback

Reverter os commits da branch; o perfil fica no disco do app e pode ser apagado sem afetar o rclone.

## Comunicação

- PR didático com mídia e evidência.
- Notas do trem de release quando o SWE publicar.
