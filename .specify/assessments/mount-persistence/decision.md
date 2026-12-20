# Decision: persistência de mounts

- **Slug**: mount-persistence
- **Decided**: 2026-12-20
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. ADR para o artefato do perfil (arquivo 0600 próprio ou `Preference` após fiar o store) antes de gravar qualquer coisa.
  2. Mount root gravável (reposicionar o default ou provisionar) provado no ambiente alvo.
  3. Stale mount via `fusermount -uz` só com revisão de segurança (novo spawn).
  4. Reconciliar sem desmontar com uploads pendentes; unmount manual é respeitado.
  5. Sem `enable` da unit e sem autostart nesta fatia.
  6. Sonda ao vivo do fork confirma `mount/mount` e `mount/listmounts` antes de implementar (mesma condição comum às demais ideias).
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Dor #8 alta, com workaround em systemd. |
| Evidence strength | adequate | Mecânica do RC e do app confirmadas no código/docs; stale mount `[NV]` no ambiente. |
| Value vs. inaction | adequate | Metade do caminho (sem login) já é útil; autostart depois. |
| Feasibility / appetite | weak | Exige ADR, revisão de segurança de novo spawn e decisão de mount root. |
| Strategic fit | adequate | Perfil = intenção; rclone = estado. |
| Risk posture | weak | Reconciliador pode desmontar dado; mitigado pelas condições 3/4. |

## Verdict & Rationale

`go` condicional estreito só para a Opção 1. O risco (desmontar com write-back) e a governança (ADR/novo spawn) são as fraquezas do placar e viram condições; a persistência entre logins (Opção 2) é `defer` com gatilho "ADR + decisão de autostart/tray".

## Handoff to /speckit.specify

- **Concept**: Option 1 — perfil + reconciliação na abertura.
- **Problem**: mounts não persistem e o usuário edita systemd à mão.
- **In scope / out of scope**: salvar perfis, reconciliar na abertura, exibir intenção × realidade · fora: autostart, `enable`, mounts nativos systemd.
- **Success metrics**: remonta ao reabrir; nunca desmonta com uploads; unmount manual respeitado.
- **Carried-forward open questions**: onde persistir o perfil; stale mount; sonda do fork.
