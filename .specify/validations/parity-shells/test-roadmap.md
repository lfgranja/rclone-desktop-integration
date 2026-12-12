# Test roadmap — parity-shells (ciclo 128, fatias T001-spike/T008/T009)

Escopo: item "Baixar cópia para…" nos dois gerenciadores — broker emite
`DOWNLOAD_COPY` (gateado: seleção única, não-raiz, backend conhecido em cache),
Dolphin (plugin C++ de ações) e Nautilus (`MenuProvider` Python) enviam só
verbo+paths e estacionam via broker (destino continua só no picker do app,
T007). Spike T001 fechado com evidência própria (`spike-t001.md` nesta pasta).
Superfície de usuário: item novo exercitável nos labs containerizados.

Pré-condições: worktree própria a partir de `origin/dev`; labs opt-in com
podman (venue declarada por lab); nenhum PNG de evidência commitado.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo fmt --check` + clippy `-D warnings` (raiz) | limpos | sim |
| 2 | `cargo nextest run -p rclone-domain -p rclone-infra --locked` | todos verdes (broker: item novo frio=false/primado=true) | sim |
| 3 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py'` | `Ran 32 tests` OK (pin do `verify.sh` atualizado na mesma fatia) | sim |
| 4 | Lab Nautilus: `SMOKE_OUT=… bash scripts/ci/nautilus_menu_validate.sh` (container) | PASS menu visível com broker / ausente sem; screenshots fora do git | sim |
| 5 | Lab Dolphin: `SMOKE_OUT=… bash scripts/ci/dolphin_menu_validate.sh` (container Fedora, build CMake do plugin) | PASS idem; prova também que o C++ novo compila | sim |
| 6 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS, exit 0 | sim |
| 7 | Tasks do spec 006 | T001/T008/T009 `[x]`; T007/T010+ inalteradas | sim |
| 8 | ACR independente (§6, contexto limpo) | veredito registrado no PR | sim |

Rollback: reverter o merge (broker volta a 2 itens; plugins ignoram o verbo novo).
