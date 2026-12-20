# Idea Research: opções de montagem no diálogo

- **Slug**: mount-options
- **Created**: 2026-12-20
- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para expor opções de mount no diálogo com perfil persistido?
- **Evidence confidence (overall)**: high
- **Fontes**: `sources/mount-options.md`.

## Users & Demand

O mount do app usa defaults (`vfs-cache-mode=off`); isso explica dores #1/#2/#15 (cache/perda de escrita/allow-other). Concorrentes dão valor alto a configuração de mount e credenciais.

## Prior Art

rclone aceita `vfsOpt`/`mountOpt` no `mount/mount` e publica o schema em `options/info`; o app envia só `{fs, mountPoint}`.

## Market & Context

Pulado (produto interno).

## Data & Constraints

- `options/info blocks=vfs,mount` é o schema em runtime (varia por versão/fork) `[EV]`.
- Chaves desconhecidas em bloco aninhado são **silenciosamente ignoradas** → validação no cliente é obrigatória `[EV]`.
- Sem read-back: `mount/listmounts` devolve só `Fs`, `MountPoint`, `MountedOn`; mudar opção exige remount `[EV]`.
- `Preference` não é fiado no app (ADR 0008) → perfil persistido é fatia própria `[EV]`.

## Evidence Against the Idea

`option`/`fuse_flag`/`daemon*` são perigosos ou inúteis; allow-other exige fuse.conf; cache em disco ilimitado pode esgotar o disco; timeout de 5 s pode dar falso negativo em mount criado.

## Síntese

`go` para o diálogo com schema de `options/info`, validadores no domínio e pré/pós-condições; `defer` a persistência do perfil (ADR 0008); `kill` passthrough cru/daemon/debug e read-back do mount vivo. Guarda-corpos para allow-other (fuse.conf), read-only e cache-mode/limites.

## Gaps & Open Questions

- `[NV]` o fork pinado expõe `options/info` e os mesmos nomes?
- `[NEEDS CLARIFICATION: o diálogo substitui o atual ou é uma seção avançada?]`
- `[NEEDS CLARIFICATION: fallback quando options/info falhar?]`

## URL Trust Policy

Fontes públicas `https` (rclone.org, github.com) + sondas locais → classe pública permitida sob o pedido do operador (branch `confirmed-by-user`, intake); nenhuma recusada.

## Fontes

Ver `sources/mount-options.md` §6 (RC docs, mount docs, global docs, sonda v1.76.1, repo 468da80, ADR 0008, AGENTS).
