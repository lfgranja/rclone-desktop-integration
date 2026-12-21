# Release: remote-form (spec 018)

**Data**: 2026-12-21 · **Trem de release**: `v0.0.x-alpha` (o bump é decisão do SWE).

## SemVer

- Nova capacidade (formulário tipado por provedor) sem quebra de contrato → **minor** no trem: `v0.0.20-alpha` (ou o número que o SWE decidir).

## Changelog

- Criar remote agora mostra os campos que o provedor anuncia (`config/providers`): tipo, obrigatoriedade, ajuda e exemplos.
- Segredos são mascarados; opções avançadas ficam recolhidas; provedores com muitas opções têm busca.
- Schema indisponível degrada para o texto livre atual, sem erro cru.

Fecha: FR-001..FR-009 do `specs/018-remote-form/spec.md`.

## Rollback

Reverter os commits da branch; nada é persistido (o formulário não grava configuração local).

## Comunicação

- PR didático com mídia e evidência.
- Notas do trem de release quando o SWE publicar.
