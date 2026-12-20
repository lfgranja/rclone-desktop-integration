# Idea Intake: operações de remote como jobs RC

- **Slug**: remote-operations
- **Created**: 2026-12-20
- **Source**: pedido do SWE (2026-12-20) + `.specify/assessments/feature-scan-20261220/research.md` (candidato #7)
- **Type**: new-capability

## Idea (as captured)

> "Operações de remote como jobs RC."

## Restated

Permitir executar operações no remote (listar, criar/apagar pastas, mover/renomear, copiar/sincronizar como job assíncrono) pelo app, com confirmação explícita para as destrutivas, acompanhando o resultado como transferência.

## Origin & Context

- **Raised by**: SWE, 2026-12-20.
- **Trigger**: concorrente #11 (cópia server-side) e dor #5/#14; hoje o app só observa e gerencia config/mount.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: navegar o remote sem mount (operations/list|stat) é pré-requisito?]
- [NEEDS CLARIFICATION: quais operações exigem confirmação destrutiva dupla e gate por operations/fsinfo?]
- [NEEDS CLARIFICATION: sync/copy assíncrono entra na UI de transferências existente?]
- [NEEDS CLARIFICATION: respeita as anti-metas (rclone executa, app aciona via RC)?]
