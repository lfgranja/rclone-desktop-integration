# Assessment (por slug) — mount-liveness-watchdog

Este diretório existe para o casamento por slug exigido pelo gate documental
(`scripts/ci/check_sdd_completeness.py`). A pesquisa e o veredito **não** são
repetidos aqui: o funil completo está em
`.specify/assessments/feature-scan-20261223/` (`intake → research → problem →
concept → decision`), com `Veredito: go` condicional para o watchdog.

Condições herdadas (decision.md):
1. Probe com timeout real e restart seguro preservando opções e fila.
2. Sem duplicar estado operacional (só leitura via RC).
3. Aviso in-app pode entrar se couber no escopo; sem tray/daemon.

Spec correspondente: `specs/024-mount-liveness-watchdog/`.
