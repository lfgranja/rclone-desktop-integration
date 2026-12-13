# Restrições locais — platform-installers (eixo: restrições-locais)

## Pergunta do eixo

O que as restrições verificadas DESTE repo permitem/proíbem para uma release
matrix por formato (deb/rpm/AppImage no Linux, exe no Windows, dmg no macOS,
apk no Android)? Cobertura: mecânica do asset-gate atual do `release.yml`,
achado Qt_6.12 (ciclo 149), falhas de compilação Windows (ciclo 150), falha de
teste do broker no macOS escopada à suíte `--lib` com hipótese `sun_path` [INF]
(ciclo 150), ausência de projeto Android/P4 (ciclo 151, venue de emulador
apenas), custo de runners (repo PUBLIC), estrutura `verify.sh`/CI, e bundle
config (targets só `deb`, resources `overlay-payload`).

## Findings

### F1 — Release atual: job único `ubuntu-latest`, gate por presença de `.deb` apenas

- **Claim:** `release.yml` tem um único job (`ubuntu-latest`) e decide
  "needed" por substring `.deb` no nome de qualquer asset da release; se um
  `.deb` existir, todos os steps subsequentes são pulados
  (`needed=false`). Não há enumeração de assets esperados por formato.
- **Seal:** [EV] leitura direta do workflow + [EV] release real `v0.0.5-alpha`
  (run/triagem do ciclo 160 registrada em `STATE.md`; conferência `gh release
  view` não reexecutada neste eixo).
- **Source:** `.github/workflows/release.yml:11-14` (job/`runs-on`),
  `:39-55` (gate: `case "$ASSETS" in *".deb"*`), `:60-73` (staging Dolphin),
  `:125-132` (`tauri build --bundles deb`), `:159-166` (upload só `*.deb`
  com `--clobber`). Todos os steps de build/upload têm
  `if: steps.check.outputs.needed == 'true'`.
- **Confidence:** Alta para a mecânica atual (arquivo lido linha a linha);
  a implicação "release com `.deb` presente e outro formato ausente não
  reconstrói nada" é decorrência direta do `if` único — registrada como
  leitura, não como run observado neste eixo.

### F2 — Qt: artefato fedora:45 exige `Qt_6.12` em runtime; fedora:44 não emitiu o aviso

- **Claim:** Builds do plugin Dolphin compilam em `fedora:44` (Qt 6.11.3) e
  `fedora:45` (Qt 6.12.1), mas `ldd` no host (Qt 6.11.3) reporta
  `version 'Qt_6.12' not found` para o artefato da fedora:45; o artefato da
  fedora:44 não emitiu esse aviso no mesmo host. O `.deb` atual empacota o
  build fedora:45 pinado no CI.
- **Seal:** [EV] lab executado 2026-12-13T12:47:37Z e reexecutado
  13:08:01Z com hashes idênticos; hash do overlay fedora:45 idêntico ao
  artefato do run CI 49040556254 (conferido na ACR do ciclo 149).
- **Source:** `.specify/validations/qt-kf-matrix-lab/evidence.md:3,7-8,10,12`;
  `scripts/ci/dolphin_build.sh:12,19` (`FEDORA_IMAGE` default `fedora:45`).
- **Confidence:** Alta para compile+hashes+símbolo versionado via `ldd`;
  **Baixa/NV** para carregamento real dentro do Dolphin GUI em cada versão
  (resíduo declarado em `evidence.md:14`).

### F3 — Windows: probe não compilou; erros concentrados em APIs só-Unix (10+5+4 refs)

- **Claim:** Run 49116432639 (push `feature/150-platform-probe` @ `25c09c4`,
  2026-12-13T13:38Z) concluiu failure nos 2 jobs do probe: `windows-latest`
  não compilou, com erros em `overlays/broker.rs` (10 refs `std::os::unix`),
  `storage/secure_file.rs` (5: `DirBuilder::mode`, `Permissions::from_mode`,
  `Metadata::ino/mode`) e `overlays/setup.rs` (4). O resultado é do probe,
  não do gate principal.
- **Seal:** [EV] run CI 49116432639 + leitura atual do código (HEAD
  `3516da5`): `broker.rs:15-16` importa `std::os::unix::fs::PermissionsExt`
  e `std::os::unix::net::{UnixListener, UnixStream}` sem `#[cfg]` visível no
  topo; em `secure_file.rs` os caminhos de produção são `#[cfg(unix)]`
  (`:36-53`, `:75` em diante) mas helpers de teste usam `.mode()`/`from_mode`
  sem gate (`:233-239`, `:296`); em `setup.rs` a produção é gated
  (`:759-762`) e usos em teste importam `PermissionsExt` localmente
  (`:945,1072,1222`).
- **Source:** `.specify/validations/platform-runners-lab/evidence.md:3,8,10`;
  `libs/infra/src/overlays/broker.rs:15-16`;
  `libs/infra/src/storage/secure_file.rs:13,36-53,233-239,296`;
  `libs/infra/src/overlays/setup.rs:22-23,759-762,945`.
- **Confidence:** Alta para "o probe @ `25c09c4` não compilou no Windows"
  (run linkado); Média para a distribuição atual por arquivo (código lido em
  HEAD posterior ao probe — parte dos usos de produção já aparece gated, os
  de teste não; nenhum run Windows novo foi observado neste eixo).

### F4 — macOS: compila e roda; 79 passed / 1 failed na suíte `--lib` executada (broker)

- **Claim:** No mesmo run 49116432639, `macos-latest` compilou e rodou:
  79 passed / 1 failed em `rclone-infra --lib`. Falha única:
  `overlays::broker::tests::socket_server_answers_and_cleans_up` — panic
  `broker serves: Unavailable`. O `cargo test` parou na falha, logo as suítes
  de integração seguintes do infra **não rodaram** nesse run.
