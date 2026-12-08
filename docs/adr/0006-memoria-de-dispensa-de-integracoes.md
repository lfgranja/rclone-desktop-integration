# ADR 0006 — Memória de dispensa da lista de integrações

## Contexto

O assess `overlay-setup-ux` decidiu que “Pular” vale a sessão na v1 e que lembrar a dispensa entre launches exigiria um segundo store local, adiado até uma ADR (a constituição VII limita o `StateStore` Rust às 6 chaves de `Preference`). A UI já persiste uma preferência puramente visual em `localStorage` (`vfs-observatory-theme`, `ThemeToggle.svelte`), então existe precedente para preferência de apresentação fora do `Preference`.

## Decisão

1. A dispensa da lista de integrações é uma **preferência de apresentação**, guardada em `localStorage` sob `vfs-observatory-overlay-setup-dismissed` com o valor `"1"`. Ela não é estado operacional: não descreve remotes, mounts, cache, uploads nem credenciais, e é descartável a qualquer momento.
2. O `StateStore` Rust e as 6 chaves de `Preference` **não** mudam. Nada cruza o IPC por causa da dispensa.
3. “Mostrar integrações” apaga a chave (reabre a lista); a leitura é tolerante a storage indisponível (como no tema): sem storage, a lista simplesmente reaparece.
4. A chave é por usuário/máquina, como o tema; não sincroniza entre dispositivos.

## Consequências

**Positivas**: a lista deixa de reaparecer a cada launch sem poluir o estado operacional nem exigir migração de schema; o consumidor decide quando ver de novo.

**Negativas / custos aceitos**: um segundo lugar de preferência local (documentado aqui); `localStorage` é do webview, não auditável pelo backend Rust.

## Alternativas rejeitadas

- **Nova chave em `Preference`**: violaria a constituição VII e o contrato de 6 chaves por um dado puramente visual.
- **Arquivo no runtime dir como a projeção (ADR 0005)**: a projeção tem TTL natural; uma dispensa precisa sobreviver a restarts e não é derivada de estado do rclone.
- **Não lembrar (sessão apenas)**: custo de repetição a cada launch sem ganho de segurança.

## Evidência

- `[EV]` precedente de `localStorage` para tema (`apps/desktop/src/lib/design/ThemeToggle.svelte`); nota: o tema também é uma das 6 chaves do `Preference`, então esse precedente é uma divergência pré-existente (duplicação), não um padrão endossado.
- `[EV]` assess `overlay-setup-ux/decide.md`: memória de “dispensado” exigiria ADR.
- `[EV]` e2e do painel em modo mock (Playwright) é a superfície de prova.

## Data/Status

**Data:** 2026-12-08 · **Status:** Aceita
