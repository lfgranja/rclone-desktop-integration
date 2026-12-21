# Converge: 015 safe-unmount

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-21

- **FR-007 (gate na parada do daemon) adiado**: o aviso e o dreno cobrem o caminho de unmount do remote; a integração com o diálogo de fechamento do daemon fica para uma fatia seguinte. Gatilho nomeado: próxima mudança no `DaemonClosePrompt` ou pedido explícito do operador. Motivo: manter o PR revisável e a condição 4 do `decision.md` permite separação explícita.
- **Timeout do dreno**: 30 s por rodada, renovável; a duplicação do valor no frontend (`DRAIN_TIMEOUT_MS`) espelha a constante do domínio porque a UI não importa código Rust.
- **ErasedRcClient**: os métodos novos têm corpo padrão (`Unavailable`) para que fakes existentes continuem honestos sem boilerplate; o blanket impl sobre `RcClient` faz o caminho real.
