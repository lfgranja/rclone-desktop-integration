# Roteiro de testes — edit-remote

- **Slug**: `edit-remote`
- **Data**: 2026-12-04
- **Alvo**: FR-010 (fatia de edição de parâmetros; T030 parcial / issue #126) — editar parâmetros de um remote existente pela interface, via `/config/update`.
- **Superfície**: Rust/CLI (`RemoteService::update` + `RcClient::update_remote_parameters` → `/config/update`), IPC Tauri (`update_remote`), UI (`updateRemote()`, store `update()` e editor inline no painel de remotes).
- **Contrato fixo**:
  - Comando Tauri `update_remote`, argumentos `{ name: string, parameters: Record<string, string> }` (mapa ordenado no lado Rust), retorno unit.
  - `name` é aparado; **cada chave** de parâmetro é aparada e chaves que ficam vazias são descartadas. Valores são opacos: não são aparados nem alterados, inclusive quando vazios ou com espaços.
  - Nome vazio ou só espaços → `"remote name is required"`, rejeitado **antes** de qualquer chamada à ponte RC.
  - Mapa de parâmetros vazio ou sem nenhuma chave não vazia após o aparo → `"at least one parameter is required"`, rejeitado **antes** de qualquer chamada à ponte RC.
  - Endpoint inválido/sem ponte → `"RC endpoint configuration is invalid"`.
  - Falha da ponte/RC → `"unable to update rclone remote"`.
  - Nenhum nome de parâmetro ou valor de parâmetro pode aparecer em erro, log ou captura de evidência. O mapa nunca é ecoado, serializado em mensagem nem exibido pela UI.
  - A ponte envia `POST /config/update` com o corpo `{ "name": <nome aparado>, "parameters": <mapa com chaves aparadas e valores intactos> }`; `provider`/`type` não fazem parte da edição e não são enviados.
- **Pré-condições**:
  - Worktree `.specify/queue/worktrees/edit-remote`, branch `feature/038-edit-remote` sobre `dev @ 587ece3` (ou head do ciclo).
  - Toolchain fixada em `rust-toolchain.toml` (rustc 1.100.0) e `cargo-nextest` instalado.
  - Node 22 com dependências de `apps/desktop` instaladas e Chromium do Playwright disponível.
  - `rclone v1.75.2` no `PATH` para a sonda real; `curl` e `jq` disponíveis; uma porta TCP livre em `127.0.0.1` e diretório temporário em `/tmp`.
  - A sonda real usa **somente** um `--config` temporário em `/tmp` e a variável `RCLONE_CONFIG` desfeita. Nunca apontar para `~/.config/rclone/rclone.conf`, `RCLONE_CONFIG` do usuário ou qualquer configuração real. `/config/get` só pode ser chamado contra o config temporário, porque pode devolver valores de parâmetros em claro.

## Passos

| # | Superfície | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|---|
| 1 | Rust/CLI | `cargo nextest run --workspace --locked` | Toda a workspace passa; os testes de domínio/infra da edição continuam verdes: `RemoteService::update` valida nome/provedor e delega ao cliente, e `HttpRcClient::update_remote_parameters` (porta usada pelo comando) envia `POST /config/update` com `name` e `parameters` (sem `provider`/`type`), preservando os valores recebidos; nenhuma regressão nos demais testes. | sim |
| 2 | IPC Tauri | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | A suíte Tauri passa, incluindo os testes de `update_remote`: sucesso retorna unit e chama a ponte uma vez com o nome aparado, as chaves aparadas e os valores exatamente como recebidos (sem aparo, inclusive vazios ou com espaços); mapa vazio, só chaves em branco ou só espaços após o aparo → exatamente `"at least one parameter is required"` sem tocar na ponte; nome em branco → exatamente `"remote name is required"` sem tocar na ponte; endpoint inválido/sem ponte → `"RC endpoint configuration is invalid"`; falha da ponte/RC → `"unable to update rclone remote"`; usando chave e valor sentinela, nenhuma mensagem contém qualquer um dos dois. | sim |
| 3 | Frontend (estático) | `npm --prefix apps/desktop run check` (ou `npm run check` dentro de `apps/desktop`) | `svelte-check` conclui com 0 erros e 0 avisos, incluindo o editor inline e o contrato de `updateRemote()`. | sim |
| 4 | UI/Store (unitário) | `npm --prefix apps/desktop run test:unit` | Vitest passa integralmente. Os testes do store cobrem sucesso (cliente chamado com nome aparado e o mapa de parâmetros; lista reconsultada; `updateError` limpo), falha (lista anterior preservada e mensagem sanitizada exposta em `updateError`) e rejeição local de nome vazio ou conjunto sem chave não vazia (retorno falso, sem chamada ao cliente). Os testes do componente cobrem um controle de edição rotulado por remote e o formulário inline com campo de parâmetros. O wrapper `updateRemote(name, parameters)` permanece `invoke('update_remote', { name, parameters })` e é coberto pelo `check` de tipos. | sim |
| 5 | UI (E2E) | `npm --prefix apps/desktop run test:e2e` (ou `npm run test:e2e` dentro de `apps/desktop`) | A suíte Playwright passa integralmente (painel de remotes incluído): com `?mock=1`, clicar em `remote-edit` de um remote, preencher `remote-edit-params` com `chave=valor`, enviar por `remote-edit-submit` e observar o formulário fechado, a linha preservada na lista e nenhum `remotes-update-error`; em falha simulada (`setUpdateFailure`), `remotes-update-error` exibe a mensagem fixa e a linha anterior permanece. A rejeição de envio vazio é coberta pelo teste de store (passo 4). | sim |
| 6 | Rust/CLI + RC real | Sonda isolada: subir `rclone rcd` em `127.0.0.1:<porta>` com `--rc-no-auth` e `--config` temporário, criar o remote `probe` do tipo `local`, chamar `POST /config/update` com `{"name":"probe","parameters":{"nounc":"true"}}`, conferir `{}` e `nounc` em `/config/get`, remover com `/config/delete` e conferir a listagem vazia. Comandos detalhados abaixo. | `/config/create` responde `{}`; `/config/update` responde exatamente `{}`; `/config/get` reflete `nounc` com valor `"true"`; `/config/delete` responde HTTP 2xx; `/config/listremotes` final é vazio. Encerrar o `rcd` e remover o diretório temporário. Nenhum arquivo de configuração real é lido ou alterado. | sim |
| 7 | UI (inspeção manual) | Abrir o painel com `?mock=1`, acionar o editor inline de um remote, inspecionar rótulos e estado inicial, enviar parâmetros e capturar a tela; repetir com falha simulada e com envio vazio. | Existe um editor inline acionável por `remote-edit` no painel; o campo de parâmetros tem rótulo; enviar com parâmetros válidos fecha o editor e reconsulta a lista sem reload; envio vazio ou sem parâmetros exibe validação sem atualizar; falha simulada exibe mensagem fixa e preserva a lista; nenhum nome ou valor de parâmetro, endpoint ou credencial aparece na tela, no console ou na captura. | não |

### Sonda real isolada (passo 6)

Executar em um shell descartável, a partir da raiz do worktree. Substituir `<porta>` por uma porta livre em `127.0.0.1`; todos os caminhos ficam restritos a `/tmp`.

```sh
unset RCLONE_CONFIG
tmp="$(mktemp -d /tmp/rclone-update-probe.XXXXXX)"
conf="$tmp/rclone.conf"
port="<porta>"

# Guarda de isolamento: o arquivo usado deve estar em /tmp.
case "$conf" in /tmp/*) ;; *) echo "config fora de /tmp" >&2; exit 1;; esac

# 1. Daemon RC isolado, sem autenticação, apenas em loopback.
rclone rcd --rc-addr "127.0.0.1:$port" --rc-no-auth --config "$conf" \
  >"$tmp/rcd.log" 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null; rm -rf "$tmp"' EXIT

# 2. Esperar a API RC responder.
for _ in $(seq 1 50); do
  curl -fsS "http://127.0.0.1:$port/config/listremotes" >/dev/null && break
  sleep 0.1
done

# 3. Criar o remote fictício, tipo local, no config temporário.
created="$(curl -fsS -X POST -H 'Content-Type: application/json' \
  -d '{"name":"probe","type":"local","parameters":{}}' \
  "http://127.0.0.1:$port/config/create")"
printf 'create: %s\n' "$created"
[ "$created" = "{}" ] || { echo "resposta inesperada de /config/create" >&2; exit 1; }

# 4. Atualizar exatamente como a ponte fará: nome + mapa de parâmetros.
updated="$(curl -fsS -X POST -H 'Content-Type: application/json' \
  -d '{"name":"probe","parameters":{"nounc":"true"}}' \
  "http://127.0.0.1:$port/config/update")"
printf 'update: %s\n' "$updated"
[ "$updated" = "{}" ] || { echo "resposta inesperada de /config/update" >&2; exit 1; }

# 5. O parâmetro aplicado deve aparecer na configuração do remote.
got="$(curl -fsS -X POST -H 'Content-Type: application/json' \
  -d '{"name":"probe"}' \
  "http://127.0.0.1:$port/config/get")"
printf 'get: %s\n' "$got"
printf '%s' "$got" | jq -e '(.config // .) | .nounc == "true"' >/dev/null \
  || { echo "nounc não refletido em /config/get" >&2; exit 1; }

# 6. Remover o remote fictício.
deleted="$(curl -fsS -X POST -H 'Content-Type: application/json' \
  -d '{"name":"probe"}' \
  "http://127.0.0.1:$port/config/delete")"
printf 'delete: %s\n' "$deleted"

# 7. Depois: a listagem deve estar vazia.
after="$(curl -fsS "http://127.0.0.1:$port/config/listremotes")"
printf 'after: %s\n' "$after"
printf '%s' "$after" | jq -e '.remotes == []' >/dev/null \
  || { echo "listagem final não está vazia" >&2; exit 1; }
```

A sonda não usa credenciais e o config temporário só contém o remote `local`. `/config/get` é usado apenas contra esse arquivo temporário; nunca contra o config do usuário. O único parâmetro da sonda é `nounc=true`, sintético e não secreto; ainda assim, a captura registra apenas a presença da chave, nunca valores de parâmetros reais. Se algum valor distintivo for usado para provar o não vazamento, use um valor descartável e **não** o registre em log nem em captura; redija antes de anexar.

## Plano de captura

- Criar `/tmp/edit-remote-captures/` e salvar a saída de cada comando com `2>&1 | tee`:
  - passo 1 → `passo-01-workspace.log`
  - passo 2 → `passo-02-tauri.log`
  - passo 3 → `passo-03-check.log`
  - passo 4 → `passo-04-unit.log`
  - passo 5 → `passo-05-e2e.log` (anexar também o diretório `test-results/` quando houver falha)
  - passo 6 → `passo-06-rc.log` (inclui `create`, `update`, `get`, `delete`, as listagens e o `rcd.log` temporário)
  - passo 7 → `passo-07-ui.png` (captura do editor inline, do estado de envio e da mensagem de erro)
- As capturas ficam fora do git. A coluna “Referência de captura” em `evidence.md` é preenchida pelo orquestrador após a execução, com o caminho real ou o identificador do job.
- Não registrar saída que contenha credencial, nome ou valor de parâmetro. A sonda não usa credenciais; qualquer payload de teste com valores distintivos deve ser redigido na captura e no log antes de ser referenciado. O `rcd.log` também deve ser inspecionado/redigido antes de anexar.

## Critério de aceite

- Passos 1–5 verdes na mesma execução; nenhuma falha encoberta por filtro de teste ou rerun seletivo.
- Comando `update_remote` respeita argumentos, retorno, erros fixos, aparo do nome e das chaves, valores intactos, rejeição de nome vazio e de conjunto sem chave não vazia antes da ponte, e ausência de vazamento de nome/valor de parâmetro.
- Sonda real atualiza `probe` no config temporário: `/config/update` responde `{}`, `/config/get` reflete `nounc=true`, `/config/delete` remove o remote e a listagem final fica vazia.
- Editor inline acessível por remote no painel; validação local para envio sem parâmetros; erro de edição preserva a lista anterior e não expõe parâmetros.
- Nenhum arquivo de configuração real do usuário é lido ou alterado pela sonda ou pelos testes.

## Rollback

- Reverter o merge/commit do ciclo (`git revert` do commit de merge) restaura o registro de comandos, a API, o store e o painel; não há migração de schema nem estado operacional persistido a desfazer.
- A edição é uma mutação externa no rclone: a sonda usa config temporário e o teste E2E usa `?mock=1`, portanto nenhum remote real é alterado. Se algum passo for executado contra um config real, restaurar o backup do arquivo antes do teste (não recomendado e fora do escopo deste roteiro); `/config/update` não tem desfazer automático.
- O `trap` da sonda encerra o `rclone rcd` e apaga `/tmp/rclone-update-probe.*`, mesmo em falha.
