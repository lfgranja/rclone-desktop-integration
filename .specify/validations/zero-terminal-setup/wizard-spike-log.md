# Spike: máquina de estados do wizard OAuth via RC (spec 010 tranche 2)

**Data**: 2026-12-15 · **Host**: Fedora 44, rclone v1.75.2 (`/usr/bin/rclone`), `rcd` manual em `127.0.0.1:15574` com config temporário vazio.

## Diálogo medido (drive, `config/create` com `opt.nonInteractive`)

1. `parameters:{}` → `State: client_id_warning`, pergunta `config_shared_client_id` (bool, default true; ajuda: client_id compartilhado aposenta em 2026).
2. `continue` com `result` = **string JSON** `{"config_shared_client_id":"true"}` → `State: client_id_set`, pergunta `client_id`.
3. `result {"client_id":""}` → `State: client_secret_set`, pergunta `client_secret`.
4. `result {"client_secret":""}` → `State: *oauth-islocal,teamdrive,oauth,`, pergunta `config_is_local`.
5. `continue` com `result` = **string crua `"true"`** → entra em `*oauth-do`: a chamada HTTP **bloqueia**; `POST /config/oauthstatus` responde `{"status":"running","authUrl":"http://127.0.0.1:53682/auth?state=<128ch>"}` e há listener em `127.0.0.1:53682`. Com `result` em mapa JSON (`{"config_is_local":"true"}` ou bool), o daemon trata como fluxo remoto (`*oauth-authorize` + pergunta `config_token`) — formato errado silencioso, por isso o passo 5 é inválido em mapa.
6. `POST /config/oauthstop` durante o bloqueio → a chamada `continue` retorna erro `oauth authentication was cancelled`, `oauthstatus` volta a `stopped`, porta 53682 liberada.
7. Sem o parâmetro `config_auth_no_browser`, o daemon tenta abrir o browser sozinho (`OpenURL`/xdg-open) e loga o link; com o parâmetro, essa tentativa é suprimida e a URL segue disponível via `oauthstatus` — o produto usa a segunda via (o app abre exatamente uma vez).

## Erro real do provedor (probe do operador, sem credencial no artefato)

Com `client_id` vazio, a página de autorização do Google respondeu **401 `invalid_client` ("The OAuth client was not found")**: o caminho vazio não autentica. Consequência de desenho registrada na UI: Drive exige pré-condição nomeada na tela (próprio `client_id`/`client_secret` quando o compartilhado deixar de funcionar), nunca um start silencioso condenado. A captura da página **não** foi arquivada (contém identificador pessoal da conta do operador).

## O que o spike prova / não prova

- **Prova**: formato exato de `result` por tipo de estado, bloqueio do `continue`, `oauthstatus`/`oauthstop`, supressão da auto-abertura, listener 53682.
- **Não prova**: happy path ponta-a-ponta com login real do provedor (exige conta + client válido do operador) — segue `[NV]`; é exatamente o desenho que o fake-server roteirizado (`http_oauth_wizard.rs`) e o mock e2e exercitam até a borda do browser.
