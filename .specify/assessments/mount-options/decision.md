# Decision: opções de montagem no diálogo

- **Slug**: mount-options
- **Decided**: 2026-12-20
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. Sonda do fork confirma `options/info blocks=vfs,mount` com os mesmos nomes (falhou ⇒ escalar).
  2. Validação no cliente obrigatória (o rclone ignora chaves desconhecidas em bloco aninhado) e a forma certa por canal: **FieldName Go no aninhado**, **Name de CLI no flat** - usar o Name no `vfsOpt`/`mountOpt` é silenciosamente ignorado (provado ao vivo).
  3. Guarda-corpos: `allow-other` só com fuse.conf; `read-only` explicado; cache-mode com limites sugeridos.
  4. Passthrough cru, `daemon*` e `debug_fuse` nunca expostos.
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Defaults explicam dores reais de cache/escrita. |
| Evidence strength | strong | Schema provado ao vivo (v1.76.1); fork `[NV]`. |
| Value vs. inaction | strong | Habilita #1/#2 (cache e unmount útil). |
| Feasibility / appetite | adequate | Formulário + validadores + testes; sem novo estado na fatia A. |
| Strategic fit | strong | Configuração honesta do mount pelo app. |
| Risk posture | adequate | Mitigado pelos guarda-corpos; perfil deferido. |

## Verdict & Rationale

`go` condicional para A (diálogo tipado). A persistência (B) fica deferida pela ADR 0008; o passthrough cru é `kill`.

## Handoff to /speckit.specify

- **Concept**: Option A — diálogo tipado a partir de `options/info`.
- **Problem**: mount sem opções (defaults).
- **In scope / out of scope**: escolher/validar opções seguras · fora: perfil persistido, passthrough cru, daemon, read-back.
- **Success metrics**: opções válidas aplicadas no mount real; inválidas rejeitadas; guarda-corpos.
- **Carried-forward open questions**: posição do diálogo; fallback do schema; sonda do fork.
