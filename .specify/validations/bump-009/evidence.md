# Ciclo 176 — bump `0.0.9-alpha` e preparação da promoção

**Data:** 2026-12-14 (UTC).
**Head-base:** `dev@0311f7b` (merge #554).
**Política:** assess `auto-release-main` (`Veredito: go` estreito) — promoção com mudança
releasável ⇒ bump + CHANGELOG no mesmo fluxo; `release.yml` cria a tag a partir de
`apps/desktop/src-tauri/tauri.conf.json` no push em `main`. O merge em `main` é do SWE; o agente
prepara e escala.

## 1. Mudança `[EV]`

Versão `0.0.8-alpha` → `0.0.9-alpha` sincronizada nos três sítios vivos:

| Sítio | Papel |
|---|---|
| `apps/desktop/src-tauri/tauri.conf.json` | fonte da tag `v0.0.9-alpha` no `release.yml` |
| `apps/desktop/src-tauri/Cargo.toml` | versão do pacote `rclone-desktop` |
| `apps/desktop/src-tauri/Cargo.lock` | entrada `rclone-desktop` (`cargo check --locked` consistente) |

Entrada datada `## [0.0.9-alpha] — 2026-12-14` no topo do `CHANGELOG.md`, descrevendo o
conteúdo releasável acumulado em `dev` desde `v0.0.8-alpha`:

- ciclo 174 (PR #551/#552): registros de promoção/release/reconciliação da `v0.0.8-alpha`;
- ciclo 175 (PR #553): seção **Falharam** com ids de falhas reais, sem expor texto do daemon e sem confundir paradas;
- ciclo 176 (PR #555): bump `0.0.9-alpha`.

Parar inline (ciclo 171) e velocidade/ETA (ciclo 172) **já estavam na `v0.0.8-alpha`** — não são conteúdo desta promoção (confirmação pinada: `git show 19649b2:CHANGELOG.md`, a base da promoção).

`git tag --list 'v0.0.9*'` vazio no início do ciclo; nenhuma ocorrência viva de `0.0.8-alpha`
resta nos três sítios; o que sobra é histórico em STATE/CHANGELOG/evidências antigas.

## 2. Gates no head `[EV]`

```
bash verify.sh                                                    -> exit 0
  56 e2e, "Ran 34 tests" (Nautilus), secrets-hygiene 934 scan/0 findings
cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml --locked -> Finished (4m37s)
cargo fmt --check / clippy --all-targets -- -D warnings / test --locked -> 3/3 exit 0
```

## 3. Sequência de entrega

1. PR de bump → `dev` (tríade: este roteiro + ACR independente + CI no head exato).
2. STATE de encerramento → `dev` (antes da escalada, para o head escalado já o incluir).
3. PR `dev → main` com o diff desde `v0.0.8-alpha` (ciclos 174–176), ACR e babysitter
   até CI GREEN nos dois runs do head final.
4. Escalonamento ao SWE com o pacote do Anexo D.

## 4. Fronteira

Publicação `[NV]` até o merge do SWE em `main`; o agente não mescla `main`, não publica e
não toca tags/releases. Rollback do preparo: fechar os PRs; rollback pós-publicação exige
decisão humana própria.
