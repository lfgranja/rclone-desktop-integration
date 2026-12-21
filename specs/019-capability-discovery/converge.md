# Converge: 019 capability-discovery

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-21

- O mapa vale a sessão e é refeito quando o app reconecta ao daemon (sem persistência, condição 3 do `decision.md`).
- Comparação de métodos é exata pelo `Path` anunciado (case e separadores como o daemon manda).
- Consumidores desta fatia: histórico de transferências, desmontar tudo, formulário do provedor e perfil de mounts; as operações do #7 ficam para o próximo ciclo.
- E2E do gate não adicionado: injetar capacidades no mock exigiria um reload do store; o recorte é coberto pelos testes de store (fail-open, conhecido, falha) e pelo teste SSR do painel de transferências.

## 2026-12-21 - ACR

- Correção: o mapa NÃO é refeito ao reconectar - ele vale a sessão; um daemon trocado a quente só é refletido ao reabrir o app.
- Features por remote (FR-002): comando, DTO e contrato prontos e testados na ponte; o consumidor de UI entra com o #7 (navegador), que é quem usa features. Corte registrado.
- O helper do domínio é a referência testada; a UI espelha a decisão fail-open em TS porque não importa código Rust.
- `query_remote_features` sem `_impl` testável nem teste dedicado da ponte (compile-checked + contrato no adapter).
- Gates aplicados de fato: `reconcileMounts` só roda com `mount/listmounts`; o poll do histórico e as ações só com os métodos correspondentes; a seção de perfil só com `mount/listmounts`.
