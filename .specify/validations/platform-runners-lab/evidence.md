# Evidência — probe de runners Windows/macOS (venue R$0)

Run: [49116432639](https://github.com/lfgranja/rclone-desktop-integration/actions/runs/49116432639) (push em `feature/150-platform-probe` @ `25c09c4`, 2026-12-13T13:38Z, conclusão **failure** nos 2 jobs — resultado do probe, não do gate principal). Custo: runners standard em repo público (gratuitos pela doc de billing do GitHub).

| Plataforma | Resultado | Detalhe observado |
|---|---|---|
| `macos-latest` | **compila e roda**; 79 passed / 1 failed (`rclone-infra --lib`) | Falha única: `overlays::broker::tests::socket_server_answers_and_cleans_up` — panic `broker serves: Unavailable` (`broker.rs:836`). Hipótese `[INF]`: limite de 104 bytes do `sun_path` no macOS vs caminho do `tempfile` do runner (`/var/folders/…/T/.tmpXXXXXX/runtime/rclone-desktop-integration/broker.sock`) — o `serve` falha ao bindar; causa-raiz a confirmar em ciclo de fix |
| `windows-latest` | **não compila** | Erros concentrados em APIs só-Unix não gated: `overlays/broker.rs` (10 refs: `std::os::unix` em imports/uso), `storage/secure_file.rs` (5: `DirBuilder::mode`, `Permissions::from_mode`, `Metadata::ino/mode`) e `overlays/setup.rs` (4). Portabilidade Windows = trabalho de `cfg`/equivalentes, fora do escopo do probe |

**Leitura:** a venue funciona e é gratuita — o probe executou nas duas plataformas em ~1min. O que ele mediu: **macOS está a 1 teste do verde na suíte `--lib` executada** (broker/sun_path; o `cargo test` parou na falha, então as suítes de integração seguintes do infra não rodaram nesse run); **Windows precisa de uma camada de portabilidade** nas três áreas acima antes de compilar. Nenhum dos dois bloqueia o gate Linux/Tauri existente; os achados alimentam o backlog P2 multiplataforma com causa-raiz localizada.

**Resíduos `[NV]` que esta evidência NÃO cobre:** app Tauri nessas plataformas, overlays Explorer/Finder Sync (inexistentes), runtime além de `cargo test`, runners maiores/pagos (fora da política R$0).
