# Clarify: first-run-setup-ui (R3 — máx. 3 esclarecimentos, um por vez)

**Data**: 2026-12-15 · **Origem**: assess `first-run-setup-ui` (go estreito Option A; condições no `decision.md` rodada 2)

## Q1 — Semântica de "pular" no modo pré-flight

- **Pergunta**: o painel herda o "Pular" dispensável do `OverlaySetup` (ADR 0006)? Para onde ele dispensaria, se o app principal não pode existir sem credencial?
- **Estado da evidência**: `[EV]` — sem credencial válida não há cliente RC nem estado pronto (`main.rs:38-53`); pular para o painel principal exigiria degradar o fail-closed (premortem F6).
- **Resolução (default registrado)**: **sem skip para o app**. O painel é a superfície inteira no modo pré-flight; as únicas saídas são fechar a janela (sair) ou corrigir e reverificar. "Dispensável" vale só dentro do modo pronto para reabrir o diagnóstico em Settings — fora desta fatia.
- **Efeito**: destrava FR-006; nenhuma métrica depende de skip.

## Q2 — Reabrir o app após o conserto: comando de restart próprio?

- **Pergunta**: ao ficar pronto, o painel reinicia o processo por um comando novo, ou instrui fechar/reabrir?
- **Estado da evidência**: `[EV]` — um restart próprio é um comando a mais na superfície pré-flight; o ganho sobre fechar/reabrir não foi medido com humanos (leg `[NV]`).
- **Resolução (default registrado)**: **sem comando de restart em v1** — "Verificar de novo" recalcula ao vivo; pronto ⇒ sucesso + instrução de fechar e reabrir. Superfície mínima vence conveniência não medida (condição 1 do go: pré-flight sem comandos além do diagnóstico).
- **Efeito**: destrava FR-005/FR-006; reabrir é registrado como fricção conhecida para a legibilidade da validação.

## Q3 — trailing newline também conta como "pronto" no Windows/editor? E a família de distro?

- **Pergunta**: (a) arquivo com newline final é erro fatal de diagnóstico ou aviso tolerado? (b) Como escolher `dnf` vs `apt` sem executar nada?
- **Estado da evidência**: `[EV]` — o contrato atual não faz trim (`main.rs:44-47`): newline vira parte da senha e a auth falha depois, opaca. `/etc/os-release` é leitura pública estática nos dois formatos-alvo.
- **Resolução**: (a) **erro classificável próprio** (`credential_file` = formato/newline), nunca tolerado em silêncio — é exatamente o modo F5 que a fatia existe para expor; (b) família por `ID` de `/etc/os-release` (`fedora`→dnf; `debian`/`ubuntu`→apt; demais/ausente→ambos rotulados).
- **Efeito**: destrava FR-002/FR-005/FR-006; nenhum segredo precisa ser lido por ninguém além do classificador Rust local.
