# Evidência — validação real do overlay Dolphin (ciclo 079)

- **Roteiro**: [test-roadmap.md](test-roadmap.md)
- **Base**: `origin/dev @ ad58592` · **Branch**: `feature/079-dolphin-real-validation`
- **Host**: Fedora 44 KDE, Dolphin 26.08.3, Qt 6.11.2, KF6 6.32.0

| Passo | Comando/ação | Saída observada | PASS/FAIL | Captura |
|-------|--------------|-----------------|-----------|---------|
| 1 | script sem toolchain (`PATH` mínimo) | `SKIP: g++ ausente`; exit 77 | PASS | terminal |
| 2 | `dolphin_overlay_validate.sh --gui` (build) | `PASS build` | PASS | terminal |
| 3 | projeção fresca (inclui path fora dos roots) | `PROBE: PASS (0 failures)` nos 6 casos | PASS | terminal |
| 4 | projeção expirada com entries presentes | `PROBE (expired): PASS (0 failures)` | PASS | terminal |
| 5 | benchmark 4 vs 10k entradas | `PASS median 0.58 us/call (4 entries) vs 1.54 us/call (10k entries)` — ambas em µs, variância de medição | PASS | terminal |
| 6 | prova gráfica no Dolphin | `gui control diff: 0 \| expired diff: 487.642` | PASS | screenshots comparados por pixel |
| 7 | Gate completo do PR | pendente | pendente | `gh pr checks` |

## Observações

- A prova gráfica roda em `HOME`, `XDG_RUNTIME_DIR`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME` e
  `XDG_CACHE_HOME` temporários, `QT_QPA_PLATFORM=xcb`, plugin em
  `~/.local/share/qt6/plugins/kf6/overlayicon/` e `QT_PLUGIN_PATH` exportado (limitação
  medida do Fedora). Nada toca o `$HOME` real do operador.
- O controle (reescrita idêntica da projeção) difere 0 px, então a diferença na expiração
  não é ruído de UI.
- O caso "fora dos roots" tem uma entrada real na projeção: remover a checagem
  `isInsideRoots` do plugin faz o probe falhar (mutação executada pela ACR em cópia de
  `/tmp`, nunca na worktree).
- `[NV]`: outros gerenciadores Linux, Windows/macOS, Dolphin em sessão real do usuário,
  portabilidade do script fora de Fedora, R4 completo.

## ACR (independente, contexto limpo)

- Rodada 1: `correct-with-findings`, sem blocker/high.
- **M1 corrigido**: métricas do `compare` validadas por regex estrita e existência dos
  screenshots; um erro do `compare` não pode mais virar "0 px" via coerção do awk.
- **M2 corrigido**: entrada real para o path fora dos roots; o guard passou a ser exercitado.
- **L1**: README/evidência passaram a declarar "total de pixels alterados", não geometria.
- **L2**: comentários restritos ao que o probe cobre (expirado); futuro/regressivo é lógica
  do plugin não exercitada pelo probe, registrado como `[NV]`.
- **L3 corrigido**: a etapa GUI expira por TTL mantendo as entries, não por lista vazia.
- **L5/L7/L8 corrigidos**: `umask 077`, runtime `0700`, projeção `0600`; traps INT/TERM
  terminam o script; XDG dirs e `QT_QPA_PLATFORM` fixados no harness.
- **L9 corrigido**: asserts de `100000 hits` e benchmark com 10k entradas.
- **L4/L6/L10 aceitos**: caminhos de headers/libs são Fedora-first (`qtpaths6` cobre Qt;
  KF6 fica em `/usr/include/KF6`), interpolação de JSON com `TMPDIR` patológico e sleeps
  fixos não foram tratados neste ciclo.
