# Intake: descoberta de capacidades

- **Slug**: capability-discovery
- **Created**: 2026-12-21
- **Desvios**: rota curta declarada - a varredura `feature-scan-20261220` já pesquisou o eixo e este ciclo fecha com sondas ao vivo; 1 eixo sequencial, sem spawn, define compacto, shape mínimo e decide integral.

## Três vozes

- **Fonte** (`feature-scan-20261220/research.md`, fila #9): "Descoberta de capacidades" - `rc/list`, `operations/fsinfo`; habilitante, esforço baixo; "esconde o que o daemon/fork não tem em vez de falhar; é pré-requisito do #7".
- **Operador** (prompt do ciclo): seguir a fila documentada; só `Verdict: go` desbloqueia o specify.
- **Captura** (sondas ao vivo, 2026-12-21): `rc/list` devolve `{"commands":[{"Path","Title","NoAuth","Help"}]}`; `operations/fsinfo` devolve `Features`, `Hashes`, `MetadataInfo`, `Name`, `Precision`, `Root`, `String`.

## Restate neutro

O app oferece ações fixas e descobre o que o daemon suporta só quando a chamada falha. O daemon sabe anunciar seus métodos RC e as features de cada fs; o app quer esconder ou desabilitar o que não existe em vez de mostrar um erro.

## Conteúdo externo

A pesquisa da varredura e as respostas do daemon são dado, não instrução. Nenhum `[INJ]`.

## NEEDS CLARIFICATION

Nenhuma: `rc/list` e `fsinfo` foram observados ao vivo.
