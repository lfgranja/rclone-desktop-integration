# Idea Intake: unmount seguro com fila de uploads

- **Slug**: safe-unmount
- **Created**: 2026-12-20
- **Source**: pedido do SWE (2026-12-20) + `.specify/assessments/feature-scan-20261220/research.md` (candidato #2)
- **Type**: improvement

## Idea (as captured)

> "Unmount seguro com fila de uploads (vfs/queue) — risco de perda de dados."

## Restated

Ao desmontar ou parar, avisar (e opcionalmente esperar) enquanto houver uploads pendentes no cache de escrita, expondo quantos arquivos faltam, para que nada "salvo" pelo usuário se perca.

## Origin & Context

- **Raised by**: SWE, 2026-12-20.
- **Trigger**: dor #2 (desmontar antes do write-back perde arquivos), a dor de maior impacto do scan.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: `vfs/queue` informa pendências e permite drenar/adiar? comportamento no fork?]
- [NEEDS CLARIFICATION: podemos bloquear o `mount/unmount` até a fila esvaziar, ou só avisar?]
- [NEEDS CLARIFICATION: o que acontece hoje no app quando o daemon é parado com uploads pendentes?]
