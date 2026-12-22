# Release: verified-gaps (spec 023)

**Data**: 2026-12-22 · **Trem de release**: `v0.0.x-alpha` (o bump é decisão do SWE).

## SemVer

- Sem mudança de produto (testes, config do Playwright e docs) → **patch** ou nenhum bump; o SWE decide no trem `v0.0.x-alpha`.

## Changelog

- Testes unitários e de componente para os validadores e o controle de banda (018/021/022), e e2e do controle.
- `webServer.timeout` de 120 s no Playwright (mesmo comando; só o flake de cold start local sai).
- Registro do Dolphin corrigido: visualização em lista provada; temas/outros DEs seguem `[NV]`.

Fecha: FR-001..FR-008 do `specs/023-verified-gaps/spec.md`.

## Rollback

Reverter os commits da branch; nada persiste.

## Comunicação

- PR didático com mídia.
