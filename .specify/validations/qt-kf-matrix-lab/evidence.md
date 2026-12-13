# Evidência — matriz Qt/KF em containers (venue R$0)

Executor: `scripts/ci/qt_kf_matrix_lab.sh` sobre o `dolphin_build.sh` existente, imagens públicas `fedora:44`/`fedora:45`, corrida iniciada em 2026-12-13T12:47:37Z e reexecutada após os fixes da ACR às 13:08:01Z com resultado idêntico (mesmos hashes; aviso `Qt_6.12` visível na saída do lab) (host Fedora 44, Docker disponível).

| Imagem | Qt6 (`qt6-qtbase`) | KF6 (`kf6-kio`) | Build | `rcloneoverlay.so` sha256 | `rcloneaction.so` sha256 |
|---|---|---|---|---|---|
| `fedora:44` (`15da97ed…`) | 6.11.3 | 6.32.0 | PASS | `ecba2853fc3b…` | `bc5a6b46d064…` |
| `fedora:45` (`a7d72ba2…`) | 6.12.1 | 6.33.0 | PASS | `c4a1578e83b7…` | `2abbd6ea422c…` |

Hashes completos no log da corrida (ver PR): fedora:44 `ecba2853…f49ae`/`bc5a6b46…608a5`; fedora:45 `c4a1578e…98e45`/`2abbd6ea…db6dd`. O hash do overlay da fedora:45 (`c4a1578e…`) é idêntico ao artefato do run CI 49040556254 (dolphin-build) — reprodutibilidade do build pinado confirmada [EV: artefato baixado e conferido na ACR do ciclo 149]. Resultado final do lab: `qt-kf-matrix-lab: PASS images=fedora:44 fedora:45`.

**Achado de compatibilidade (ldd no host, Qt 6.11.3):** o artefato construído na fedora:45 exige símbolos versionados `Qt_6.12` — `ldd` no host reporta `version 'Qt_6.12' not found`. Ou seja: **builds cruzados compilem nas duas versões, mas o binário da fedora:45 não carrega num runtime Qt < 6.12**. O artefato da fedora:44 não emitiu esse aviso no mesmo host. Implicação registrada: o `.deb` atual empacota o build fedora:45 (CI pinado); usuários em Qt/KF mais antigos podem não carregar o plugin — mitigação (build na versão mais antiga suportada ou matriz de runtime) é decisão futura, fora do escopo deste lab.

**Resíduos `[NV]` que esta evidência NÃO cobre:** carregamento em runtime dentro do Dolphin GUI em cada versão (labs containerizados de menu existentes cobrem a perna atual), outras distros além de Fedora (Debian/Arch via `QT_KF_MATRIX_IMAGES` futuro), hardware variado.
