# Ciclo 173 — bump `0.0.8-alpha` e preparação da promoção

**Data:** 2026-12-14 (UTC).
**Head-base:** `dev@55ca789` (merge #547).
**Política:** assess `auto-release-main` (`Veredito: go` estreito) — promoção com mudança
releasável ⇒ bump + CHANGELOG no mesmo fluxo; o `release.yml` dispara no push em `main` e cria
a tag a partir de `apps/desktop/src-tauri/tauri.conf.json`. O merge em `main` é do SWE; o agente
prepara e escala.

## 1. Mudança `[EV]`

Versão `0.0.7-alpha` → `0.0.8-alpha` sincronizada nos três sítios vivos:

| Sítio | Papel |
|---|---|
| `apps/desktop/src-tauri/tauri.conf.json` | fonte da tag `v0.0.8-alpha` no `release.yml` |
| `apps/desktop/src-tauri/Cargo.toml` | versão do pacote `rclone-desktop` |
| `apps/desktop/src-tauri/Cargo.lock` | entrada `rclone-desktop` (consistência provada por `cargo check --locked`) |

Entrada datada `## [0.0.8-alpha] — 2026-12-14` no topo do `CHANGELOG.md`, descrevendo o
conteúdo releasável acumulado em `dev` desde `v0.0.7-alpha`:

- ciclo 171 (PRs #543/#544): Parar inline por transferência — `job_id` canônico no
  `TransferView`, botão na linha vinculada, nenhum id fabricado;
- ciclo 172 (PR #546): velocidade/ETA por linha vindos de `/core/stats` (só valores
  válidos e positivos renderizam), interpretação do FR-006 em `converge.md`.

`git tag --list 'v0.0.8*'` vazio no início do ciclo — a tag não reutiliza release existente.
Busca posterior por `0.0.7-alpha` nos três sítios: nenhuma ocorrência viva restante
(restam apenas registros históricos em STATE/ROADMAP/CHANGELOG).

## 2. Gates no head `[EV]`

```
bash verify.sh
verify_exit=0   (56 e2e, secrets-hygiene 0 findings, suíte Nautilus "Ran 34 tests")

cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml --locked   → Finished (3m31s)
cargo fmt    --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check → OK
cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings → OK
cargo test   --manifest-path apps/desktop/src-tauri/Cargo.toml --locked  → OK (todas as suítes verdes)
```

## 3. Sequência de entrega

1. PR de bump → `dev` (tríade: este roteiro + ACR independente + CI no head exato).
2. STATE de encerramento do ciclo 173 → `dev` (antes da escalada, para o head escalado já o incluir).
3. PR `dev → main` com o diff completo desde `v0.0.7-alpha` (ciclos 171–173), ACR e
   babysitter até CI GREEN nos dois runs do head final.
4. Escalonamento ao SWE com o pacote do Anexo D (o merge em `main` dispara o `release.yml`,
   que cria a pré-release `v0.0.8-alpha` com `.deb` + `.rpm`).

## 4. Fronteira

- A publicação em si **não** é ato do agente: sem o merge do SWE em `main`, nada é tagueado
  nem publicado `[NV]` até lá.
- Rollback do preparo: fechar os PRs; rollback pós-merge do SWE = `git revert` da promoção
  (a tag/release publicada exigiria decisão humana própria).
