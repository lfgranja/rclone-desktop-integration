# Evidência do eixo `restricoes-e-premortem`

- **Pergunta decisória**: quais restrições locais/constitucionais e modos de falha podem derrubar as três mudanças (OAuth guiado; systemd ausente conduzido; perguntar persistência do daemon ao fechar)?
- **Responsável**: subagente de evidência (somente leitura), 2026-12-17
- **Selos**: [EV] verificado na fonte acessada · [NV] não verificado · [INF] inferência-síntese do agente

## Constituição
1. [EV] VII: `StateStore` persiste só `Preference`+conexão, `0o600`, sem banco local; apresentação não lê arquivo de preferências (`.specify/memory/constitution.md:48`) ⇒ 7ª chave exige emenda.
2. [EV] RC loopback por padrão; não-loopback sem auth recusado antes de conectar (`constitution.md:62`); segredos `0o600`, nunca em log/erro (`:63`).
3. [EV] Nenhum agente aprova a própria saída; gate nunca relaxado (`:75,82`) ⇒ mudanças pedem ACR/R4, não autoaprovação.

## ADRs e preferências
4. [EV] ADR 0006: dispensa do overlay em `localStorage` é preferência de apresentação; nova chave em `Preference` violaria VII (`docs/adr/0006-...:9-12,22`).
5. [EV] ADR 0008: só tema em `localStorage`; nova chave de aplicação exige fiação do `FileStateStore` em ciclo próprio; o app Tauri não usa o store (`docs/adr/0008-...:7,13-16`).
6. [EV] ADR 0007: desvios por tier com gatilho de revisão; dívida shadcn aberta (`docs/adr/0007-...:35`).
7. [EV] `Preference` = 6 campos (`libs/domain/src/model.rs:311-319`); store fixa `[&str; 6]` e rejeita chave estranha (`libs/infra/src/storage/file_state_store.rs:19-26,121-123`); porta `StateStore` só `load/save_preferences` (`libs/domain/src/ports.rs:289-302`); zero usos no app Tauri (ADR 0008).
8. [EV] `localStorage` hoje: tema (`apps/desktop/src/routes/+layout.svelte:13`; `lib/design/ThemeToggle.svelte:10,22`) e dispensa do setup (`lib/components/OverlaySetup.svelte:21,30,32`).

## Contratos de segurança
9. [EV] `HttpRcClient` valida exposição antes do socket e recusa não-loopback (`libs/infra/src/rc/http_client.rs:201,239-241`).
10. [EV] Credencial gerada só no Rust, `0600`, no-clobber, fora de payload/UI/erro (`apps/desktop/src-tauri/src/commands/setup.rs:129-132`; `specs/010-zero-terminal-setup/spec.md:65`).
11. [EV] Segredo do daemon em envfile `0600`; unit sem `--rc-pass` e sem env do processo filho (`libs/infra/src/rc/daemon.rs:11-12,184-188,259-260`; `spec.md:67`).
12. [EV] Broker só sob `XDG_RUNTIME_DIR`, diretório `0700`, mounts fail-closed (`apps/desktop/src-tauri/src/main.rs:176-198`; `libs/infra/src/overlays/broker.rs:626-629`) ⇒ prompt não pode virar canal do broker/plugin.

## Registro Tauri e modos
13. [EV] Três registrações: `generate_handler!` (`main.rs:110-116,219-252`), `AppManifest` (`apps/desktop/src-tauri/build.rs:5-36`), capabilities (`apps/desktop/src-tauri/capabilities/default.json:9-40`).
14. [EV] Pré-flight expõe só diagnóstico + 4 ações (`main.rs:94-116`); pronto inclui o wizard (`main.rs:219-252`); teste-guardião proíbe wizard no pré-flight (`commands/oauth.rs:171-196`).

## Testes, gate e STATE
15. [EV] `verify.sh` cobre workspace Rust, Nautilus fixado em 34, frontend e secrets (`verify.sh:5-34`); o crate Tauri fica fora do gate (AGENTS.md) ⇒ regressão em `src-tauri` passa verde local.
16. [EV] Wizard entregue e spec 010 fechada; login real segue `[NV]` (`.specify/memory/STATE.md:33,45,47`); unit systemd iniciada, nunca habilitada; download e WebKitGTK `[NV]` (`STATE.md:52,54`).
17. [NV] Sem `[EV]` de systemd real no STATE atual ⇒ supervisão em sessão real não provada; ciclo novo exige gatilho (`STATE.md:58-59`) [INF].

## Premortem
1. [EV] Preferência duplicada/não persistida: `localStorage` viola ADR 0008:13; em `Preference` exige 7ª chave (`constitution.md:48`; `file_state_store.rs:19`).
2. [EV] Órfão/daemon morto: hook só para o daemon desta sessão (`setup.rs:238-248`; `main.rs:107,216`); "lembrar" inverte FR-004 (`spec.md:22,67`); adoção por porta ignora credencial divergente (`spec.md:58`).
3. [EV] Vazamento: `auth_url`/token em UI, log ou DTO quebra a redação (`model.rs:350-359`; `constitution.md:63`).
4. [EV] Escopo inflado: fiação do `FileStateStore` + emenda de VII viram pré-requisitos (ADR 0008:16).
5. [EV] Regressão de teste: Tauri fora do gate; guardião de handler quebra com comando no modo errado (`oauth.rs:175-196`).
6. [EV] UX enganosa: systemd ausente deve falhar nomeado, sem spawn silencioso (`spec.md:57`); prometer persistência sem habilitar a unit engana (`daemon.rs:200-207`).
7. [NV] systemd real de desktop: mocks passam, unit real pode falhar (sem `[EV]` no STATE).

## Evidência contra cada ideia
- **OAuth guiado**: [EV] já entregue (`STATE.md:45`); o que falta é login real `[NV]`, dependente de conta/`client_id` do operador (`STATE.md:45,47`). *(Conflito a resolver com o cabeçalho da spec 010 e tasks.md.)*
- **systemd ausente conduzido**: [EV] a spec já fixa mensagem nomeada + caminho manual externo (`spec.md:57`); spawn alternativo derruba FR-004 (`spec.md:67`).
- **Perguntar persistência ao fechar**: [EV] FR-004 manda parar o daemon da sessão (`spec.md:67`); persistir exige emenda + decisão de chave (`constitution.md:48`; ADR 0008:16); a unit nunca é habilitada (`daemon.rs:200-207`).

## Pontos que precisam de decisão do orquestrador

- Persistência do daemon é preferência de aplicação (fiar `FileStateStore`, emenda VII) ou emenda de FR-004?
- systemd ausente: guia é só UI documental ou prevê fallback executável?
- OAuth guiado: escopo é o já entregue ou login real com credencial do operador?
- Onde o prompt de fechamento vive (pré-flight vs pronto) e qual comando Tauri novo?
