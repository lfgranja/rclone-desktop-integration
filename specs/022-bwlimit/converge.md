# Converge: 022 bwlimit

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-22

- Assessment reaproveitado do registro existente (`.specify/assessments/bwlimit/`, terminal com `Verdict: go` desde 2026-12-20); o funil não foi reexecutado.
- A sonda ao vivo confirma `core/bwlimit` com `rate` único e retorno canônico de 4 chaves (tabela em `sources/rc-bwlimit.md`).
- O retorno do daemon é lossy (`1M` → `1Mi`): a UI exibe o texto canônico E os bytes/s numéricos.

## 2026-12-22 - ACR

- Parser restrito: a cauda aceita só `"" | "i" | "ib"` (o daemon também rejeita `1KB`/`1MB`/`1Bi`); o sufixo `E` fica fora do conjunto da spec.
- A taxa atual exibe Tx/Rx numéricos ao lado do texto canônico.
- Validador rejeita bytes menores que `-1`; consulta gated por capacidades; guard de in-flight na aplicação; input com rótulo acessível.
- Spec unitário do validador adicionado; teste de componente e e2e do controle seguem como `[NV]`.
