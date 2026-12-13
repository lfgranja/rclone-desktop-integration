# Roteiro — labs de cópia nos dois managers (T012 da spec 006)

**Escopo:** T012 fecha a spec 006 — labs opt-in do verbo `DOWNLOAD_COPY` ("Baixar cópia para…") nos dois managers, sobre os labs de menu existentes (spec 005): Nautilus em container Ubuntu 24.04 e Dolphin em container Fedora 45, ambos headless (Xvfb) contra broker fake com respostas enlatadas; o destino é escolhido no app (nunca via plugin), então o lab prova o **contrato de menu→broker→`PICKER_REQUIRED`**, não a cópia de arquivo em si (coberta pelos testes do broker/picker, T002/T007/T011).
**Executores:** `scripts/ci/nautilus_menu_validate.sh`, `scripts/ci/dolphin_menu_validate.sh` (opt-in, fora do `verify.sh`).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Broker fake anuncia `DOWNLOAD_COPY enabled` e responde `PICKER_REQUIRED` | Item de menu habilitado nos dois managers | Sim |
| 2 | Nautilus: menu do arquivo mostra "Baixar cópia para…" (OCR) e o clique (OCR-located) chega ao broker | `REQ DOWNLOAD_COPY` no log; screenshot do menu | Sim |
| 3 | Dolphin: idem em estágio próprio (launch fresco; reabertura de menu não resserve itens do plugin — achado do ciclo) | `REQ DOWNLOAD_COPY` no log; screenshot do menu | Sim |
| 4 | Porta negativas intactas: sem broker, nenhum item lite aparece | OCR sem "Atualizar"/itens | Sim |
| 5 | Gate completo no head: `verify.sh` (raiz) + checks do crate Tauri (check/fmt/clippy/test) | PASS nos dois | Sim |

**Rollback:** reverter o PR (labs voltam ao comportamento dos ciclos 105/106; nenhum produto muda).
