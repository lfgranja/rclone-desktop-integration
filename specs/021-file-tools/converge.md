# Converge: 021 file-tools

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-22

- `copyurl` e `cleanup` ficam fora desta fatia (o assessment os separou pelo risco: sobrescreve destino / apaga lixeira). Gatilho nomeado: quando a UI de download por URL e a confirmação destrutiva do cleanup existirem.
- A revogação usa o endpoint existente com `unlink: true`; a expiração continua sem promessa (prova registrada exigida pelo 006).
- `operations/check` neste build não devolve `match`: o modelo não tem esse campo.
