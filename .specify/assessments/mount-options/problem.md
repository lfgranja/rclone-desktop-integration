# Problem Definition: opções de montagem no diálogo

- **Slug**: mount-options
- **Created**: 2026-12-20
- **Inputs used**: intake.md · research.md

## Problem Statement

Ao montar um remote, o usuário não consegue escolher nenhuma opção do rclone: o app envia só `fs` e `mountPoint`, então todo mount roda com defaults (`vfs-cache-mode=off`, cache sem limite, sem read-only) - configurações que explicam várias dores de escrita e de disco.

## Affected Users & Stakeholders

- Quem monta remotes pelo app e espera comportamento de cópia/escrita.
- Quem precisa de `read-only`, `allow-other` ou limites de cache.

## Goals

- G1: diálogo com as opções de `vfsOpt`/`mountOpt`, gerado do schema do daemon (`options/info`).
- G2: validação no cliente (o rclone ignora chaves desconhecidas em bloco aninhado).
- G3: guarda-corpos para `allow-other`, `read-only` e cache em disco.
- G4: nunca expor passthrough cru/daemon/debug.

## Non-Goals

- Ler/editar opções do mount vivo (sem read-back).
- Persistência do perfil (ADR 0008: fatia própria).
- Outras plataformas.

## Success Metrics

- Opções válidas chegam ao mount real (sonda) e inválidas são rejeitadas com mensagem útil.
- `allow-other` só oferecido quando fuse.conf permite.
- Nenhum typo silencioso.

## Cost of Inaction

Mounts seguem nos defaults; dores de cache/perda de escrita continuam.

## Open Questions

- O diálogo substitui o atual ou é seção avançada?
- Fallback se `options/info` falhar?
