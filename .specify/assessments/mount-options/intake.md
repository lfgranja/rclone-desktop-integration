# Idea Intake: opções de montagem no diálogo

- **Slug**: mount-options
- **Created**: 2026-12-20
- **Source**: pedido do SWE (2026-12-20) + `.specify/assessments/feature-scan-20261220/research.md` (candidato #3)
- **Type**: improvement

## Idea (as captured)

> "Opções de montagem no diálogo (vfsOpt/mountOpt) — hoje usa defaults."

## Restated

Permitir escolher, ao montar um remote, as opções que o rclone já aceita (modo/tamanho do cache, write-back, read-ahead, somente leitura, allow-other, volname), com valores validados e perfil persistido por remote.

## Origin & Context

- **Raised by**: SWE, 2026-12-20.
- **Trigger**: hoje o mount usa defaults (`vfs-cache-mode=off`), o que explica várias dores de escrita (#1, #2, #15 do eixo de dores).

## First-Glance Unknowns

- [NEEDS CLARIFICATION: quais opções o `mount/mount` do fork aceita via `vfsOpt`/`mountOpt`?]
- [NEEDS CLARIFICATION: onde persistir o perfil por remote sem duplicar estado operacional (Preference?)?]
- [NEEDS CLARIFICATION: validação de cada valor (faixas/unidades) e defaults seguros?]
