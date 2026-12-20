# Idea Research: histórico de transferências + jobs

- **Slug**: transfer-history
- **Created**: 2026-12-20
- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para um histórico persistente e um painel de jobs?
- **Evidence confidence (overall)**: high
- **Fontes**: `sources/transfer-history.md`.

## Users & Demand

Dor #7 (GUI não mostra o estado real) e concorrente #10 (fila com histórico/retry). O painel hoje só mostra ids de concluídos/falharam, sem nome, tempo, tamanho ou erro.

## Prior Art

`core/transferred` (buffer volátil de 100 por grupo), `job/status`, `job/list`, `core/stats-reset`. Nenhum concorrente citado foi mapeado neste eixo além do scan.

## Market & Context

Pulado (produto interno).

## Data & Constraints

- Buffer volátil e lossy: 100 por grupo, checagens expulsam transferências, sem cursor, reinício zera `[EV]`.
- `job/list` é ruído para o painel contínuo e o poll aparece como job; o teste pina zero `/job/list` no snapshot `[EV]`.
- Persistir histórico no app colide com a constituição VII e a ADR 0008 `[EV]`.
- Doc de `core/transferred` diverge do payload real → parsear pelo payload e tolerar extras `[EV]`.
- Fork `[NV]`.

## Evidence Against the Idea

Histórico "durável" não é alcançável com as regras atuais; "100% completo" é uma promessa falsa; texto de erro do daemon traz caminhos e o app deliberadamente nunca o mostra.

## Síntese

`go` para **B (histórico da sessão) + D (painel de jobs one-shot)**: ler `core/transferred` no refresh, deduplicar por `(group,name,completed_at,what)`, exibir nome/tamanho/tempos/what, erro só como "falhou", rotulado "desta sessão do rclone", com reset escopado a `group`; jobs via `job/status` só sob ação do usuário. `defer/kill`: persistência entre reinícios (E; precisa decisão ADR 0008/constituição), `finishedIds` como histórico, reset global.

## Gaps & Open Questions

- `[NV]` `core/transferred` no fork.
- `[NEEDS CLARIFICATION: exportar (C) entra nesta fatia ou depois?]`

## URL Trust Policy

Fontes públicas `https` (rclone.org, github.com, forum.rclone.org) sob pergunta de eixo registrada → allowlist por classe; nenhuma recusada.

## Fontes

Ver `sources/transfer-history.md` §7.
