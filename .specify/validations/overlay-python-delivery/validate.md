# Validação de Entrega — overlay-python-delivery (payload embutido)

- **Slug**: `overlay-python-delivery`
- **Data**: 2026-12-10
- **Status**: **R4 emitido com ressalvas** (ciclo 090)
- **Resultado R4**: **APROVADO COM RESSALVAS** pelo operador (SWE) em 2026-12-10, após execução autorizada das validações reais abaixo. Escopo estrito: entrega do payload Python embutido (FR-001..FR-008). **Não** cobre SC-002/SC-003/P4 do spec 001, contrato upstream real do rclone (#8779), axe/FUSE em montagem real nem deploy — o “R4 completo” continua pendente de capacidade externa.

## Cobertura observada

| Área | Evidência | Status |
|---|---|---|
| FR-001/002/003 (embutido, instalação, sem payload dir) | crate Tauri 24 + integração no head `c47f4f8`; **deb real da CI** instalando pela UI sem `RCLONE_OVERLAY_PAYLOAD_DIR` → 9 arquivos exatos | `[EV]` |
| FR-004 (erros fixos, sem segredo) | testes do override inválido e dos comandos existentes | `[EV]` |
| FR-005/008 (remoção, estado, reparo) | testes de infra (30) + crate | `[EV]` |
| FR-006 (precedência env > embutido > XDG) | teste `explicit_override_wins_over_the_embedded_payload` + decisão na spec; XDG sem branch de código por desenho | `[EV]` |
| FR-007 (build sem assets falha) | mutação: `cargo check` sem `shell_integration/nautilus/` → `EXIT=101` | `[EV]` |
| SC-001/SC-002 | deb real + **Nemo com emblemas observados visualmente**; **Caja** (sandbox `python3-caja`) com emblemas observados visualmente e controle sem extensão sem nenhum emblema | `[EV]` no escopo sandbox/deb |
| Nautilus (compromisso visual) | provider carregado/chamado e `add_emblem` aceito (host + Nautilus 46 em sandbox); grade atual **não desenha** os emblemas coloridos — só glifo cinza de imagem ausente, também com `scalable/emblems`+`index.theme`+cache | `[EV]` provider / **`[NV]` desenho**; painel promete emblema só para Nemo+Caja |
| Pasta grande (10k) | Nemo/Xvfb: janela 11,5 s com extensão vs 8,9 s sem, sem traceback; emblemas não visíveis naquela captura | `[EV]` tempo / `[NV]` percepção |
| SC-003 | remoção idempotente nos testes; retenção de ícones compartilhados | `[EV]` parcial |
| SC-004 | `verify.sh` + crate Tauri no head de implementação | `[EV]` (head registrado em `evidence.md`) |
| SC-005 | mutação de build sem assets | `[EV]` `EXIT=101` |

## Ressalvas (`[NV]` que permanecem após o R4)

1. Nautilus desenhando o emblema — mecanismo não provado (hipóteses: raster PNG de emblemas, mudanças GTK4/Nautilus 46); tripwire em `scripts/ci/nautilus_overlay_validate.sh`.
2. Loader do host realmente ausente — não simulado (pacotes do sistema presentes); a degradação “sem a nossa extensão” está provada no Nemo e no Caja.
3. Sessão Wayland real e pasta de 10k com percepção visual — só o tempo até a janela é `[EV]`.
4. Host sem `python3-caja`: o Caja do usuário exige o pacote do host (o app não instala pacotes do sistema); a validação foi em sandbox Ubuntu 24.04 descartável.

## Bloqueios removidos neste ciclo

- ~~Deb real com payload embutido~~ — executado pela UI (9 arquivos) + Nemo.
- ~~Caja runtime~~ — executado em sandbox com loader real, com controle negativo.
- ~~Mutação build sem assets~~ — já era `[EV]`.

**Encerramento:** a promoção `dev → main` continua decisão humana; R7 em `.specify/releases/overlay-python-delivery/release.md`.
