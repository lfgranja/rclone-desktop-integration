# Evidence — dolphin-overlay-spike (ciclo 055)

- **Data**: 2026-12-06 (execuções locais; Fedora 44 KDE, Dolphin 26.08.3, Qt 6.11.2, KIO 6.32.0, `DISPLAY=:0`)
- **Âncora**: `feature/055-dolphin-overlay-spike` @ `origin/dev` (`cd91ca0`)
- **Capturas**: `/tmp/opencode/dolphin-spike/shot{0,1b}.png` (sem/com plugin) e `lat-*.png` (latência). Artefatos fora do git (imagens); as contagens estão abaixo.

| Passo | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `dnf download --resolve` + `rpm2cpio|cpio` em prefixo `/tmp/opencode/dolphin-spike/prefix` (x86_64/noarch) | 100 RPMs; headers `KF6/KIOCore/koverlayiconplugin.h`, cmake `KF6KIO`; `moc` e headers usados por `g++` direto | PASS |
| 2 | Instalação per-user + `QT_PLUGIN_PATH` | Dolphin carrega o plugin; **sem** `QT_PLUGIN_PATH` não carrega (contagens de cor = 0). Em Fedora 44 o diretório de usuário não está no caminho padrão | PASS com limitação (packaging por distro `[NV]`; 2ª distro não testada) |
| 3 | `plugin_probe rcloneoverlay.so` | `a-local → rclone-ok`, `b-syncing → rclone-syncing`, `c-error → rclone-error`, `subdir/d-remote → rclone-remote`, `e-no-badge → []`, `outside → []`; `PROBE: PASS (0 failures)` | PASS |
| 4 | Projeção com `expiresAtMs` no passado → probe | Todos os paths mapeados retornam `[]` (badges suprimidos); projeção restaurada → `PROBE: PASS` | PASS |
| 5 | `--bench` 100k chamadas | 5 entradas: `0,24 µs/chamada`; 10.004 entradas: `0,26 µs/chamada` (100k hits) | PASS (custo independente do tamanho) |
| 6 | Coexistência | `mountedisooverlay.so` do sistema continua em `/usr/lib64/qt6/plugins/kf6/overlayicon/` enquanto o plugin de usuário renderiza | PASS (parcial: dolphin-plugins do Dropbox/Nextcloud não instalados) |
| 7 | Latência: badge `syncing → error` por escrita atômica com Dolphin aberto; capturas a cada ~1,4 s | Primeira captura com o novo badge em **~3,5 s** (1 repetição); série ruidosa (pixels vermelhos 8→70→288); sem prova de p95 | PARCIAL — ≤5 s p95 segue `[NV]` |
| 8 | Desligar/limpar | Sem `QT_PLUGIN_PATH` os badges somem (contagens 0); `.so` e ícones `rclone-*.svg` removidos do `$HOME` ao final | PASS |
| 9 | CI remota `verify.sh` + ACR | observadas no PR antes do merge | ver PR |

## Renderização (determinística, mesmo cenário)

Contagem de pixels com fuzz de 8% no mesmo diretório e janela:

| Cor do badge | Sem plugin (`shot0.png`) | Com plugin (`shot1b.png`) |
|---|---:|---:|
| verde `#10B981` (ok) | 0 | 164 |
| azul `#0077B6` (syncing) | 0 | 134 |
| vermelho `#EF4444` (error) | 0 | 144 |

As três cores aparecem somente com o plugin carregado. O operador confirmou visualmente os overlay icons na tela `[RELATO]` (2026-12-06) — complementa, não substitui, as contagens determinísticas.

## Limitações honestas

- Instalação per-user só carregou via `QT_PLUGIN_PATH` nesta distro; instalação system-wide e outras distros são `[NV]`.
- A projeção usada foi escrita manualmente (schema do ADR 0005) no cenário de spike; o publisher Rust já é provado em `libs/infra` (ciclo 054).
- Latência medida 1×; sem daemon fork/VFS reais o p95 formal permanece `[NV]`.
- `dolphin-plugins` de terceiros não estavam instalados: coexistência provada só contra `mountedisooverlay.so`.
