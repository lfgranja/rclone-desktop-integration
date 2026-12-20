# Concept: persistência de mounts

- **Slug**: mount-persistence
- **Created**: 2026-12-20
- **Recommended option**: 1

## Options

### Option 1 — Perfil + reconciliar na abertura (recomendada, fatia mínima)
Salvar perfis (remote, ponto, opções) e, ao abrir o app, `listmounts` → montar o que falta, sem desmontar o que o usuário desmontou à mão; nunca com uploads pendentes.
- Prós: sobrevive a reinício do app/daemon; respeita FR-004 (sem `enable`); sem autostart novo.
- Contras: não persiste entre logins.

### Option 2 — 1 + autostart do app no login
`.desktop`/unit do app inicia no login, sobe o daemon com `start` e reconcilia.
- Prós: persistência real entre logins sem rever FR-004. Contras: artefato de autostart, ordem gráfica, stale mount, anti-meta (sem tray).

### Option 3 — `enable` da unit do rcd no login (+ linger) + reconciliador
- Prós: robusto sem GUI. Contras: emenda FR-004/FR-006, segundo dono do mount, segredo no login.

### Option 4 — Mounts nativos systemd/fstab por mount
- Prós: padrão upstream no boot. Contras: fora do modelo RC (`listmounts` não vê; app vira observador de `/proc`).

### Option 5 — Defer/kill
- Prós: honesto. Contras: não resolve a dor #8.

## Recommendation

**Opção 1 agora**, **Opção 2 depois** (com ADR e decisão de autostart/tray). A 3 é `kill` por default (contraria specs) e a 4 duplica autoridade.

## Out of Scope (for the recommended option)

Autostart no login, `enable` da unit, mounts nativos systemd.

## Assumptions to Validate

- Mount root gravável (default `/mnt/rclone` pode exigir root).
- O `rcd` adotado é o dono dos mounts do perfil.
- `fusermount -uz` é aceitável como novo spawn de segurança.
