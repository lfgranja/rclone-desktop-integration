# Test Roadmap — overlay-notice

- **Slug**: `overlay-notice`
- **Data**: 2026-12-04
- **Alvo**: FR-007 — quando o sistema não oferece mecanismo de overlay, o painel e a gestão de remotes continuam operacionais e o usuário é informado da limitação.
- **Superfície**: painel desktop (aviso), comando Tauri read-only `overlay_support`, agregação pura de `OverlayCapabilities`. Sem adaptadores reais neste ciclo.
- **Pré-condições**: `dev @ 9bf5c47`.

## Passos

1. Domínio: `cargo nextest run -p rclone-domain --locked` — `OverlaySupport::from_capabilities` com registro vazio ⇒ indisponível; badge/percentage agregados por OU; `available` = badge ∨ percentage.
2. Tauri: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` — `overlay_support` devolve `{available,badge,percentage}`; registro compilado vazio ⇒ false; injeção de capabilities no impl prova o caminho true; sem IO.
3. Frontend: `npm run check`; `npm run test:unit` — API valida payload; store expõe suporte/erro; `OverlayNotice` renderiza `role="status"` `data-testid="overlay-unavailable"` quando indisponível e nada quando disponível/erro.
4. E2E: `npx playwright test tests/e2e/overlay_notice.spec.ts` — `?mock=1`; suporte indisponível mostra o aviso; alternar para disponível o remove; painel e remotes continuam visíveis.
5. Gates SDD/secrets e CI no PR.
6. Captura do aviso no painel (`?mock=1`) para evidência visual.

## Critério de aceite

- Aviso textual (não só cor) com a limitação; nenhum bloqueio de painel, paths ou remotes.
- Nenhum adaptador/overlay falso; `available=true` continua suportado no contrato para quando houver adaptador.
- Rollback: revert do merge; o aviso desaparece e o comportamento anterior (silencioso) retorna.
