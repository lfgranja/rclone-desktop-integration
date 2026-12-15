# Evidence: preparo da promoção 0.0.10-alpha (ciclo 195)

**Head**: `feature/195-promotion-0-0-10-alpha` @ 5d33da9 (código) · **Roteiro**: `test-roadmap.md` · **Data**: 2026-12-15

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | Grep dos três sítios + diff do `Cargo.lock` | `tauri.conf.json`, `Cargo.toml` e entrada `rclone-desktop` no lock em `0.0.10-alpha`; diff do lock = exatamente 1 linha (versão); grep residual `0.0.9-alpha` nos sítios = vazio | PASS | — |
| 2 | Crate Tauri `--locked`: `check`, `fmt --check`, `clippy --all-targets -D warnings`, `test` | `TAURI_EXIT=0` (log da sessão) | PASS | — |
| 3 | `bash verify.sh` | Rodada 1 e 2: estágios fmt→clippy→nextest→deny→audit→Python 34→docs_gates→npm ci→svelte-check 0/0→vitest (200 testes) **PASS**; estágio Playwright morreu 2× no timeout de 60 s do `webServer` (compile frio sob load médio ~7, verificado com `uptime`) — flake ambiental conhecida (precedentes 186/188), sem tocar em timeout/config. Suíte e2e completa executada à parte contra o dev server pré-aquecido do próprio worktree (porta estrita conferida): **58/58 PASS** em duas corridas (56 + reexecução dos 2 flakes de `waitForFunction` sob load, 8/8 nos specs accessibility/design_system) | PASS* | logs da sessão |
| 4 | ACR independente no PR do bump | ver PR (sincronia tripla + fidelidade do CHANGELOG ao log desde `main`) | ver PR | comentário no PR |
| 5 | Tríade do PR do bump no head exato ⇒ merge em `dev` | pendente neste registro | pendente | — |
| 6 | PR de promoção `dev→main` + ACR + babysit até CI verde | pendente; **merge em `main` é ato humano/SWE** (dispara o `release.yml`: tag `v0.0.10-alpha` a partir de `tauri.conf.json` + assets `.deb`/`.rpm`) | pendente | — |

## Notas

- *Passo 3 com ressalva ambiental documentada: o estágio Playwright dentro do `verify.sh` não concluiu localmente por timeout de compile frio sob carga da máquina compartilhada; a suíte completa passou contra o servidor do próprio worktree e o CI remoto do PR (runner dedicado) é a prova autoritativa no head exato.
- Nenhuma mudança de comportamento de produto: só versão + CHANGELOG + este registro.
