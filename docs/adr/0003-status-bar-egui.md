# ADR 0003 — Status bar em eframe/egui como spike

## Contexto

O produto precisa de overlays de status de cache/upload no gerenciador de arquivos e de um painel de status, no espírito de OneDrive/Google Drive. A integração real no Android passa por `DocumentsProvider` (Android SAF, https://developer.android.com/guide/topics/providers/document-provider), e no desktop por extensões de Nemo/Dolphin/Nautilus. O contrato upstream que exporia o estado por arquivo no rclone ainda não está fechado: a issue https://github.com/rclone/rclone/issues/8779 está aberta, com a proposta do mantenedor de `vfs/dir-status`/`vfs/file-status` com `status` e `percentage`, e um pedido de alinhamento de contrato datado de 28/11/2026 ainda sem resposta (`[NV]`).

Foi autorizado um spike controlado em eframe/egui (`rclone-desktop-integration-egui`, commit `bcef041`) para provar o consumidor do endpoint `vfs/file-status` com um painel mínimo em Rust puro, cobrindo desktop e Android sem WebView e sem esperar a decisão upstream. A constituição do satélite permite eframe/egui **apenas** como exceção restrita a uma status bar, documentada por ADR, e veda expressamente que ela substitua a GUI principal.

O próprio projeto egui declara "native looking interface" como **não-goal** e alerta que novas versões trazem breaking changes. A matriz comparativa prévia (critérios C1–C10) posiciona Tauri+Svelte em 86.2 e egui em 64.4 — diferença que reforça a conveniência de manter egui fora do produto.

## Decisão

Autorizar **eframe/egui exclusivamente como spike e painel de diagnóstico** (status bar), com as seguintes fronteiras:

- O spike permanece em `rclone-desktop-integration-egui`, separado da aplicação principal. Ele consome o mesmo domínio Rust por portas (`StatusSource`/`RcClient`, ADR 0002), sem chamar o RC diretamente e sem armazenar credenciais próprias.
- A GUI principal continua sendo **Tauri v2 + Svelte 5 Runes + Tailwind v4** (ADR 0001). Nenhuma funcionalidade de configuração, gerenciamento de remotes ou interação do usuário final migra para egui; o painel não é usado para overlays de file manager.
- O objetivo do spike é validar a leitura e a apresentação do status de cache/upload em desktop e Android. Após a validação, o contrato aprovado é portado para a GUI principal (Svelte/Tauri), e o painel egui é mantido apenas como ferramenta de diagnóstico de desenvolvedor, atrás de flag, ou arquivado.
- "Native looking" é **não-goal aceito**: o painel é diagnóstico, não a experiência do usuário final. Eventual instabilidade de API do egui fica confinada ao spike.
- Se o contrato upstream mudar (vocabulário de `status`, `percentage`, `vfs/dir-status`), a mudança é absorvida no adaptador do spike, sem reescrever o domínio nem a GUI principal.

## Consequências

**Positivas**

- Prototipagem rápida em Rust puro, com reuso imediato do domínio e das portas já definidas.
- Validação antecipada em Android e desktop, sem depender de WebView nem da resposta pendente na issue #8779.
- Risco de UI e de API instável confinado a um repositório separado; a stack normativa permanece intacta.
- Aprendizado sobre o contrato de status antes de comprometer a implementação da GUI principal.

**Negativas / custos aceitos**

- Dois toolkits de UI coexistem no curto prazo, com alguma duplicação de apresentação de estado.
- Risco de o spike "virar produto" por inércia; mitigado pelo escopo explícito, pelo repositório separado, pela flag de diagnóstico e por esta ADR.
- Aparência não nativa do painel e breaking changes do egui são aceitos apenas dentro do spike.
- Será necessário portar o contrato validado para Svelte/Tauri ao final; esse trabalho é parte do spike, não um adiamento sem prazo.

**Neutras**

- Nenhuma alteração em persistência ou identidade (ADR 0002); nenhum impacto no gate `./verify.sh`, que continua autoritativo para o espaço de trabalho.

## Alternativas rejeitadas

- **Implementar o painel diretamente em Tauri+Svelte desde o início:** é o destino final (score 86.2), mas exigiria WebView/Android e ciclo de iteração maior para validar um contrato ainda em discussão; o spike egui responde mais rápido e é descartável.
- **Promover egui a GUI principal ou usá-lo para configuração/remotes:** score 64.4, fora da stack normativa, "native looking" como não-goal e API sujeita a breaking changes.
- **GTK4-rs (66.3) para o spike:** repete o legado Python/GTK, é mais pesado e não traz vantagem sobre egui para um painel de diagnóstico.
- **Slint (76.5), Dioxus (74.4), iced (63.2) para o spike:** scores superiores ao egui, mas sem ganho relevante para um painel mínimo em Rust puro; egui já era o spike autorizado pelo commit `bcef041` e pela decisão `ADAPT spike O2 eGUI` registrada no README do spike.
- **Aguardar o fechamento da issue #8779 antes de prototipar:** resposta pendente (`[NV]`) bloquearia a validação; o adaptador isolado permite acomodar a mudança de contrato depois.

## Evidência

- `[EV]` `git show -s bcef041` em `/home/luis/development/MDMV/projetos/rclone-desktop-integration-egui` → "feat: add egui status panel spike" (2026-11-28); `README.md` do spike: "Fora de escopo: substituir a GUI principal. O produto permanece Tauri v2 + Svelte 5 Runes, conforme `STACK_TECNOLOGICA_MDMV.md` §8. A decisão registrada foi `ADAPT spike O2 eGUI` apenas para provar o consumidor do endpoint."
- `[EV]` Leitura local de `.specify/memory/constitution.md` v1.2.0 — Project Scope Note: exceção eframe/egui restrita a status bar, documentada por ADR, sem substituir a GUI principal.
- `[EV]` `curl -LsS https://raw.githubusercontent.com/emilk/egui/main/README.md` → "### Non-goals — Native looking interface"; "If you want a GUI that looks native, egui is not for you"; `eframe` suporta Web, Linux, Mac, Windows e Android; "New releases will have breaking changes".
- `[EV]` `curl -LsS https://api.github.com/repos/rclone/rclone/issues/8779/comments` → comentário de `ncw` (2025-08-27) propõe estados `cached`/`uncached`/`partial`/`dirty`/`uploading`/`error`, campo `percentage`, `vfs/dir-status` e `vfs/file-status`; comentário de `lfgranja` (2026-11-28) pede alinhamento de contrato antes do review. Issue aberta, 2 comentários.
- `[NV]` Resposta do mantenedor ao pedido de alinhamento de contrato de 2026-11-28 — pendente na consulta; a issue permanece aberta.
- `[EV]` Matriz comparativa prévia reportada no briefing (critérios C1–C10): Tauri+Svelte 86.2 > Slint 76.5 > Dioxus 74.4 > GTK4-rs 66.3 > egui 64.4 > iced 63.2. `[NV]` Recálculo independente e numeração exata da spec 019 não confirmados nesta sessão (o `comparative-evaluation.md` local da spec 019 trata de runtime/harness); valores usados como insumo do briefing.
- `[EV]` `curl -LsS https://v2.tauri.app/start/` → HTTP 200 (Tauri v2: desktop + mobile).
- `[EV]` Documentação Android SAF: https://developer.android.com/guide/topics/providers/document-provider (DocumentsProvider como integração real no Android) — citada como fonte canônica; conteúdo não reconsultado nesta sessão.
- `[INF]` A decisão de manter o spike separado, com flag e destino final em Tauri, decorre da constituição do satélite combinada aos scores e ao não-goal declarado do egui.

## Data/Status

**Data:** 2026-11-28 · **Status:** Aceita (escopo restrito a spike/painel de diagnóstico; não autoriza substituir a GUI principal)
