# Converge — 006 (append-only)

- 2026-12-12: assess `max-parity-experience-rclone` com `Verdict: go` (Option B) e specify landed — spec/clarify/plan/checklist/tasks/analyze mergeados; nenhum código de produto ainda.
- 2026-12-12: broker `DOWNLOAD_COPY` landed (ciclo 126) — verbo novo no broker Unix: estaciona a seleção (TTL 120s) e responde `PICKER_REQUIRED`; o destino é escolhido dentro do app, nunca enviado pelo plugin. Fixes de ACR (cache, expiração, destino) no mesmo ciclo.
- 2026-12-12: comandos Tauri + picker no app landed (ciclo 127) — `pending_copy_request`/`confirm_copy`/`cancel_copy` com a disciplina de segredos e registros triplos do bridge.
- 2026-12-12: itens de menu de cópia nos shells landed (ciclo 128) — Nautilus (família Python) e Dolphin (plugin C++) expõem "Baixar cópia para…" gated pelo broker; spike formal e gating por diretório/cache registrados.
- 2026-12-13: painel de transferências landed (ciclo 142, T010) — store single-flight com guard de revisão, fila/progresso/parar (nunca "pausar") e cota gated por remote via `operations/about`; mock determinístico sob `?mock=1`.
- 2026-12-13: testes de paridade landed (ciclo 143, T011) — contadores RC zero na montagem, isolamento de cota, honestidade do painel, higiene de payload (pin Python 34).
- 2026-12-13: labs de cópia nos dois managers + gate completo landed (ciclo 155, T012) — Nautilus e Dolphin containerizados provam menu→broker→`PICKER_REQUIRED` com click-through real; gate raiz + crate Tauri verdes no head. **Spec 006 implementada (12/12)**; `validate.md` (R4) segue não emitido por decisão evidence-first do SWE — convergência de implementação não é aprovação formal.
