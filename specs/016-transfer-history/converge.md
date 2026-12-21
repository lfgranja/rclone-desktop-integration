# Converge: 016 transfer-history

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-21

- **Jobs (`/job/list`) fora do escopo**: o invariante do ALVO fixa zero chamadas a `/job/list`; a lista de jobs fica para quando o contrato for redesenhado (ex.: parada por grupo a partir de `runningIds`, sem polling). Gatilho nomeado no `decision.md`.
- **Confirmação inline em dois passos** (botão vira "Confirmar…") em vez de um diálogo modal: ação destrutiva explícita e testável sem novo componente de overlay.
- **Histórico lido na montagem do painel e após ações**, não a cada poll de 2 s: o snapshot ao vivo continua vindo de `core/stats`.

## 2026-12-21 - ACR

- O histórico acompanha o poll de 2 s (não só a montagem do painel e as ações): o e2e mostrou que sem isso o painel nunca atualizaria. Registro anterior corrigido por este append (converge é append-only).
- Adapter estrito: campo com tipo errado (ou número negativo) omite o item; campo ausente vale o zero value do Go. Antes, um `error` não-string virava "ok".
- O histórico é mantido quando um refresh falha: é dado do passado, não uma afirmação sobre o agora (documentado no store).
- Ações sem método no cliente agora reportam `unavailable` em vez de sucesso silencioso.
- Contratos HTTP dos três endpoints adicionados (`http_transfer_history.rs`), fechando o achado HIGH.
