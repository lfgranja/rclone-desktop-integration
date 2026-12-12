# Feature Specification: Nautilus emblems via sized PNG icons

**Feature Branch**: `feature/094-nautilus-emblem-pngs`

**Created**: 2026-12-11

**Status**: Draft (R1 `go` em `.specify/assessments/nautilus-emblem-rendering/decision.md`, ciclo 093)

**Input**: implementar o feixe C2 provado no assess 093: PNGs rasterizados 16/22/32/48 instalados por usuário fazem o Nautilus 46 desenhar os emblemas; remover o guard do ciclo 091 que suprimia `add_emblem` sob o namespace Nautilus.

## User Scenarios & Testing

### User Story 1 - Ver os emblemas no Nautilus (Priority: P1)

Um usuário com Nautilus abre uma pasta sobre um mount rclone e vê os mesmos badges que já vê no Nemo/Caja (nuvem, visto, sincronização), em vez de nada (091) ou do glifo cinza (090).

**Independent Test**: instalar a família Python num HOME temporário via payload embutido; abrir o Nemo/Nautilus em sandbox com projeção ADR 0005 e inspecionar visualmente os três emblemas desenhados pelas duas rotas de instalação (embutida e override).

**Acceptance Scenarios**:

1. **Given** instalação embutida concluída, **When** o Nautilus abre a pasta projetada, **Then** os três emblemas estão desenhados nos arquivos correspondentes.
2. **Given** falha de escrita num diretório sized durante a instalação, **When** o erro é reportado, **Then** nenhum arquivo criado por aquela chamada permanece (rollback created-only existente, estendido aos PNGs).
3. **Given** um override incompleto (sem os PNGs), **When** o usuário ativa, **Then** o erro fixo existente é retornado, sem fallback silencioso.

---

### User Story 2 - Desinstalar limpa tudo o que é nosso (Priority: P2)

Ao desativar a família Python, scripts e PNGs somem; os SVGs compartilhados seguem a regra de retenção com o Dolphin; arquivos alheios ficam intactos.

**Independent Test**: instalar (embutido), remover, e verificar ausência dos 57 arquivos próprios (3 scripts + 6 SVG + 48 PNG = 24 payload × 2 contextos), sobrevivência de um arquivo estranho num diretório sized e dos SVGs quando o Dolphin está instalado.

---

### User Story 3 - Estado instalado continua honesto (Priority: P3)

O predicado `python_overlay_installed` segue contando apenas os três arquivos de extensão (decisão registrada abaixo), e reinstalar repara qualquer subconjunto removido.

## Requirements

### Functional Requirements

- **FR-001**: O payload embutido DEVE incluir, além do script e dos seis SVGs, os 24 PNGs (6 nomes × tamanhos `16x16`, `22x22`, `32x32`, `48x48`) pré-rasterizados dos mesmos SVGs; nenhum download ou rasterização em runtime.
- **FR-002**: Ativar a família DEVE instalar os PNGs em `icons/hicolor/<size>/{emblems,apps}/` na data home do usuário, com escrita atômica e rollback created-only iguais aos dos demais arquivos.
- **FR-003**: A completude do override (`RCLONE_OVERLAY_PAYLOAD_DIR`) DEVE exigir os 24 PNGs legíveis sob `png/<size>/<nome>.png`; incompleto segue o erro fixo sem fallback (FR-006 do spec 003, estendida).
- **FR-004**: Desativar DEVE remover os PNGs sempre (são exclusivos da família Python) e os SVGs só quando o Dolphin não estiver instalado (regra vigente); diretórios sized criados devem ser removidos somente se vazios.
- **FR-005**: A extensão NÃO DEVE suprimir emblemas sob o namespace Nautilus (guard do 091 removido); Nemo/Caja inalterados.
- **FR-006**: O predicado de estado instalado NÃO MUDA: continua sendo os três arquivos de extensão. Justificativa: o badge significa "a extensão está instalada"; PNG parcial degrada só o desenho no Nautilus e uma reinstalação repara — registrar esta decisão é parte do requisito.
- **FR-007**: O instalador do Dolphin e seu payload NÃO MUDAM (validação dele não passa a exigir PNGs).
- **FR-008**: Painel, README e scripts de lab DEVEM refletir o desenho no Nautilus (lab vira assertiva positiva; textos sem a ressalva provider-only, mantendo `[NV]` para temas não validados).

### Key Entities

- **PNG emblem set**: 24 arquivos `png/<size>/rclone-<state>.png`, gerados dos SVGs por `rsvg-convert` (comando registrado na evidência).
- **Sized icon dirs**: `hicolor/<size>/{emblems,apps}` por usuário — destino exclusivo da família Python.

## Success Criteria

- **SC-001**: Nautilus 46 em sandbox desenha os três emblemas com o payload embutido (inspeção visual + contagem >0 por cor), e o lab do repositório passa como assertiva positiva.
- **SC-002**: Nemo (validador existente) e Caja seguem pintando sem regressão.
- **SC-003**: Instalar+remover deixa zero arquivos próprios (57 instalados na ativação embutida: 3 + 6 + 24×2), preserva estranhos e retém SVGs com Dolphin instalado.
- **SC-004**: Override sem PNGs é rejeitado pelo erro fixo; override completo instala bytes distinguíveis (incl. PNGs).
- **SC-005**: Gate completo verde nos dois workspaces; suíte Python segue com 30 testes.

## Assumptions

- O feixe C2 completo é instalado (sem bissecionar subconjunto mínimo — DEFER do assess).
- Temas além do Adwaita e a view em lista não são validados neste ciclo (`[NV]` registrados).
- Clarify (R3): nenhuma pergunta ao operador — a única decisão em aberto (predicado de estado) foi resolvida no FR-006 com justificativa; o escopo vem do assess `go`.
