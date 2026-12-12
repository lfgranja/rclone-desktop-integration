# Concept: Paridade máxima honesta com OneDrive/Google Drive/Dropbox sobre as primitivas reais do rclone

- **Slug**: max-parity-experience-rclone
- **Created**: 2026-12-12
- **Recommended option**: Option B — Paridade máxima honesta sobre primitivas reais, em fases Linux → plataformas

## Options

### Option A — Manter o lite entregue (do-nothing)
- **Sketch**: o usuário continua vendo emblemas de status nos quatro gerenciadores Linux e executando apenas atualizar listagem e copiar link público gated; todo o resto continua em painel restrito, CLI ou web do provedor, com os workarounds atuais de cache.
- **Appetite**: small (zero incremento; só manutenção do shipped).
- **Trade-offs**: ganha custo zero e nenhuma superfície nova para manter; sacrifica toda a fricção nomeada no problema (troca de contexto, wipe manual, flags artesanais) exatamente onde já existe primitiva real para agir com segurança. Risco principal: o vocabulário familiar continua ausente e o usuário conclui, pelo silêncio da UI, que o backend não suporta nem o que suporta.
- **Rabbit holes**: nenhum técnico novo; o buraco é de produto — cada mês sem as ações com primitiva reforça o workaround manual como regime permanente.

### Option B — Paridade máxima honesta sobre primitivas reais, em fases (RECOMMENDED)
- **Sketch**: o usuário passa a agir, na mesma superfície de hoje, sobre tudo o que o backend prova suportar — copiar um arquivo para um lugar escolhido pelo menu do gerenciador; acompanhar transferências e trabalhos do remote no painel (com parar rotulado como parar, nunca como pausar); ver cota/uso quando o backend expõe; mexer em lixeira quando o backend expõe limpeza/restauração; gerar link com validade somente quando o backend prova honrá-la. Cada plataforma nova (Explorer, Finder Sync, SAF) entra depois, com assess e venue próprios, reusando a mesma projeção e o mesmo broker como desenho — nunca uma sonda de rede na abertura do menu e nunca um rótulo além da primitiva.
- **Appetite**: large como budget total do programa, executado em fatias medium/small por fase (Linux primeiro; cada plataforma é fase própria com venue).
- **Trade-offs**: ganha a quase totalidade da experiência *honest* de OneDrive/Drive/Dropbox que o rclone sustenta — presença, progresso, ações destrutivas seguras, cota, lixeira onde houver — dentro das fronteiras vigentes (sem conta, sem motor próprio, sem credencial fora do app); sacrifica a promessa literal de 100%: pin, liberar-espaço e share por pessoa ficam fora porque o backend não os tem, e dizê-lo na UI é parte do comportamento. Riscos: matriz por backend (cada feature é por fornecedor), chooser de download por shell a provar, e multiplicação de manutenção por plataforma (mitigada pelo faseamento por venue).
- **Rabbit holes**: chooser nativo por shell (pode virar subsistema próprio); endpoints de jobs/stats sobre o daemon que o produto realmente usa (o status por arquivo já depende de contrato fork — a specify deve provar cada endpoint no daemon-alvo, não só na doc); matriz de features por backend virar suporte infinito se cada fornecedor virar uma fase.

### Option C — Cliente de sync integral (posse do motor)
- **Sketch**: o aplicativo deixa de observar um mount alheio e passa a ser o dono da réplica: registra sync root próprio em cada SO, hidrata sob demanda, mantém conta/identidade, resolve conflitos, expõe pin/liberação/share com semântica própria e funciona sem app aberto via serviço residente.
- **Appetite**: large (meses, e na prática um produto novo).
- **Trade-offs**: é a única rota que entrega a paridade literal tipo CFAPI/File Provider — o histórico mostra fornecedores entregando paridade real exatamente quando possuem o sync root; em troca, abandona a fronteira do satélite (estado operacional no rclone, sem conta/backend/daemon), exige emenda constitucional e multiplica custo de manutenção por plataforma sem a receita que sustenta os equivalentes comerciais. Risco dominante: virar um segundo rclone pior mantido, com autoridade de credencial total ampliada a cada verbo novo.
- **Rabbit holes**: tudo — motor de sync robusto, conta, permissões, distribuição/assinatura por SO, e a substituição do produto shipped que hoje funciona.

## Recommendation

Recomendo a **Option B**. Ela é a única opção que fecha as goals do problema sem violar constraints: elimina troca de contexto e workarounds exatamente onde há primitiva nomeada e provada (cópia, jobs/stats, cota gated, lixeira gated, expiração só provada), mantém a promessa visível igual à semântica do backend (zero simulação), preserva o desenho shipped que já prova credencial contida e menu barato, e trata cada plataforma como fase com venue em vez de promessa. A Option A deixa primitiva real sem uso; a Option C troca o produto por outro para perseguir os itens que, mesmo assim, o backend não sustenta (pin por arquivo e share por pessoa não nascem de CFAPI nenhum — nascem de ser dono da conta, que é a fronteira rejeitada). O teto honesto fica nomeado: items sem primitiva ficam fora, com o motivo visível no escopo, nunca maquiados.

## Fora do shape (Out of Scope da recomendada)

- Pin "sempre neste dispositivo", liberar-espaço/evict por arquivo, share por pessoa/senha, link com expiração não provada pelo backend.
- Pausa/retomada de transferências e qualquer rótulo que chame parar de pausar.
- Motor de sync contínuo operado pela GUI, seleção de pastas como produto, resolução de conflitos como experiência própria.
- Conta/login, busca indexada em nuvem, web app, colaboração, notificações como serviço, telemetria.
- Daemon/tray mantendo menu com o app fechado; credencial ou sonda de rede fora do app/processo do gerenciador.
- Versões/atividade/lixeira genéricas onde o backend não expuser list/restore — só o recorte gated por feature, se a specify provar por backend.
- Percentual numérico dentro do emblema (número continua no painel).

## Assumptions to Validate

- O chooser de destino para cópia é viável por shell (Dolphin/Nautilus primeiro) dentro do orçamento de menu — spike antes de qualquer compromisso de UX.
- Cada endpoint novo (copyfile, jobs/stats, about, cleanup/untrash, expire) se comporta no daemon que o produto realmente serve, por backend usado — provar no `rcd` real por backend, não só na doc.
- A matriz de features por backend (About/CleanUp/PublicLink/expire) é enumerável via `fsinfo` a ponto de o gating nunca precisar sondar rede nem adivinhar.
- Há sinal de demanda pós-release mensurável sem telemetria (issues/fóruns/labs) para priorizar fases — premissa do operador declarada, nunca disfarçada de medição.
- Existe venue Windows, macOS e Android (SO ou emulador/device + toolchain + distribuição) para as fases de plataforma; sem ela, a fase não começa.
- O contrato de status (fork hoje; upstream `[NV]`) continua respondendo por arquivo nas superfícies novas sem congelar o parser no fork.
