# Evidence — payload Python embutido (ciclo 089)

- **Date**: 2026-12-10
- **Branch/worktree**: `feature/089-embed-overlay-payload` / `.specify/queue/worktrees/embed-overlay-payload`
- **Base**: `dev @ 3f2790f`
- **Head do PR**: `2029a64`; implementação em `c47f4f8` (gate completo executado nesse commit, árvore limpa; `2029a64` é delta documental)
- **Ciclo 090 (validação real)**: branch `feature/090-real-host-validation` sobre `dev @ fe1b914`; artefato deb da CI em `ab8e411`; head de implementação `527bed9`

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --lib overlay` | 30 passed | PASS (bytes installer, rejeições e rollback) |
| 2 | crate Tauri: `cargo fmt --check`, `clippy -D warnings`, `cargo test --locked` | fmt/clippy limpos; `--lib` 24 passed + integração 6/3/2/6 | PASS (embedded install sem payload dir, override vence, override inválido falha, wiring default, assets SVG, rollback) |
| 3 | crate fmt/clippy | fmt ok; `No issues found` | PASS |
| 4 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py'` | `Ran 18 tests ... OK` | PASS (extensão inalterada) |
| 5 | `bash scripts/ci/nemo_overlay_validate.sh` | `NEMO_OVERLAY_VALIDATE: PASS`, `EXIT=0`; contagens fresh/expired/swap/noext inalteradas | PASS |
| 6 | `bash verify.sh` (head `c47f4f8`) + crate Tauri | `EXIT=0`; `verify: PASS`; 54 e2e; `secrets-hygiene: PASS (734)`; crate `cargo test` 97 passed em 13 suítes | PASS |
| 7 | Build sem `shell_integration/nautilus/` (mutação: mover o diretório e `cargo check`) | `error: couldn't read .../rclone-unavailable.svg`; `EXIT=101` | PASS: falha em compile time |
| 8 | Ciclo 090: crate Tauri (`fmt --check`, `clippy -D warnings`, `cargo test --locked`) + `bash verify.sh` no head `527bed9` | `fmt=0 clippy=0 test=0`; `verify: PASS EXIT=0`; 54 e2e; `secrets-hygiene: PASS (794, 0 findings)` | PASS |

## Validações de computer use (ciclo 089)

- **Pasta grande (10k arquivos), Nemo sob Xvfb, sandbox**: janela pronta em **11.531 ms com a extensão** e **8.881 ms sem a extensão**; sem traceback; a captura não mostrou pixels de emblema nas posições analisadas (os dois arquivos com badge podem estar fora da área renderizada ou a captura ocorreu antes da pintura). Registrado como `[EV]` de tempo de abertura e `[NV]` para a percepção de fluidez/emblema na pasta grande; a contagem de syscalls é provada pelo teste de throttle.
- **Nautilus 4.1 (Xvfb + dbus privado, 2026-12-10)**: a janela renderizou a pasta de teste correta (OCR do caminho e dos dois arquivos). Uma sonda temporária de `InfoProvider` (fora do produto) provou que o Nautilus **carrega e chama** `update_file_info` e aceita `add_emblem("rclone-remote")` sem erro. Mesmo assim, **0 pixels** dos emblemas apareceram na captura — inclusive para o emblema adicionado pela sonda. Conclusão `[EV]`: o carregamento do provider funciona; o **desenho do emblema no Nautilus 4.1 neste ambiente** não foi observado (`[NV]`/possivelmente não renderizado pela view/tema). A extensão do produto não foi acusada de falha; a sonda foi removida e a original restaurada.
- **Caja real (host)**: `python3-caja` (loader) não instalado; runtime no host `[NV]`; ver sandbox abaixo.
- **Loader do host ausente**: não simulável sem remover o pacote do sistema; o teste cobre "sem a nossa extensão" (degradação), não "sem o loader".

## Validação de entrega real (ciclo 090)

### Deb real com payload embutido — `[EV]`

- **Artefato**: `deb-bundle` da CI, run 48622994547 (push em `dev @ ab8e411`), `rclone-desktop-integration_0.0.1-alpha_amd64.deb`; o binário `/usr/bin/rclone-desktop` contém `InfoProvider` (payload compilado).
- **Ambiente**: container Ubuntu 24.04 descartável; app real sob Xvfb 1920×1400, **sem `RCLONE_OVERLAY_PAYLOAD_DIR`**, HOME vazio.
- **Ação**: OCR localizou o grupo “Nautilus / Nemo / Caja (extensão Python)” e clicou em **Ativar** (1541,1328).
- **Resultado**: exatamente **9 arquivos** instalados —
  `caja-python/extensions/rclone_overlay.py`, `nautilus-python/extensions/rclone_overlay.py`, `nemo-python/extensions/rclone_overlay.py`
  e os 6 `icons/hicolor/scalable/apps/rclone-*.svg`; o script instalado contém `InfoProvider`.
