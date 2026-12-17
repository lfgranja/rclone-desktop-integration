# Test roadmap — promoção 0.0.12-alpha (ciclo 212)

**Escopo**: bump sincronizado nos três sítios vivos + entrada de CHANGELOG, preparando a promoção
`dev → main`. **Nunca** mesclar `main` (decisão do SWE; o merge em `main` dispara o deploy).
**Pré-condições**: `origin/dev = d4ab83e` com mudanças releasáveis (`feat`/`fix` desde `v0.0.11-alpha`).
**Rollback**: reverter o merge; a versão volta a 0.0.11-alpha.

| ID | Passo (ação) | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | `grep 0.0.12-alpha` nos 3 sítios | 3/3 (tauri.conf.json, Cargo.toml, Cargo.lock) | sim |
| S2 | `sed -n '3,5p' CHANGELOG.md` | seção `[0.0.12-alpha]` no topo | sim |
| S3 | `cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | exit 0 (lock consistente) | sim |
| S4 | `sh scripts/ci/docs_gates.sh` | exit 0 | sim |
| S5 | CI remoto no head exato do PR para `dev` | contexto obrigatório verde | sim |
| S6 | CI remoto do PR `dev → main` | verde e **escalado ao SWE** (nunca mesclado) | sim |

**Evidência**: `.specify/validations/promotion-0-0-12-alpha/evidence.md`.
