# Idea Decision: próxima funcionalidade do rcloneDI

- **Slug**: feature-scan-20261223
- **Decided**: 2026-12-23
- **Veredito**: `go`
- **Go scope**: conditional
- **Conditions**:
  1. O próximo SDD é o **watchdog de liveness por mount + triagem** (A), com
     probe de timeout real e restart seguro que preserve opções de mount e fila
     de uploads; sem duplicar estado operacional (só leitura via RC).
  2. O **preview de operação destrutiva** (B) foi fechado neste ciclo como
     correção R5 (`fix/recursive-delete-preview`), não como feature nova.
  3. **Notificações in-app** (C) podem entrar na spec de A como superfície de
     aviso, se couberem no escopo; sem tray/daemon.

## Handoff mínimo

- **Problema**: mounts travados ou que mentem não são distinguíveis de mounts
  saudáveis hoje, e uma listagem lenta pode congelar gerenciador/aparelho.
- **Conceito recomendado**: A (watchdog + triagem), com C como superfície se
  couber.
- **Dentro de escopo**: probe com timeout, classificação, restart seguro,
  aviso in-app; leitura via RC.
- **Fora de escopo**: motor de sync, banco local, tray/daemon, pin/evict,
  Android por-file status (defer), Windows/macOS (defer).
- **Sucesso**: um mount travado é exibido como tal (nunca como saudável) e o
  usuário consegue reiniciá-lo com segurança; teste ao vivo com mount travado.
- **Unknowns carregados**: `vfs/stats` de um mount travado responde? Qual o
  timeout que distingue lento de travado sem falso positivo?

## Base

`research.md` (§a fila priorizada), `problem.md`, `concept.md` e as fontes em
`sources/`. Os candidatos B e C têm evidência de dor/consumidor; D fica na fila.
