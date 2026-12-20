# Decision: descoberta de capacidades

- **Slug**: rc-capabilities
- **Decided**: 2026-12-20
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. Sonda do fork confirma `rc/list` e `operations/fsinfo` (falhou ⇒ manter comportamento estático e escalar).
  2. O parser de `fsinfo` aceita `Features` e `features` (bug atual), com fixture real capturada.
  3. Resultado tri-estado; `Unknown` nunca vira "unsupported"; falha de sonda não desliga tudo.
  4. Cache: `rc/list` por sessão com geração de conexão; `fsinfo` por fs com TTL 300 s; nada persistido entre sessões.
  5. Nunca sondar no caminho do menu; presença de método perigoso nunca habilita UI.
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | O app já quebrou por método ausente e o casing esconde ações. |
| Evidence strength | strong | Medições ao vivo de `rc/list`/`fsinfo` e parser confirmado no código; fork `[NV]`. |
| Value vs. inaction | strong | Base para toda UI dependente do daemon/backend. |
| Feasibility / appetite | adequate | A é barato; B exige cache e correção do parser. |
| Strategic fit | strong | Honestidade de estado é o diferencial do produto. |
| Risk posture | adequate | Mitigado pelas condições 3/4/5. |

## Verdict & Rationale

`go` condicional: A é o menor slice definitivo; B completa com tri-estado. O que não está provado (fork) é condição, e o casing é bug real a corrigir.

## Handoff to /speckit.specify

- **Concept**: Option B, entregue como A primeiro.
- **Problem**: ações oferecidas sem saber se o daemon/backend suporta.
- **In scope / out of scope**: matriz de capacidades tri-estado com cache e motivo · fora: persistência, sondagem no clique, habilitar perigosos.
- **Success metrics**: nada não registrado habilitado; casing correto; zero sonda no menu; falha ⇒ Unknown.
- **Carried-forward open questions**: alcance da matriz; sonda do fork.
