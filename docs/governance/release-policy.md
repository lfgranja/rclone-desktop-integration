# Política de Release (SemVer) — rclone-desktop-integration

## Definição

Para este projeto, **deploy = RELEASE**. Não há deploy de runtime/infra separado: promover `main` significa publicar uma release versionada.

## Versionamento (SemVer)

- Esquema: `MAJOR.MINOR.PATCH[-PRERELEASE]`
- Faixa adotada: `0.0.1-alpha` até `0.99.99-rc99` (incrementos graduais).
- Progressão de pré-release (exemplo): `0.0.1-alpha` → `0.0.1-alpha.1` → `0.0.1-beta.1` → `0.0.1-rc.1` → `0.0.1`.
- Enquanto `MAJOR=0`, mudanças podem ocorrer em qualquer incremento menor/patch; a API/contrato ainda não é estável.

## Fonte de verdade da versão

- `apps/desktop/src-tauri/tauri.conf.json` (`version`) — fonte canônica.
- `apps/desktop/src-tauri/Cargo.toml` (`version`) — deve espelhar a fonte canônica.

## Gatilho

- Merge/push em `main` dispara o workflow `.github/workflows/release.yml`.
- O workflow cria a tag `v<version>` e a GitHub Release correspondente (idempotente: não falha se já existir).
- Merge em `main` é decisão humana (SWE). Agentes não mesclam `main`.

## Critérios mínimos antes de promover

- PR `dev -> main` com CI `verify.sh (MDMV satellite gate)` GREEN no head exato.
- Evidência de validação/roteiro e ACR sem blockers (conforme ciclo 80/20).
- R7 (quando aplicável): `.specify/releases/<slug>/release.md` com SemVer + changelog (IDs FR/T/bug) + rollback + comunicação.

## Rollback

- Reverter o commit de merge em `main` e publicar uma nova release incremental corretiva (não reutilizar tag).
