# Concept: Ações de gerenciador sobre mounts rclone no Linux

- **Slug**: drive-parity-rclone
- **Created**: 2026-12-11
- **Recommended option**: B — Ações lite via broker local, canal in-process plugin→app (estreita; iteração 2)

## Options

### Option A — Status-only (não fazer nada novo)

- **Sketch**: manter o observatório como está — painel completo + emblemas provados em sandbox no Dolphin/Nautilus/Nemo/Caja. Nenhuma ação nova no gerenciador; quem precisa agir usa painel, CLI ou a GUI web do rclone.
- **Appetite**: small
- **Trade-offs**: zero risco novo, fronteira de produto intacta, honestidade FR-007 preservada; sacrifica a conveniência de agir sem trocar de ferramenta. É a opção que vários precedentes do ecossistema adotaram (estado dentro do app).
- **Rabbit holes**: nenhum técnico novo; o risco é de produto — usuários de FM seguirem sem o gesto direto.

### Option B — Ações lite via broker local

- **Sketch**: no menu de contexto do Dolphin e do Nautilus aparecem somente as ações que o mount/backend realmente sustenta — "atualizar listagem", "copiar link público" (quando o backend cria link e honra expiração), "baixar cópia para escolher onde" — executadas por um intermediário local do próprio app, nunca pelo plugin do gerenciador falando direto com credencial. O que o backend não sustenta simplesmente não aparece. _(redação da iteração 1; a revisão estreita da iteração 2 está ao fim)_
- **Appetite**: medium (budget, não estimativa)
- **Trade-offs**: entrega o gesto sem trocar de ferramenta e sem prometer pin/liberação/permissão inexistentes; exige desenhar o canal seguro menu→app (o plugin roda dentro do FM: nada de rede/credencial no caminho de montar o menu), conviver com restart/loader por manager e com a variância por backend ("suportado aqui, ausente ali" precisa ser visível, não silencioso).
- **Rabbit holes**: autoridade do intermediário (quem pode mandar executar o quê); estado stale logo após a ação até a projeção republicar; seleção grande virando rajada de operações; matriz de carga por manager×distro (loader ausente = ação some sem erro visível).

### Option C — Presença local gerida (pin/free/share por emulação)

- **Sketch**: completar a paridade com "sempre manter neste dispositivo", "liberar espaço" e "compartilhar com pessoa" construídos sobre o que há: ler arquivo para popular cache, limpar cache manualmente, links públicos e metadados de permissão por backend.
- **Appetite**: large (budget, não estimativa)
- **Trade-offs**: maximiza semelhança visual com OneDrive/Google Drive, mas cada ação troca a semântica prometida (pin sem garantia de retenção; liberar espaço sem primitiva por arquivo; compartilhar-pessoa inexistente); encosta no território já rejeitado de dono da réplica e multiplica riscos de corrupção de cache e de promessa falsa.
- **Rabbit holes**: dois processos sobre o mesmo cache; upload pendente perdido em "liberação" apressada; link público eterno vendido como compartilhamento; virar, na prática, um segundo motor de sincronização sem o orçamento dele.

## Recommendation

**Option B**, condicional: ela é a única que fecha dor observável (agir sem trocar de ferramenta sobre o que o mount já suporta) sem fabricar semântica. A condição é a pergunta herdada NC-2 — se o revisit de research não encontrar demanda observada além do operador, a Option A vence sem custo adicional, e B volta a ser refinamento inelegível. C é rejeitada como conceito: simula paridade onde falta primitiva.

## Fora do shape:

- Motor de sincronização contínuo (seletivo, pausa, conflitos) e serviços de conta (ACL por pessoa, versões, atividade, busca na nuvem, cota) — camadas de outro produto, fora mesmo da Option B.
- Pin com garantia de retenção e "liberar espaço" por arquivo como ações nomeadas — só reabrem com primitiva upstream real.
- Windows/macOS/Android, percentual no emblema, qualquer daemon permanente só para pintar estado.

## Assumptions to Validate

- Existe um canal menu→app que executa ações sem credencial em argv/plugin e sem consulta na hora de montar o menu (resposta sai de cache/projeção fresca) — a validar com spike por shell antes de especificar.
- Dá para saber, por backend, se link público/expiração são reais antes de mostrar a ação — e mostrar "não suportado" melhor que falhar calado.
- Após a ação, o estado no FM converge com o painel sem janela de mentira stale perceptível.
- Há consumidor externo para as ações lite (NC-2) — sem isso, B não tem valor que supere A.

## Iteração 2 — shape revisado (ciclo 101)

Option B fica **estreita e com canal nomeado** (evidência `sources/broker-shape.md`):

- **Canal**: plugins in-process voltados ao app (o padrão Nextcloud de socket local: menu pergunta ao app com cache, ativação envia só verbo+paths) — **não** servicemenus estáticos, cujo helper-por-clique não tem precedente shipped e não sustenta gating por estado.
- **Pré-condição honesta**: sem app aberto, o menu não aparece — a mesma vida que os emblemas já têm hoje (projeção com TTL). Nenhum daemon/tray novo entra no escopo.
- **Ações do go estreito**: somente "atualizar listagem" e "copiar link público" **sem promessa de expiração** (não há sinal upstream de que o backend honra `expire` — CL-13), ambas visíveis só quando o backend suporta, via cache de capacidades (nunca sonda RC na montagem do menu).
- "Baixar cópia para local escolhido" sai da Option B revisada (chooser por shell = rabbit hole próprio) e vira item DEFER separado.
- Assumptions restantes a validar no specify: runtime Wayland dos menus, mode owner-only do socket no Linux, janela stale pós-ação, transferência de demanda multi-superfície → Linux (CL-10 `[INF]`).
