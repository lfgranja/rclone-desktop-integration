# Roteiro de testes — create-remote

- **Slug**: `create-remote`
- **Data**: 2026-12-04
- **Alvo**: FR-010 (fatia de criação; T030 parcial / issue #126) — criar um remote configurado pela interface, via `/config/create`.
- **Superfície**: Rust/CLI (`RemoteConfig` + `RcClient::add_remote` → `/config/create`), IPC Tauri (`create_remote`), UI (`createRemote()`, store `create()` e formulário de criação no painel de remotes).
- **Contrato fixo**:
  - Comando Tauri `create_remote`, argumentos `{ name: string, provider: string, parameters: Record<string, string> }` (mapa ordenado no lado Rust), retorno unit.
  - `name` e `provider` são aparados; o mapa `parameters` é encaminhado sem alteração.
  - Nome vazio ou só espaços → `"remote name is required"`, rejeitado **antes** de qualquer chamada à ponte RC.
  - Provedor vazio ou só espaços → `"remote provider is required"`, rejeitado **antes** de qualquer chamada à ponte RC.
  - Endpoint inválido/sem ponte → `"RC endpoint configuration is invalid"`.
  - Falha da ponte/RC → `"unable to create rclone remote"`.
  - Nenhum endpoint, credencial, **nome de parâmetro ou valor de parâmetro** pode aparecer em erro, log ou captura de evidência.
- **Pré-condições**:
  - Worktree `.specify/queue/worktrees/create-remote`, branch `feature/037-create-remote` sobre `dev @ faa009e` (ou head do ciclo).
  - Toolchain fixada em `rust-toolchain.toml` (rustc 1.100.0) e `cargo-nextest` instalado.
  - Node 22 com dependências de `apps/desktop` instaladas e Chromium do Playwright disponível.
  - `rclone v1.75.2` no `PATH` para a sonda real; uma porta TCP livre em `127.0.0.1` e diretório temporário em `/tmp`.
  - A sonda real usa **somente** um `--config` temporário em `/tmp` e a variável `RCLONE_CONFIG` desfeita. Nunca apontar para `~/.config/rclone/rclone.conf`, `RCLONE_CONFIG` do usuário ou qualquer configuração real.

## Passos

| # | Superfície | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|---|
| 1 | Rust/CLI | `cargo nextest run --workspace --locked` | Toda a workspace passa; os testes de domínio/infra da criação continuam verdes: `RemoteConfig` preserva nome, provedor e parâmetros, e `HttpRcClient::add_remote` envia `POST /config/create` com `name`, `type` e `parameters`; nenhuma regressão nos demais testes. | sim |
| 2 | IPC Tauri | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | A suíte Tauri passa, incluindo `create_remote_command.rs`: sucesso retorna unit e chama a ponte uma vez com o nome aparado, o provedor aparado e os parâmetros exatos (valores sem aparo; a ordenação de chaves do `BTreeMap` é irrelevante para o JSON); nome em branco → exatamente `"remote name is required"` sem tocar na ponte; provedor em branco → exatamente `"remote provider is required"` sem tocar na ponte; endpoint inválido/sem ponte → `"RC endpoint configuration is invalid"`; falha da ponte/RC → `"unable to create rclone remote"`; nenhuma mensagem contém endpoint, credencial, nome ou valor de parâmetro. | sim |
| 3 | Frontend (estático) | `npm --prefix apps/desktop run check` (ou `npm run check` dentro de `apps/desktop`) | `svelte-check` conclui com 0 erros e 0 avisos, incluindo o formulário de criação e o contrato de `createRemote()`. | sim |
| 4 | UI/Store (unitário) | `npm --prefix apps/desktop run test:unit` | Vitest passa integralmente. Os testes do store cobrem sucesso (draft repassado ao cliente e lista refletindo o novo remote após o refresh), falha (lista anterior preservada e mensagem exposta em `createError`) e nome/provedor em branco (retorno falso, sem chamada ao cliente). Os testes do componente cobrem os campos de nome, provedor e parâmetros do formulário. O wrapper `createRemote(draft)` permanece `invoke('create_remote', { name, provider, parameters })` e é coberto pelo `check` de tipos. | sim |
| 5 | UI (E2E) | `npm --prefix apps/desktop run test:e2e` (ou `npm run test:e2e` dentro de `apps/desktop`) | A suíte Playwright passa integralmente (painel de remotes incluído): com `?mock=1`, preencher e enviar o formulário cria o remote, limpa o formulário e mostra a nova linha na lista sem reload; em falha, a lista anterior permanece e a mensagem de erro é exibida; enviar com nome ou provedor vazio não dispara criação e mostra a validação local. Nenhum valor de parâmetro aparece na mensagem de erro. | sim |
| 6 | Rust/CLI + RC real | Sonda isolada: criar `rclone.conf` temporário, subir `rclone rcd` em `127.0.0.1:<porta>` com `--rc-no-auth`, chamar `POST /config/create` com `{"name":"probe","type":"local","parameters":{}}`, conferir `{}` e a presença de `probe` em `/config/listremotes`, remover com `POST /config/delete` e conferir a listagem vazia. Comandos detalhados abaixo. | `/config/create` responde exatamente `{}`; `/config/listremotes` contém `"probe"`; `/config/delete` responde HTTP 2xx; a listagem seguinte **não** contém o nome. Encerrar o `rcd` e remover o diretório temporário. Nenhum arquivo de configuração real é lido ou alterado. | sim |
| 7 | UI (inspeção manual) | Abrir o painel com `?mock=1`, abrir o formulário de criação, preencher nome, provedor e parâmetros, enviar e capturar a tela; repetir com nome vazio, provedor vazio e falha simulada. | Existe um formulário de criação acessível no painel; os campos têm rótulo; enviar com dados válidos mostra estado de criação e depois a nova linha; nome/provedor vazio exibe validação sem criar; falha simulada exibe mensagem fixa e preserva a lista; nenhum valor de parâmetro, endpoint ou credencial aparece na tela ou no console. | não |

### Sonda real isolada (passo 6)

Executar em um shell descartável, a partir da raiz do worktree. Substituir `<porta>` por uma porta livre em `127.0.0.1`; todos os caminhos ficam restritos a `/tmp`.

```sh
unset RCLONE_CONFIG
tmp="$(mktemp -d /tmp/rclone-create-probe.XXXXXX)"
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

# 3. Criar exatamente como a ponte fará: provedor local, sem parâmetros.
created="$(curl -fsS -X POST -H 'Content-Type: application/json' \
  -d '{"name":"probe","type":"local","parameters":{}}' \
  "http://127.0.0.1:$port/config/create")"
printf 'create: %s\n' "$created"
[ "$created" = "{}" ] || { echo "resposta inesperada de /config/create" >&2; exit 1; }

# 4. O remote criado deve aparecer na listagem.
listed="$(curl -fsS "http://127.0.0.1:$port/config/listremotes")"
printf 'listremotes: %s\n' "$listed"
case "$listed" in
  *'"probe"'*) ;;
  *) echo "remote probe ausente após /config/create" >&2; exit 1;;
esac

# 5. Remover o remote fictício, exatamente como a fatia de remoção fará.
deleted="$(curl -fsS -X POST -H 'Content-Type: application/json' \
  -d '{"name":"probe"}' \
  "http://127.0.0.1:$port/config/delete")"
printf 'delete: %s\n' "$deleted"

# 6. Depois: a listagem não pode mais conter o nome.
after="$(curl -fsS "http://127.0.0.1:$port/config/listremotes")"
printf 'after: %s\n' "$after"
case "$after" in
  *'"probe"'*) echo "remote probe ainda presente após /config/delete" >&2; exit 1;;
esac
```

A sonda não usa credenciais e o config temporário só contém o remote `local`. Se a execução precisar de um valor de parâmetro distintivo para provar o não vazamento, use um valor descartável e **não** o registre em log nem em captura; redija antes de anexar.

## Plano de captura

- Criar `/tmp/create-remote-captures/` e salvar a saída de cada comando com `2>&1 | tee`:
  - passo 1 → `passo-01-workspace.log`
  - passo 2 → `passo-02-tauri.log`
  - passo 3 → `passo-03-check.log`
  - passo 4 → `passo-04-unit.log`
  - passo 5 → `passo-05-e2e.log` (anexar também o diretório `test-results/` quando houver falha)
  - passo 6 → `passo-06-rc.log` (inclui `create`, as três respostas de `/config/listremotes`/`delete` e o `rcd.log` temporário)
  - passo 7 → `passo-07-ui.png` (captura do formulário, do estado de criação e da mensagem de erro)
- As capturas ficam fora do git. A coluna “Referência de captura” em `evidence.md` é preenchida pelo orquestrador após a execução, com o caminho real ou o identificador do job.
- Não registrar saída que contenha credencial, nome ou valor de parâmetro. A sonda não usa credenciais; qualquer payload de teste com valores distintivos deve ser redigido na captura e no log antes de ser referenciado.

## Critério de aceite

- Passos 1–5 verdes na mesma execução; nenhuma falha encoberta por filtro de teste ou rerun seletivo.
- Comando `create_remote` respeita argumentos, retorno, erros fixos, aparo de nome/provedor, encaminhamento intacto dos parâmetros e ausência de vazamento de parâmetro.
- Sonda real cria o remote fictício no config temporário, lista o nome e o remove; a listagem final fica vazia.
- Formulário de criação acessível no painel; validação local para nome/provedor vazio; erro de criação preserva a lista anterior.
- Nenhum arquivo de configuração real do usuário é lido ou alterado pela sonda.

## Rollback

- Reverter o merge/commit do ciclo (`git revert` do commit de merge) restaura o registro de comandos, a API, o store e o painel; não há migração de schema nem estado operacional persistido a desfazer.
- A criação é uma mutação externa no rclone: a sonda usa config temporário e o teste E2E usa `?mock=1`, portanto nenhum remote real é criado. Se algum passo for executado contra um config real, remover o remote `probe` e restaurar o backup do arquivo antes do teste (não recomendado e fora do escopo deste roteiro).
- O `trap` da sonda encerra o `rclone rcd` e apaga `/tmp/rclone-create-probe.*`, mesmo em falha.
