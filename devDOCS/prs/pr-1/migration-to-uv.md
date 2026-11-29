# Migração do Projeto para Utilizar `uv` em vez do Poetry

## Descrição

Este issue documenta a migração completa do projeto `rclone-desktop-integration` da ferramenta Poetry para a ferramenta `uv` para gerenciamento de dependências e ambientes virtuais. Esta mudança faz parte do nosso compromises contínuo com a modernização da stack de desenvolvimento e melhoria da eficiência do processo de desenvolvimento.

## Motivação

A ferramenta `uv` é uma ferramenta moderna, extremamente rápida e promissora para gerenciamento de dependências Python. Ela oferece vantagens significativas em termos de velocidade e simplicidade em relação ao Poetry, especialmente para projetos em phase inicial como o nosso.

## Alterações Realizadas

### 1. Atualização do `pyproject.toml`

- Conversão completa do formato do arquivo para set compatível com `uv`
- Atualização das seções de dependências e grupos de desenvolvimento
- Resolução de problems com setuptools e descoberta de pacotes

### 2. Criação do `uv.lock`

- Geração do novo arquivo de lock usando `uv lock`

### 3. Atualização dos Scripts de Desenvolvimento

- Modificação do `scripts/run_checks.sh` para usar `uv sync` e commandos diretamente
- Remoção de todas as referências ao Poetry nos scripts

### 4. Atualização do Workflow de CI/CD

- Modificação do `.github/workflows/ci.yml` para usar `uv` em vez de Poetry
- Atualização do caching para usar `uv.lock`

### 5. Atualização da Documentação

- Atualização do `CONTRIBUTING.md` com as novas instruções de instalação

## Benefícios da Migração

- **Velocidade**: O `uv` oferece uma experiência de desenvolvimento significativamente mais rápida
- **Modernidade**: Adoção de uma ferramenta de ponta que está se tornando o padrão da indústria
- **Simplicidade**: Unificação das funcionalidades de gerenciamento de dependências, ambientes virtuais e execução de scripts

## Verificação

Todos os commandos de desenvolvimento foram testados e estão funcionando corretamente:
- `uv sync --all-extras --dev` cria o ambiente virtual com sucesso
- `pytest`, `ruff`, `mypy` funcionam corretamente no ambiente
- Os pacotes do projeto (`rclone_rc_client`, `gui`) são importados com sucesso

## Próximos Passos

1. Monitorar o workflow de CI/CD para garantir que está funcionando corretamente
2. Atualizar qualquer documentação adicional que mencione Poetry
3. Treinar a equipe sobre o uso do `uv`
