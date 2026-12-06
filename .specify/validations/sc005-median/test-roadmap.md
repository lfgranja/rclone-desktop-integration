# Test Roadmap — sc005-median (ciclo 049)

Escopo: SC-005 (mediana de instalações limpas) — colheita das amostras já produzidas pela CI e registro no `validate.md`. Sem código novo; o probe permanente já roda a cada `verify.sh`.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Para cada run listado: `gh run view <id> --log \| grep clean_install_probe` | uma linha `install_seconds/total_seconds` por run | sim |
| 2 | Ordenar totais, computar mediana, conferir n≥5, teto 600s, % sem intervenção | mediana calculável e reproduzível a partir da tabela versionada | sim |
| 3 | Conferir que cada run usou container Ubuntu 24.04 novo (probe) e `.deb` do próprio head | amostras são instalações limpas comparáveis | manual (agente) |
| 4 | Gates SDD baratos no baseline + após edição | PASS | sim |
| 5 | CI no head do PR (o próprio run vira a 9ª amostra) | GREEN + nova amostra registrada em follow-up se aplicável | sim |

Superfície: logs/artefatos de CI. Rollback: revert da seção no `validate.md` e desta pasta.
