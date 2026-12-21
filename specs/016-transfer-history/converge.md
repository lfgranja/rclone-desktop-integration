# Converge: 016 transfer-history

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-21

- **Jobs (`/job/list`) fora do escopo**: o invariante do ALVO fixa zero chamadas a `/job/list`; a lista de jobs fica para quando o contrato for redesenhado (ex.: parada por grupo a partir de `runningIds`, sem polling). Gatilho nomeado no `decision.md`.
- **Confirmação inline em dois passos** (botão vira "Confirmar…") em vez de um diálogo modal: ação destrutiva explícita e testável sem novo componente de overlay.
- **Histórico lido na montagem do painel e após ações**, não a cada poll de 2 s: o snapshot ao vivo continua vindo de `core/stats`.