- **Nemo** com projeção ADR 0005 real: `remote` **284 px** (bbox 241,155–264,178), `ok` **337 px** (365,155–388,178), `syncing` **282 px** (489,155–512,178); sem traceback (só avisos GVFS); total 331 s.
- **Transcrição**: `scripts/ci/deb_overlay_probe.sh` (opt-in, containerizado) reproduz o roteiro. Script do repo executado em 2026-12-10T20:08:47Z: `PASS deb_overlay_probe nine_files=9` (clique OCR 1541,1328; Nemo 284/337/282 px) e captura **inspecionada visualmente** com os três emblemas presentes.

### Caja em sandbox descartável — `[EV]`

- **Ambiente**: Ubuntu 24.04, `python3-caja`, typelib `Caja 2.0`, loader `libcaja-python.so`; Xvfb + dbus privado.
- **Com a extensão**: `remote` **155 px** (bbox 250,121–267,138), `ok` **177 px** (411,121–428,138), `syncing` **154 px** (572,121–589,138); sem traceback.
- **Controle sem a extensão**: **0 px** das três cores; os mesmos 6 avisos `GLib-GIO-CRITICAL` (symlink-target/sort-order) aparecem — são do Caja no ambiente, não da extensão.
- **Transcrição**: `scripts/ci/caja_overlay_validate.sh` (opt-in, containerizado; `EXT=0` é o controle). Script do repo executado em 2026-12-10T20:02:34Z: `PASS caja_overlay_validate ext=1` (155/177/154 px, bbox idênticos).

### Inspeção visual direta (ciclo 090) — método primário

As capturas foram **visualizadas diretamente** (modelo com visão, via leitura
da imagem), não apenas contadas por cor:

- **Nemo (deb real, `/tmp/deb-ui-lab/out/nshot.png`)**: janela do Nemo em
  `tmp/w/demo` com três arquivos em grade. `a-remote.txt` exibe um círculo
  **azul-claro com uma nuvem branca** sobreposto ao canto inferior direito do
  ícone de documento; `b-ok.txt`, um círculo **verde com um visto branco**;
  `c-syncing.txt`, um círculo **azul-escuro com setas circulares brancas de
  sincronização**. Os três emblemas são distintos entre si e estão apenas nos
  arquivos projetados.
- **Caja com a extensão (`/tmp/caja-lab/out/shot.png`)**: mesma pasta e mesmos
  três arquivos, com os mesmos três emblemas (nuvem azul, visto verde,
  sincronização azul), aqui posicionados no canto superior direito de cada
  ícone de documento.
- **Caja sem a extensão — controle (`/tmp/caja-lab/out/shot-noext.png`)**:
  janela idêntica, porém os três arquivos aparecem como **documentos em branco,
  sem nenhum círculo colorido**. A ausência visual no controle prova que os
  emblemas vêm da extensão do produto, não do tema do gerenciador.

A contagem exata de pixels registrada acima é apenas corroboração automática
dos mesmos screenshots; a presença/ausência **observada visualmente** é a
evidência aceita para o R4.

### Nautilus em sandbox descartável — provider-only `[EV]`/`[NV]`

- **Ambiente**: Ubuntu 24.04 descartável, Nautilus 46, pacote `python3-nautilus` (4.0-1build4), loader `/usr/lib/x86_64-linux-gnu/nautilus/extensions-4/libnautilus-python.so`, typelib `Nautilus 4.0`; Xvfb + dbus privado; extensão e projeção ADR 0005 reais.
- **Inspeção visual direta da captura**: janela “Files” em `Ubuntu / tmp / w / demo` com os três arquivos; **nenhum emblema colorido desenhado** — cada documento exibe apenas um pequeno glifo cinza de imagem ausente no canto superior direito, idêntico nos três arquivos (recorte ampliado inspecionado).
- **Variante testada**: segunda rodada com os ícones também em `scalable/emblems`, `index.theme` local copiado do hicolor do sistema e `gtk-update-icon-cache` — resultado **visual idêntico**, sem emblemas coloridos.
- **Falhas de lab corrigidas no caminho** (não do produto): nome do pacote (`nautilus-python` inexistente; correto `python3-nautilus`), diretório do loader (`extensions-4`, não `extensions-4.0`) e timeout de `apt` (480 s com recommends; resolvido com `--no-install-recommends`).
- **Conclusão**: carregamento/chamada do `InfoProvider` `[EV]` (sonda do host + loader/typelib do sandbox); **desenho do emblema no Nautilus `[NV]`** — o compromisso visual do produto é **Nemo + Caja**, e o painel diz isso. Mecanismo do não-desenho não provado (hipóteses não testadas: raster PNG em tamanhos de emblema, mudanças do GTK4/Nautillus 46).
- **Transcrição**: `scripts/ci/nautilus_overlay_validate.sh` (opt-in, containerizado) é um tripwire: passa enquanto o comportamento observado se mantiver e falha se o Nautilus passar a desenhar os emblemas. Script do repo executado em 2026-12-10T19:58:48Z: `PASS nautilus_overlay_validate observed-no-draw` (0 px nas três cores).
