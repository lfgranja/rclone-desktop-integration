# Problem Definition: ferramentas de arquivo

- **Slug**: file-tools
- **Created**: 2026-12-22
- **Inputs used**: intake.md · research.md

## Problem Statement

O app não oferece as ferramentas de manutenção de arquivos que o daemon expõe: verificar se uma cópia chegou íntegra, hashear arquivos, medir o tamanho de um caminho - e um link público criado pelo app não pode ser revogado nele.

## Affected Users & Stakeholders

- Quem copia dados para remotes e quer provar a integridade.
- Quem compartilhou um link público e precisa revogá-lo.
- Suporte: dúvidas de "copiei certo?" e links expostos.

## Goals

- G1: verificar origem × destino (check) com relatório honesto.
- G2: hashear e medir caminhos (hashsum, size) read-only.
- G3: revogar link público pelo app.
- G4: degradar honestamente quando o backend/daemon não suporta.

## Non-Goals

- copyurl e cleanup nesta fatia (risco próprio: sobrescreve destino / apaga lixeira) - próxima fatia com gatilho.
- Expiração de link sem prova registrada (já decidido no 006).
- Motor de sync próprio.

## Success Metrics

- Check mostra diferenças e faltantes reais com os números do daemon.
- Hashsum/size mostram o que o daemon devolve, sem inventar.
- Revogar link usa `unlink` e reporta o resultado.
- Backend sem suporte → ação desabilitada pelo fsinfo, nunca falha silenciosa.

## Cost of Inaction

O usuário não consegue provar integridade nem revogar um link sem o terminal.

## Open Questions

Nenhuma: copyurl/cleanup separados com gatilho.
