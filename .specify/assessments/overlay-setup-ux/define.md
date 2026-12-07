# Define: Ativação de integrações na instalação/primeira execução

- **Slug**: overlay-setup-ux
- **Stage**: define (após `intake.md`/`research.md`)
- **Inputs**: `[EV]` baseline local e `[EXT]` frentes A–D em `research.md`; `specs/001-rclone-desktop-integration/spec.md` (FR-005–FR-007); ADR 0005; assess `overlay-integrations` (decisões por plataforma); constituição v1.3.0.

## Problema (uma frase)

O usuário não tem como descobrir, escolher e ativar as integrações de shell que fazem sentido na sua máquina: hoje o app não instala nada, não pergunta nada e não conhece os hosts instalados, enquanto a instalação manual exige copiar arquivos e variar `QT_PLUGIN_PATH` conforme a distro.

## Quem usa

- **Pessoa em desktop Linux** (primeiro caso: KDE/Dolphin; depois família GNOME). Precisa ver o que existe, ligar o que quer e desligar depois.
- **Pessoa em Windows/macOS**: o mecanismo é diferente e o custo de distribuição é maior; decisões anteriores já os puseram em DEFER. A UX deve ser a mesma, mas a implementação é futura.
- **Pessoa em máquina multiusuário**: a escolha é por usuário; a integração nunca deve exigir admin do sistema inteiro.
- **Mantenedor do projeto**: precisa de um caminho de distribuição sustentável (sem backend, sem receita), que não multiplique canais de atualização.

## Goals (resultados observáveis)

- **G1 — Detectar honestamente**: numa máquina real, a UI mostra apenas gerenciadores presentes, em três eixos (instalado, rodando, extensível), com o motivo concreto quando presente mas não utilizável (pacote hospedeiro ausente, Flatpak, ABI, `QT_PLUGIN_PATH`, extensão do SO desabilitada). Nunca promete o que o host não carrega.
- **G2 — Consentir explicitamente**: nada é instalado sem ação do usuário; cada integração é um toggle individual, default desligado, reversível, com "Pular" sempre disponível e a seção reabrível em Settings.
- **G3 — Aprovisionar de forma verificável**: o payload vai embarcado (funciona offline); o registro por host é feito por usuário quando o host permite. Download em runtime só existiria com manifesto assinado e chave fixada no app — nunca hash servido pelo mesmo canal nem TOFU.
- **G4 — Refletir no painel (presença, não prova de carga)**: o aviso do FR-007 segue o **mecanismo detectado** (plugin presente num diretório pesquisado) e volta quando é desligado; ele pode sumir mesmo que o shell não carregue o plugin (Fedora sem `QT_PLUGIN_PATH`, ABI) — limitação documentada em `capability.rs`. A projeção continua expirando por TTL.
- **G5 — Não tocar o que é do SO**: sem `sudo`, sem alterar configuração do gerenciador, sem reiniciar o gerenciador à força; quando o SO exige consentimento próprio (macOS), explicar e abrir a tela.
- **G6 — Contrato de versão**: plugin e app declaram faixa de schema/versão suportada; mismatch é mensagem clara, não degradação silenciosa.

## Non-goals

- Wizard obrigatório de primeira execução (KDE HIG proíbe perguntar preferências opcionais nele).
- Instalar silenciosamente qualquer extensão ou ativá-la por default.
- Pedir `sudo`/elevação para instalar extensão; ou instalar no sistema (`/usr/share`, HKLM) por padrão.
- Baixar binários sem verificação criptográfica de autenticidade.
- Implementar agora Windows/macOS/Android além do que o assess anterior decidiu (DEFER/P4).
- Mudar o modelo canônico, o contrato de status, o painel visual ou a projeção (ADR 0005).
- Criar novo armazenamento persistente sem ADR (a memória de “dispensado” não cabe nas 6 chaves de `Preference`).

## Restrições herdadas

| Restrição | Fonte | Consequência |
|---|---|---|
| `StateStore` grava só `Preference` (6 chaves) | constituição VII; ADR 0002 | Estado por item = presença do plugin no disco; memória de “dispensado” exige ADR ou fica de fora da v1 |
| Sem segredo/IPC inseguro | FR-012 | manifestos assinados, sem token em URL |
| Sem bloqueio síncrono na pintura | FR-004 | instalação/registro fora do callback do shell |
| Extension nunca consulta RC | FR-001 | continua lendo só a projeção |
| FR-007: sem mecanismo, aviso e painel funcional | spec | desligar = aviso volta, nada quebra |
| Licença: app MIT, plugins GPL | Frente B8 | plugin é arquivo/processo separado, nunca linkado |

## Riscos carregados

- Extensão in-process pode derrubar o gerenciador (Nautilus/Python, Explorer/COM): têmpera mínima + toggle de emergência.
- ABI/churn: KF6, Nautilus 43/49, sequoia/tahoe, Win11; pacote da distro ou recompilação é o padrão maduro.
- Custo recorrente macOS (US$ 99/ano) e HKLM/11 slots no Windows: já em DEFER pelo assess anterior.
- Canibalização de foco: o produto robusto é o mount como pasta; overlay é conveniência visual.

## Critérios de aceite da fatia mínima (quando implementar)

1. Em Fedora KDE com Dolphin instalado e `QT_PLUGIN_PATH` unset: a tela lista Dolphin com o motivo “diretório de plugins de usuário não está no caminho” e oferece “Ativar mesmo assim” (instala e explica a variável) ou “Configurar caminho”. Após “Ativar mesmo assim”, o aviso do FR-007 some (detecção por presença), mas a tela continua mostrando o aviso de que o Dolphin pode não carregar até `QT_PLUGIN_PATH` ser definido.
2. Em máquina sem nenhum gerenciador suportado: a tela mostra “nenhum detectado” com os nomes checados, sem toggle falso.
3. Ativar cria `.so` + ícones por usuário (`0700`/`0644`), desativar remove só o que é nosso, o aviso FR-007 acompanha, e a projeção expira por TTL.
4. Escolhas sobrevivem ao restart (o estado por item é o plugin no disco). “Pular” apenas recolhe a seção **nesta sessão**: sem nova persistência, a lista volta no próximo launch enquanto nada estiver instalado, por isso ela é **inline e dispensável** (não um modal) e a seção vive também em Settings. `Preference.overlay_enabled` hoje não é usado por nenhuma superfície; ele não ganha semântica de “já perguntei” sem mudança de spec/ADR.
5. Nada chama `sudo`; nenhum arquivo em `/usr`; nenhum processo novo; testes determinísticos (tempdir) para detecção/instalação/remoção.

## Perguntas que `shape`/`decide` devem fechar

1. Lista inline no first-run + Settings, ou Settings apenas? (HIG sugerem inline com “Pular”.)
2. Payload embarcado vs subpacote vs download: qual combinação por canal?
3. Como detectar extensibilidade sem inflar: binário + pacote hospedeiro + dirs de plugin + rodando?
4. O que exatamente é persistido e onde (plugin no disco; “dispensado” precisa de ADR?).
5. Ordem e limites: Dolphin agora; GNOME depois; Windows/macOS/Android herdam DEFER/P4.
