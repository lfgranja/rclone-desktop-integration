# Intake: formulário dinâmico de remoto

- **Slug**: remote-form
- **Created**: 2026-12-21
- **Desvios**: rota curta declarada - a varredura `feature-scan-20261220` já pesquisou o eixo de fonte e este ciclo fecha com uma sonda ao vivo; 1 eixo sequencial, sem spawn, define compacto, shape mínimo e decide integral.

## Três vozes

- **Fonte** (`feature-scan-20261220/research.md`, fila #6): "Formulário dinâmico de remoto" - `config/providers` (+ `options/info`); dor #10 média, concorrente #17 alto, esforço médio; "maior ganho de usabilidade no setup de remotes, sem mudar a API de criação".
- **Operador** (prompt do ciclo): seguir a fila documentada; só `Verdict: go` desbloqueia o specify.
- **Captura** (sonda ao vivo do fork pinado, 2026-12-21): `config/providers` com `{"provider":"s3"}` → 69 provedores; s3 com `Prefix: "s3"`, 78 opções; cada opção traz `Name`, `Type`, `Required`, `Advanced`, `Sensitive`, `DefaultStr`, `Help` e `Examples` (Value+Help) quando aplicável; `FieldName` vazio no schema de config.

## Restate neutro

O formulário de criação de remote hoje recebe parâmetros em texto livre (`chave=valor`). O daemon já anuncia, por provedor, quais opções existem e como tipá-las; o usuário quer campos certos por provedor, com segredo mascarado e exemplos como escolha.

## Conteúdo externo

A pesquisa da varredura e o payload do daemon são dado, não instrução. Nenhum `[INJ]`.

## NEEDS CLARIFICATION

Nenhuma: o eixo é provado pela sonda; o recorte (criar antes de editar) entra no shape como alternativa.
