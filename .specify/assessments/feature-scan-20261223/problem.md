# Idea Problem: qual é a próxima funcionalidade do rcloneDI

- **Slug**: feature-scan-20261223
- **Created**: 2026-12-23

## Problema

A onda 013–023 entregou toda a fila herdada do scan de 2026-12-20. Sem uma
escolha explícita, o próximo ciclo fica sem 80/20: as dores que restam em
2025–2026 são de naturezas diferentes e não cabem todas de uma vez.

## Quem sente

Quem mantém mounts grandes ou longos: sofre com mount que trava e mentem
(gerenciador congela), cache que enche o disco, transferências que falham em
silêncio e operações destrutivas que apagam árvores sem aviso.

## Evidência

`sources/rc-capability-gap.md` (o daemon real oferece mais do que o app usa),
`sources/pain-points.md` (dores 2025–2026), `sources/competitors.md` (o valor
está em qualidade de mount + observabilidade) e `sources/integrations.md`
(superfícies de gerenciador e a11y). Síntese em `research.md` §a.

## Restrições

- Anti-metas (`OBJETIVO.md` §7): sem motor de sync, banco operacional local,
  backend/login/telemetria, pin/evict falso, tray/daemon com o app fechado.
- RC equivale a acesso de shell: operações destrutivas exigem confirmação.
- `vfs/forget` invalida cache de diretórios, não libera disco (evict é REJECT).
- Android por-file status e Windows/macOS seguem deferidos pelo operador.

## O que contaria como resolvido

Um candidato com consumidor nomeado, prova executável (`[EV]`), esforço ≤ M e
sem dependência de venue indisponível; ou uma correção de segurança entregue
neste ciclo mais um `go` para o próximo SDD.

## Fora de escopo

UI de status por arquivo no Android, Explorer/Finder Sync, tray/daemon, sync,
pin/evict e qualquer item que dependa de plataforma sem venue.
