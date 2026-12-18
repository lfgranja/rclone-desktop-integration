# Evidência do eixo `oauth-guiado`

- **Pergunta decisória**: o que falta para criar um remote OAuth pela GUI sem terminal nem colar segredo, e o que já existe de suporte no RC API e no app?
- **Responsável**: subagente de evidência (somente leitura), 2026-12-17
- **Selos**: [EV] verificado na fonte acessada · [EV-mirror] republicação da mesma origem · [NV] não verificado · [INF] inferência-síntese do agente

## 1. Estado shipped da criação de remotes no app
1. [EV] `RemoteManager.svelte:25-27,160-203`: formulário = nome, provedor em **texto livre** e textarea `chave=valor`; sem lista/dropdown de provedores (`config/providers` não é chamado em nenhum arquivo do produto: grep vazio).
2. [EV] `RemoteManager.svelte:78-86,205-267`: cartão OAuth só para 5 tipos hardcoded (`drive, onedrive, dropbox, pcloud, box`), com pré-condição textual por provedor, botões start/cancel/open e fallback manual `rclone authorize` apenas como texto.
3. [EV] `remotes.ts:12-16,35-49`: `RemoteDraft {name, provider, parameters}`; `createRemote/updateRemote` sem `opt`, estado ou OAuth.
4. [EV] `commands/remotes.rs:196,250,304` (create/update/remove) e `commands/oauth.rs:59,86,103,130` (wizard start/status/cancel, open URL), registrados só no modo pronto (`main.rs:248-251`; guarda em `oauth.rs:175-196`; capabilities `default.json:37-40`).
5. [EV] Wizard entregue em `dev`/`main` via PR #623 (git log `38dc83a`, 2026-12-15) e no CHANGELOG do `v0.0.11-alpha` (`CHANGELOG.md:9`); T009–T011 `[x]` (`tasks.md:20-22`), **T008 segue `[ ]`** (`tasks.md:16`) apesar do merge do PR #621 no git log. Cabeçalho da spec (`spec.md:5`, "Status: Draft") está stale.
6. [EV] `intake.md` (captura do operador) diz "wizard OAuth, ainda não entregue" — contradiz o repositório atual (PR #623 + CHANGELOG + `STATE.md:42,45`); captura desatualizada, não retomada.

## 2. O que a spec 010 fixa
7. [EV] `spec.md:70` FR-007 (tranche 2): wizard assíncrono RC com `opt`, browser, polling, cancelamento, sem timeout curto, sem colar segredo como caminho primário; provedores de credencial = formulário com pré-condições nomeadas.
8. [EV] `spec.md:85` SC-005 exige abandono e porta ocupada tratados; `spec.md:49` (cenário 2) pede erro nomeado sem eco de segredo e cancelamento limpando estado; `spec.md:71` FR-008 nomeia porta 53682 ocupada/bloqueada com código fechado + fallback.
9. [EV] `converge.md:14` tranche 1 exclui FR-007/SC-005; `converge.md:40-45` registra tranche 2 implementada (PASS-mock/fake+spike; login real `[NV]`); `analyze.md:15,18` traça FR-007→T009/T010.
10. [EV] `.specify/validations/zero-terminal-setup/validate.md:15,27`: SC-005 = PASS-mock/fake + spike até a borda do browser; login real com provedor `[NV]`.

## 3. Assess anterior `zero-terminal-setup-ui` (resumo das fontes, sem re-pesquisa)
11. [EV] `oauth-guiado.md:18`: RC já expõe as peças do wizard (`config/create` com `opt`, `config/providers`, `continue/state/result`); orquestração E2E no produto era `[NV]`.
12. [EV] `:19`: OAuth local sobe webserver em `127.0.0.1:53682`; redirect devolve o código ao daemon, sem colar nada.
13. [EV-mirror]+[INF] `:20`: o passo `continue` até `*oauth-do` **bloqueia** até o browser voltar; não há endpoint RC dedicado "iniciar OAuth" (só `oauthstatus`/`oauthstop`).
14. [EV] `:21`: o daemon abre o browser sozinho ou entrega `authUrl` (suprimível com `config_auth_no_browser`); `:22`: rotas de token pré-obtido exigem `rclone authorize` em algum lugar (terminal alheio).
15. [EV] `:23`: o cliente RC shipped (5s, `config/create` síncrono sem `opt`) não dirigia o wizard; `:26`: opener ausente do Tauri; `:27`: sessão OAuth singleton; `:41-46`: evidência contra (timeout, sem endpoint de start, firewall 53682, browser, cancelamento); `:50-55`: gaps (E2E real, versão mínima do binário, formato de token, ambiente do rcd, device-code).

## 4. Suporte real do RC API (docs oficiais)
16. [EV] `https://rclone.org/rc/` §`config/create`: `opt` aceita `nonInteractive`, `continue`, `state`, `result`, `all`, `obscure/noObscure/noOutput`.
17. [EV] `https://rclone.org/rc/` §`config/update`: o mesmo dicionário `opt`.
18. [EV] `https://rclone.org/rc/` §`config/providers`: por backend `Name`, `Options`, `CommandHelp`, `Aliases`, `Hide`, `Overview` (permite formulário dinâmico).
19. [EV] `https://rclone.org/rc/` §`config/oauthstatus`: `status` `running|stopped` + `authUrl`, exemplo `http://127.0.0.1:53682/auth?state=...`; §`config/oauthstop`: para o servidor OAuth e "can be used to recover from an interrupted OAuth flow"; erro se nada em curso.
20. [EV] `https://rclone.org/commands/rclone_config_create/`: `config_is_local=false` para remote authorization; `--non-interactive` devolve a pergunta em JSON; senhas auto-ofuscadas.
21. [EV] `https://rclone.org/drive/`: webserver local em `127.0.0.1:53682`, pode exigir liberar firewall ou modo manual; fluxo "Waiting for code... Got code".
22. [EV-mirror] `https://raw.githubusercontent.com/rclone/rclone/master/lib/oauthutil/oauthutil.go`: `bindPort = "53682"`, `bindAddress = "127.0.0.1:53682"`, `Init()` faz `net.Listen` e erro vira `failed to start auth webserver` — **sem porta alternativa**.

## 5. O que "não falhar e sair" significa aqui (estados a desenhar)
23. [EV] Códigos existentes: `already_running`, `not_running`, `unsupported_step`, `auth_url_unavailable`, `transport`, `name_exists` (`error.rs:155-175`; `oauth.rs:30-39`); cancelamento chama `oauthstop` e apaga o remote parcial (`http_client.rs:1632-1658`); o spike confirma que `oauthstop` libera 53682 (`wizard-spike-log.md:12`).
24. [INF] Porta 53682 ocupada = `net.Listen` falha no daemon → `continue` erra → cai no código genérico `transport`; não há código próprio nem teste (grep não achou cenário de bind ocupado), apesar de FR-008 pedir código fechado.
25. [INF] Timeout de 600s (`http_client.rs:33`) grava `Transport` na thread sem chamar `oauthstop` (`:1446-1455`): a sessão OAuth do daemon pode seguir ocupada e o remote parcial pode sobrar (cleanup só existe no cancel).
26. [EV] Falha do `xdg-open` vira `open_failed`, mas a `authUrl` não é exibida como texto copiável — só o botão (`RemoteManager.svelte:231-240`; `remotes.svelte.ts:590-598`).
27. [NV] Fechar a janela/app com fluxo ativo: sem evidência de `oauthstop` no shutdown.
28. [EV] A UI mostra o código cru numa linha + fallback estático (`RemoteManager.svelte:255-265`), sem orientação por código (o que fazer em `transport`, `open_failed`, `unsupported_step`).

## 6. Evidência contra
29. [EV] Início do OAuth é efeito colateral de um `continue` bloqueante, não um POST único (`oauth-guiado.md:20,42`; `wizard-spike-log.md:11`).
30. [EV] Sessão singleton e serializada (`http_client.rs:72-75`; teste `http_oauth_wizard.rs:296`); dois fluxos simultâneos não são suportados.
31. [EV] Plumbing é thread destacada sobre transporte síncrono (`http_client.rs:72-90,1446-1455`), timeout dedicado de 600s vs `IO_TIMEOUT` de 5s (`:28-33`) — concorrência/timeout são superfície de bug.
32. [EV] Formato exato do `result` é sensível (mapa JSON nas perguntas, string crua `"true"` no `*oauth-islocal`; `wizard-spike-log.md:11`) e o spike foi contra rclone 1.75.2 stock (`:3`) enquanto o binário pinado é o fork `1.76.0-beta...` (`libs/infra/src/rc/provision.rs:19`) → versão-alvo `[NV]`.
33. [EV] `client_secret` digitado atravessa IPC e corpo RC como parâmetro (`remotes.ts:12-16`; textarea em `RemoteManager.svelte:190-202`); a doc RC declara que acesso à API equivale a shell; token fica no daemon/rclone.conf (`oauth-guiado.md:24`).
34. [EV] Testes existentes: fake local 6 testes (`http_oauth_wizard.rs:229-354`), e2e mock 14 (`remotes.spec.ts`), store 31; porta ocupada, timeout e fechamento do app não têm teste; login real segue `[NV]` (`validate.md:15`).
35. [EV] Browser via `xdg-open` argv fixo (`commands/oauth.rs:157-165`), sem plugin opener do Tauri (`oauth-guiado.md:26`) — dependência Linux/ambiente gráfico.
36. [EV] Sem `config/providers` no app, não há formulário por provedor nem pré-condições para provedores de credencial (iCloud/Proton/MEGA ausentes da UI) — FR-007 só parcialmente coberto.

## Pontos que precisam de decisão do orquestrador

1. Escopo: retomar FR-007 inteiro (formulários por provedor + wizard) ou apenas estados de erro/abandono/porta ocupada do wizard já shipped.
2. Porta 53682 ocupada: código fechado próprio com orientação, tentativa em porta alternativa, ou fallback manual nomeado.
3. Política de timeout/abandono: o que fazer com remote parcial e sessão OAuth do daemon após 600s, cancelamento e fechamento do app.
4. Exibir `authUrl` copiável quando `xdg-open` falhar.
5. Lista de provedores OAuth dinâmica via `config/providers` ou manter os 5 hardcoded; incluir pré-condições de provedores de credencial.
6. Entra no escopo o login real com provedor (conta/cliente do operador) ou segue `[NV]`.
7. Re-spike contra o binário pinado (fork 1.76) antes de tratar o wizard como verificado na versão-alvo.
