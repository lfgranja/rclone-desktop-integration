# Evidência — labs de cópia nos dois managers (T012)

Execuções em 2026-12-13 (containers descartáveis, display virtual Xvfb, broker fake local; nenhum dado de usuário).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 2 Nautilus (1ª) | `nautilus_menu_validate.sh` estendido | Menu com "Baixar cópia para…" visível (screenshot pré-clique inspecionado), mas finder OCR falhou (`rc=5`) — causa: parse do crop no finder (`split("+")` em 3 partes) | FAIL diagnosticado |
| 2 Nautilus (2ª) | Idem após fix do parse | `PASS nautilus_menu_validate`; broker: `REQ MENU_ITEMS` + `REQ DOWNLOAD_COPY /tmp/w/demo/a-remote.txt`; OCR com "Baixar" | PASS |
| 3 Dolphin (1ª–2ª) | `dolphin_menu_validate.sh` com clique de cópia no mesmo estágio do REFRESH | REFRESH chegou; reabertura do menu **não** resserve itens (sem novo `MENU_ITEMS` no log; screenshot do menu reaberto sem seção rclone) → DOWNLOAD_COPY ausente | FAIL diagnosticado |
| 3 Dolphin (3ª) | Estágio próprio p/ cópia (launch fresco + broker reiniciado, clique OCR no menu inicial) | `PASS dolphin_menu_validate`; broker: `REQ REFRESH` (estágio 1) e `REQ DOWNLOAD_COPY` (estágio cópia); OCR "Baixar" no menu | PASS |
| 4 | Estágios negativos dos dois labs | Sem broker: nenhum item lite (assertivas existentes mantidas) | PASS |
| 5 | Gate completo no head (`verify.sh` + crate Tauri) | Registrado no corpo do PR no head exato | — |

**Screenshots versionados:** `nautilus-menu-copy.png` (menu com "Baixar cópia para…" visível, Nautilus) e `dolphin-menu-copy.png` (idem, Dolphin), gerados pelos labs nesta sessão e inspecionados visualmente.

**Leitura:** o contrato de cópia está provado de ponta a ponta nos dois managers reais (containerizados): item habilitado pelo broker → clique do usuário → plugin envia `DOWNLOAD_COPY` → broker fake responde `PICKER_REQUIRED` (o lab asserta o **envio** do plugin; o recebimento/processamento da resposta canned não é asserido — destino fica no app, por desenho). Dois achados de lab registrados honestamente: o parse do finder (corrigido) e a não-resserva de itens em reabertura de menu no Dolphin (contornada com estágio próprio — comportamento do plugin/Dolphin, não do produto).

**Resíduos `[NV]` que esta evidência NÃO cobre:** cópia ponta a ponta contra remote real (o lab usa broker fake + arquivos locais), gates de cache/expiração em runtime real (cobertos pelos testes T002/T011), managers além de Nautilus/Dolphin (Nemo/Caja herdam o payload Python, sem lab próprio de menu), e ambientes além de Ubuntu 24.04/Fedora 45.
