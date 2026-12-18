# Implementation Plan: Condução guiada do setup e persistência opcional do daemon

**Branch**: `feature/011-setup-guidance` | **Date**: 2026-12-17 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/011-setup-guidance/spec.md` + R1 `.specify/assessments/setup-guidance-and-daemon-lifecycle/decision.md`

## Summary

Fechar os três becos de saída do setup shipped sem ampliar a superfície constitucional: (1) quando `systemd --user` não existe, o painel passa a refletir isso antes de ofertar a ação, o comando manual fica copiável e "Parar daemon" nunca mente sucesso; (2) o wizard OAuth existente ganha orientação por código fechado, URL de autorização copiável, código próprio para porta 53682 ocupada e cleanup no timeout/fechamento; (3) ao fechar com daemon iniciado nesta sessão, o app pergunta se ele deve ficar até o logout, com default parar, sem habilitar login e sem persistir a escolha.

## Technical Context

**Language/Version**: Rust 1.100.0 (pinned em `rust-toolchain.toml`), Svelte 5 (runes) + TypeScript strict, Tauri 2.13.0

**Primary Dependencies**: `tauri = "=2.13.0"`, `tauri-build = "=2.8.0"`, Svelte 5, Vite, `@tailwindcss/vite`, `lucide-svelte`; crates internas `rclone-domain` e `rclone-infra`

**Storage**: nenhuma persistência nova; `Preference` continua com exatamente 6 chaves e `localStorage` continua restrito a tema + dispensa do setup (ADR 0008); `rclone.conf`/RC continua sendo a autoridade

**Testing**: `cargo nextest` no workspace; `cargo test` no crate Tauri (fora do `verify.sh`); vitest (store/api); Playwright e2e em `?mock=1`

**Target Platform**: Linux desktop (famílias Fedora/RHEL e Debian/Ubuntu)

**Project Type**: desktop-app (Tauri + SvelteKit static SPA + Rust hexagonal)

**Performance Goals**: cleanup de fechamento com teto de tempo (nunca bloquear o fechamento indefinidamente); poll de status de 2s inalterado

**Constraints**: RC só loopback autenticado; segredo `0600` nunca em argv/env de filho/UI/payload/log; unit systemd nunca `enable`; nenhum spawn alternativo; porta OAuth fixa 53682 (sem alternativa); guardião de paridade de handlers mantido

**Scale/Scope**: 1 daemon por sessão de usuário; 1 fluxo OAuth singleton; 3 user stories, 10 FRs

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Trabalho determinístico primeiro**: PASS — tudo verificado por fakes/mocks determinísticos (setup fake, RC fake, e2e mock), sem depender de systemd real.
- **II. Invariantes testadas por property-based testing**: PASS — invariantes novos (pergunta só com posse `started-this-session`; cleanup idempotente; stop nunca `ok` sem systemd) entram com testes de propriedade/unitários determinísticos.
- **III. Linting no nível mais estrito não conflitante**: PASS — `cargo fmt --check`, `clippy::pedantic -D warnings`, `svelte-check`.
- **IV. Roteamento de modelo por custo/benefício**: N/A — sem chamada de modelo no app.
- **V. Governança do fluxo SDD com portarias obrigatórias**: PASS — R1 existe (`decision.md`), R4/R7 previstos ao fim do ciclo.
- **VI. Acoplamento por adaptador/interface**: PASS — mudanças ficam atrás das portas/comandos existentes; nenhuma dependência externa nova.
- **VII. Estado operacional pertence ao rclone**: PASS — sem 7ª chave de preferência, sem duplicar credencial/estado do rclone no app.
- **VIII. Contrato de status trocável por configuração**: N/A — o contrato de status não é tocado.

Re-check após Phase 1: sem violações; nada a justificar em Complexity Tracking.

## Project Structure

### Documentation (this feature)

```text
specs/011-setup-guidance/
├── plan.md              # este arquivo
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/           # Phase 1
│   ├── setup-diagnostics.md
│   ├── oauth-errors.md
│   └── close-decision.md
└── tasks.md             # Phase 2 (/speckit.tasks)
```

### Source Code (repository root)

```text
libs/domain/src/
├── error.rs                  # códigos fechados (DaemonError/Setup/RemoteError) e mensagens fixas
└── model.rs                  # DTOs de domínio compartilhados

libs/infra/src/rc/
├── daemon.rs                 # sonda systemd, start/stop/status, unit + envfile
└── http_client.rs            # sessão OAuth singleton, oauthstop, cleanup do remote parcial

apps/desktop/src-tauri/src/
├── main.rs                   # WindowEvent/CloseRequested, registro de comandos por modo
├── state.rs                  # flags de sessão e geração
├── build.rs                  # AppManifest (lista de comandos)
├── capabilities/default.json # allow-* por comando
└── commands/
    ├── setup.rs              # diagnóstico, ações, decisão de fechamento
    ├── oauth.rs              # wizard (start/status/cancel/open)
    └── remotes.rs            # create/update/remove (limpeza do parcial)

apps/desktop/src/
├── lib/api/{setup,remotes}.ts # validação de payloads e vocabulário fechado
├── lib/stores/{setup,remotes}.svelte.ts
└── lib/components/{FirstRunSetup,RemoteManager}.svelte

apps/desktop/tests/e2e/         # fluxos mock
```

**Structure Decision**: monorepo real do ALVO (libs/domain ← libs/infra ← apps/desktop/src-tauri ← apps/desktop/src); nenhuma estrutura nova, apenas extensão dos arquivos existentes.

## Complexity Tracking

> Sem violações constitucionais; nada a justificar.
