# Test Roadmap — wire-batching (ciclo 051)

Escopo: SC-007 (`≤4 consultas/ciclo` no fio) + metade-transporte do SC-001 (ciclo completo path→HTTP→apresentado em <5s), FR-003/FR-006. Novo teste hermético `libs/infra/tests/wire_batching_probe.rs` com servidor TCP fake contador servindo payloads fork.

Pré-condições: nenhuma rede externa; servidor loopback efêmero por teste.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --locked --test wire_batching_probe` (10k paths) | exatamente 4 requisições HTTP observadas pelo servidor; 200 statuses apresentados; ciclo <5s | sim |
| 2 | Mesmo comando (100 paths × 3 repetições) | 2 requisições/ciclo (6 no total); 100 apresentados/ciclo; cada ciclo <5s; durações impressas com `--nocapture` | sim |
| 3 | `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings` + fmt | limpo sob pedantic | sim |
| 4 | `cargo nextest run --workspace --locked` | suíte padrão verde incluindo os 2 testes novos (não ignorados) | sim |
| 5 | CI no head do PR | GREEN no head exato (inclui smoke/instalação limpa inalterados) | sim |

Superfície: HTTP loopback fake (sem UI; screenshot não se aplica — evidência = contagens e durações impressas).
Rollback: remover o arquivo de teste; nenhum código de produto muda.
