# Test roadmap — promoção 0.0.13-alpha (ciclo 232)

**Escopo**: bump sincronizado nos três sítios vivos + entrada de CHANGELOG, preparando a promoção
`dev → main`. **Nunca** mesclar `main` (decisão do SWE; o merge em `main` dispara o deploy).
**Pré-condições**: `origin/dev = a6ccbce` com mudanças releasáveis (`feat`/`fix` desde `v0.0.12-alpha`:
ciclos Android 213–230).
**Rollback**: reverter o merge; a versão volta a 0.0.12-alpha.

| ID | Passo (ação) | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | `grep 0.0.13-alpha` nos 3 sítios | 3/3 (tauri.conf.json, Cargo.toml, Cargo.lock) | sim |
| S2 | `sed -n '1,8p' CHANGELOG.md` | seção `[0.0.13-alpha]` no topo | sim |
| S3 | `cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | exit 0 (lock consistente) | sim |
| S4 | `sh scripts/ci/docs_gates.sh` | exit 0 | sim |
| S5 | CI remoto no head exato do PR para `dev` | contexto obrigatório verde | sim |
| S6 | CI remoto do PR `dev → main` | verde e **escalado ao SWE** (nunca mesclado) | sim |

**Evidência**: `.specify/validations/promotion-0-0-13-alpha/evidence.md`.
