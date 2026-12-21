# Research: capability-discovery

**Pergunta decisória**: o daemon anuncia métodos RC e features por fs de forma consultável o suficiente para o app esconder o que não existe, sem inventar capacidade?

**Eixo** (`sources/rc-capabilities.md`):

- `rc/list` devolve `commands[]` com `Path` (nome do método) em fork e stock `[EV]`.
- `operations/fsinfo` devolve `Features` e `Hashes` por fs `[EV]`.
- Ambos são leitura pura; nenhum muda estado.
- Daemons antigos (1.60.1 do CI) não têm parte desses métodos: a descoberta tem de degradar para "não sei" (mostrar a ação e deixar o erro honesto), nunca fingir ausência.

**Síntese**: dá para montar um mapa de capacidades por daemon (métodos) e por remote (fsinfo) e usá-lo para esconder/desabilitar ações; a degradação quando a descoberta falha é o requisito crítico.
