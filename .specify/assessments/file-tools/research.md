# Idea Research: ferramentas de arquivo

- **Slug**: file-tools
- **Created**: 2026-12-20
- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para expor check, hashsum, size e copyurl como botões com relatório?
- **Evidence confidence (overall)**: high
- **Fontes**: `sources/file-tools.md`.

## Users & Demand

Concorrente #14 (verificação pós-cópia) e dor #5 (perda silenciosa). Consumidor: quem precisa auditar um backup/cópia.

## Prior Art

`operations/{check,hashsum,hashsumfile,size,copyurl,cleanup}` no RC; o app já faz `_async` + `job/status` para `copyfile`.

## Market & Context

Pulado (produto interno).

## Data & Constraints

- `_async` é obrigatório: o timeout de 5 s do cliente deixaria um job órfão `[EV]`.
- Relatório do job expira em 60 s e o app hoje descarta o output `[EV]`.
- `check` exige dois paths e o app não tem navegador de arquivos `[EV]`.
- `copyurl` busca URL arbitrária (SSRF), sem teto, sobrescreve `[EV]`.
- Fork `[NV]`.

## Evidence Against the Idea

Arrays de relatório sem teto podem ter MBs; hashsum omite arquivos com erro; check conta sem-hash-comum como igual; copyurl é um vetor de rede; paths locais por RC dão acesso ao FS do daemon.

## Síntese

`go` condicional para o trio read-only **size → hashsum → check** (async obrigatório, captura do output antes da expiração com teto e mensagem honesta, rótulos de incompletude), em painel inline. `defer` para copyurl até existir política de URL (só https, bloquear loopback/privado, destino explícito, noClobber, max-transfer) ou `kill` se não houver apetite. `cleanup` fica fora.

## Gaps & Open Questions

- `[NV]` endpoints no fork.
- `[NEEDS CLARIFICATION: teto do relatório (linhas/bytes)?]`

## URL Trust Policy

Fontes públicas `https` (rclone.org, github.com) + repo local sob pergunta de eixo registrada → classe pública permitida sob o pedido do operador (`confirmed-by-user`, intake); nenhuma recusada.

## Fontes

Ver `sources/file-tools.md` §7.
