# Converge: 019 capability-discovery

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-21

- O mapa vale a sessão e é refeito quando o app reconecta ao daemon (sem persistência, condição 3 do `decision.md`).
- Comparação de métodos é exata pelo `Path` anunciado (case e separadores como o daemon manda).
- Consumidores desta fatia: histórico de transferências, desmontar tudo, formulário do provedor e perfil de mounts; as operações do #7 ficam para o próximo ciclo.
- E2E do gate não adicionado: injetar capacidades no mock exigiria um reload do store; o recorte é coberto pelos testes de store (fail-open, conhecido, falha) e pelo teste SSR do painel de transferências.
