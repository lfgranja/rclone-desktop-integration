# Evidence — payload Python embutido (ciclo 089)

- **Date**: 2026-12-10
- **Branch/worktree**: `feature/089-embed-overlay-payload` / `.specify/queue/worktrees/embed-overlay-payload`
- **Base**: `dev @ 3f2790f`
- **Head do PR**: `2029a64`; implementação em `c47f4f8` (gate completo executado nesse commit, árvore limpa; `2029a64` é delta documental)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --lib overlay` | 30 passed | PASS (bytes installer, rejeições e rollback) |
| 2 | crate Tauri: `cargo fmt --check`, `clippy -D warnings`, `cargo test --locked` | fmt/clippy limpos; `--lib` 24 passed + integração 6/3/2/6 | PASS (embedded install sem payload dir, override vence, override inválido falha, wiring default, assets SVG, rollback) |
| 3 | crate fmt/clippy | fmt ok; `No issues found` | PASS |
| 4 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py'` | `Ran 18 tests ... OK` | PASS (extensão inalterada) |
| 5 | `bash scripts/ci/nemo_overlay_validate.sh` | `NEMO_OVERLAY_VALIDATE: PASS`, `EXIT=0`; contagens fresh/expired/swap/noext inalteradas | PASS |
| 6 | `bash verify.sh` (head `c47f4f8`) + crate Tauri | `EXIT=0`; `verify: PASS`; 54 e2e; `secrets-hygiene: PASS (734)`; crate `cargo test` 97 passed em 13 suítes | PASS |
| 7 | Build sem `shell_integration/nautilus/` (mutação: mover o diretório e `cargo check`) | `error: couldn't read .../rclone-unavailable.svg`; `EXIT=101` | PASS: falha em compile time |

## Validações de computer use (ciclo 089)

- **Pasta grande (10k arquivos), Nemo sob Xvfb, sandbox**: janela pronta em **11.531 ms com a extensão** e **8.881 ms sem a extensão**; sem traceback; a captura não mostrou pixels de emblema nas posições analisadas (os dois arquivos com badge podem estar fora da área renderizada ou a captura ocorreu antes da pintura). Registrado como `[EV]` de tempo de abertura e `[NV]` para a percepção de fluidez/emblema na pasta grande; a contagem de syscalls é provada pelo teste de throttle.
- **Nautilus 4.1 (Xvfb + dbus privado, 2026-12-10)**: a janela renderizou a pasta de teste correta (OCR do caminho e dos dois arquivos). Uma sonda temporária de `InfoProvider` (fora do produto) provou que o Nautilus **carrega e chama** `update_file_info` e aceita `add_emblem("rclone-remote")` sem erro. Mesmo assim, **0 pixels** dos emblemas apareceram na captura — inclusive para o emblema adicionado pela sonda. Conclusão `[EV]`: o carregamento do provider funciona; o **desenho do emblema no Nautilus 4.1 neste ambiente** não foi observado (`[NV]`/possivelmente não renderizado pela view/tema). A extensão do produto não foi acusada de falha; a sonda foi removida e a original restaurada.
- **Caja real**: `python3-caja` (loader) não instalado; runtime `[NV]`.
- **Loader do host ausente**: não simulável sem remover o pacote do sistema; o teste cobre "sem a nossa extensão" (degradação), não "sem o loader".
