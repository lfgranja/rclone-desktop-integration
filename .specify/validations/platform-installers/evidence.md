# Evidência — instaladores por plataforma (spec 007, ciclo 164)

Executor: sessão agente, host Fedora 44 + Docker, 2026-12-13T22:40–23:14Z, sobre a base `3ae97d5` (dev pós-#527). Mudança: `tauri.conf.json` targets `["deb","rpm"]`, default do `dolphin_build.sh` fedora:45→fedora:44, gate do `release.yml` por formato (`needed_deb`/`needed_rpm`, uploads separados, pacote `rpm` nos prerequisites, `--bundles deb,rpm`).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| T001 build do plugin na nova base | `SMOKE_OUT=/tmp/dolphin-out-164 bash scripts/ci/dolphin_build.sh` (default novo) | `PASS` 22:44:25Z; BUILD_INFO `image=fedora:44`; hashes `ecba2853…f49ae` (overlay) / `bc5a6b46…608a5` (action) — **idênticos à matriz do ciclo 149** (build reprodutível) | PASS |
| T004 simulação do gate | snippet real do step `check` extraído do YAML + `gh` falso em PATH, 4 estados de assets | nenhum→T/T/T; só-deb→F/T/T; só-rpm→T/F/T; ambos→F/F/F (`needed_deb/needed_rpm/needed`) | PASS 4/4 |
| T004 parse/validação | `yaml.safe_load(release.yml)` + `bash -n dolphin_build.sh` | YAML OK (14 steps, uploads deb/rpm nomeados); bash -n OK | PASS |
| T005 pré-requisito rpm | container `ubuntu:24.04`: `apt-get install rpm` | `/usr/bin/rpmbuild`, `RPM version 4.18.2` | PASS |
| T005 geração do `.rpm` | container `ubuntu:24.04` espelhando o `release.yml` (apt prerequisites + `rpm`, Node 22.14, Rust 1.100.0 pinned, `npm ci`, payload F44 staged, `tauri build --bundles rpm`) | `rclone-desktop-integration-0.0.5-alpha-1.x86_64.rpm`, 3.697.009 B, sha256 `cc093c4b13393baa26b2b3f22cbce8b3829c477f8889cb6e54bf8115bfe901d6`; payload inclui os dois `.so` F44 + 6 SVGs em `/usr/lib/rclone-desktop-integration/resources/overlay-payload/` | PASS |
| T005 install probe F44 | container limpo `fedora:44`: `dnf install` do `.rpm` gerado | `RPM_INSTALL_RC=0` | PASS |
| T005 install probe F45 | container limpo `fedora:45`: idem | `RPM_INSTALL_RC=0` | PASS |
| Forward-compat (ldd) | nas duas imagens, com stack desktop presente (`qt6-qtbase kf6-kio kf6-kcoreaddons`): `ldd` dos dois `.so` instalados | `LDD_NOTFOUND_COUNT = 0` para overlay e action em F44 **e** F45; em runtime F45 isolado (probe A) idem. O `.so` F44 registra no máximo `Qt_6.11` (`objdump -T`), nunca `Qt_6.12` | PASS (nível ldd) |
| T006 gate no head | `bash verify.sh` + checks do crate Tauri (`check`/`fmt --check`/`clippy -D warnings`/`test`) no head `6503b65` | `verify: PASS` (Playwright 56/56; antes disso, falha transitória de permissão em `.svelte-kit/` root-owned residual do build em container, removido e reexecutado) + crate Tauri 4/4 PASS; `docs_gates.sh` PASS (sdd-completeness/converge 7/7) | PASS |
| Limpeza | remoção via container dos artefatos gerados (target/node_modules/dist/.so staged) | `git status` só com os 3 arquivos modificados + `specs/007-platform-installers/` untracked | PASS |

## Limitações e `[NV]` explícitos

- **Carregamento em janela Dolphin GUI real por versão: `[NV]`.** A prova é de instalação (`dnf` rc=0) + resolução de bibliotecas (`ldd` limpo) nas duas imagens; os labs de menu existentes cobrem o carregamento GUI na perna atual.
- **O `.rpm` não declara Qt/KF6 no `Requires`** (o bundler deriva requires do binário principal: `libgtk-3`, `libwebkit2gtk-4.1`). Num container mínimo sem KDE, os `.so` do payload ficam com libs não resolvidas até a stack do Dolphin estar presente — mesmo padrão de payload do `.deb` atual (resources não geram Depends). No desktop-alvo (Dolphin instalado) a stack está presente [EV nos probes]. Follow-up possível: declarar requires adicionais se o bundler suportar.
- **O run real de release em `main`: `[NV]` até a promoção do SWE.** A geração foi provada em container espelho do workflow; o pipeline remoto com o novo gate só roda no merge em `main`.
- Piso do binário principal segue `ubuntu-latest` rolling — resíduo declarado no plan, não desta fatia.
- Rollback: reverter workflow/config volta ao mono-`.deb`; o `.rpm` defeituoso (se aparecer) pode ser reconstruído por formato via rerun no mesmo SHA.

## Ciclo 165 — bump `0.0.6-alpha` (head `e6a766e`, 2026-12-14Z)

Executor: sessão agente, worktree `.specify/queue/worktrees/release-006-alpha` sobre `origin/dev` `d0c50a8`, host Fedora 44. Mudança: bump sincronizado `0.0.5-alpha → 0.0.6-alpha` nos três sítios vivos + entrada de CHANGELOG (spec 007, FR-001..FR-003, T001–T006).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 consistência dos três sítios | `grep -n '0\.0\.6-alpha'` em `tauri.conf.json`, `Cargo.toml`, `Cargo.lock`; busca por `0.0.5-alpha` nos mesmos | 1 ocorrência nova por sítio (`tauri.conf.json:4`, `Cargo.toml:5`, `Cargo.lock:2379`); nenhuma `0.0.5-alpha` remanescente | PASS |
| 2 lock coerente | `cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | `Finished` no perfil dev em 5m42s, exit 0 | PASS |
| 3 crate Tauri | `cargo fmt --check`, `cargo clippy --all-targets --locked -D warnings`, `cargo test --locked` | exit 0 nos três; clippy sem warnings; `test` em 3m20s com 97 testes, 0 falhas | PASS |
| 4 gate autoritativo | `bash verify.sh` na worktree | `verify: PASS`; nextest 244/244 (3 skipped), Python `Ran 34 tests … OK`, Playwright 56/56 (1.6m), secrets 927 arquivos/0 achados | PASS |
| 5 docs gates | `sh scripts/ci/docs_gates.sh` | sdd-completeness, work-order-dag, task-id-uniqueness e converge-append-only PASS | PASS |
| 6 remoto | CI heavy + ACR no head do PR | observados nos checks/comentários do PR no head exato; este arquivo não antecipa o resultado | `[NV]` até o verde |
| 7 pós-promoção | run do `release.yml` em `main` | `[NV]` até o SWE mesclar a promoção; esperado: tag `v0.0.6-alpha` com assets `.deb` e `.rpm` | `[NV]` |

**Limitações**: o run real de release e o carregamento do plugin em janela Dolphin GUI por versão seguem `[NV]` (prova de instalação/`ldd` na seção do ciclo 164). Nenhuma release/tag/deploy é criada por este bump; a promoção `dev → main` é ato do SWE.

**Rollback**: reverter o bump devolve `0.0.5-alpha` e nada é tagueado; se `v0.0.6-alpha` já existir e um formato falhar, o rerun no mesmo SHA reconstrói e anexa só o ausente (gate por formato).
