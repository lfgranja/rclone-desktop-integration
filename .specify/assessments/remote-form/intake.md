# Idea Intake: formulário dinâmico de remoto

- **Slug**: remote-form
- **Created**: 2026-12-20
- **Source**: pedido do SWE (2026-12-20) + `.specify/assessments/feature-scan-20261220/research.md` (candidato #6)
- **Type**: improvement

## Idea (as captured)

> "Formulário dinâmico de remoto."

## Restated

Trocar o editor de remote em texto livre (`provider` + `chave=valor`) por um formulário gerado a partir do que o próprio rclone anuncia (`config/providers`), com campos tipados, defaults e opções avançadas, sem mudar a API de criação.

## Origin & Context

- **Raised by**: SWE, 2026-12-20.
- **Trigger**: dor #10 (erros de auth/token crípticos) e concorrente #17 (setup de conta).

## First-Glance Unknowns

- [NEEDS CLARIFICATION: shape de `config/providers` no fork (Option blocks, campos, defaults, advanced)?]
- [NEEDS CLARIFICATION: como tratar campos sensíveis (token/password) sem exibir valor?]
- [NEEDS CLARIFICATION: o formulário substitui o atual para todos os remotes ou é um modo alternativo?]
- [NEEDS CLARIFICATION: validação por campo (regex/faixa) vem do provider ou é nossa?]
