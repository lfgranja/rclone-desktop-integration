# Intake — mapeamento de estado canônico para SAF (Android P4)

- **Data**: 2026-12-17
- **Origem**: `specs/001-rclone-desktop-integration/spec.md` US4 (P4), FR-020/FR-021; `clarify.md` CL003; issues T033–T036 (#129–#132).
- **Ideia**: definir como os dez estados canônicos e o percentual (`0..=100`) aparecem no `DocumentsProvider`/SAF e como o provider obtém esse estado do núcleo sem duplicar o modelo.
- **Por que agora**: o R4 está registrado; P4 = 0%; T034/T035 estão bloqueadas porque o contrato de apresentação SAF nunca foi decidido.
- **Dentro do escopo**: colunas SAF, estrutura de roots, mapeamento estado→documento, fonte de estado (bridge), permissões do provider, fallback sem provider e estratégia de teste.
- **Fora do escopo**: mount nativo, root, overlay de desktop no Android, sincronização entre dispositivos, backend.
- **Saída**: `decision.md` com `Veredito: go` (ou no-go) e o contrato que T033–T036 implementam.
