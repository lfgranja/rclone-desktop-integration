# Tasks — Nautilus emblems via sized PNG icons

- [x] **T001**: gerar os 24 PNGs (`png/<size>/rclone-*.png`) dos SVGs com `rsvg-convert` e registrar o comando na evidência
- [x] **T002**: infra — constantes de tamanhos/chaves PNG e `png_icon_dirs` em `PythonOverlayInstallPaths`
- [x] **T003**: infra — validação e escrita dos PNGs nos instaladores por caminho e por bytes (rollback único)
- [x] **T004**: infra — uninstall remove PNGs sempre + diretórios sized vazios; retenção de SVGs inalterada
- [x] **T005**: tauri — constantes embutidas dos 24 PNGs, completude do override estendida e montagem do payload por caminho
- [x] **T006**: extensão — remover o guard do ciclo 091 e atualizar os testes Python (Nautilus volta a pintar)
- [x] **T007**: painel/README/labs — texto honesto, lab do Nautilus positivo, contagens do probe do deb (57 arquivos)
- [x] **T008**: gate completo (root + crate), labs Nemo/Caja/Nautilus, evidência pinada no head e PR com tríade
