# Sources — eixo: formulário dinâmico de remoto

- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para gerar o formulário de remote a partir de `config/providers`?
- **Executado por**: subagente de pesquisa (evidência apenas; síntese no research.md), 2026-12-20.
- **Selos**: `[EV]` = doc/código/sonda citados; `[NV]` = não confirmado.

## Veredito resumido

- **go (escopo estreito, criar/formulário)**: `config/providers` é endpoint RC sem parâmetros que anuncia por backend um schema tipado (`Options` no formato de `options/info`), e o app já cria/edita via `config/create|update` [S1][S2][S7]. O `Option` block traz `Type`, `Default`/`DefaultStr`, `Examples`, `Required`, `Advanced`, `Sensitive`, `IsPassword`, `Hide`, `Exclusive`, `Provider` [S1][S2].
- **defer (editar/preencher valores existentes)**: o app não tem `config/get`; o rclone devolve senhas **obscuradas** (reversíveis) e `token` em claro [S7][S2][S3] → editar só é seguro com "em branco = manter".
- **defer (formulário OAuth completo)**: o wizard responde só 3 nomes de pergunta e aborta em outras (`UnsupportedStep`) [S7]; `setup-guidance` já decidiu DEFER para formulários dinâmicos por provedor [S8].
- **kill**: substituir o editor bruto por completo (é fallback de provedor desconhecido/fork e do token manual) [S7][S8]; pré-preencher campos secretos com valores armazenados [S2][S3].
- **`[NV]`**: shape de `config/providers` no fork pinado; piso de versão do binário que o expõe.

## 1. Shape de `config/providers`

Topo `{"providers": [...]}`. Cada provider: `Name`, `Description`, `Prefix`, `Options`, `CommandHelp`, `Aliases`, `Hide`, `MetadataInfo`, `Overview` [S1][S2]. Cada `Option` (tabela normativa da doc) [S1]: `Name`, `FieldName`, `Help`, `Groups`, `Provider`, `Default`, `Value`, `Examples[{Value,Help,Provider?}]`, `ShortOpt`, `Hide` (bitmask 0/1 CLI/2 configurador/3 ambos), `Required`, `IsPassword`, `NoPrefix`, `Advanced`, `Exclusive`, `Sensitive`, `DefaultStr` (arredonda), `ValueStr` (usável), `Type` (`string|bool|int|float64|Duration|SizeSuffix|Encoding|Bits|CommaSepList|SpaceSepList|stringArray|Tristate|Time|compostos`).

Escala real (sonda v1.76.1): **71 providers, 1007 options; 712 Advanced, 237 Sensitive, 37 IsPassword, 66 Required, 1 Exclusive**; `drive` = 52 options. `Sensitive` ≠ `IsPassword` (drive: client_id/client_secret/token/root_folder_id são Sensitive e não IsPassword; sftp: pass é IsPassword e não Sensitive) [S1][S2].

## 2. Tratamento atual de campos sensíveis `[EV]` (repo)

Formulário = nome + provider texto livre + textarea `chave=valor`; `config/providers` nunca é chamado; sem `config/get`; parâmetros repassados verbatim; erros sem eco de nome/valor; `RemoteConfig` Debug só imprime chaves. Wizard OAuth injeta `config_auth_no_browser=true`, responde 3 perguntas + `*oauth-islocal`=true, valida a URL loopback `127.0.0.1:53682`, cancela com `config/oauthstop`, apaga o remote meio-criado e recusa nome existente; pré-condições de 5 provedores hardcoded. Token nunca é lido de volta. Fallback manual manda colar `rclone authorize` no `token` em claro. Só o wizard normaliza provider (lowercase).

## 3. Requisitos para não vazar segredo nem quebrar OAuth

- Nunca pré-preencher `Sensitive`/`IsPassword` com valor armazenado (senha obscurada reversível, token claro) [S2][S3]; mascarar os dois flags; edição "em branco = manter" (update é merge por chave; `config/unset` remove); segredo nunca em help/erro/log/localStorage/URL/DOM.
- OAuth pelo wizard, nunca pelo create comum: `config/create` **grava a seção e responde `{}` mesmo faltando parâmetros** (sonda: sftp só com host criou `[half]` e retornou sucesso) e o app hoje trata 200 como sucesso [S2][S7][S9].
- Generalizar `wizard_answer` para qualquer `State`/`Option` (`continue`, `state`, `result`) [S1][S7]; `token` só como avançado/fallback mascarado; manter sessão singleton, porta 53682, `oauthstop`/cleanup e validação da URL.
- Chave enviada = `FieldName` se não vazio, senão `Name` [S1]; converter por `Type` com `Value`/`ValueStr` (nunca `DefaultStr`) [S2]; `Hide` 2/3 fora; `Advanced` colapsado; `Required` sem default bloqueia; `Exclusive` vira select; provider da lista normalizado.

## 4. Fallback quando `config/providers` falha

Manter o editor bruto **visível e rotulado** ("schema indisponível, use chave=valor"), nunca silencioso [S7][S8]; retry 1x + cache do último schema bom por sessão com badge "desatualizado" [INF]; validar o payload antes de usar [S7]; não cair para lista hardcoded [S2][S7]. Em pre-flight não há comandos de remotes [S7].

## 5. Opções

A substituir o editor · B dois modos (bruto padrão + assistido) · C formulário só no criar, editar continua bruto (blank=keep) · D wizard dirigido por perguntas (`config/create` nonInteractive + continue/state/result) · E stepper provider-first (A+D em fases).

## 6. Riscos `[EV]`

Vazamento por prefill; OAuth quebrado por pergunta não tratada; falso sucesso do create; drift de schema (master ≠ v1.76.1; fork `[NV]`); conversão de tipos; obscure/noObscure; confundir Sensitive/IsPassword; provider errado (aliases, Hide, casing); FieldName aninhado `[NV]`; UX com 1007 options (colapso obrigatório); i18n (Help em inglês); cache envenenado [INF]; porta 53682 ocupada; acessibilidade 44px/foco.

## 7. Fontes (acesso 2026-12-20)

- [S1] RC docs: https://rclone.org/rc/ (md: https://raw.githubusercontent.com/rclone/rclone/master/docs/content/rc.md)
- [S2] Sonda RC ao vivo rclone v1.76.1 local (`rclone rcd --rc-no-auth` + curl): `config/providers`, `options/info`, `config/create|get|update`
- [S3] Drive backend docs: https://rclone.org/drive/
- [S4] rclone docs (config/senhas obscuradas): https://rclone.org/docs/
- [S5] Remote setup: https://rclone.org/remote_setup/
- [S6] config create/update docs: https://rclone.org/commands/rclone_config_create/ · https://rclone.org/commands/rclone_config_update/
- [S7] Repo (read-only): `RemoteManager.svelte`, `remotes.svelte.ts`, `api/remotes.ts`, `commands/{remotes,oauth}.rs`, `rc/http_client.rs`, `domain/{model,ports}.rs`
- [S8] Assessments do repo: `.specify/assessments/{remote-form,intake; setup-guidance/decision; zero-terminal-setup-ui/sources/oauth-guiado; mount-options/sources/mount-options; feature-scan-20261220/research}.md`
- [S9] rclone `fs/config/rc.go` (master): https://raw.githubusercontent.com/rclone/rclone/master/fs/config/rc.go
