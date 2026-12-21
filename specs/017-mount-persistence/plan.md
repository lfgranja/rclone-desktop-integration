# Implementation Plan: Persistência de mounts e reconciliação na abertura

**Branch**: `feature/017-mount-persistence` · **Spec**: `specs/017-mount-persistence/spec.md` · **Data**: 2026-12-21

## Summary

Gravar a intenção de mount num arquivo app-local `0600` (ADR 0009), reconciliar uma vez na abertura montando o que falta (`mount/listmounts` + `mount/mount`), nunca desmontar, e mostrar intenção × realidade. Sem autostart e sem `enable` da unit.

## Technical Context

- **Stack**: Rust (domínio/infra/ponte Tauri) + Svelte 5 runes/TS. Sem dependência externa nova.
- **Testes**: nextest (modelo puro, store de arquivo com dir temporário, contratos HTTP), vitest/Playwright, gates do crate Tauri.
- **Restrições**: domínio IO-free; rclone é a verdade operacional; perfil é intenção; nunca desmontar na reconciliação; sem segredo no perfil.

## Constitution Check

| Princípio | Como o plan honra |
|---|---|
| I. Determinismo primeiro | Decisão de reconciliação pura (perfil + mounts → o que montar); IO nos adapters. |
| II. Proptest | Invariantes: reconciliação nunca produz unmount; nunca monta remote ausente; desejado desligado nunca monta. |
| III. Lint estrito | clippy pedantic `-D warnings`, `max_width = 100`. |
| V. SDD | Spec de `decision.md` `go`; ADR 0009 antes da primeira gravação; roteiro/evidência/validate/release. |
| VI. Adaptador/interface | Store de perfil no infra atrás de uma porta; nenhum IO no domínio. |
| VII. Estado operacional é do rclone | Perfil só guarda intenção; mounts lidos do RC; reconciliação só via RC. |
| VIII. Contrato trocável | Reaproveita `list_mounts`/`mount_remote` existentes; degrada quando o RC não responde. |

## Project Structure

### Documentation

- `docs/adr/0009-perfil-de-mounts.md` - artefato do perfil (arquivo próprio `0600`, não `Preference`).
- `specs/017-mount-persistence/{spec,plan,tasks,analyze,converge}.md` + `checklists/`.
- `.specify/validations/mount-persistence/{test-roadmap,evidence,validate}.md` · `.specify/releases/mount-persistence/release.md` · `docs/media/017-mount-persistence/`.

### Source Code

- `libs/domain/src/model.rs` - `MountIntent`, `MountProfile`, `ReconcilePlan`.
- `libs/domain/src/service/mount_profile.rs` - merge/consulta e plano de reconciliação (puro).
- `libs/infra/src/storage/mount_profile.rs` - store do arquivo (atômico, `0o600`, chaves estritas).
- `apps/desktop/src-tauri` - comandos `mount_reconcile`, `mount_intent_set`, `mount_profile_get`; registros triplos.
- `apps/desktop/src/lib/api/mount_profile.ts`, store, painel no `RemoteManager` e testes.

## Complexity Tracking

Uma porta nova (perfil) + um adapter de arquivo; nenhuma dependência externa, nenhum spawn novo.
