# Idea Intake: Paridade máxima de experiência GUI com OneDrive/Google Drive/Dropbox sobre o rclone

- **Slug**: max-parity-experience-rclone
- **Created**: 2026-12-12
- **Source**: pasted text (disparo do prompt do ciclo completo de assess, sessão do operador)
  - **Ficha da fonte**: S1 · disparo colado do operador (tabela comparativa + declaração de objetivo) · autor/publisher: operador da sessão · data: 2026-12-12 · idioma: pt-BR · capturado_em: 2026-12-12 · estado: ativa · tipo `cabeça`/ramo A (texto colado; etiqueta: verbatim do operador) · assessment relacionado: `drive-parity-rclone` (terminal, escopo estreito de ações lite — este disparo declara objetivo mais amplo; não é duplicata por ID canônico porque o objeto declarado mudou)
  - **Operator request** (voz `operador`, registrado; o intake em modo ciclo não para aqui por §0 do prompt do ciclo): executar o funil intake → research → define → shape → decide neste disparo, com parada dura no decide, sem specify/implementação; permitir na allowlist todas as URLs necessárias ao research.

## Idea (as captured)

**Voz `fonte`** (verbatim tipado do texto colado, por trecho):

> Fonte: paridade com as funcionalidades oferecidas tanto pelo Microsoft OneDrive quanto pelo Google Drive no Windows, mas para o rclone (primeiramente no Linux, depois outras plataformas).

| Área | RcloneDI no Dolphin/Nautilus | OneDrive/Google Drive no Windows |
|---|---|---|
| Ações no gerenciador | Somente overlay/visual; não há menu de contexto próprio de sincronização | "Always keep on this device", "Free up space", compartilhar, versão/atividade etc. |
| Offline/pin | Depende da configuração externa do mount/VFS do rclone; não há comando fixar/liberar no arquivo | Files On-Demand/streaming, mirror e marcação manual offline |
| Sincronização | É uma camada de observação sobre rclone RC/VFS; não é o motor de sincronização nem cliente de conta nuvem | Cliente sincroniza nos dois sentidos, com seleção de pastas, pausa, retomada e resolução de erros |
| Compartilhamento | Não há ícone/ação de "compartilhado com" nem gestão de permissões na integração | Ícone de compartilhado e ações de permissão/link |
| Busca e conta | Não substitui conta, cota, web/mobile, histórico de versões, lixeira, atividade/notificações | Esses serviços fazem parte do produto |
| Percentual no ícone | O percentual fica no painel; o overlay mostra família genérica de sincronização | Em vários casos o estado visual também é resumido, mas integrado ao restante da experiência de sincronização |

> O OneDrive documenta ícones para somente online, disponível localmente, sempre manter no dispositivo, sincronizando, compartilhado e bloqueado, além das ações de contexto para manter/liberar espaço. (Microsoft Support, ícones do OneDrive) O Google Drive for Desktop documenta streaming versus mirror, acesso offline manual, sincronização contínua e funcionamento condicionado ao app em streaming. (Google Support)

> Além disso, mesmo dentro do escopo Linux, ainda há `[NV]` registrados — por exemplo, sessão Wayland real e temas além de Adwaita/Yaru; no Dolphin há dependências de ambiente/distro como QT_PLUGIN_PATH (shell_integration/dolphin/README.md:71-75).

**Voz `operador`** (verbatim tipado):

> A decisão aqui JÁ É GO! É uma decisão incondicional, de fato, esse deve ser o OBJETIVO.md de fato desse aplicativo.
>
> O objetivo desse assessment é fazer um levantamento de tudo o que é necessário para implementar o máximo de funcionalidades GUI/frontend/visuais oferecidas por aplicativos como Microsoft OneDrive, Google Drive, Dropbox, entre outros, dentro do serviço, funcionalidades e possibilidades que o rclone oferece enquanto backend, oferecendo o mais próximo de 100% da experiência que esses aplicativos de armazenamento em nuvem para o Windows, mas para o Linux (primariamente, depois, para outras plataformas).

**Manifesto de perdas**

- S1: URLs dos suportes Microsoft/Google citados pela fonte não foram fornecidas no texto colado (só os nomes) — as primárias serão buscadas no research; imagens/anexos da fonte original não importados.

## Restated

**Voz `captura`**: Levantar, item a item, o que seria necessário para o aplicativo oferecer no Linux — e depois nas demais plataformas — o máximo das funcionalidades visuais e de gerenciador de arquivos típicas de OneDrive, Google Drive e Dropbox, restrito ao que o rclone como backend realmente oferece. A fonte registra onde a experiência atual no Dolphin/Nautilus difere da experiência desses produtos no Windows.

## Origin & Context

- **Raised by**: operador da sessão (identidade pessoal não declarada no texto colado)
- **Trigger**: confronto entre a integração atual no Dolphin/Nautilus e a experiência OneDrive/Google Drive no Windows, registrado na tabela da fonte S1; contexto imediato: a análise de paridade já gravada em `OBJETIVO.md` §10 na sessão anterior

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — Quais itens de paridade têm primitiva real e provada no RC/VFS/operações do rclone, e quais só poderiam ser simulados pela GUI?]
- [NEEDS CLARIFICATION: NC-2 — Existe demanda observada (comportamento, não desejo declarado) no Linux além das ações lite já entregues?]
- [NEEDS CLARIFICATION: NC-3 — A expansão declarada cabe nas anti-metas e invariantes vigentes, ou quais itens exigem emenda constitucional/adr para sequer entrarem no shape?]
