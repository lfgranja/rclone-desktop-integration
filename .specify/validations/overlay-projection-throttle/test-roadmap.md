# Roteiro — throttle de stat na extensão Python (ciclo 088)

- **Escopo**: a extensão Nautilus/Nemo lê a projeção ADR 0005 uma vez a cada 100 ms por processo, em vez de `open`+`fstat` por arquivo visível por repaint; o TTL continua checado a cada chamada. Fecha o follow-up de performance registrado no ACR do ciclo 084.
- **Consumidor**: thread de UI do gerenciador em pastas grandes (10k arquivos ⇒ ~10k syscalls por repaint antes).
- **Fora**: cache por diretório, throttle configurável por env, mudanças no publicador.

| # | Passo | Esperado | Automatizável |
|---|---|---|---|
| 1 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py' -v` | 18 PASS, incluindo `test_stat_is_throttled_and_ttl_still_applies` (1 open; 0 dentro da janela; 1 após 100 ms; TTL é checado mesmo quando o stat não recarrega (arquivo inalterado)) | sim |
| 2 | `bash scripts/ci/nemo_overlay_validate.sh` | `NEMO_OVERLAY_VALIDATE: PASS` (pintura, expiração, troca, sem extensão) | sim (lab) |
| 3 | `bash verify.sh` | PASS (inclui o gate Python com contagem) | sim |
| 4 | Pasta real com milhares de arquivos no Nemo | repaint sem travamento perceptível | **não** (manual/[NV]; o teste determinístico prova a contagem de syscalls) |

**Rollback**: reverter o PR; a extensão volta a abrir/fstatar a cada chamada.
