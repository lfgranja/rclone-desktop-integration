# Converge: 022 bwlimit

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-22

- Assessment reaproveitado do registro existente (`.specify/assessments/bwlimit/`, terminal com `Verdict: go` desde 2026-12-20); o funil não foi reexecutado.
- A sonda ao vivo confirma `core/bwlimit` com `rate` único e retorno canônico de 4 chaves (tabela em `sources/rc-bwlimit.md`).
- O retorno do daemon é lossy (`1M` → `1Mi`): a UI exibe o texto canônico E os bytes/s numéricos.
