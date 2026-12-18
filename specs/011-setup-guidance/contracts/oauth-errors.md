# Contract: OAuth wizard errors, guidance and cleanup

## Códigos exibidos (vocabulário fechado existente + novo)

| Código | Quando | Orientação exigida (frontend) |
|---|---|---|
| `already_running` | já há fluxo ativo | retomar ou cancelar o fluxo em andamento |
| `not_running` | status/cancel sem fluxo | iniciar um fluxo |
| `unsupported_step` | pergunta não suportada pelo wizard | usar o fallback manual nomeado |
| `auth_url_unavailable` | sem URL de autorização | reabrir o fluxo/fallback manual |
| `open_failed` | `xdg-open` falhou | **exibir a URL como texto copiável** + instrução de abrir manualmente |
| `transport` | falha de transporte no `continue`/status | tentar de novo; se persistir, fallback manual |
| `name_exists` | remote com o nome já existe | escolher outro nome |
| **`oauth_port_unavailable`** (novo) | 53682 ocupada por outro processo ou bloqueada | liberar a porta/firewall ou usar o fallback manual; **nunca** tentar outra porta |

## Detecção da porta (D5)

No erro do `continue`: consultar `oauthstatus`. Se `status=stopped` **e** `127.0.0.1:53682` aceitar conexão ⇒ outro processo ocupa a porta ⇒ `oauth_port_unavailable`. Se o status for `running`, o webserver do próprio daemon está de pé: manter `transport` (ou orientação genérica).

## Cleanup

- Cancelamento explícito: `oauthstop` + remoção do remote parcial (comportamento atual preservado).
- Timeout dedicado do `continue`: `oauthstop` best effort + remoção do parcial antes de reportar a falha.
- Fechamento da janela com fluxo ativo: `oauthstop` + remoção do parcial, com teto curto e sem bloquear o fechamento.
- Idempotente: repetir depois de cancelado devolve `not_running`/no-op.

## Invariantes de segredo

Nenhum token, `authUrl` com `state` sensível não redigido, `client_secret` ou linha de env aparece em DTO, UI, log ou mensagem de erro. A `authUrl` exibida é a do fluxo local (loopback) e pode ser copiada; o texto de orientação nunca ecoa parâmetros além dela.
