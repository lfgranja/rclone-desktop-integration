# Evidence — chunked-rc-response

- **Slug**: `chunked-rc-response`
- **Data**: 2026-12-04
- **Âncora**: base `origin/dev @ 8338819`; head do PR registrado após push.
- **Ambiente**: rustc 1.100.0, cargo-nextest 0.9.149, rclone v1.75.2 (Fedora 44).

| Passo | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | `curl -D - … /config/listremotes` com 150 remotes no `rclone rcd` real | `HTTP/1.1 200 OK`, `Transfer-Encoding: chunked`, corpo 2270 bytes | EV (bug real) |
| 1 | `cargo nextest run -p rclone-infra --test http_chunked_response` (código antigo) | `2 failed` (`list_remotes`, extensões) / `1 passed` (malformado) | RED |
| 3 | mesmo comando após a correção | `4 tests run: 4 passed` | PASS |
| 4 | `cargo nextest run -p rclone-infra --locked` | `62 tests run: 62 passed` | PASS |
| 3b | `cargo nextest run -p rclone-infra --lib` (unidades do de-chunk após ACR) | `24 tests run: 24 passed` | PASS |
| 4 | `cargo nextest run --workspace --locked` | `153 tests run: 153 passed` | PASS |
| 5 | `cargo fmt --all -- --check` | sem diff | PASS |
| 5 | `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings` | `No issues found` | PASS |
| 6 | teste efêmero com `rclone rcd` real + 150 remotes chamando `HttpRcClient::list_remotes` | `PASS real_rclone_listremotes_over_chunked_http`; 150 nomes (`remote000`…`remote149`) | PASS |
| 7 | gates SDD/secrets no head do PR | ver bloco de verificação do PR | PASS |

## Notas

- O teste efêmero do passo 6 foi removido após a execução (depende de `rclone` instalado e não deve entrar no gate); o teste versionado usa um servidor loopback que reproduz exatamente o enquadramento observado no rclone real.
- O caminho não-chunked continua zero-copy (`Cow::Borrowed`); a alocação só ocorre quando há enquadramento de chunks.
- Chunk malformado (tamanho inválido, dados truncados ou CRLF ausente) retorna `Unavailable`; não há panic nem alocação ilimitada.

## `[NV]`

- CI remoto no head exato: observado apenas após push.
- Endpoint de status real (`/vfs/file-status`) segue indisponível no rclone upstream; só o adaptador fork o fornece.

## Agentic Code Review

- `AcrChunked031` (contexto limpo, modelo distinto): `correct`, confiança 0.86, `no deterministic blocker`. Achados info: (a) o teste de chunk malformado não distinguia rejeição do decodificador de rejeição do JSON — coberto por 5 testes unitários em `chunked_tests` (tamanho maior que o corpo, CRLF ausente, linha de tamanho truncada, detecção case-insensitive, extensões); (b) leniência aceita conscientemente: tamanho com `+` e chunk `0` sem CRLF final (payload já completo). Nenhuma mudança de produção exigida.
