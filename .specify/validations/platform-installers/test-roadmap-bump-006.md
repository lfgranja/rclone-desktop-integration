# Test roadmap — bump 0.0.6-alpha (cycle 165)

- **Slug**: `platform-installers`
- **Escopo**: bump de versão que habilita a publicação do `.rpm` na promoção `dev → main` (spec 007, FR-001..FR-003, T001–T006). Nenhum comportamento de GUI muda.
- **Base**: `origin/dev` `d0c50a8`; branch `feature/165-release-006-alpha`.
- **Pré-condições**: checkout limpo na worktree; toolchain pinada (`rust-toolchain.toml`), Node 22 e dependências npm instaláveis; nenhuma release `v0.0.6-alpha` existente.

| # | Ação | Resultado esperado | Superfície | Automatizável? |
|---|---|---|---|---|
| 1 | `grep -n '0\.0\.6-alpha' apps/desktop/src-tauri/{tauri.conf.json,Cargo.toml,Cargo.lock}` e busca por `0.0.5-alpha` nesses três arquivos | 1 ocorrência nova em cada sítio; nenhuma `0.0.5-alpha` remanescente neles | CLI | sim |
| 2 | `cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | exit 0 — `Cargo.lock` coerente com o `Cargo.toml` | CLI | sim |
| 3 | `cargo fmt --check`, `cargo clippy --all-targets --locked -D warnings`, `cargo test --locked` (crate Tauri) | exit 0 nos quatro comandos | CLI | sim |
| 4 | `bash verify.sh` na worktree | `verify: PASS`, incluindo 56/56 Playwright, pin Python `Ran 34 tests` e secrets | CLI/headless (Playwright headless) | sim |
| 5 | `sh scripts/ci/docs_gates.sh` | PASS nos quatro gates (sdd-completeness, work-order-dag, task-id-uniqueness, converge-append-only) | CLI | sim |
| 6 | PR → CI remoto no head exato + ACR independente | contexts verdes no head do PR; achados determinísticos corrigidos | CI remoto | sim |
| 7 | Pós-promoção (SWE): run do `release.yml` em `main` | tag `v0.0.6-alpha` com assets `.deb` **e** `.rpm`; plugin F44 | GitHub Actions | fora do escopo deste PR (registrado `[NV]` até o run) |

**Rollback**: reverter este PR devolve a versão `0.0.5-alpha`; nenhum asset/tag é criado por ele. Se a release `v0.0.6-alpha` já existir e um formato falhar, rerun no mesmo SHA reconstrói e anexa só o ausente (gate por formato), sem tocar o asset já publicado.
