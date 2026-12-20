# Problem Definition: limitador de banda

- **Slug**: bwlimit
- **Created**: 2026-12-20
- **Inputs used**: intake.md · research.md

## Problem Statement

Enquanto mounts e transferências rodam, o usuário não consegue ver nem ajustar o limite de banda do rclone, e a rede inteira fica saturada sem um controle à mão.

## Affected Users & Stakeholders

- Quem usa a conexão para outra coisa enquanto um mount sincroniza.
- Redes domésticas e de escritório compartilhadas.

## Goals

- G1: exibir o limite atual (rate canônico) e permitir ajustá-lo em runtime.
- G2: comunicar que o limite é **global do daemon**, não por transferência.
- G3: validar no cliente (o erro do servidor não chega à UI hoje).
- G4: nenhuma persistência nova (runtime-only; ADR 0008).

## Non-Goals

- Limite por mount/remote/job (o rclone não tem).
- Persistir o limite entre sessões (decisão separada).
- Timetable via RC (não aceito).

## Success Metrics

- Aplicar `1M:100k` e a UI mostrar `1Mi:100Ki` (valores binários canônicos), e `off` desliga.
- Nenhuma confusão com cota (seções e rótulos distintos).
- Erro de formato é rejeitado localmente com mensagem nossa, nunca texto Go cru.

## Cost of Inaction

Rede saturada sem controle; o usuário desliga o mount inteiro para navegar.

## Open Questions

- Presets fixos ou só campo livre?
