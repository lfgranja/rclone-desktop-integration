# Roteiro de testes — remote-removal

- **Slug**: `remote-removal`
- **Data**: 2026-12-04
- **Alvo**: FR-010 (fatia de remoção, T030 / issue #126) — remover um remote configurado pela interface, via `/config/delete`.
- **Superfície**: Rust/CLI (`RemoteService::remove` → `/config/delete`), IPC Tauri (`remove_remote`), UI (`removeRemote()`, store `remove(name)` e botão de remoção por remote com confirmação).
- **Contrato fixo**:
  - Comando Tauri `remove_remote`, argumentos `{ name: string }`, retorno `null`/unit.
  - Nome vazio ou só espaços → `"remote name is required"`, rejeitado **antes** de qualquer chamada à ponte RC.
  - Endpoint inválido/sem ponte → `"RC endpoint configuration is invalid"`.
  - Falha da ponte/RC → `"unable to remove rclone remote"`.
  - Nenhum endpoint, credencial ou valor de parâmetro pode aparecer em erro.
  - O nome recebido é aparado e o valor aparado é o enviado à ponte.
- **Pré-condições**:
  - Worktree `.specify/queue/worktrees/remote-removal`, branch `feature/036-remote-removal` sobre `dev @ 9aec551` (ou head do ciclo).
  - `rclone v1.75.2` no `PATH` para a sonda real; `cargo-nextest`, toolchain fixada em `rust-toolchain.toml`.
  - Node 22 com dependências de `apps/desktop` instaladas e Chromium do Playwright disponível.
  - Uma porta TCP livre em `127.0.0.1` para a sonda; diretório temporário em `/tmp`.
  - A sonda real usa **somente** um `--config` temporário. Nunca apontar para `~/.config/rclone/rclone.conf`, `RCLONE_CONFIG` do usuário ou qualquer configuração real.

## Passos

| # | Superfície | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|---|
| 1 | Rust/CLI | `cargo nextest run --workspace --locked` | Toda a workspace passa; os testes de domínio/infra da remoção continuam verdes: `RemoteService::remove` delega o nome recebido e `HttpRcClient::remove_remote` envia `POST /config/delete`; nenhuma regressão nos demais testes. | sim |
| 2 | IPC Tauri | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | A suíte Tauri passa, incluindo os testes de `remove_remote`: sucesso retorna unit e chama a ponte uma vez com o nome aparado; nome vazio/só espaços retorna exatamente `"remote name is required"` sem tocar na ponte; endpoint inválido/sem ponte retorna `"RC endpoint configuration is invalid"`; falha da ponte/RC retorna `"unable to remove rclone remote"`; nenhuma mensagem contém endpoint, credencial ou o nome do remote. | sim |
| 3 | Frontend (estático) | `npm --prefix apps/desktop run check` | `svelte-check` conclui com 0 erros e 0 avisos. | sim |
| 4 | UI/Store (unitário) | `npm --prefix apps/desktop run test:unit` | Vitest passa integralmente. Os testes do store cobrem sucesso (entrada removida da lista), falha (lista preservada e mensagem exposta) e não reentrância durante uma remoção; os do componente cobrem um controle de remoção rotulado por remote. O wrapper `removeRemote(name)` permanece `invoke('remove_remote', { name })` e é coberto pelo `check` de tipos. | sim |
| 5 | UI (E2E) | `npm --prefix apps/desktop run test:e2e` | A suíte Playwright passa integralmente (painel de remotes incluído): confirmar a remoção remove a linha e a mantém fora da lista; em falha, a linha permanece e a mensagem de erro é exibida. O cancelamento é verificado no passo manual 7. | sim |
| 6 | Rust/CLI + RC real | Sonda isolada: criar `rclone.conf` temporário, subir `rclone rcd` em `127.0.0.1:<porta>` com `--rc-no-auth`, criar um remote fictício `local`, chamar `POST /config/delete` e conferir `/config/listremotes`. Comandos detalhados abaixo. | O `config create` grava o remote no arquivo temporário; `/config/listremotes` o lista antes; `POST /config/delete` responde HTTP 2xx; a listagem seguinte **não** contém o nome. Encerrar o `rcd` e remover o diretório temporário. Nenhum arquivo de configuração real é lido ou alterado. | sim |
| 7 | UI (inspeção manual) | Abrir o painel com `?mock=1`, acionar o botão de remoção de um remote e inspecionar a confirmação; cancelar e repetir confirmando; capturar a tela. | Existe um botão de remoção por remote; o clique abre confirmação com o nome do remote; cancelar mantém a linha e não chama remoção; confirmar remove a linha e a lista reflete o resultado sem reload; nenhuma credencial ou endpoint aparece na tela. | não |

### Sonda real isolada (passo 6)

Executar em um shell descartável. Substituir `<porta>` por uma porta livre em `127.0.0.1`; os caminhos ficam restritos a `/tmp`.

```sh
unset RCLONE_CONFIG
tmp="$(mktemp -d /tmp/rclone-remove-probe.XXXXXX)"
conf="$tmp/rclone.conf"
port="<porta>"
name="probe-remote"

# Guarda de isolamento: o arquivo usado deve estar em /tmp.
case "$conf" in /tmp/*) ;; *) echo "config fora de /tmp" >&2; exit 1;; esac

# 1. Remote fictício no config temporário.
rclone --config "$conf" config create "$name" local

# 2. Daemon RC isolado, sem autenticação, apenas em loopback.
rclone rcd --rc-addr "127.0.0.1:$port" --rc-no-auth --config "$conf" \
  >"$tmp/rcd.log" 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null; rm -rf "$tmp"' EXIT

# 3. Esperar a API RC responder.
for _ in $(seq 1 50); do
  curl -fsS "http://127.0.0.1:$port/config/listremotes" >/dev/null && break
  sleep 0.1
done

# 4. Antes: o remote deve existir.
curl -fsS "http://127.0.0.1:$port/config/listremotes"

# 5. Remover via RC, exatamente como a ponte fará.
curl -fsS -X POST -H 'Content-Type: application/json' \
  -d "{\"name\":\"$name\"}" \
  "http://127.0.0.1:$port/config/delete"

# 6. Depois: o nome não pode mais aparecer.
after="$(curl -fsS "http://127.0.0.1:$port/config/listremotes")"
printf '%s\n' "$after"
case "$after" in
  *"$name"*) echo "remote ainda presente após /config/delete" >&2; exit 1;;
esac
```

## Plano de captura

- Criar `/tmp/remote-removal-captures/` e salvar a saída de cada comando com `2>&1 | tee`:
  - passo 1 → `passo-01-workspace.log`
  - passo 2 → `passo-02-tauri.log`
  - passo 3 → `passo-03-check.log`
  - passo 4 → `passo-04-unit.log`
  - passo 5 → `passo-05-e2e.log` (anexar também o diretório `test-results/` quando houver falha)
  - passo 6 → `passo-06-rc.log` (inclui as três respostas de `/config/listremotes` e o `rcd.log` temporário)
  - passo 7 → `passo-07-ui.png` (captura da confirmação e da lista após remover)
- As capturas ficam fora do git. A coluna “Referência de captura” em `evidence.md` é preenchida pelo orquestrador após a execução, com o caminho real ou o identificador do job.
- Não registrar saída que contenha credenciais; a sonda não usa credenciais e o config temporário só contém um remote `local`.

## Critério de aceite

- Passos 1–5 verdes na mesma execução; nenhuma falha encoberta por filtro ou rerun seletivo.
- Comando `remove_remote` respeita nome, retorno, erros fixos, aparo e ausência de vazamento.
- Sonda real remove o remote fictício do config temporário e a listagem posterior não o contém.
- Botão por remote exige confirmação; cancelar preserva a lista.
- Nenhum arquivo de configuração real do usuário é lido ou alterado pela sonda.

## Rollback

- Reverter o merge/commit do ciclo (`git revert` do commit de merge) restaura o registro anterior de comandos, a API, o store e o painel; não há migração de schema nem estado operacional persistido a desfazer.
- A remoção é uma mutação externa no rclone: a sonda usa config temporário e o teste manual usa `?mock=1`, portanto nenhum remote real é apagado. Se algum passo for executado contra um config real, restaurar o backup do arquivo antes do teste (não recomendado e fora do escopo deste roteiro).
- O `trap` da sonda encerra o `rclone rcd` e apaga `/tmp/rclone-remove-probe.*`, mesmo em falha.
