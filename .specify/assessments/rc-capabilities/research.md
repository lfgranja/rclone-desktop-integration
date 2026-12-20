# Idea Research: descoberta de capacidades

- **Slug**: rc-capabilities
- **Created**: 2026-12-20
- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para adaptar a UI ao que o daemon expõe?
- **Evidence confidence (overall)**: high
- **Fontes**: `sources/rc-capabilities.md`.

## Users & Demand

O app já sofreu com método ausente (`/vfs/file-status` só no fork; `Command not found`). Consumidor: toda tela que oferece ação dependente do daemon/backend.

## Prior Art

`rc/list` (NoAuth, ~80 KB, 97 métodos medidos) e `operations/fsinfo` (por fs, instancia backend, AuthRequired desde 1.76.1).

## Market & Context

Pulado (produto interno).

## Data & Constraints

- `rc/list` é barato e definitivo para métodos `[EV]`.
- `fsinfo` é por fs, custa instanciar backend e o parser do app **não lê o shape real** (`features` × `Features`) `[EV]`.
- Matriz tri-estado é a única honesta; nunca sondar no caminho do menu `[EV]`.
- Fork `[NV]`.

## Evidence Against the Idea

`fsinfo` pode mentir (casing), a sonda pode falhar e desligar tudo, 404 ambíguo, presença de método perigoso não deve habilitar UI.

## Síntese

`go` condicional para **A agora** (`rc/list` + tabela de capacidades no domínio) e **B depois** (matriz tri-estado com `fsinfo`), corrigindo o casing como condição, com cache de sessão para `rc/list` e TTL para `fsinfo`; `kill` a sondagem reativa no clique e qualquer persistência entre sessões.

## Gaps & Open Questions

- `[NV]` `rc/list`/`fsinfo` no fork.
- `[NEEDS CLARIFICATION: a matriz cobre só ações do menu/broker ou toda a UI?]`

## URL Trust Policy

Fontes públicas `https` (rclone.org, github.com) + medições locais sob pergunta de eixo registrada → classe pública permitida sob o pedido do operador (`confirmed-by-user`, intake); nenhuma recusada.

## Fontes

Ver `sources/rc-capabilities.md` §7.
