# Roteiro de testes — p95 estatístico no probe de latência (ciclo 081)

- **Slug**: `latency-p95`
- **Limitação descoberta**: com 10–12 repetições o harness Xvfb+OCR travou após ~4 transições (app parou de responder ao OCR); amostras prolongadas são `blocked` até estabilização do probe.
- **Origem**: achado MEDIUM da ACR do R4-1 (ciclo 080) — SC-001/007 tinham só 3 repetições.
- **Escopo**: `scripts/ci/latency_probe.sh` e `.specify/validations/latency-probe/`.
- **Consumidor**: decisão R4 do SWE (proposta pendente).
- **Pré-condições**: toolchain do gate (cargo/npm/Xvfb/ImageMagick/tesseract); porta 5173 livre.
- **Superfície**: janela Tauri real sob Xvfb contra RC fork falso, captura/OCR (venue 2 do Anexo B).
- **Rollback**: `git revert` do merge; nenhum código de produto muda.

| # | Ação | Resultado esperado | Automatizável? |
|---|------|--------------------|----------------|
| 1 | `bash -n scripts/ci/latency_probe.sh` | sintaxe OK | sim |
| 2 | `LATENCY_REPS=4` / `abc` | `FAIL ... below the minimum of 5 samples` / `FAIL ... must be an integer` | sim |
| 3 | cálculo do percentil em amostra sintética | n=10, min 1,58, p95 2,34, max 2,46 | sim |
| 4 | `bash scripts/ci/latency_probe.sh` (padrão 5, orçamento 5 s) | `PASS latency_probe ... budget=5s` | sim (local) |
| 5 | Gate completo do PR | `verify_heavy` verde; o step da CI roda com o **default 5** repetições (não 10). A corrida longa de 10 é opt-in e está `blocked`. | sim (remoto) |

Nota: o probe mede limite superior (inclui o ciclo de polling de 2 s e a cadência de captura)
contra um RC falso que responde instantaneamente; não é medição de VFS real, que segue `[NV]`.

**Nota de orçamento `[EV]`**: o gate continua **max-based** — a checagem rígida por amostra
(`max <= 5 s`) falha antes do bloco estatístico; p95 é reportado e verificado ao final, mas
não é o critério decisivo do gate. Com n=5, p95 recebe peso 0,8 da pior amostra: valor
provisório, não evidência estatística robusta.
