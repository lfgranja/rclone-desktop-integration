# Test roadmap — verification batch 2026-12-23

- **Slug**: `verification-batch-20261223`
- **Head de código**: `f9d0202` (dev) + branch `docs/verification-batch-20261223`
- **Escopo**: contrato upstream real; matriz Dolphin/Qt; build Android; inventário
  de acessibilidade; correção do nome acessível dos botões de cópia; gate do ALVO.
- **Pré-condições**: `rclone` upstream 1.76.1 no PATH; binário do fork pinado em
  `/var/tmp/fork/.../rclone` (só para o controle positivo); docker; Android SDK
  em `~/Android/Sdk`; JDK 21 para o Gradle; `node_modules` instalado.

## Passos

| ID | Superfície | Passo | Esperado | Automação |
|---|---|---|---|---|
| UPSTREAM-1 | daemon rclone upstream | `.specify/validations/upstream-contract-real/probe.sh /usr/bin/rclone <porta>` | 7 métodos `vfs/*`; `vfs/file-status` e `vfs/dir-status` → 404 | auto |
| UPSTREAM-2 | daemon rclone fork pinado | mesmo probe com o binário do fork | `vfs/file-status` presente e respondendo no formato do fork; `vfs/dir-status` → 404 | auto (requer binário) |
| UPSTREAM-3 | cliente RC de produção | `RCLONE_BIN=/usr/bin/rclone cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored` | 7 passed | auto |
| DOLPHIN-1 | plugin C++ | `SMOKE_OUT=… FEDORA_IMAGE=fedora:<43\|44\|46> bash scripts/ci/dolphin_build.sh` | PASS; símbolo Qt mínimo 6.10/6.11/6.12 | auto (docker) |
| DOLPHIN-2 | Dolphin GUI (fedora:46) | projeção fresca/controle/expirada sob Xvfb | controle = 0; expirado > 50 | semi (container) |
| ANDROID-1 | provider SAF | `./gradlew :provider:testDebugUnitTest` | BUILD SUCCESSFUL; 69 testes, 0 falhas | auto |
| ANDROID-2 | app Android | `:app:assembleDebug -PtargetAbi=x86_64` e `:app:assembleRelease` | APKs gerados; release unsigned | auto |
| A11Y-1 | frontend (mock) | inventário Playwright das 3 rotas | 0 interativos sem nome acessível | auto |
| A11Y-2 | componente de setup | `npm --prefix apps/desktop run test:unit -- src/lib/components/tests/first_run_setup.spec.ts` | 7 passed | auto |
| GATE | ALVO | `bash verify.sh` (ou CI remoto do PR) no head exato | verde | semi |

## Evidência por eixo

- `.specify/validations/upstream-contract-real/evidence.md`
- `.specify/validations/dolphin-qt-matrix/evidence.md`
- `.specify/validations/android-build-distribution/evidence.md`
- `.specify/validations/a11y-tree-inventory/evidence.md`
- Run de CI do PR desta branch (autoridade remota).

## Rollback

Reverter os commits da branch. Nenhum estado de produção, credencial ou
configuração do operador é tocado.
