# Converge: 020 remote-browser

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-21

- O painel do navegador cobre um remote por vez (o selecionado no `RemoteManager`) com listagem, criar pasta, apagar e copiar; mover entra na mesma operação de destino da cópia quando o backend anunciar `Move`.
- A cópia é `sync/copy` com `_async: true`: o app não mantém job próprio; o painel de transferências existente lê `core/stats`.
- Ações destrutivas usam confirmação em dois passos no próprio botão (mesmo padrão do 016), sem modal novo.
