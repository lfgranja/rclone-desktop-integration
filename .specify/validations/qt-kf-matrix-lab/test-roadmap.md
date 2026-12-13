# Roteiro — matriz Qt/KF em containers (venue R$0)

**Escopo:** decisão da entrevista SWE de 2026-12-13, Item 3 — venue R$0 já. O `[NV]` de compatibilidade Qt/KF do `.so` do Dolphin diz respeito a máquinas variadas; a primeira evidência executável sem hardware extra é **build cruzado**: as mesmas fontes compilando contra dois ambientes Qt6/KF6 distintos. Venue: containers Docker locais (imagens públicas `fedora:44`/`fedora:45`), via o `scripts/ci/dolphin_build.sh` existente (`FEDORA_IMAGE`).
**Executor:** `scripts/ci/qt_kf_matrix_lab.sh` (opt-in, fora do `verify.sh`).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Para cada imagem: `dolphin_build.sh` completo (dnf dev deps + cmake + build dos 2 `.so` + probe) | PASS com artefatos e `SHA256SUMS` | Sim |
| 2 | Registrar versão `qt6-qtbase`/`kf6-kio` da imagem (rpm no container) | Duas versões distintas documentadas | Sim |
| 3 | `ldd` dos artefatos (sonames Qt6/KF6) | Dependências coerentes por imagem | Sim |
| 4 | Comparar hashes entre imagens | Divergência/convergência registrada (informativo; build-id/compilador diferem por ambiente) | Sim |

**Fora de escopo (segue `[NV]`):** carregamento em runtime dentro do Dolphin GUI em cada versão (labs containerizados de menu já existentes cobrem a perna Fedora atual), hardware variado, outras distros (Debian/Arch) — matriz pode crescer via `QT_KF_MATRIX_IMAGES`.

**Rollback:** reverter o PR; lab não deixa estado (containers temporários removidos pelo `dolphin_build.sh`, artefatos em temp com trap de remoção).
