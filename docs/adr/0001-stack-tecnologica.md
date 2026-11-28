# ADR 0001 — Adoção da stack tecnológica MDMV

## Contexto

O satélite `rclone-desktop-integration` entrega uma GUI multiplataforma (Linux, macOS, Windows e Android) para rclone, no espírito de OneDrive/Google Drive: overlays de status de cache/upload no gerenciador de arquivos e um painel de status. O projeto anterior (https://github.com/lfgranja/rclone-desktop-integration — descrição recebida via briefing: Python/GTK, extensões Nemo/Dolphin/Nautilus, `rclone_rc_client/`, `rclone-vfs-native-library/`; `[NV]` conteúdo não verificado, a URL respondeu HTTP 404 em 2026-11-28 `[EV]`) usa linguagem e toolkit fora da stack MDMV, chama o RC sem uma porta de domínio e não separa lógica de negócio de integração.

A MDMV possui uma stack normativa de produto (`~/development/MDMV/STACK_TECNOLOGICA_MDMV.md`, formalizada em 19/11/2026), que prevalece sobre os manuais legados: Rust no domínio, Tauri v2 + Svelte 5 Runes na GUI principal, adaptadores obrigatórios para todo serviço ou provedor, governança Rust estrita e gates determinísticos. A constituição deste satélite (v1.2.0, ratificada em 23/11/2026) adota essa stack e admite uma única especificidade: o painel de status em eframe/egui é uma **exceção documentada por ADR**, restrita a uma status bar, e **não substitui a GUI principal**.

Existe, além disso, um spike autorizado em `rclone-desktop-integration-egui` (commit local `bcef041`, 28/11/2026) para validar o consumidor do endpoint `vfs/file-status`. Trata-se de exceção pontual de prototipagem, não de uma mudança da stack do produto.

## Decisão

Adotar integralmente a stack MDMV neste projeto:

- **Domínio em Rust puro.** Lógica de negócio em `libs/domain/`, sem IO e sem framework; implementações concretas em `libs/infra/`; aplicações em `apps/desktop/` (Aroeira, conforme §3 da stack). Traits de portas no domínio, adaptadores na infraestrutura — nenhum código de domínio importa ou instancia rclone, RC, persistência, identidade, telemetria ou qualquer SDK/provedor (princípio VI da constituição).
- **Governança Rust obrigatória:** `unsafe_code = "forbid"`, `clippy::pedantic = "deny"`, **proibido `.unwrap()`/`.expect()` em código de produção**; erros com `Result<T, E>` + `?`, `thiserror` em libs e `anyhow` em apps; `cargo fmt` (max_width 100), `cargo clippy -D warnings`, `cargo nextest run`, `./verify.sh` e gate de supply-chain antes de concluir.
- **GUI principal:** Tauri v2 (desktop e mobile), com commands Rust em `apps/desktop/src-tauri/src/commands/`; front-end em TypeScript + **Svelte 5 Runes obrigatório** (`$state`, `$derived`, `$effect`, `$props` — nunca `export let` ou stores legados), Tailwind CSS v4, componentes shadcn-svelte copiados para `apps/desktop/src/lib/components/ui/`, ícones `lucide-svelte`, `cn()` de `$lib/utils` e `{#snippet}` para slots.
- **Testes:** Vitest para unitários e Playwright para E2E no front-end; no Rust, `cargo test`/`cargo nextest run`, `proptest` para invariantes e testes de segurança separados (path traversal, symlink, timing).
- **eframe/egui como exceção pontual e justificada:** permitido apenas no spike/painel de diagnóstico descrito na ADR 0003, em repositório separado, com o mesmo domínio Rust consumido via portas. Justificativas: (1) é o único toolkit que permite prototipar rapidamente um painel de status em Rust puro cobrindo desktop **e Android** sem introduzir WebView; (2) o contrato upstream de status por arquivo ainda está em discussão (`[NV]`), e um spike descartável isola essa incerteza; (3) a constituição do satélite autoriza a exceção explicitamente. O painel **não** é a GUI do produto, não recebe funcionalidades de configuração/gerenciamento e não define a stack. O fato de "native looking" ser não-goal do egui é aceitável justamente porque se trata de diagnóstico, não da experiência final do usuário.

## Consequências

**Positivas**

- Um único domínio Rust reutilizável entre Tauri, spike, extensões de file manager e eventual serviço, com fronteiras explícitas (portas) para substituir adaptadores.
- Segurança por construção: RC fica atrás de adaptador com bind em loopback e autenticação (ADR 0002); nenhum segredo em log/erro; escrita com permissões `0o600`/`0o700`.
- Lint estrito e gates desde o início reduzem dívida técnica e variância de implementação (princípios I e III da constituição).
- Cobertura desktop/mobile coerente com Tauri v2 e com a stack normativa, sem lock-in proprietário.

**Negativas / custos aceitos**

- Migração do legado Python/GTK e curva de aprendizado de Svelte 5 Runes + Tauri v2.
- Dois toolkits de UI convivem no curto prazo (Tauri + egui); o risco de duplicação é mitigado pelo escopo restrito do spike, pelo repositório separado e pela ADR 0003.
- O painel egui não entrega aparência nativa (não-goal declarado pelo próprio projeto egui) e sua API tem breaking changes entre versões; ambos os fatos ficam confinados ao spike.
- Custo de gates adicionais (fmt, clippy pedantic, supply-chain, Vitest, Playwright, `verify.sh`) em cada entrega.

**Neutras**

- Decisões de persistência e identidade são tratadas na ADR 0002; nenhuma dependência de banco ou IdP é introduzida por esta ADR.

## Alternativas rejeitadas

- **egui/eframe como GUI principal** (score 64.4 na matriz comparativa): abaixo de Tauri+Svelte (86.2), fora da stack normativa e com "native looking" como não-goal explícito.
- **Slint (76.5), Dioxus (74.4), GTK4-rs (66.3), iced (63.2)** para a GUI principal: scores inferiores e/ou fora do padrão MDMV; GTK4-rs repetiria o legado Python/GTK e não resolve a coerência com o ecossistema da factory.
- **Manter Python/GTK e as extensões legadas como base:** Python tem ressalvas fortes na stack (§3) e o legado é classificado como contaminado; não há porta de domínio nem governança Rust.
- **Adotar ORM ou SQLite "por conveniência":** SeaORM está revogado e SQLite removido do padrão pela stack (§4); ver ADR 0002.

## Evidência

- `[EV]` Leitura local de `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` (19/11/2026): §1 (adaptadores obrigatórios), §3 (Rust padrão + governança), §8 (Svelte 5 Runes, Tailwind v4, Tauri v2, Vitest/Playwright), §10 (qualidade).
- `[EV]` Leitura local de `.specify/memory/constitution.md` v1.2.0 (ratificada em 2026-11-23), princípios I, III e VI, e "Project Scope Note (satélite)" — exceção eframe/egui restrita a status bar.
- `[EV]` `curl -LsS https://v2.tauri.app/start/` → HTTP 200; documentação oficial cobre desktop e mobile.
- `[EV]` `curl -LsS https://raw.githubusercontent.com/emilk/egui/main/README.md` → "Non-goals: Native looking interface"; "If you want a GUI that looks native, egui is not for you"; eframe suporta Web/Linux/Mac/Windows/Android; "New releases will have breaking changes".
- `[EV]` `git show -s bcef041` em `rclone-desktop-integration-egui` → `bcef041bb84ba4cfd8664a86389de5ced9ac977a`, "feat: add egui status panel spike" (2026-11-28); `README.md` do spike: "Fora de escopo: substituir a GUI principal... Tauri v2 + Svelte 5 Runes".
- `[EV]` Matriz comparativa prévia reportada no briefing (critérios C1–C10): Tauri+Svelte 86.2 > Slint 76.5 > Dioxus 74.4 > GTK4-rs 66.3 > egui 64.4 > iced 63.2. `[NV]` Recálculo independente e a numeração exata da spec 019 da factory não foram confirmados nesta sessão (o `comparative-evaluation.md` local da spec 019 trata de runtime/harness); os valores são insumo do briefing.
- `[INF]` A manutenção do egui como exceção, e não como padrão, decorre da constituição do satélite combinada aos scores e ao não-goal "native looking".

## Data/Status

**Data:** 2026-11-28 · **Status:** Aceita
