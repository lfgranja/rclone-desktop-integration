# Evidência — reconcile-main-dev-post230

## Contexto [EV]
- `origin/main` = `594458f56507492a03634b22f70a8a7e1a46285c` (Merge pull request #230 from lfgranja/dev).
- `origin/dev` = `ea86a34c1ea2aef9fe11bcf9579f0b4e43df5920`.
- `git rev-list --left-right --count origin/main...origin/dev` => `1 0` (main 1 à frente, dev 0).
- `git merge-base origin/main origin/dev` = `ea86a34...` (dev é ancestral de main).
- `git merge-base --is-ancestor origin/main origin/dev` => exit 1 (main NÃO é ancestral de dev) — gap confirmado.
- `git diff --name-only origin/dev..origin/main` => vazio; `git diff --quiet origin/dev..origin/main` => exit 0. Árvores idênticas.

## Mudança
- Apenas artefatos de validação desta reconciliação (`.specify/validations/reconcile-main-dev-post230/*`).
- Nenhum código de produto alterado.

## Gates
- CI do PR: pendente na abertura (será registrado com URL/SHA após abertura).
- ACR: pendente.

## Risco
- Baixo: sem diff de produto; restaura ancestralidade `main -> dev`.

## Capturas
- N/A (sem mudança observável de UI/produto).
