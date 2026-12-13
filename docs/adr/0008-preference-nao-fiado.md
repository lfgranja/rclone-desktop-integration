# ADR 0008 — Exceção controlada: `Preference`/`StateStore` não fiado no app

## Contexto

A constituição (princípio VII) estabelece que remotes, cache VFS, uploads e jobs permanecem apenas na configuração e na API RC do rclone, e que o `StateStore` persiste somente `Preference` (6 chaves) e a configuração de conexão, com escrita atômica `0o600` via `SecureFileCreator`/`PathValidator` — sem banco local, SQLite, Postgres, ORM ou IdP neste cliente (`.specify/memory/constitution.md:48`).

A realidade verificada em 2026-12-13 diverge do mecanismo, não do princípio: o `Preference` está definido no domínio (`libs/domain/src/model.rs:312`) e o `FileStateStore` está implementado e testado em `libs/infra` (`storage/file_state_store.rs`, contratos e proptest), mas **o app Tauri não o fia** — busca por `StateStore`/`FileStateStore` em `apps/desktop/src-tauri/src` e `apps/desktop/src` retorna zero usos. A única persistência real da GUI hoje é o tema claro/escuro em `localStorage` (chave `vfs-observatory-theme`, lida em `routes/+layout.svelte` e escrita em `lib/design/ThemeToggle.svelte`). Nenhuma das demais chaves (ex.: `last_remote_id`, `overlay_enabled`) persiste em lugar nenhum.

Esta divergência já causou uma correção factual no `AGENTS.md` (ciclo 119): quem lê o invariante assume que o produto persiste `Preference`; não persiste. O SWE decidiu em entrevista (2026-12-13, item 3/5) registrar a exceção controlada — o mesmo padrão da ADR 0005, que delimitou a leitura literal do princípio VII e da ADR 0002 para a projeção efêmera — em vez de fiar o store sem consumidor ou manter a divergência silenciosa.

## Decisão

1. **Estado persistido real da GUI**: somente o tema claro/escuro, em `localStorage` (`vfs-observatory-theme`). Nenhuma outra preferência persiste hoje, e nenhuma chave nova entra em `localStorage` sem decisão de fiação (item 4).
2. **`FileStateStore`/`Preference` permanecem capacidade de biblioteca** (domínio/infra, testados), não comportamento de produto. O produto não os expõe via comandos Tauri nem os lê no frontend enquanto esta ADR vigorar.
3. **Leitura delimitada do invariante VII**: o núcleo do MUST segue intacto — estado operacional pertence só ao rclone, nenhum banco local entra neste cliente, nenhuma apresentação lê RC/config diretamente. O que esta ADR delimita é apenas o mecanismo: “persistir somente `Preference` via `StateStore`” descreve a capacidade implementada, não o comportamento atual do app. Emendar a constituição para apagar o mecanismo é decisão separada e não é feita aqui.
4. **Gatilho de revisão**: quando uma feature precisar persistir preferência além do tema (ex.: último remote, ligado do overlay), fiar o `FileStateStore` em ciclo próprio (comandos + migração do frontend + testes) em vez de espalhar chaves em `localStorage`. Até lá, esta ADR é a resposta única à pergunta “onde minhas preferências ficam?”.

## Consequências

**Positivas**: papel e realidade coincidem; nenhum agente futuro assume persistência que não existe; a capacidade testada continua disponível para a fiação futura sem custo de retrabalho.

**Negativas / custos aceitos**: o mecanismo do invariante VII fica dormente por decisão registrada — se uma segunda preferência surgir sem passar pelo item 4, a exceção vira precedente de atalho (mitigado pelo gatilho explícito). A constituição continua literalmente mais forte que o produto até uma emenda própria, se o SWE quiser fazê-la.

## Alternativas rejeitadas

- **Fiar o `FileStateStore` já**: comandos Tauri de get/set + migração do tema mudando de `localStorage` — trabalho real sem consumidor além do tema, que já persiste onde está.
- **Manter a divergência silenciosa**: foi o estado até o ciclo 119 e já gerou correção factual no `AGENTS.md`; cada leitor pagaria o custo de re-derivá-la.

## Evidência

- `[EV]` constituição VII (`.specify/memory/constitution.md:48`); precedente de forma na ADR 0005 (exceção controlada contra leitura literal de VII/ADR 0002).
- `[EV]` zero usos de `StateStore`/`FileStateStore` em `apps/desktop/src-tauri/src` e `apps/desktop/src` (grep, 2026-12-13); definições em `libs/domain/src/model.rs:312` e `libs/infra/src/storage/file_state_store.rs` (+ `tests/state_store_contract.rs`, `tests/preference_proptest.rs` em rclone-infra).
- `[EV]` tema em `localStorage`: `apps/desktop/src/routes/+layout.svelte:9` e `apps/desktop/src/lib/design/ThemeToggle.svelte:5` (chave `vfs-observatory-theme`).
- `[EV]` decisão do SWE em entrevista de clarificação (2026-12-13, item 3/5): ADR de exceção, não fiação imediata.

## Data/Status

**Data:** 2026-12-13 · **Status:** Aceita (decisão SWE em entrevista) · **Revisão:** quando feature que precise persistir preferência além do tema entrar em escopo — fiar o store (item 4) em vez de revisar esta ADR.
