# Implementation Plan: Setup zero-terminal pela GUI (Option A)

**Feature**: `specs/010-zero-terminal-setup` · **Branch**: `feature/196-zero-terminal-setup` (base `origin/dev` 753a3d3)
**Input**: `spec.md` (FR-001…FR-008), `clarify.md` (Q1–Q3), assess `zero-terminal-setup-ui` (`Verdict: go` condicional, Option A)

## Summary

A janela de diagnóstico deixa de ser só leitura: ela conserta o núcleo do primeiro uso pela GUI — obtém o binário rclone pinado/per-user quando ausente, gera a credencial RC em arquivo `0600` sem sobrescrever existente (segredo nunca sai do Rust), sobe o daemon autenticado sob supervisão própria no modelo que passar no spike-gate, e entra no painel principal quando endpoint+credencial ficam prontos. Raiz de credencial efetiva = env não-vazia ou padrão por usuário (mesma resolução nos dois modos). Wizard OAuth assíncrono é a tranche 2 sob esta mesma spec (T009+).

## Technical Context (re-lido no head)

- **Domínio puro**: portas RPITIT em `libs/domain/src/ports.rs`, erros `thiserror` secret-free em `error.rs`. Novas dependências externas ⇒ portas no domínio + adapters na infra (regra do AGENTS).
- **Pré-flight atual**: handler com exatamente `setup_diagnostics`; classificação por códigos (`libs/infra/src/rc/preflight.rs`), sondas em `commands/setup.rs` do bridge; `ready` = endpoint ok ∧ credencial ok.
- **Escritor seguro existente**: `SecureFileCreator` (temp `create_new` 0600 + rename incondicional — **não** serve para no-clobber; a escrita nova usa hard-link do temp para o destino, que falha se destino existe).
- **Spike já executado na sessão do assess** (host Fedora 44, rclone 1.75.2): `systemd-run --user` com `EnvironmentFile` 0600 (`RCLONE_RC_*`) sobe `rcd` com auth (401 sem, 200 com), para limpo e libera a porta; `/vfs/file-status` = 404 no binário stock (status degrada como hoje com binário de distro, sem regressão). T001 formaliza isso como roteiro repetível.
- **Provisão**: upstream publica zips por versão + `SHA256SUMS` oficial (v1.76.1 conferida: `rclone-v1.76.1-linux-amd64.zip` sha256 `76e009a1…`, ~31,7 MB). Pin = versão+SHA commitados no adapter; nunca canal latest.

## Constitution Check

- VII preservada: nenhum `rclone.conf` é lido na presentation; autofill usa nomes via RC e códigos de presença já sancionados; estado operacional continua só no rclone/RC.
- Segredo: geração só no Rust, arquivo `0600`, diretório `0700` quando criado, no-clobber, erros fixos sem caminho/valor; daemon sobe com segredo em arquivo de ambiente `0600` referenciado pela unidade (nunca argv, nunca env de processo do filho como desenho-alvo).
- Fail-closed pré-auth redesenhado com auditoria: handler pré-flight passa a ter exatamente 5 comandos (diagnóstico + 4 ações de setup); status/remotes/overlay/transfers continuam inexistentes nesse modo. Diff de handler/capabilities é artefato de revisão obrigatório (condição do go).

## Design

### 1. Spike-gate de ownership (T001, antes de codar o adapter)

Roteiro executável em `validations/zero-terminal-setup/spike-log.md`: unidade transitória via `systemd-run --user` com envfile, provando (a) sobe autenticado, (b) para limpo e libera a porta, (c) coexistência: daemon manual já rodando → unidade falha nomeada e o diagnóstico adota o manual, (d) segunda tentativa com unit presente é idempotente/recusada com erro nomeado. Critério de passagem no clarify Q2. Se `systemd --user` não passar em nenhum subcritério, o fallback desenhado é filho supervisionado **só** com segredo fora de env/argv (arquivo htpasswd ou equivalente provado) — sem prova equivalente, volta a shape.

### 2. Portas de domínio + adapters infra

