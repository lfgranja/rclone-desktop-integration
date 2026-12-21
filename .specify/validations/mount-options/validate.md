# Validate: 014 mount-options

**Data**: 2026-12-21 · **Branch**: `feature/014-mount-options` · **PR**: #735.

## Veredito

Aprovado para release, condicionado ao gate remoto do head final (CI do PR #735).

## O que foi validado

- Roteiro `.specify/validations/mount-options/test-roadmap.md` executado: evidência em `evidence.md` (domínio e infra por nextest; ao vivo com fork, stock 1.76.1 e 1.60.1; ponte Tauri; frontend com `check`, 242 testes unitários e e2e de remotes).
- Gate local `bash verify.sh`: PASS (head pré-rustfmt); gates do crate Tauri (`check`, `fmt --check`, `clippy -D warnings`, `test`) exit 0 no head.
- ACR independente do PR #735: 12 achados triados. HIGH `fuse_flag` exposto → corrigido no domínio (allowlist) com teste e proptest; médios e baixos baratos corrigidos (default não é enviado, tipo desconhecido não vira input livre, `allow_root` sob a mesma guarda, `off` aceito em duration/size, single-flight das opções, mensagem específica do fuse.conf, testes de revalidação na ponte e de seleções no e2e). Restantes registrados como advisory no PR.
- Requisitos FR-001..FR-009: cobertos por testes de domínio (validação por tipo, enum por exemplos anunciados, allowlist, guarda), de infra (contratos de `options/info` e `mount/mount` com `vfsOpt`/`mountOpt`) e de frontend (validador de payload não confiável, store e painel).
- SC-001: teste ao vivo confirma `CacheMode=writes` no `vfs/stats`. SC-002: uma seleção com valor inválido nunca chega à ponte (teste na ponte) e os testes de contrato usam servidor de resposta única, então uma segunda chamada ao endpoint de mount falha o teste por construção. SC-003: guarda do allow-other/allow-root testada no domínio; a mensagem do fuse.conf chega à UI no erro (a indisponibilidade antecipada do campo segue como advisory).

## Riscos residuais

- `allow-other`/`allow-root` dependem de `user_allow_other` no `/etc/fuse.conf`; a UI mostra o motivo no erro.
- Nenhum perfil é salvo: fechar o diálogo descarta as opções.
- `fuse_flag` e tipos não suportados aparecem como omitidos/avisados, nunca como input livre.
