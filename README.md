# Saudador CLI - Paradigma de Ferramentas CLI Configuráveis

Este projeto apresenta um paradigma simples para desenvolver ferramentas de linha de comando (CLI) configuráveis via arquivos TOML. Inspirado em ferramentas como `just` e `ujust`, permite definir "receitas" (comandos) em um arquivo de configuração, executando-as dinamicamente sem recompilar o código.

## Paradigma

- **Configuração Declarativa**: Comandos são definidos em `config.toml`, não no código. Adicione/edit/remova comandos editando o TOML ou importando arquivos `.command`.
- **Execução Dinâmica**: O programa lê o config em runtime, lista opções via fzf (para seleção interativa) ou executa diretamente.
- **Importação Modular**: Permite importar comandos de arquivos externos via `--import`, facilitando compartilhamento e organização.
- **Extensibilidade**: Fácil adicionar novos comandos; ideal para automação, scripts pessoais ou ferramentas de equipe.
- **Linguagens**: Implementável em Bash, Rust, Go, etc. Aqui, exemplo em Rust para performance e portabilidade.

## Instalação

1. Baixe o executável `saudador` (ex.: de releases do repositório).
2. Coloque `saudador` e `config.toml` no mesmo diretório.
3. Torne executável: `chmod +x saudador`.

## Uso

### Comandos Diretos
```bash
./saudador ola-mundo          # Executa "ola mundo!"
./saudador ola-nome           # Pede nome e saúda
./saudador numeros-aleatorios # Lista 10 números aleatórios 1-30
```

### Seleção Interativa
```bash
./saudador --options  # Abre menu fzf para escolher comando
```

### Importar Comandos
```bash
./saudador --import /caminho/para/arquivo.command  # Importa e adiciona ao config.toml
```

### Adicionar Novos Comandos
Edite `config.toml` manualmente:
```toml
[novo-comando]
action = "echo 'Olá, novo comando!'"
```
Ou importe de arquivos `.command`:
```bash
./saudador --import /caminho/para/arquivo.command  # Adiciona ao config.toml após checagens
```
Reinicie ou recarregue o programa.

## Estrutura do config.toml

- **Chaves**: Nomes dos comandos (ex.: `[ola-mundo]`).
- **Campos**: 
  - `action`: Comando shell a executar (ex.: `"echo 'texto'"`).

Exemplo completo:
```toml
[ola-mundo]
action = "echo 'ola mundo!'"

[ola-nome]
action = "echo 'Digite seu nome:'; read nome; echo \"ola $nome\""

[numeros-aleatorios]
action = "for i in {1..10}; do echo $((RANDOM % 30 + 1)); done"
```

## Desenvolvimento

### Implementação Básica
1. Leia `config.toml` (use bibliotecas como `serde` + `toml` em Rust).
2. Parseie em mapa de comandos.
3. Para `--options`: Liste chaves para fzf.
4. Para `--import`: Cheque arquivo, parseie, valide conflitos, anexe ao config.toml.
5. Execute ação via subprocess (ex.: `sh -c action`).

### Vantagens do Paradigma
- **Manutenibilidade**: Separa lógica de configuração.
- **Colaboração**: Equipes editam config sem código.
- **Reusabilidade**: Padrão aplicável a qualquer CLI (builds, deploys, etc.).

### Extensões Possíveis
- Suporte a YAML/JSON.
- Validação de config.
- Cache de comandos.
- Integração com shells (autocompletar).
- Repositório de imports (semelhante a pip/cargo).

## Contribuição
Abra issues/PRs para melhorias. Licença: MIT.

Este paradigma simplifica CLIs, tornando-as mais acessíveis e poderosas. Experimente e adapte!