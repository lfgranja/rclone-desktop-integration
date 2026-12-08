# Evidence — ci-apt-retries (elevar a CI)

- **Data**: 2026-12-08
- **Âncora**: branch `feature/071-ci-apt-retries` @ `origin/dev` (`2a9129d`)

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | parse YAML | documento válido; step de pré-requisitos com `timeout-minutes: 20` | PASS |
| 2 | grep | `Acquire::Retries=5` em update e install | PASS |
| 3 | efeito no run do PR | `[NV]` até o run deste PR (anterior: 2 timeouts de 10 min, runs 48085447532 e 48104398610) | PENDENTE no remoto |

## Notas

- Não é mudança de gate: o mesmo `verify.sh` roda; só a instalação de pré-requisitos ganhou retries e orçamento de tempo justificado por duas falhas medidas do mirror do apt.
