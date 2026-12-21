# Problem Definition: formulário dinâmico de remoto

- **Slug**: remote-form
- **Created**: 2026-12-21
- **Inputs used**: intake.md · research.md

## Problem Statement

Criar um remote pela UI exige digitar parâmetros em texto livre, sem saber quais existem, quais são obrigatórios, quais são segredo nem quais valores são aceitos - e um erro de digitação só aparece quando o daemon recusa.

## Affected Users & Stakeholders

- Quem configura um remote pela primeira vez (a maioria dos usuários).
- Suporte: erros de configuração digitados à mão.

## Goals

- G1: campos certos por provedor, tipados a partir do que o daemon anuncia.
- G2: obrigatórios visíveis; segredos mascarados; exemplos como escolha quando anunciados.
- G3: o que o schema não tipa vira texto identificado, nunca campo inventado.
- G4: o payload final continua sendo o mapa de parâmetros que `config/create` já recebe.

## Non-Goals

- Mudar a API de criação no daemon.
- Editar remotes existentes (o recorte do create entra no shape como alternativa).
- Validação de valor além do que o schema anuncia (o daemon valida ao criar).

## Success Metrics

- Com o schema disponível, cada opção aparece uma vez, com tipo e obrigatoriedade reais.
- Segredo nunca é ecoado em claro no formulário.
- Schema indisponível → cai no texto livre atual, sem erro cru.

## Cost of Inaction

O setup de remotes continua sendo a parte mais frágil da UI (dor #10, concorrente #17 alto).

## Open Questions

Nenhuma aberta: o recorte criar-vs-editar é decidido no shape.