- `ports.rs`: `BinaryProvisioner` (`ensure_binary(dest_dir) -> Result<PathBuf, ProvisionError>`) e `DaemonSupervisor` (`start(spec)`, `stop()`, `status()`) com erros fechados secret-free. Assinaturas espelham o estilo RPITIT existente (`impl Future + Send`), implementação bloqueante por dentro como o `HttpRcClient` atual.
- `libs/infra/src/rc/provision.rs`: download blocking pinado (reqwest blocking/rustls) → verificação SHA-256 (sha2) contra a constante commitada → extração da entrada do binário (zip) → escrita atômica per-user `0755`. Qualquer divergência = erro fechado + limpeza de resíduo.
- `libs/infra/src/rc/daemon.rs`: geração pura da unidade (`~/.config/systemd/user/rclone-desktop-integration-rcd.service`) e do envfile `0600` + spawns `systemctl --user` de argv fixo (daemon-reload/enable --now/stop/is-active) via `std::process::Command` no adapter (primeiro spawn de produto fora de teste — escopo travado a estes argv constantes).
- `libs/infra/src/rc/preflight.rs`: `write_credential_no_clobber(root) -> CredentialCheck` (diretório `0700` se ausente; temp `create_new` `0600`; hard-link para o destino falhando se existir; classificação final pela mesma função shipped) + `effective_credential_root()` compartilhado por startup e diagnóstico.

### 3. Bridge Tauri (comandos + startup)

- `commands/setup.rs`: `setup_generate_credential`, `setup_provision_binary`, `setup_start_daemon`, `setup_stop_daemon` — retornam DTO de códigos (`{ok, code}` validados no frontend), erros como strings fixas secret-free (padrão dos comandos atuais).
- Registro triplo dos 4 comandos nos três lugares (handler pré-flight = diagnostics + 4; handler pronto = atuais + diagnostics + 4; `build.rs`; `capabilities/default.json` com `allow-setup-*`).
- `main.rs`: raiz efetiva (env não-vazia ou padrão por usuário) alimenta diagnóstico **e** material; contrato efetivo = env `RCLONE_RC_CONTRACT` quando válida, senão `Upstream` quando o binário provisionado per-user existe, senão o default atual. Comportamento com env presente permanece byte-a-byte o shipped.

### 4. Frontend

- `lib/api/setup.ts`: clientes das 4 ações com validação estrita dos DTOs de código; store ganha execução single-flight por ação + refresh do diagnóstico ao concluir.
- `FirstRunSetup.svelte`: por item faltante, botão de ação correspondente (Obter rclone / Gerar credencial / Subir daemon / Parar daemon quando supervisionado), estados ocupado/erro nomeado, e a nota de env existente adaptada à raiz efetiva (env continua override, apenas não é mais obrigatória). Nenhuma senha digitada ou exibida em nenhum fluxo da tranche 1.
- Mock: ações do mock mutam o payload determinístico (`?mock=1&setup=1` começa não-pronto; gerar/obter/subir reconciliam os checks) para o e2e do fluxo completo sem rede/daemon.

### 5. Wizard OAuth (tranche 2, T009+)

Plumbing assíncrono no cliente RC (opt `nonInteractive`+`continue`, timeout dedicado à chamada bloqueante, polling `oauthstatus`, cancelamento via `oauthstop`), permissão opener mínima escopada a loopback `53682`, e checkout por provedor na RemoteManager existente. Desenho detalhado entra no ciclo da tranche 2 com o spike do cliente atual como baseline (timeout 5 s síncrono não dirige o wizard).

## Risks

- **Ownership é o risco dominante** (premortem F3/F6): mitigado pelo spike-gate com critérios executáveis e pela separação auditável de handlers; sem prova, não shipa spawn.
- **Supply-chain do download**: pin + SHA-256 commitado + verificação antes de instalar; resíduo removido em falha; canal latest rejeitado por desenho.
- **Skew de contrato**: binário stock não implementa `/vfs/file-status` (status degrada como hoje — sem regressão); seleção derivada da versão pinada é provada contra daemon real em teste ignorado/platform.
- **Circuito de gates**: novas deps (reqwest/sha2/zip no infra) entram no `cargo deny`/`audit` do verify — qualquer achado bloqueia o merge até troca de versão/justificativa registrada.

## Validation (roteiro antes do PR — Anexo B)

Roteiro completo em `.specify/validations/zero-terminal-setup/test-roadmap.md`; aqui, os checks determinísticos que ele executa sobre o head exato: suítes Rust (workspace + crate Tauri), svelte-check, vitest, e2e mock do fluxo completo, spike systemd executado no host, greps SC-003 (sem argv/env com segredo nos caminhos novos) e `bash verify.sh` + checks do crate Tauri.
