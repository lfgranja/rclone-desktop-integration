# Evidence — dolphin-overlay-spike (ciclo 055)

- **Data**: 2026-12-06 (execuções locais; Fedora 44 KDE, Dolphin 26.08.3, Qt 6.11.2, KIO 6.32.0, `DISPLAY=:0`)
- **Âncora**: branch `feature/055-dolphin-overlay-spike`; a rodada 1 da ACR revisou `0f95b38` e a rodada 2 revisou `170a2ee` (fixes M1–M3, L1–L7, L9). O único item remanescente (M4, CMake) foi corrigido e verificado no configure mínimo (`LIBOUT` definido).
- **Capturas**: `/tmp/opencode/dolphin-spike/shot{0,1b}.png` (sem/com plugin). Artefatos fora do git (imagens); as contagens estão abaixo.

| Passo | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `dnf download --resolve` + `rpm2cpio|cpio` em prefixo `/tmp/opencode/dolphin-spike/prefix` (x86_64/noarch) | 100 RPMs; headers `KF6/KIOCore/koverlayiconplugin.h`, cmake `KF6KIO`; `moc` + `g++` direto compilam o plugin | PASS |
| 2 | Instalação per-user + `QT_PLUGIN_PATH` | Dolphin carrega o plugin; **sem** `QT_PLUGIN_PATH` não carrega (contagens de cor = 0). Fedora 44 não inclui o diretório de usuário no caminho padrão | PASS com limitação (2ª distro `[NV]`) |
| 3 | `plugin_probe rcloneoverlay.so` | `a-local → rclone-ok`, `b-syncing → rclone-syncing`, `c-error → rclone-error`, `subdir/d-remote → rclone-remote`, `e-no-badge → []`, `outside → []`; `PROBE: PASS (0 failures)` | PASS |
| 3b | Entrada plantada `outside.txt → remote` com `roots=[demo]` | `outside → []` (validação de roots rejeita) | PASS |
| 4 | `--expect-expired` com `expiresAtMs` passado | `PROBE (expired): PASS (0 failures)` — nada é pintado | PASS |
| 4b | `--expect-expired` com `generatedAtMs` no futuro (+1 dia) | `PROBE (expired): PASS (0 failures)` | PASS |
| 4c | `generation` regressiva | rejeitada por `generation >= m_lastGeneration` (fix M2; verificado pela ACR na rodada 2) | PASS (ACR) |
| 5 | `--bench` (3 repetições, 100k chamadas) | 10.004 entradas: min 0,51 / mediana 0,58 / max 0,75 µs por chamada; 5 entradas: ~0,24–0,37 µs (rodadas da sessão e da ACR). Custo O(1) independente do tamanho | PASS |
| 6 | Coexistência | `mountedisooverlay.so` do sistema permanece enquanto o plugin de usuário renderiza | PASS (parcial: dolphin-plugins de terceiros não instalados) |
| 7 | Latência: badge trocado por escrita atômica com Dolphin aberto; capturas a cada ~1,4 s | Primeira captura com o novo badge em ~3,5 s (1 repetição); série ruidosa | PARCIAL — p95 ≤5 s `[NV]` |
| 8 | Desligar/limpar | Sem `QT_PLUGIN_PATH` os badges somem; `.so` e ícones removidos do `$HOME` ao final da coleta | PASS |
| 9 | CI remota `verify.sh` + ACR | observadas no PR antes do merge | ver PR |

## Renderização (determinística, mesmo cenário)

Contagem de pixels com `convert shot.png -fuzz 8% -fill black +opaque '<cor>' -fill white -opaque '<cor>' -format '%[fx:mean*w*h]' info:` (fuzz de 8% por canal, mesma janela e diretório):

| Cor do badge | Sem plugin (`shot0.png`) | Com plugin (`shot1b.png`) |
|---|---:|---:|
| verde `#10B981` (ok) | 0 | 164 (recontagem da ACR: 162; borda de antialiasing) |
| azul `#0077B6` (syncing) | 0 | 134 |
| vermelho `#EF4444` (error) | 0 | 144 |

As três cores aparecem somente com o plugin carregado. O operador confirmou visualmente os overlay icons na tela `[RELATO]` (2026-12-06) — complementa, não substitui, as contagens.

## Limitações honestas

- Instalação per-user só carregou via `QT_PLUGIN_PATH` nesta distro; outras distros e instalação system-wide são `[NV]`.
- O caminho CMake (com `ECM` + `KDECMakeSettings`) foi corrigido mas não configurado neste host `[NV]`; o build verificado foi `moc` + `g++`.
- A projeção usada foi gerada no cenário de spike (schema do ADR 0005); o publisher Rust já é provado em `libs/infra` (ciclo 054).
- Latência medida 1×; p95 formal `[NV]`. Sinais `overlaysChanged` (diff/expiração) são verificados por leitura de código e pela ACR, não por teste automatizado de sinais.
- `dolphin-plugins` de terceiros não estavam instalados: coexistência provada só contra `mountedisooverlay.so`.
