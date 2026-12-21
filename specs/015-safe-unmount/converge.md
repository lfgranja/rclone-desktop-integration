# Converge: 015 safe-unmount

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-21

- **FR-007 (gate na parada do daemon) adiado**: o aviso e o dreno cobrem o caminho de unmount do remote; a integração com o diálogo de fechamento do daemon fica para uma fatia seguinte. Gatilho nomeado: próxima mudança no `DaemonClosePrompt` ou pedido explícito do operador. Motivo: manter o PR revisável e a condição 4 do `decision.md` permite separação explícita.
- **Timeout do dreno**: 30 s por rodada, renovável; a duplicação do valor no frontend (`DRAIN_TIMEOUT_MS`) espelha a constante do domínio porque a UI não importa código Rust.
- **ErasedRcClient**: os métodos novos têm corpo padrão (`Unavailable`) para que fakes existentes continuem honestos sem boilerplate; o blanket impl sobre `RcClient` faz o caminho real.

## 2026-12-21 - ACR

- HIGH: poll com erro durante o dreno contava como "vazio" e desmontava. Corrigido: `snapshotQueue` devolve `null` para não observável; o dreno espera até o deadline e só desmonta com fila realmente vazia. Teste de regressão no store.
- Proptests do 015 adicionados (`libs/domain/tests/safe_unmount_proptest.rs`): nunca avisa sem itens, nunca expira antes do deadline, renovação nunca encurta a espera (guarda monotônica no `DrainSession::renew`).
- `DrainSession`/`DRAIN_TIMEOUT_MS` seguem sem consumidor de produção para o deadline: a UI roda o polling em TS e espelha o timeout. Gatilho nomeado: mover o polling para a ponte Rust (comando de dreno server-side) quando o cancelamento no backend existir.
- Validador: inteiros seguros e agregados conferidos contra os itens; spec do validador adicionada.
- Diálogo: foco no mount, Escape e backdrop como o `DaemonClosePrompt`.
- Contratos HTTP: linha de requisição fixada (`POST /vfs/queue`, `POST /vfs/queue-set-expiry`) e corpo vazio quando `fs` é `None`.
- Ponte Tauri: filtro por prefixo extraído e testado (`demo:` não casa `demo2:`); a decisão de aviso do domínio passou a ser o filtro do que cruza o IPC.
- `allow-other` não participa desta feature; o advisory da disponibilidade pertence ao 014.

## 2026-12-21 - ACR r2

- N1: a ponte devolve `observable: false` por mount quando `vfs/queue` falha; o dreno só conclui com todos os mounts observáveis e vazios. Validador, store e fixtures atualizados.
- N2: rustfmt reexecutado nos dois workspaces.
- N3: identidade da sessão de dreno por número de sequência, não pelo nome do remote.
- N5: teste de DOM dos handlers do diálogo recusado - o harness de componentes do repo é SSR puro; fica como `[NV]` até existir teste de DOM.
- Contagem de proptests corrigida na evidência (4).
