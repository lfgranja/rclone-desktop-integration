# Idea Research: limitador de banda

- **Slug**: bwlimit
- **Created**: 2026-12-20
- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para expor o limite de banda em runtime?
- **Evidence confidence (overall)**: high
- **Fontes**: `sources/bwlimit.md`.

## Users & Demand

Impacto médio no scan; o interesse é não saturar a rede durante mounts e transferências.

## Prior Art

`core/bwlimit` no RC (consulta/aplicação), `--bwlimit` na CLI com timetable (não aceito via RC).

## Market & Context

Pulado (produto interno).

## Data & Constraints

- Limite é **global do daemon**, não por mount/job `[EV]`.
- Formato `UP:DOWN` em B/s binário; retorno canônico lossy `[EV]`.
- Erro do servidor não chega à UI hoje (colapsa em `Unavailable`) `[EV]`.
- Persistência exigiria ADR 0008 (defer) `[EV]`.
- Fork `[NV]`.

## Evidence Against the Idea

Confusão com cota (mesma tela), efeito global inesperado, bits × bytes, timetable parcialmente aceito.

## Síntese

`go` condicional para **C + A** (primeiro somente-leitura com escopo global rotulado, depois presets/custom no header do painel), runtime-only; `defer` persistência; `kill` controle por mount.

## Gaps & Open Questions

- `[NV]` `core/bwlimit` no fork (sonda).
- `[NEEDS CLARIFICATION: presets fixos ou só campo livre?]`

## URL Trust Policy

Fontes públicas `https` (rclone.org, github.com, forum.rclone.org) sob pergunta de eixo registrada → classe pública permitida sob o pedido do operador (`confirmed-by-user`, intake); nenhuma recusada.

## Fontes

Ver `sources/bwlimit.md` §7.
