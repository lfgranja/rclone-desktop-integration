# Idea Research: persistência de mounts

- **Slug**: mount-persistence
- **Created**: 2026-12-20
- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para remontar mounts salvos entre reinícios/login?
- **Evidence confidence (overall)**: medium
- **Fontes**: `sources/mount-persistence.md`.

## Users & Demand

Dor #8 (mounts não persistem; systemd vira o "verdadeiro GUI"). Alta frequência.

## Prior Art

Comunidade usa systemd user/system units, fstab/autofs, XDG autostart, `--daemon`, `Type=notify`, linger. O RC não tem mount persistente: `daemon` é rejeitado sobre a API e `liveMounts` é em memória.

## Market & Context

Pulado (produto interno).

## Data & Constraints

- Persistir = reconstruir (perfil + ator que remonta + limpeza de stale) `[EV]`.
- O app tem daemon supervisionado, start/stop, adoção por porta, mount/unmount; falta perfil, autostart, reconciliação, limpeza `[EV]`.
- Perfil persistido exige ADR nova/emenda (ADR 0008) `[EV]`.
- Mount root default `/mnt/rclone` não é gravável por usuário neste host `[EV host]`.
- `systemctl --user start` sem `enable` é invariante de specs (FR-004/FR-006) `[EV]`.

## Evidence Against the Idea

Sem autostart não persiste entre logins; reconciliação agressiva pode desmontar com write-back pendente; sem tray, persistir o mount sem o app entrega metade do produto; `enable` da unit contraria specs vigentes.

## Síntese

`go` condicional para a **Opção 1** (perfil + reconciliar na abertura do app, sem autostart) como fatia mínima e honesta, com condições: ADR do artefato de perfil, mount root gravável, stale mount com `fusermount -uz` em revisão de segurança, nunca desmontar com uploads pendentes. `defer` para persistência entre logins (Opção 2) com gatilho "ADR + decisão de autostart/tray"; `kill` para `enable` por default (Opção 3) e mounts nativos systemd como fonte (Opção 4).

## Gaps & Open Questions

- `[NEEDS CLARIFICATION: o perfil fica em arquivo próprio 0600 ou em Preference após fiar o store?]`
- `[NV]` stale mount e comportamento do FUSE após crash no ambiente do operador.

## URL Trust Policy

Fontes públicas `https` (rclone.org, github.com, freedesktop.org, gitlab.freedesktop.org, fóruns/blogs) sob pergunta de eixo registrada → allowlist por classe; nenhuma recusada.

## Fontes

Ver `sources/mount-persistence.md` §7.
