# Idea Research: operações de remote como jobs RC

- **Slug**: remote-operations
- **Created**: 2026-12-20
- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para o app executar operações no remote com confirmação destrutiva?
- **Evidence confidence (overall)**: high
- **Fontes**: `sources/remote-operations.md`.

## Users & Demand

Concorrente #11 (cópia server-side) e dores #5/#14. Hoje o app observa e gerencia config/mount; não navega nem muta o remote.

## Prior Art

rclone RC oferece `list|stat|mkdir|rmdir|deletefile|delete|purge|movefile|copyfile|sync/copy|move|sync` com `_async`, `_group`, `_config`, `job/status|stop|stopgroup`; o app já tem transporte autenticado, tracking de job e padrão de confirmação (broker).

## Market & Context

Pulado (produto interno).

## Data & Constraints

- `_async` é requisito (timeout 5 s); jobs expiram ~1 min; `executeId` desambigua `[EV]`.
- `sync/sync` apaga no destino; `purge`/`delete` irreversíveis; `delete` recebe só `fs` `[EV]`.
- `fsinfo` gate é advisory e o parser tem bug de casing `[EV]`.
- Base do fork ≥1.74.3 é `[NV]` (advisories críticas do RC).
- Anti-metas: motor de sync próprio vedado; acionar via RC permitido `[EV]`.

## Evidence Against the Idea

Risco destrutivo alto, TOCTOU, sem rollback, sem lixeira; o RC equivale a shell access; confirmação dupla precisa de UI nova.

## Síntese

`go` condicional em fases: **B (navegador read-only)** agora; **C (CRUD de item único)** em seguida; **D (copy/sync como job)** só com preview/dry-run, dupla confirmação digitada e `max_delete`; `sync/sync` automático e `E` deferidos; execução de comando (`core/command`/`backend/command`) é `kill`.

## Gaps & Open Questions

- `[NV]` daemon servido (fsinfo casing, `_async`, raiz).
- `[NEEDS CLARIFICATION: navegador de remote entra na UI principal ou em aba própria?]`

## URL Trust Policy

Fontes públicas `https` (rclone.org, github.com, forum.rclone.org) + repo local sob pergunta de eixo registrada → classe pública permitida sob o pedido do operador (`confirmed-by-user`, intake); nenhuma recusada.

## Fontes

Ver `sources/remote-operations.md` §7.
