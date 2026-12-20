# Problem Definition: persistência de mounts

- **Slug**: mount-persistence
- **Created**: 2026-12-20
- **Inputs used**: intake.md · research.md

## Problem Statement

Quem monta um remote pelo app perde o mount ao reiniciar o app ou sair da sessão, e acaba editando units do systemd para manter os mounts - o app não lembra o que o usuário queria montado.

## Affected Users & Stakeholders

- Usuários com mounts de longa duração (backup, mídia, nuvem).
- Suporte: "meus mounts sumiram depois do reboot".

## Goals

- G1: salvar os mounts desejados (remote + ponto + opções) e reconciliar ao abrir o app (montar o que falta, desmontar o que saiu), com semântica explícita.
- G2: nunca desmontar com uploads pendentes (liga com safe-unmount).
- G3: sem novo artefato persistido sem ADR; sem `enable` da unit sem emenda.
- G4: estado real do rclone é a fonte da verdade; o perfil é intenção.

## Non-Goals

- Persistência entre logins (defer com gatilho).
- Substituir systemd/fstab como dono dos mounts.
- Tray ou daemon novo.

## Success Metrics

- Reabrir o app remonta o perfil persistido (com o daemon de pé).
- Perfil × realidade são exibidos sem mentir; unmount manual é respeitado.
- Nenhum arquivo desmontado com write-back pendente.

## Cost of Inaction

A dor #8 continua; o usuário mantém units systemd manualmente.

## Open Questions

- Perfil em arquivo próprio 0600 ou em `Preference` após fiar o store?
