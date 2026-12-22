# Decision: verified-gaps

- **Slug**: verified-gaps
- **Decided**: 2026-12-22
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. O lote agora é só: 4 testes S + `webServer.timeout` + registro/mídia do Dolphin. Nada de Android nem de mudança do gate e2e.
  2. Android fica `defer` com gatilho C3 (fork expor VFS sem mount nativo ou status RC independente de mount).
  3. Temas do Dolphin ficam `defer` até o plugin sair de spike/empacotado.
  4. O e2e-preview só entra via SDD próprio (muda o que o gate prova) e deve tratar o squatter da porta.
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Registro falso (Dolphin) e lacunas de teste reais. |
| Evidence strength | strong | 4 eixos com citações file:line `[EV]`/`[NV]`. |
| Value vs. inaction | strong | Fecha 80/20 barato e corrige confiança nos registros. |
| Feasibility / appetite | strong | 4 testes S + 1 linha + docs. |
| Strategic fit | strong | Honestidade de evidência do produto. |
| Risk posture | strong | Nenhuma mudança de semântica do gate. |

## Verdict & Rationale

`go` condicional para A: o que é barato e verificável fecha agora; o que depende de capacidade externa (Android) ou de empacotamento (Dolphin) fica com gatilho nomeado, sem trabalho inventado.

## Handoff to /speckit.specify

- **Concept**: A - lote barato de verificação.
- **Problem**: lacunas de teste + flake e2e + registro falso.
- **In scope / out of scope**: 4 testes S, timeout, registro · fora: Android, temas Dolphin, preview.
- **Success metrics**: testes novos verdes, timeout sem flake, registro correto.
- **Carried-forward open questions**: nenhuma.
