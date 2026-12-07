# Decision: Ativação de integrações na instalação/primeira execução

- **Slug**: overlay-setup-ux
- **Decided**: 2026-12-07
- **Veredito: go** — para a fatia mínima (lista de integrações no primeiro run + Settings, detecção multi-sinal, instalação/remoção per-user do Dolphin); os demais hosts mantêm os vereditos do assess #274 (Nautilus/Nemo/Caja e Thunar/PCManFM **ADAPT** sequenciados; Windows/macOS **DEFER**; Android **ADAPT** como P4)
- **Artifacts reviewed**: intake.md (sim) | research.md (sim) | define.md (sim) | shape.md (sim)

## Decisões por proposta

| # | Proposta | Veredito | Justificativa sintética | Próximo passo / gatilho |
|---|---|---|---|---|
| 1 | **Perguntar no instalador** quais integrações ativar | **ADAPT** | Instaladores de pacote (apt/dnf/msi) são silenciosos; onde há instalador interativo/feature (MSI, subpacotes) a escolha cabe, mas não é o momento confiável no Linux. | Subpacotes por gerenciador (padrão Nextcloud) e feature opcional do MSI quando Windows retomar. |
| 2 | **Perguntar na primeira execução** (lista inline) | **ADOPT** | HIG de KDE/GNOME/Apple/Microsoft pedem opt-in, opcional e pulável; pCloud/Syncthing Tray mostram o padrão lista+toggle; exige reinício do gerenciador ser avisado. | Implementar a tela com detecção, toggles, “Pular” e seção permanente em Settings. |
| 3 | Wizard obrigatório de first-run | **AVOID** | KDE HIG proíbe perguntar preferências opcionais em wizard; rclone opera sem integração. | Nunca bloquear o app por integração. |
| 4 | **Detectar no computador atual** | **ADOPT** | Quatro sinais complementares (binário, pacote hospedeiro, dirs de plugin, rodando) e três eixos (instalado/rodando/extensível); Flatpak e ABI são motivos concretos. | Implementar `overlay_availability` por gerenciador com motivo nomeado. |
| 5 | **Embarcar os plugins (offline)** | **ADOPT** | Funciona em air-gapped; é o único jeito no macOS (appex no bundle); evita supply-chain de binário. Payload no pacote + registro por host. | Empacotar payload; deb/rpm como subpacote/Recommends; Flatpak extension; snap content. |
| 6 | **Baixar na hora dos releases do GitHub** | **DEFER** | GitHub Releases é canal mutável sem autenticidade por si; exigiria manifesto assinado + chave fixada + hash antes de carregar; o webgui do rclone mostra o anti-padrão. Nenhuma necessidade medida na v1. | Só com manifesto assinado, chave embutida e razão medida (ex.: canal sem subpacote). |
| 7 | **Instalar por usuário, sem root** | **ADOPT** | Dirs de usuário (`~/.local/share/...`) são o padrão no Linux; macOS/Windows exigem consentimento do SO em tela separada. | Implementar cópia/remoção per-user; nunca `sudo`. |
| 8 | Instalar tudo que for detectado por padrão | **REJECT** | Extensão roda no processo do gerenciador; consentimento é princípio; multiusuário. | Default desligado, opt-in por item. |
| 9 | **Lembrar a escolha e re-detectar em silêncio** | **ADAPT** | Estado por item = plugin no disco; “Pular” vale a sessão (a seção é inline/dispensável e volta no launch seguinte até algo ser instalado, sem modal); re-pergunta só se ambiente mudar materialmente ou em Settings. Memória de “dispensado” entre launches exigiria 2º store → DEFER até ADR; `overlay_enabled` não é reaproveitado sem mudança de spec. | Implementar sem nova chave; ADR se quiser lembrar o dismiss. |
| 10 | Re-perguntar automaticamente quando um novo gerenciador aparecer | **DEFER** | Nenhum precedente documentado implementa; watcher de ambiente é custo sem demanda medida. | Re-detectar ao abrir Settings; watcher só com demanda. |
| 11 | **Windows Explorer overlay** | **DEFER** (3a **AVOID** COM clássico; 3b **REJECT** CFAPI) | Herda o assess `overlay-integrations`: HKLM, 11 slots, crash in-process; CFAPI é outro produto. | Reabrir só com instalador assinado sustentável. |
| 12 | **macOS FinderSync** | **DEFER** | Herda: appex + US$ 99/ano + QA por versão; sem sponsor/Mac. | Gatilhos do assess anterior. |
| 13a | **Android** — `DocumentsProvider` (SAF) | **ADAPT** (mantido do #274; sequenciado como P4) | É a integração real do Android; toolchain/emulador ausentes neste host. | Story P4 própria. |
| 13b | **iOS** — File Provider como produto | **REJECT** (mantido do #274) | US$ 99/ano, Mac, provisioning; open-source sem backend não distribui. | Só com backend + sponsor. |
| 14 | **Mount como pasta** (alternativa mais robusta) | **ADOPT** (já é o produto) | RcloneView/Mountain Duck mostram que montar/embutir é o caminho robusto; overlay é conveniência. | Manter o painel/mount como núcleo; integração como extra. |
| 15 | Ativação lazy no ponto de uso (menu “mostrar no gerenciador”) | **ADAPT** (fase 2) | Precedente SeaDrive/Google Drive; complementa a lista sem substituí-la. | Só depois da lista funcionar. |

## Decisões transversais

| Tema | Veredito | Motivo |
|---|---|---|
| Detecção reporta “instalado” ≠ “funcionando” | **ADOPT** | Documentado: Fedora exige `QT_PLUGIN_PATH`, Flatpak/ABI/HKLM mudam o resultado. |
| Download de binário sem assinatura com chave fixada | **REJECT** | HTTPS+hash do mesmo canal não autentica. |
| Novo store persistente escondido | **REJECT** na v1 | Constituição VII; requer ADR explícita. |
| Sudo/elevação para instalar extensão | **REJECT** | Per-user é suficiente no Linux; SO consente o resto. |
| Reiniciar gerenciador à força | **REJECT** | Avisar e deixar o usuário reiniciar. |

## Scorecard

| Critério | Nota | Justificativa |
|---|---|---|
| Validade do problema | strong | Não há como ativar integrações sem passos manuais; usuário não descobre o que existe. |
| Força da evidência | adequate/strong | HIGs e precedentes primários por 4 frentes; comportamento de cada cliente em cada distro segue `[NV]`. |
| Valor vs inação | strong | Fecha o caminho entre o plugin existente e o usuário, sem prometer o que não carrega. |
| Viabilidade/escopo | adequate | Detecção+instalação Dolphin per-user é executável aqui; GNOME precisa de host/autorização; Windows/macOS DEFER. |
| Ajuste estratégico | strong | Preserva read-only, sem backend, sem root, sem novo estado operacional. |
| Postura de risco | adequate | Riscos nomeados com mitigação (crash in-process, ABI, slots, custo macOS, licença). |

## Racional

**Veredito: go para a fatia mínima.** O desenho vencedor é o mais barato que respeita os invariantes: detectar com sinais complementares, perguntar por lista inline opt-in (não wizard), instalar apenas no host detectado e por usuário, embarcar o payload e nunca baixar binário sem autenticidade. A proposta do operador é assim **adotada em parte** (pergunta + detecção + offline), **adaptada em parte** (instalador só onde faz sentido; sem memória persistente nova) e **adiada** onde o custo real está (download em runtime; Windows/macOS; re-pergunta automática).

## Se precisa de esclarecimento

Nenhum esclarecimento é necessário para o veredito. Autorizações que a implementação pedirá: instalar pacotes hospedeiros GNOME (ou usar outro host) para a fase 2; e ADR prévia se quiser persistir “dispensado”. Ambas são decisões do SWE, não bloqueiam a fatia Dolphin.
