# Test Roadmap: preparo da promoção 0.0.10-alpha (ciclo 195)

**Escopo/IDs**: bump sincronizado `0.0.9-alpha → 0.0.10-alpha` (`tauri.conf.json` + `Cargo.toml` do crate Tauri + entrada no `Cargo.lock` do crate) e entrada `[0.0.10-alpha]` no `CHANGELOG.md`. Política: promovações anteriores (ciclos 165/169/173/176) e assess `auto-release-main` (bump + CHANGELOG obrigatórios em toda promoção com mudança releasável). Sem bump de maior (`0.1.0` já existe como tag de set/2025 sem assets — não reutilizar).

## Pré-condições

- Worktree `promotion-195` @ `feature/195-promotion-0-0-10-alpha`, base `origin/dev` (9bd6ac6); `main` ancestral confirmado na abertura.
- Nenhuma tag `v0.0.10*` existente (verificado na abertura).

## Passos

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Grep dos três sítios de versão + diff do `Cargo.lock` | só as linhas de versão mudam; nenhum outro `0.0.9-alpha` funcional em `src-tauri` | sim |
| 2 | Checks do crate Tauri com `--locked`: `check`, `fmt --check`, `clippy --all-targets -D warnings`, `test` | verdes no lockfile atualizado | sim |
| 3 | `bash verify.sh` | PASS | sim |
| 4 | PR do bump para `dev` + ACR independente (sincronia tripla + fidelidade do CHANGELOG ao log desde `main`) | sem blocker/high | via subagente |
| 5 | Tríade no head exato do PR do bump ⇒ merge em `dev` | CI verde ao vivo + gates + ACR | sim |
| 6 | PR `dev→main` de promoção (corpo Anexo D) + ACR + babysit até CI verde no head exato | checks SUCCESS; **merge em `main` é ato humano/SWE** (o merge dispara o `release.yml`, que lê a versão de `tauri.conf.json`, cria a tag `v0.0.10-alpha` e publica `.deb`+`.rpm`) | sim (até o clique humano) |

## Rollback

Antes do merge em `dev`: reverter os commits do bump. Depois do merge em `dev` e antes da promoção: revert do PR do bump. Depois do merge humano em `main`: a release nasce do workflow — desfazer exige decisão do SWE (revert em `main` + nova promoção), fora do alcance deste ciclo.

## Notas

- Mudança de usuário nesta fatia: nenhuma além do número de versão exibido pelo app/pacotes; o conteúdo releasável é o já mergeado em `dev` (ciclos 177–194), inventariado no CHANGELOG.
