# Test Roadmap — chunked-rc-response

- **Slug**: `chunked-rc-response`
- **Data**: 2026-12-04
- **Alvo**: `HttpRcClient` deve decodificar respostas HTTP/1.1 com `Transfer-Encoding: chunked`, que o `rclone rcd` real usa quando o JSON passa do limiar de buffer do Go (~2 KiB). Hoje o corpo chega com o enquadramento de chunks e o decode JSON falha (`Unavailable`), derrubando `list_remotes` em configurações com muitos remotes.
- **Superfície**: biblioteca Rust (`libs/infra`), sem UI. Consumidor: `RcClient::list_remotes` → `RemoteManager`.
- **Pré-condições**: `dev @ 8338819`; toolchain 1.100.0; rclone 1.75.2 disponível localmente para a prova real (não exigido pelo teste versionado).

## Passos

1. Reprodução RED: `cargo nextest run -p rclone-infra --test http_chunked_response` com o teste novo antes da correção; esperado `Unavailable` nos casos `list_remotes` e chunk com extensões.
2. Correção: `response_body` detecta `Transfer-Encoding: chunked` e remove o enquadramento com `Cow` (sem alocar no caminho comum).
3. GREEN: o mesmo comando deve passar 4/4 (`list_remotes`, `query_status`, extensões de chunk, chunk malformado → `Unavailable`).
4. Regressão da crate: `cargo nextest run -p rclone-infra --locked` (62/62) e `cargo nextest run --workspace --locked` (148/148).
5. Estilo: `cargo fmt --all -- --check`; `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings`.
6. Prova com rclone real (efêmera, não versionada): subir `rclone rcd` com 150 remotes (JSON > 2 KiB, resposta chunked observada via `curl -D -`), chamar `HttpRcClient::list_remotes` e exigir 150 nomes.
7. Gates determinísticos do repo + secrets; CI no PR.

## Critério de aceite

- O teste versionado cobre o enquadramento chunked e falha no código antigo.
- `list_remotes` e `query_status` funcionam com corpo chunked; chunk malformado continua `Unavailable`, sem panic.
- Caminho não-chunked permanece emprestado (`Cow::Borrowed`), sem alocação extra.
- Nenhuma dependência nova; `unsafe` continua proibido; nenhum segredo em erro/log.
- Rollback: revert do merge; o comportamento antigo (falha em chunked) retorna.
