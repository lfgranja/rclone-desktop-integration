# Implementation Plan: 024 mount liveness watchdog

**Spec**: `specs/024-mount-liveness-watchdog/spec.md` · **Branch**: `024-mount-liveness-watchdog`

## Abordagem técnica

Domínio puro ← adaptadores ← superfícies finas (constituição VI).

- **Domínio (`libs/domain`)**: um classificador puro de liveness a partir de observações
  (`MountObservation { last_success: Option<Tick>, probe_elapsed, probe_outcome, resumed_at }`)
  produzindo `MountLiveness { Responsive, Slow, Unresponsive, Disconnected, StaleAfterResume }`.
  Invariantes em `proptest`: um mount saudável nunca é `Unresponsive`; `StaleAfterResume` só
  depois de uma retomada; a classificação nunca regride por tempo sem nova observação.
- **Infra (`libs/infra`)**: o probe usa o `HttpRcClient` existente com teto próprio e cancelável,
  mais `mount/listmounts` (já usado) e `core/pid` para o processo. Sem transporte novo.
- **Tauri (`apps/desktop/src-tauri`)**: comando `query_mount_liveness` + DTO validado; registros
  triplos (`generate_handler!`, `AppManifest`, `capabilities`).
- **Frontend (`apps/desktop/src`)**: store de liveness, seção no painel de saúde do VFS, diálogo de
  triagem (desmontar / tentar de novo) e aviso in-app; tudo com validação de payload.
- **Ações**: reutilizam `mount/unmount` (com a fila da spec 015) e as opções persistidas (014/017).

## Testes

- Domínio: unitários + `proptest` (falso positivo zero).
- Infra: contrato com servidor fake (timeout vs. erro vs. resposta).
- Lab ao vivo: mount FUSE real com o processo paralisado por `SIGSTOP` (SC-001/SC-004).
- Frontend: vitest do store/validador + e2e em mock (alarme, triagem, aviso).
- Gate: `bash verify.sh` + CI-heavy; Android fora do escopo.

## Riscos

- Probe no mesmo mount travado pode travar o próprio watchdog → teto rígido e cancelamento.
- Remount pode perder fila/opções → reutilizar os caminhos provados (015/017) e confirmar.
- Falso positivo por mount ocioso → probe barato e limiar conservador.

## Constitution Check

- Não duplica estado operacional (só leitura via RC). Não adiciona banco, login ou telemetria.
- Sem tray/daemon. Erros sem segredo. Paths validados.
