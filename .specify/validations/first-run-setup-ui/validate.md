# Validate: first-run-setup-ui (009)

**Veredito**: aprovado · **Data**: 2026-12-15 · **Aprovado por**: orquestrador do ciclo 188 (autor) — revisão independente via ACR no PR (par autor→revisor registrado no ledger/PR)

## Critérios

| Critério | Resultado | Evidência |
|---|---|---|
| SC-001 launch sem env abre diagnóstico | PASS | `evidence.md` passo 5 (processo vivo 20 s sob Xvfb, stderr vazio) + passo 4 (painel mock-setup) |
| SC-002 classes de credencial corretas, sem segredo | PASS | `evidence.md` passo 1 (8/8) + passo 7 (greps) |
| SC-003 caminho pronto sem regressão | PASS | `evidence.md` passos 2/3/6 (crate Tauri verde, suítes existentes, smoke com fixture) |
| SC-004 axe zero + alvos/foco do DS | PASS | `evidence.md` passo 4 (axe 0 violações após correções h1/h2/wrap) |
| SC-005 zero spawn/escrita/parse; handler mínimo | PASS | `evidence.md` passo 7 |

## Residuais `[NV]` aceitos

- NC-1 volume de demanda: `[NV]` estrutural, não-portante para a fatia (decision rodada 2); gatilhos DEFER dependem dele.
- Render em WebKitGTK real: `[NV]` (registro do repo) — smokes cobrem processo, e2e cobre a UI em browser headless mock.
- CI remoto do PR ainda não observado neste artefato (verde local ≠ verde remoto — a tríade do merge exige o check remoto no head exato, T008).
