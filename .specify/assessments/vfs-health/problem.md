# Problem Definition: saúde do cache VFS e disco por mount

- **Slug**: vfs-health
- **Created**: 2026-12-20
- **Inputs used**: intake.md · research.md

## Problem Statement

Hoje o usuário não consegue ver, por mount, o que o cache VFS está consumindo nem quanto disco ele ocupa; quando o cache enche ou um upload fica preso, ele só descobre quando o mount trava ou o disco acaba.

## Affected Users & Stakeholders

- Quem mantém mounts rclone de longa duração (backup, mídia, nuvem) no desktop.
- O suporte: incidentes de "cache cheio" sem diagnóstico.

## Goals

- G1: visão **read-only** por mount: uso do cache vs limite, arquivos, erros, uploads pendentes/em curso, espaço em disco.
- G2: números **honestos**: nada inventado; "sem cache em disco" quando `CacheMode=off`; "ambíguo" quando o RC não endereça; `bytesUsed` rotulado como estimativa do cleaner.
- G3: nenhum estado operacional novo no app (tudo vem do rclone).
- G4: provas determinísticas (payloads validados, testes de mapeamento).

## Non-Goals

- Agir sobre o cache (evict/forget/drenar) nesta fatia.
- Métricas em tempo real.
- Atribuir estatísticas quando há 2+ VFS do mesmo fs.

## Success Metrics

- Os valores exibidos batem com `vfs/stats`/`core/du` do daemon real.
- Estados "sem cache" e "ambíguo" aparecem nos casos reais (cache off; dois VFS do mesmo fs).
- Nenhum alarme falso: `outOfSpace` não vira "disco cheio", `bytesUsed` não vira "uso do disco".

## Cost of Inaction

A dor #1/#3 continua invisível: o usuário perde trabalho e tempo sem saber o que está acontecendo.

## Open Questions

- Onde exibir (StatusTile/PathManager vs. seção nova)?
- Polling de 2 s com `metadataCache` O(n) é aceitável?
