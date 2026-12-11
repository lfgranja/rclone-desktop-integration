# Plan — Nautilus emblems via sized PNG icons

**Spec**: `specs/004-nautilus-emblem-rendering/spec.md` · **Assess**: `.specify/assessments/nautilus-emblem-rendering/decision.md` (go)

## Desenho

- `libs/infra/src/overlays/setup.rs`:
  - `PYTHON_PNG_SIZES = ["16x16","22x22","32x32","48x48"]`; chaves PNG = `<size>/<nome>.png` para os 6 nomes de `OVERLAY_ICON_FILES` trocando `.svg`→`.png` (24 chaves esperadas).
  - `PythonOverlayInstallPaths` ganha `png_icon_dirs: Vec<PathBuf>` (8 dirs `<size>/{emblems,apps}` sob `icons/hicolor`, ordem determinística tamanho→contexto).
  - `PythonOverlayPayload` e `PythonOverlayBytes` ganham o conjunto PNG; validação por conjunto exato (nomes conhecidos, não-vazio, completo) com os mesmos erros fixos.
  - Instaladores escrevem os PNGs dentro do mesmo closure de rollback (created-only); uninstall remove PNGs sempre + diretórios sized vazios, SVGs pela regra vigente.
- `apps/desktop/src-tauri/src/commands/overlay.rs`: constantes `include_bytes!` dos 24 PNGs a partir de `shell_integration/nautilus/png/<size>/`; `python_payload_is_complete` exige os 24 legíveis em `png/<size>/`.
- `shell_integration/nautilus/rclone_overlay.py`: remover guard/parâmetro `manager_namespace` (volta a assinatura pré-091); testes Python correspondentes.
- `shell_integration/nautilus/png/<size>/rclone-*.png`: gerados dos SVGs com `rsvg-convert` (comando na evidência).
- Frontend/labs: texto do painel, README da família, `nautilus_overlay_validate.sh` positivo, contagens do `deb_overlay_probe.sh` (33 arquivos).

## Fora de escopo

Bisseção de subconjunto mínimo; temas não-Adwaita; list view; qualquer mudança no Dolphin.
