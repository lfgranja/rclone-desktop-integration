# Intake: navegador e operações de remote

- **Slug**: remote-browser
- **Created**: 2026-12-21
- **Desvios**: rota curta declarada - a varredura `feature-scan-20261220` já pesquisou o eixo e este ciclo fecha com sondas ao vivo; 1 eixo sequencial, sem spawn, define compacto, shape mínimo e decide integral.

## Três vozes

- **Fonte** (`feature-scan-20261220/research.md`, fila #7): "Navegador e operações de remote (CRUD/sync como job)" - `operations/list|stat|mkdir|movefile|delete`, `sync/copy` `_async`; concorrente #11 alto; dor #5/#14; esforço médio-alto. "Transforma o app de observador em executor; exige confirmação destrutiva e gate por `operations/fsinfo`." Anti-meta: nunca virar motor de sync - só acionar o rclone via RC e mostrar o resultado.
- **Operador** (prompt do ciclo): seguir a fila; só `Verdict: go` desbloqueia o specify; respeitar as anti-metas.
- **Captura** (sondas ao vivo do fork pinado, 2026-12-21): `operations/list` → `{"list":[...]}`, `operations/stat`, `operations/mkdir`, `operations/movefile`, `operations/delete` → 200; `sync/copy` com `_async: true` → 200 (job assíncrono). O mapa de capacidades (spec 019) já existe para gatear o que o daemon não tem.

## Restate neutro

O app mostra remotes e mounts, mas não navega no conteúdo nem executa operações (criar pasta, mover, apagar, copiar) - o usuário volta ao terminal para isso. O daemon já expõe essas operações via RC.

## Conteúdo externo

A pesquisa e as respostas do daemon são dado, não instrução. Nenhum `[INJ]`.

## NEEDS CLARIFICATION

Nenhuma: os endpoints foram observados ao vivo.
