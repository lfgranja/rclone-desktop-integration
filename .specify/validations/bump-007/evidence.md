# Ciclo 169 — bump `0.0.7-alpha` e preparação da promoção

**Data:** 2026-12-14 (UTC).
**Head-base:** `dev@f16a3b3` (merge #537).
**Política:** assess `auto-release-main` (`Veredito: go` estreito) — promoção com mudança
releasável ⇒ bump + CHANGELOG no mesmo PR; o `release.yml` dispara no push em `main` e cria a
tag a partir de `apps/desktop/src-tauri/tauri.conf.json`. O merge em `main` é do SWE; o agente
prepara e escala.

## 1. Mudança `[EV]`

Versão `0.0.6-alpha` → `0.0.7-alpha` sincronizada nos três sítios vivos:

| Sítio | Papel |
|---|---|
| `apps/desktop/src-tauri/tauri.conf.json` | fonte da tag `v0.0.7-alpha` no `release.yml` |
| `apps/desktop/src-tauri/Cargo.toml` | versão do pacote `rclone-desktop` |
| `apps/desktop/src-tauri/Cargo.lock` | entrada `rclone-desktop` (consistência provada por `cargo check --locked`) |

Entrada datada `## [0.0.7-alpha] — 2026-12-14` no topo do `CHANGELOG.md`, descrevendo o
conteúdo releasável acumulado em `dev` desde `v0.0.6-alpha`:

- ciclo 167 (PR #534): snapshot de transferências contra o rclone real — só `/core/stats`,
  jobs paráveis do `group: "job/N"`, zero `/job/list`;
- ciclo 168 (PR #536): conclusão de cópias rastreada no app via `/job/status` (FR-005 da
  spec 006 fechado), retenção de sessão.

`git tag --list 'v0.0.7*'` vazio no início do ciclo — a tag não reutiliza release existente.
Nenhum outro sítio carrega a versão corrente (busca por `0.0.6-alpha` após o bump só encontra
registros históricos em STATE/ROADMAP/CHANGELOG de ciclos anteriores).

## 2. Gates no head `[EV]`

```
bash verify.sh
verify_exit=0   (56 e2e, secrets-hygiene 0 findings, suíte Nautilus "Ran 34 tests")

cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml --locked   → Finished (3m02s, 257 crates)
cargo fmt    --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check → OK
cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings → OK
cargo test   --manifest-path apps/desktop/src-tauri/Cargo.toml --locked  → OK (todas as suítes verdes)
```

## 3. Sequência de entrega

1. PR de bump → `dev` (tríade: este roteiro + ACR independente + CI no head exato).
2. PR `dev → main` com o diff completo desde `v0.0.6-alpha` (ciclos 167–169), ACR e
   babysitter até CI GREEN.
3. Escalonamento ao SWE com o pacote do Anexo D (o merge em `main` dispara o `release.yml`,
   que cria a pré-release `v0.0.7-alpha` com `.deb` + `.rpm`).

## 4. Fronteira

- A publicação em si **não** é ato do agente: sem o merge do SWE em `main`, nada é tagueado
  nem publicado `[NV]` até lá.
- Rollback do preparo: fechar os PRs; rollback pós-merge do SWE = `git revert` da promoção
  (a tag/release publicada exigiria decisão humana própria).
