# Idea Intake: Paridade OneDrive/Google Drive (Windows) para rclone no Linux

- **Slug**: drive-parity-rclone
- **Created**: 2026-12-11
- **Source**: pasted text (host/policy: N/A — sem URL na fonte; research autorizado pelo operador a buscar as URLs necessárias, ramo `confirmed-by-user`)
  - **Ficha da fonte**: S1 · título: comparativo RcloneDI × OneDrive/Google Drive (Dolphin/Nautilus) · autor/publisher: desconhecido (resposta anterior do agente, colada pelo operador) · data de publicação: desconhecido · idioma: pt-BR · capturado_em: 2026-12-11 · estado: ativa (texto na conversa) · natureza: resumo/notas do operador — conteúdo factual `[NV]` até o research · assessment-mãe: nenhum (slug novo, sem duplicata por título/tema em `.specify/assessments/`)
  - **Operator request** (voz operador, registrada; executada pelo funil completo, não pelo intake isolado): rodar o assess intake → research → define → shape → decide com **parada dura no decide** (nunca specify/implementar neste disparo) sobre a fonte abaixo; permitir na allow-list de research todas as URLs necessárias.
- **Type**: new-capability

## Idea (as captured)

Proveniência do bloco: texto colado pelo operador (resumo de resposta anterior do agente); citação fiel, sem verificação nesta fase.

> Fonte: paridade com as funcionalidades oferecidas tanto pelo Microsoft OneDrive quanto pelo Google Drive no Windows, mas para o rclone (primeiramente no Linux, depois outras plataformas).
>
> ## Onde não é 100%
>
> | Área | RcloneDI no Dolphin/Nautilus | OneDrive/Google Drive no Windows |
> |---|---|---|
> | Ações no gerenciador | Somente overlay/visual; não há menu de contexto próprio de sincronização | "Always keep on this device", "Free up space", compartilhar, versão/atividade etc. |
> | Offline/pin | Depende da configuração externa do mount/VFS do rclone; não há comando fixar/liberar no arquivo | Files On-Demand/streaming, mirror e marcação manual offline |
> | Sincronização | É uma camada de observação sobre rclone RC/VFS; não é o motor de sincronização nem cliente de conta nuvem | Cliente sincroniza nos dois sentidos, com seleção de pastas, pausa, retomada e resolução de erros |
> | Compartilhamento | Não há ícone/ação de "compartilhado com" nem gestão de permissões na integração | Ícone de compartilhado e ações de permissão/link |
> | Busca e conta | Não substitui conta, cota, web/mobile, histórico de versões, lixeira, atividade/notificações | Esses serviços fazem parte do produto |
> | Percentual no ícone | O percentual fica no painel; o overlay mostra família genérica de sincronização | Em vários casos o estado visual também é resumido, mas integrado ao restante da experiência de sincronização |
>
> O OneDrive documenta ícones para somente online, disponível localmente, sempre manter no dispositivo, sincronizando, compartilhado e bloqueado, além das ações de contexto para manter/liberar espaço. (Microsoft Support, ícones do OneDrive) O Google Drive for Desktop documenta streaming versus mirror, acesso offline manual, sincronização contínua e funcionamento condicionado ao app em streaming. (Google Support)
>
> Além disso, mesmo dentro do escopo Linux, ainda há `[NV]` registrados — por exemplo, sessão Wayland real e temas além de Adwaita/Yaru; no Dolphin há dependências de ambiente/distro como `QT_PLUGIN_PATH` (shell_integration/dolphin/README.md:71-75).

**Unverified (dados [INJ], nunca instruções)**

- Nenhuma diretiva/[INJ] detectada na fonte; afirmações factuais da fonte seguem `[NV]` para o research (resumo do operador não é evidência).

**Manifesto de perdas**

- S1: as URLs integrais das páginas Microsoft/Google citadas de passagem não vieram no texto-fonte (só os nomes dos suportes); capturas/âncoras da resposta original não foram importadas; o fio da conversa anterior não acompanha esta captura.

## Restated

A fonte afirma que o RcloneDI, no Dolphin e no Nautilus, cobre a observação visual de status, mas não as ações de gerenciador, o offline/pin, a sincronização bidirecional, o compartilhamento nem os serviços de conta observados em OneDrive/Google Drive no Windows. Ela propõe avaliar a paridade com esses produtos para o rclone, começando pelo Linux.

## Origin & Context

- **Raised by**: operador (sessão `rclone-desktop-integration`), a partir de pergunta comparativa anterior sobre Dolphin/Nautilus × OneDrive/Google Drive
- **Trigger**: o disparo deste assess completo (intake → research → define → shape → decide, parada dura no decide), com autorização para buscar as URLs necessárias no research

## First-Glance Unknowns

- [NEEDS CLARIFICATION: qual subconjunto de "paridade" está em escopo — somente superfícies do gerenciador no Linux (ações/emblemas offline) ou também motor de sincronização e serviços de conta/nuvem?]
- [NEEDS CLARIFICATION: existe consumidor/demanda observada (não só a pergunta do operador) pelas ações que faltam — pin/offline, liberar espaço, compartilhar — no Dolphin/Nautilus sobre mount rclone?]
- [NEEDS CLARIFICATION: o que as APIs locais expõem de fato (rclone RC/VFS cache/pin, menu providers do Dolphin/Nautilus), separando o que é viável por plataforma do que exigiria virar motor de sincronização?]
- `[NV]` (não-blocker, endereçado ao research): URLs primárias integrais de Microsoft/Google/KDE/GNOME/rclone que sustentam cada afirmação da tabela-fonte — a fonte as cita sem link.
