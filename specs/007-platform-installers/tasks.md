# Tasks — 007: rpm oldest-base + gate por formato

- [x] **T001**: `dolphin_build.sh` — default `FEDORA_IMAGE` fedora:45 → fedora:44 (+ header); build completo verde com o novo default (hashes registrados no evidence)
- [x] **T002**: `tauri.conf.json` — `bundle.targets` ["deb"] → ["deb", "rpm"]
- [x] **T003**: `release.yml` — gate por formato (`needed_deb`/`needed_rpm`), condições de build por qualquer formato faltante, pacote `rpm` nos prerequisites, build `--bundles deb,rpm`, uploads separados por formato; build-before-create e nota de rerun intactos
- [x] **T004**: Simulação local do gate (4 estados de presença de assets sobre o snippet real) + parse/validação do YAML + `bash -n` nos scripts tocados
- [x] **T005**: Prova de geração/instalação do `.rpm` onde viável (build local do bundle se `rpmbuild` existir; senão `[NV]` explícito com o run de release pós-merge como prova) + install probe em containers fedora:44/45 do artefato gerado, se gerado
- [x] **T006**: Evidência versionada (`.specify/validations/platform-installers/`) + `converge.md` da spec com registro no baseline append-only + gate completo (raiz + crate Tauri) no head e PR com tríade
