# Source: test-gaps

The `[NV]` entries of the three converge files: `018-remote-form/converge.md:22`, `021-file-tools/converge.md:18`, `022-bwlimit/converge.md:16`.

| ID | Falta | Onde viveria | Esforço | Risco removido |
|---|---|---|---|---|
| 018-A | spec unitário do validador do schema do provedor | `lib/api/tests/remotes.spec.ts` | S | payload malformado virando widget errado/segredo exposto; hoje só o e2e cobre o caminho feliz |
| 021-A | spec dos validadores do cliente de ferramentas | `lib/api/tests/file_tools.spec.ts` (novo) | S | payload hostil chegando ao store e renderizando `NaN`/nomes não-string |
| 021-B | teste de componente do painel de ferramentas | `components/tests/remote_manager.spec.ts` | M | markup escondendo nomes reais ou fabricando contagens; revogar sem confirmação |
| 022-A | teste de componente do controle de banda | `components/tests/transfers_panel.spec.ts` | S | UI regredindo para o texto lossy ou engolindo o erro |
| 022-B | e2e do controle de banda | `tests/e2e/transfers.spec.ts` | S | regressões de fiação no SPA real (onMount, aplicar, gate) |

**Batching**: 018-A, 021-A, 022-A e 022-B são todos S, tocam arquivos independentes e cabem num PR. 021-B (M) é o único que exige um novo cenário SSR com mock no `remote_manager.spec.ts` - melhor num segundo PR. Nota: `query_provider_options` sem `_impl` testável segue como gap adjacente (não `[NV]`) com gatilho ligado à próxima mudança nos comandos de remotes.
