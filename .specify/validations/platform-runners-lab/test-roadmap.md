# Roteiro — probe de runners Windows/macOS (venue R$0)

**Escopo:** decisão da entrevista SWE de 2026-12-13, Item 3 — venue R$0 já. Este repo é **público**, e a documentação de billing do GitHub Actions declara gratuitos os runners standard em repos públicos; `windows-latest`/`macos-latest` entram como venue de build+teste das libs, sem custo e sem virar gate obrigatório.
**Executor:** `.github/workflows/platform-probe.yml` (gatilhos: push na branch do probe + `workflow_dispatch`), toolchain pinado do `rust-toolchain.toml` via `dtolnay/rust-toolchain` (mesmo padrão do `ci.yml`).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Disparar o workflow (push da branch `feature/150-platform-probe`) | 2 jobs agendados (windows/macos) | Sim |
| 2 | `cargo test --workspace --locked` (domain+infra) em cada OS | Compila e testa; divergências de portabilidade viram achado | Sim |
| 3 | Ler logs por job (erros de compilação/teste) | Causa raiz classificada por arquivo/regra | Sim |
| 4 | Registrar no evidence com run id e SHAs | Veredito por plataforma: PASS/FAIL + causa | Sim |

**Fora de escopo:** corrigir a portabilidade (gate `cfg(unix)` ou equivalentes Windows) — este probe **mede**; o fix é ciclo próprio se aprovado. App Tauri e overlays de shell não são exercitados aqui.

**Rollback:** remover o workflow; nenhum gate existente muda.
