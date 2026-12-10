# Evidence — release com asset deb (ciclo 092)

- **Date**: 2026-12-10
- **Branch/worktree**: `feature/092-release-deb-asset` / `.specify/queue/worktrees/release-deb-asset`
- **Base**: `dev @ 0f1bcf9`
- **Head de implementação**: `6de217e` (gate completo nesse commit; este pin é delta documental)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Parse YAML (`yaml.safe_load`) + diff de pins/apt/build vs `ci.yml` | YAML válido (9 steps); SHAs `setup-node`/`dtolnay` iguais (1=1); lista apt idêntica; comandos de build idênticos | PASS |
| 2 | `grep 0.0.3-alpha/0.0.2-alpha` em conf/Cargo/lock | todos `0.0.3-alpha`; nenhum resíduo `0.0.2-alpha` nos três arquivos | PASS |
| 3 | crate Tauri (`fmt --check`, `clippy -D warnings`, `cargo test --locked`) + `bash verify.sh` no head `6de217e` | `fmt=0 clippy=0 test=0`; `verify: PASS EXIT=0` (54 e2e; secrets 741/0) | PASS |
| 4 | Asset `.deb` numa release real | `[NV]` até o merge de promoção do SWE em `main` (dispatch a partir de `dev` deliberadamente não usado) | `[NV]` |