- **Seal:** [EV] run 49116432639 para contagens/escopo; [INF] para a causa.
- **Source:** `.specify/validations/platform-runners-lab/evidence.md:3,7,10`;
  teste em `libs/infra/src/overlays/broker.rs:829-836`
  (`BrokerServer::serve(...).expect("broker serves")`).
- **Confidence:** Alta para 79/1 escopado a `--lib`; **Baixa** para a causa:
  hipótese [INF] do lab é o limite de 104 bytes do `sun_path` no macOS vs.
  caminho do `tempfile` do runner
  (`/var/folders/…/T/.tmpXXXXXX/runtime/rclone-desktop-integration/broker.sock`)
  — "causa-raiz a confirmar em ciclo de fix" (`evidence.md:7`).

### F5 — Android: venue de emulador existe e boota; projeto Android/P4 = 0%

- **Claim:** O workflow opt-in boota emulador headless (API 35,
  `google_apis/x86_64`, pixel_6) em runner standard; a corrida
  49121224215 PASSOU (`boot_completed=1`, `release=15`, `sdk=35`) em ~10min
  via TCG por software (runner sem KVM; primeira corrida 49120008044 FAILOU
  por `-accel off` sem `ANDROID_I_WANT_MY_TCG=yes`). O workflow declara
  explicitamente: "ships no Android code" e não é gate requerido. Não há
  `DocumentsProvider`/SAF: código P4 inexistente (0%), sem build
  Gradle/Kotlin.
- **Seal:** [EV] runs 49120008044 (FAIL) e 49121224215 (PASS), 2026-12-13;
  [EV] leitura do workflow; [EV] `glob` deste eixo em 2026-12-13: nenhum
  `**/android/**`, `build.gradle*`, `AndroidManifest.xml` ou `gradlew`.
- **Source:** `.specify/validations/android-emulator-lab/evidence.md:3,7-13`;
  `.github/workflows/android-emulator-probe.yml:1-7,22,32-43`.
- **Confidence:** Alta para venue+boot e para ausência de projeto Android
  (duas fontes independentes: declaração do lab e glob no tree).
  Margem de boot: ~570s medidos vs. timeout padrão 600s da action —
  operacional, não de custo (ver F6).

### F6 — Custo de runners: repo PUBLIC, runners standard gratuitos; pagos/larger fora da política R$0

- **Claim:** Os probes Windows/macOS e Android rodaram em runners standard
  de repo público sem custo, conforme a documentação de billing do GitHub
  Actions citada nos labs. Runners maiores/pagos estão registrados como
  fora da política R$0 — nenhum run observado neste repo usou runner pago.
- **Seal:** [EV] declaração nos dois labs + conferência live via
  `gh repo view --json visibility` em 2026-12-13: `visibility=PUBLIC`,
  `isPrivate=false`, `lfgranja/rclone-desktop-integration`.
- **Source:** `.specify/validations/platform-runners-lab/evidence.md:3,12`;
  `.specify/validations/android-emulator-lab/evidence.md:3`;
  `.github/workflows/ci.yml:27,67,91,286` e
  `.github/workflows/release.yml:14` (todos `ubuntu-latest` standard).
- **Confidence:** Alta para PUBLIC+standard hoje; nenhuma corrida
  observada neste repo usou runner pago (declaração dos labs + leitura
  dos workflows em 2026-12-13).

### F7 — Estrutura de gates e bundle atuais: gate linear, CI single-OS, bundle só-deb

- **Claim:** O gate local `verify.sh` é linear (fmt → clippy → nextest →
  deny/audit → suíte Python → docs gates → npm ci/check/unit/e2e →
  secrets) e **não cobre o crate Tauri** (checks separados documentados);
  o CI-heavy é `ubuntu-latest`-only (checks do crate Tauri, testes reais
  vs `rclone rcd` `--ignored`, smoke de janela, build/staging Dolphin em
  container + deb, probes de instalação limpa/latência) — não existe
  matriz multi-OS no gate principal. O bundle atual declara
  `targets: ["deb"]` e resources `overlay-payload/*`, com os `.so` do
  Dolphin staged em build-time pelo workflow (container fedora:45,
  hash-conferido) — qualquer formato novo herda esse staging se o
  workflow o reutilizar.
- **Seal:** [EV] leitura de `verify.sh`, `.github/workflows/ci.yml`,
  `apps/desktop/src-tauri/tauri.conf.json` e
  `.github/workflows/release.yml` em 2026-12-13.
- **Confidence:** Alta para a estrutura lida; o custo/tempo de uma
  matriz multi-OS não foi medido neste eixo [NV].

## Evidence against (neste eixo)

- Nenhuma restrição local bloqueia o `.rpm` no job Linux existente: o
  target é do mesmo bundler e o staging de resources já existe (F7);
  o que falta é declaração de alvos + dependências RPM + gate por
  formato (F1), não capacidade nova de build.
- A ausência de KVM no runner não bloqueia a venue Android (TCG provado,
  F5) — apenas impõe o custo de tempo de boot (~10min) já registrado.

## Gaps

- Carregamento do plugin Dolphin em GUI real por versão Qt/KF: [NV]
  (o lab mediu `ldd`/build, não a janela do Dolphin por versão).
- Causa-raiz da falha do broker no macOS: [INF] `sun_path` não confirmada.
- Piso formal de glibc/Qt a declarar para o binário principal (a base
  `ubuntu-latest` do job atual é rolling) — decisão do specify.
- Nomes exatos de dependências RPM por biblioteca (set Fedora vs Debian)
  não enumerados neste eixo — trabalho do specify/probe de instalação.
