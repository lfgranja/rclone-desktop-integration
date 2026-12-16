# Brief: promoção 0.0.11-alpha (ciclo 199)

**Data**: 2026-12-16 · **Tipo**: preparação de promoção (precedente ciclo 195)

## Topologia

- `origin/main` não era ancestral de `origin/dev` após o merge humano de #609 → reconciliação `main→dev` em PR #627 (diff de conteúdo vazio, merge `8c4f304`), verificada por ACR correta + CI verde no head exato.
- Com a ancestralidade restaurada, este bump entra em `dev` pela tríade e a promoção `dev→main` é aberta, revisada e escalada ao SWE — o agente nunca mescla `main` (§2 da orquestração; Tier 4 do ALVO).

## Versão

`0.0.11-alpha` (sequência após `v0.0.10-alpha`; `v0.1.0` é legado Python de 2025 e não é reusada) nos três sítios vivos: `apps/desktop/src-tauri/tauri.conf.json`, `apps/desktop/src-tauri/Cargo.toml` e a entrada `rclone-desktop` do `apps/desktop/src-tauri/Cargo.lock`. A tag é criada pelo `release.yml` a partir de `tauri.conf.json` no merge do SWE em `main`.

## Conteúdo promovido (sobre a base `main` 78ba6d1)

Spec 010 completa: tranche 1 (núcleo zero-terminal, PR #621) + tranche 2 (wizard OAuth, PR #623), com reconciliação de topologia (#627) e limpeza do backlog legado (ciclo 198, sem código de produto). Detalhe na entrada `0.0.11-alpha` do `CHANGELOG.md`.

## Rollback

Reverter o merge do bump em `dev` restaura `0.0.10-alpha` (nenhum asset publicado muda até o merge do SWE em `main`); a reconciliação é reversível pelo revert do merge commit.

## Execução

- Reconciliação `main→dev`: PR #627, merge `8c4f304`, ACR correct, CI heavy verde no head `91379f3` (run 49718246713).
- Bump `0.0.11-alpha`: PR #628, merge em `dev`, ACR correct-with-advisories (residual `[NV]` no CHANGELOG aplicado), CI heavy verde no head exato `a3bd492` (run 49721333829).
- Promoção `dev→main`: PR aberto sobre este `dev` (pós-registro), ACR + CI no head exato, escalado ao SWE — merge em `main` (que dispara `release.yml` → tag `v0.0.11-alpha` + assets `.deb`/`.rpm`) é ato humano.
