# ADR 0004 — Adoção do repositório como satélite MDMV

## Contexto

`https://github.com/lfgranja/rclone-desktop-integration` foi identificado como o satélite de integração desktop multiplataforma para rclone da MDMV Dark Factory: GUI Tauri v2 + Svelte 5, overlays de cache/upload, painel de estado, gestão de remotes, API RC autenticada em loopback e operação offline. O repositório hospedava uma árvore Python/GTK legada (`gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `pyproject.toml`, `uv.lock`) e um workflow de CI Python com GTK/Xvfb, com múltiplos checks previamente desabilitados; essa base está fora da stack normativa (ADR 0001) e carece de porta de domínio e governança Rust.

Em paralelo, o workspace SDD foi produzido neste checkout (`.specify/`, `specs/001-rclone-desktop-integration/`, `docs/adr/0001`–`0003`), com 22 FRs, 8 SCs, 39 tarefas e evidência documental (`[EV]` no pré-voo; 16 passos de execução `[NV]`). A constituição do satélite está em v1.3.0 como rascunho de 28/11/2026, com ratificação humana via PR pendente.

A adoção precisa preservar o histórico e o código legado sem apagá-los, manter o provedor de CI existente (GitHub) e tornar o gate autoritativo da MDMV executável no ciclo de PR, sem relaxar checks.

## Decisão

Adotar este repositório como **satélite MDMV** com os seguintes termos:

- **Base:** `dev`, HEAD `bc9995d` nesta data. A branch de trabalho de adoção é `feature/001-sdd-adoption`; `origin` permanece `https://github.com/lfgranja/rclone-desktop-integration.git`.
- **Legado preservado:** a árvore Python/GTK e seu CI anterior ficam intactos na branch `legacy/python-2026-11-28` (mesmo commit `bc9995d` nesta data). Nenhuma reescrita de histórico, force-push ou exclusão de branch.
- **CI:** manter o **GitHub Actions como provedor**; substituir o conteúdo do workflow legado em `.github/workflows/ci.yml` pelo gate MDMV — trigger em push e pull_request para `dev`/`main`; `actions/checkout@v4`; `actions/setup-python@v5` com Python 3.12; toolchain instalada a partir de `rust-toolchain.toml`; `cargo-nextest`; `actions/setup-node@v4` com Node 22 e cache npm; comando final `bash verify.sh`. Sem `continue-on-error`, checks desabilitados, auto-merge ou aprovação simulada.
- **Gate autoritativo:** `bash verify.sh` localmente e no CI. Ordem normativa: fmt → clippy pedantic → `cargo nextest run` → Vitest → Playwright → varredura de segredos; gates determinísticos da factory seguem externos, com `--root` apontando para este repositório. Nenhum gate é relaxado para obter verde.
- **Exceção egui:** limitada à **tarefa de sistema T018**, o painel de diagnóstico do desenvolvedor em `apps/status-bar/` (ADR 0003), atrás das mesmas portas. Egui não substitui a GUI principal Tauri v2 + Svelte 5 (ADR 0001), não configura remotes e não implementa overlays.
- **Escopo:** esta ADR cobre adoção de governança, CI e documentação; não implementa produto, não conclui T001–T039, não aprova R4/R7 e não autoriza merge remoto. Resultados de check remoto, ACR, PR e merge permanecem `[NV]` até observação ao vivo; a execução local do gate está registrada como `[EV]` em `evidence.md` A3.

## Consequências

**Positivas**

- Histórico e legado recuperáveis sem conflito com a nova linha de desenvolvimento; `dev` permanece a base canônica.
- Gate único e verificável (`bash verify.sh`) executado tanto localmente quanto no CI do provider já existente, sem migração de provider.
- Toolchain lida de `rust-toolchain.toml` evita deriva entre develop e CI; Python 3.12 e Node 22 ficam fixados no workflow.
- Documentação factual (`AGENTS.md`, `STATE.md`, roadmap) separa o que existe do que é norma planejada, evitando reivindicação de verde por inferência.

**Negativas / custos aceitos**

- A árvore legada coexiste no checkout até a remoção planejada pelas tarefas de implementação; isso aumenta o ruído de leitura no curto prazo.
- O workflow depende de `apps/desktop/package-lock.json` para o cache npm e de `npm ci`; o lockfile precisa existir no head do PR para o check ser verde.
- A constituição v1.3.0 ainda depende de ratificação humana, embora seja tratada como autoridade de trabalho desde já.
- A exceção egui mantém dois toolkits de UI no curto prazo, com risco de expansão indevida mitigado pelo escopo de T018 e pela ADR 0003.

**Neutras**

- Nenhuma mudança em persistência/identidade (ADR 0002) ou no contrato de status trocável (constituição VIII); nenhum resultado de produto é produzido por esta ADR.

## Alternativas rejeitadas

- **Migrar o CI para Forgejo:** o repositório vive no GitHub e a mudança de provider não foi autorizada; aumentaria custo sem beneficiar o gate.
- **Excluir a árvore Python/GTK do histórico:** destruiria trabalho prévio; a preservação em `legacy/python-2026-11-28` atende ao objetivo sem reescrita.
- **Manter o workflow Python/GTK/Xvfb com checks desabilitados:** contraria a constituição (portarias e gate determinístico) e a stack normativa (ADR 0001).
- **Promover egui a GUI principal ou estendê-lo a remotes/overlays:** fora da stack e do escopo da ADR 0003.

## Evidência

- `[EV]` `git remote -v` → `origin https://github.com/lfgranja/rclone-desktop-integration.git` (fetch/push); `git status -sb` → `feature/001-sdd-adoption...origin/dev`.
- `[EV]` `git rev-parse HEAD` → `bc9995d54fe34170425974e7c9378219000025f2`; `git branch -a` → `dev`, `legacy/python-2026-11-28`, `remote-only main`.
- `[EV]` Leitura de `.specify/memory/constitution.md` (v1.3.0, rascunho com ratificação pendente), `docs/adr/0001-stack-tecnologica.md`, `0002-persistencia-e-identidade.md`, `0003-status-bar-egui.md`, `specs/001-rclone-desktop-integration/{spec,plan,tasks}.md`.
- `[EV]` Presença no checkout de `verify.sh` (gate `bash verify.sh`) e `rust-toolchain.toml` (`channel = "1.100.0"`), `apps/desktop/package.json` (scaffold Svelte/Vitest).
- `[EV]` Arquivos de governança alterados nesta wave: `.github/workflows/ci.yml`, `AGENTS.md`, `.specify/memory/STATE.md`, `.specify/validations/rclone-desktop-integration/test-roadmap.md` e esta ADR.
- Local `verify.sh`: executado nesta wave com `PASS [EV]` — ver `.specify/validations/rclone-desktop-integration/evidence.md`, secção A3 (fmt, clippy pedantic, 7 testes `nextest`, quatro gates documentais, `svelte-check`, `vitest`, varredura de segredos). `[NV]` permanece para check remoto do GitHub Actions no head do PR, ACR, aprovação, merge em `dev`, proteções de branch e publicação: nenhum foi observado nesta wave; nenhum é afirmado como verde.

## Data/Status

**Data:** 2026-11-28 · **Status:** Aceita
