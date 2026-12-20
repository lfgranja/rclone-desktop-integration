# Idea Intake: persistência de mounts

- **Slug**: mount-persistence
- **Created**: 2026-12-20
- **Source**: pedido do SWE (2026-12-20) + `.specify/assessments/feature-scan-20261220/research.md` (candidato #5)
- **Type**: improvement

## Idea (as captured)

> "Persistência de mounts."

## Restated

Manter os mounts escolhidos pelo usuário entre reinícios do app/sistema (perfil salvo + início automático), para ele não precisar editar unit systemd ou remontar tudo a cada login.

## Origin & Context

- **Raised by**: SWE, 2026-12-20.
- **Trigger**: dor #8 (mounts não persistem; systemd vira o "verdadeiro GUI").

## First-Glance Unknowns

- [NEEDS CLARIFICATION: o app pode iniciar junto do usuário (autostart) sem novo daemon/tray (anti-meta: broker vive com o app)?]
- [NEEDS CLARIFICATION: onde persistir perfis de mount (Preference? ADR 0008 limita o store a 6 chaves)?]
- [NEEDS CLARIFICATION: remontar no login exige o daemon supervisionado? qual a ordem?]
- [NEEDS CLARIFICATION: o mount órfão de sessão anterior é adotado ou recriado?]
