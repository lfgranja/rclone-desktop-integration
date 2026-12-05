# Evidência — reconcile-main-dev-post235

## Contexto [EV]
- `origin/main` = `715dfb266578b41f14acfaaa74ab44e9c777233d` (Merge PR #235 dev->main, merged by lfgranja 2026-12-05T13:05:50Z).
- `origin/dev` = `4b777321bdc12d472bd94406238b4ae9f923c18a` (merge PR #236).
- `git rev-list --left-right --count origin/main...origin/dev` => `1 3` (main 1 à frente, dev 3 à frente) — divergência.
- `git merge-base --is-ancestor origin/main origin/dev` => exit 1 antes da reconciliação.
- Merge `origin/main` into `chore/reconcile-main-dev-post235` (base origin/dev) = clean (ort).

## Mudança
- Apenas artefatos de validação desta reconciliação + commit de merge.

## Gates
- CI do PR: pendente na abertura.
- ACR: pendente.

## Risco
- Baixo: merge limpo sem conflito de produto; restaura ancestralidade `main -> dev`.
