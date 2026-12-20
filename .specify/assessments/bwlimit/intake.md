# Idea Intake: limitador de banda

- **Slug**: bwlimit
- **Created**: 2026-12-20
- **Source**: pedido do SWE (2026-12-20) + `.specify/assessments/feature-scan-20261220/research.md` (candidato #10)
- **Type**: improvement

## Idea (as captured)

> "core/bwlimit."

## Restated

Ver e ajustar em runtime o limite de banda do rclone (subida/descida), para não saturar a rede enquanto mounts e transferências rodam.

## Origin & Context

- **Raised by**: SWE, 2026-12-20.
- **Trigger**: impacto médio, esforço baixo.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: formato do rate (ex. "1M", "1M:100k") e como validar?]
- [NEEDS CLARIFICATION: o limite é global do daemon (afeta tudo) - como deixar isso claro?]
- [NEEDS CLARIFICATION: persistir entre sessões ou só runtime?]
