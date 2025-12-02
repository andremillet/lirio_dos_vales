# LAYOUT.md - Especificações Detalhadas da TUI "Zen Mode" para Lirio dos Vales

Este documento descreve completamente o layout da Terminal User Interface (TUI) em "Zen Mode" para o programa Lirio dos Vales, um sistema CLI/TUI para gerenciamento de pacientes. O design mantém a interatividade via Chat/CLI (paradigma imperativo, comando e resposta), adaptado para destacar o Paciente como foco principal, utilizando "Modos" como facilitadores (wrappers) de comandos. Comandos também executáveis isoladamente via terminal para portabilidade e integração com IA. Inspirado no OpenCode, com foco em produtividade médica, minimalismo, indicadores visuais claros e syntax highlighting semântico. Permite reprodução completa em sessões futuras.

## 1. Visão Geral do Layout

### Paradigma
- **CLI/TUI Híbrido**: Comandos executáveis isoladamente via terminal (e.g., `./lirio_dos_vales --search-patient maria`) para automação e IA; TUI como agregador interativo.
- **Interatividade Chat/CLI**: Mantém o fluxo imperativo de comando e resposta, com histórico de audit natural no log da tela. Interface adaptada para destacar o Paciente como foco principal.
- **Full-screen vertical stack (pilha vertical)**: Componentes empilhados verticalmente, ocupando toda a tela do terminal.
- **Margens e Padding**: Conteúdo não encosta nas bordas; padding horizontal de ~2 caracteres (margem leve) ou contêiner central flutuante. Padding vertical mínimo entre componentes.
- **Fonte e Legibilidade**: Monospaced (ex.: JetBrains Mono ou Fira Code com Nerd Fonts). Boa legibilidade para texto denso (códigos, listas).
- **Tema**: Dark/Dracula-like com fundo preto sólido, focado em produtividade para devs/médicos.

### Estrutura de Componentes (De Cima para Baixo)
1. **Header Block** (Bloco de Cabeçalho) - Focado no Paciente, informativo/passivo.
2. **Viewport de Conteúdo** (Chat Stream) - Principal, scrollable, fluxo de chat com widgets renderizados.
3. **Divisor de Estado** (The Divider) - Separador efêmero.
4. **Input Box** (Caixa de Entrada com Modos) - Ativa/em foco, modos como wrappers de comandos.
5. **Rodapé** (Status Bar) - Estado do sistema e atalhos como macros.

### Responsividade
- Adapta a largura do terminal (ex.: colunas 80-200+).
- Altura: Distribui proporcionalmente (header 10%, viewport 60%, divider 5%, input 15%, footer 10%).
- Em terminais pequenos: Trunca texto, mantém estrutura.

## 2. Paleta de Cores (Tema Dark/Dracula-like)
- **Background**: #1E1E1E (Cinza muito escuro, quase preto).
- **Foreground (Texto Principal)**: #D4D4D4 (Branco gelo).
- **Accent Primary (Roxo - Foco/Ativo)**: #BD93F9 (Roxo vibrante para elementos ativos).
- **Accent Secondary (Ouro/Laranja - Destaque/Chaves)**: #FFD700 (Ouro para alertas, labels importantes).
- **Dimmed/Comments (Secundário)**: #6272A4 (Cinza azulado para metadados, subtextos).
- **Erro**: #FF5555 (Vermelho para mensagens de erro).
- **Sucesso**: #50FA7B (Verde para confirmações).
- **Aplicação**: Usar ratatui `Style` com `Color::Rgb(r, g, b)`.

## 3. Componentes Detalhados

### A. Header Block (Bloco de Cabeçalho)
- **Altura**: 2-3 linhas.
- **Indicador Visual**: Barra vertical grossa (┃) na extrema esquerda, cor #6272A4 (dimmed), largura 1 char, altura full do bloco. Indica bloco passivo/informativo.
- **Estados**:
  - **Estado A (Nenhum paciente selecionado)**:
    - **Título**: "# Visão Geral / Plantão". Cor #D4D4D4 (branco gelo), negrito. Alinhado esquerda.
    - **Subtítulo**: "Aguardando seleção de paciente...". Cor #6272A4 (dimmed). Alinhado esquerda.
    - **Metadados (Direita)**: "Pendências Totais: 12 | Última Sync: 10:00". Cor #6272A4. Alinhado direita.
  - **Estado B (Paciente Selecionado - Padrão)**:
    - **Título (Destaque Máximo)**: "Sr. Antônio Carlos da Silva". Cor #D4D4D4 (branco brilhante), negrito. Alinhado esquerda.
    - **Subtítulo (Contexto)**: "Quarto 104-B • 87 anos". Cor #6272A4 (dimmed/cinza). Alinhado esquerda.
    - **Metadados (Direita - Foco Clínico)**: "Pendências: 2 | Último Atend: 28/11 | Status: Estável". Cor #FFD700 (ouro). Alinhado direita. Formato: Pendências (número), Último Atend (data relativa, ex: "há 2 dias"), Status (se disponível).
- **Estilo Geral**: Fundo #1E1E1E, sem bordas extras. Padding interno 1 char horizontal.
- **Adaptação**: Em largura <100, trunca metadados; título sempre visível. Transição automática entre estados baseada na seleção de paciente.

### B. Viewport de Conteúdo (Chat Stream)
- **Altura**: 50-70% da tela, scrollable verticalmente.
- **Paradigma**: Fluxo de chat imperativo (comando e resposta), criando histórico de audit natural. Respostas do sistema renderizam widgets (tabelas, cards) dentro do fluxo, não apenas texto puro.
- **Conteúdo**: Mensagens de chat/respostas de comandos. Cada entrada é um bloco com role implícito (Usuário/Sistema), e conteúdo. Exemplo: Usuário digita "> /search maria" → Sistema responde com lista renderizada como widget no chat.
- **Renderização de Respostas**:
  - **Widgets no Chat**: Permite renderizar tabelas, cards de pacientes, ou blocos formatados (ex.: box com dados clínicos). Exemplo para /info: Renderiza um card com diagnósticos, alergias, medicamentos em formato visual.
  - **Syntax Highlighting Semântico**:
    - **Keys/Labels**: Palavras-chave como "Paciente:", "CPF:", "Diagnósticos:", "Medicamentos:" em #FFD700 (ouro).
    - **Headers**: Títulos de seção como "Dados de Antônio Carlos" em #BD93F9 (roxo).
    - **Listas**: Hífens (-) para itens; numeração para resultados (1., 2.).
    - **Dados Clínicos**: Pretty-printed com indentação; campos em ouro, valores em #D4D4D4.
    - **Mensagens de Sistema**: "Comando executado" em #50FA7B (verde); "Erro" em #FF5555 (vermelho).
- **Espaçamento**:
  - Linhas em branco entre mensagens para respiro.
  - Indentação 2 espaços para sub-itens.
  - Margem interna 1 char.
- **Scroll**: Sempre ativo; setas up/down rolam 1 linha, page up/down rolam página. Scrollbar visual à direita se suportado.
- **Adaptação**: Em altura pequena, mínimo 10 linhas; widgets adaptam largura.

### C. Divisor de Estado (The Divider)
- **Altura**: 1 linha.
- **Ícone**: Quadrado pequeno com contorno (▣) na cor #BD93F9 (roxo), alinhado centro-esquerda.
- **Conteúdo**: "Gerenciamento · lirio_dos_vales · 15.3s". Separador ponto (·) com espaços generosos. Cor #6272A4 (cinza claro). Indica metadados efêmeros do processo atual (ex.: "Listando Pacientes" durante comando).
- **Estilo**: Fundo #1E1E1E, linha horizontal sutil (─) acima/abaixo se necessário.
- **Adaptação**: Centralizado; trunca se largura <50.

### D. Input Box (Caixa de Entrada com Modos)
- **Altura**: 3-5 linhas.
- **Indicador Visual (Foco)**: Barra vertical grossa (┃) na extrema esquerda, cor #BD93F9 (roxo vibrante), largura 1 char, altura full. Indica bloco ativo/em foco.
- **Cursor**: Block Cursor (█) sólido, cor #BD93F9, estático.
- **Modos como Wrappers de Comandos**:
  - **Badge do Modo Atual**: Indicador visual no topo esquerdo, ex.: [NORMAL] (roxo), [PROCURAR] (ciano), [CONDUTA] (laranja). Cicla com TAB.
  - **Modo [NORMAL] (Roxa)**: Placeholder: "Digite comando ou anotação...". Comportamento: Passa texto cru; executa se começa com /, salva como nota rápida se não.
  - **Modo [PROCURAR] (Ciano)**: Placeholder: "Digite nome, CPF ou leito...". Wrapper: Input "maria" → programa vê "/search-patient query=\"maria\"". Economiza digitação.
  - **Modo [CONDUTA] (Laranja)**: Placeholder: "Prescrever ou solicitar...". Wrapper: Prefixa como /prescribe ou abre formulário TUI se input vazio.
- **Linha de Digitação**: Input editável com histórico (setas up/down navegam).
- **Estilo**: Fundo #1E1E1E, borda sutil.
- **Adaptação**: Placeholder trunca em largura pequena; input mínimo 20 chars.

### E. Rodapé (Status Bar)
- **Altura**: 1 linha.
- **Esquerda (Estado do Sistema)**: "Lirio CLI • Care System Active". Cor #6272A4 (cinza). Identidade do software e objetivo (Cuidado e Eficiência).
- **Direita (Atalhos como Macros)**:
  - "TAB: Mudar Modo" (TAB brilhante #FFD700, resto #6272A4). Cicla modos Normal/Busca/Conduta.
  - "F2: Listar" (F2 brilhante #FFD700). Injeta "/list-patients" no input e executa automaticamente.
  - "F5: Sync" (F5 brilhante #FFD700). Força sincronização com banco.
  - "ESC: Clear" (ESC brilhante #FFD700). Limpa o input.
- **Separadores**: · entre itens.
- **Estilo**: Fundo #1E1E1E, alinhamento justificado.
- **Adaptação**: Trunca direita se largura <80; esquerda sempre visível.

## 4. Funcionalidades e Interações

### TUI
- **Navegação**: Setas up/down no viewport rolam; no input, navegam histórico.
- **Eventos**: Enter envia comando; TAB cicla modos; F2/F5/ESC como macros (injetam comandos); mouse opcional para scroll.
- **Modos**: Wrappers facilitam comandos sem IA interpretativa; badge visual indica modo atual.
- **Syntax Parsing**: Simples para highlighting (regex para keys/headers); widgets renderizados no chat.
- **Histórico**: Vec<String> em memória; setas editam input.
- **Scroll**: Sempre ativo no viewport; mouse se habilitado em config.

### CLI
- **Execução Isolada**: Comandos via argumentos (e.g., `--list-patients --page 2`).
- **Saída Estruturada**: Texto para humanos; JSON potencial para IA.
- **Configuração**: Respeita `config.toml` para personalização.
- **Integração**: Facilita uso em scripts/agentes de IA.

## 5. Implementação Técnica (Ratatui)
- **Dependências**: ratatui, crossterm, tui-textarea (para input).
- **Widgets**: Paragraph para header/viewport/footer, custom para divider/input.
- **Layout**: Vertical com `Layout::default().direction(Direction::Vertical)`.
- **Styling**: Aplicar cores via `Style::default().fg(Color::Rgb(r,g,b)).bg(Color::Rgb(30,30,30))`.
- **Event Loop**: Crossterm para keys; redraw frame em cada evento.

## 6. Exemplos de Renderização

### TUI
- **Header (Estado A)**: ┃ # Visão Geral / Plantão  
  Aguardando seleção de paciente...                      Pendências Totais: 12 | Última Sync: 10:00
- **Header (Estado B)**: ┃ Sr. Antônio Carlos da Silva  
  Quarto 104-B • 87 anos                                Pendências: 2 | Último Atend: 28/11 | Status: Estável
- **Viewport (Chat Stream)**: > /search maria  
  [SISTEMA] Resultados da busca:  
  ┌──────────────────────────────────────┐  
  │ 1. Maria Silva - Quarto 101          │  
  │ 2. Maria Santos - Quarto 205         │  
  └──────────────────────────────────────┘  
  > /select 1  
  [SISTEMA] Paciente selecionado.  
  ┌──────────────────────────────────────┐  
  │ Diagnósticos: HAS, Alzheimer         │  
  │ Alergias: [DIPIRONA] (Laranja)       │  
  │                                      │  
  │ Medicamentos Ativos:                 │  
  │ - Losartana 50mg (08h)               │  
  │ - Quetiapina 25mg (22h)              │  
  └──────────────────────────────────────┘
- **Divider**: ▣ Gerenciamento · lirio_dos_vales · 15.3s
- **Input (Modo [PROCURAR])**: [PROCURAR] Digite nome, CPF ou leito...  
  maria█
- **Footer**: Lirio CLI • Care System Active                          TAB: Mudar Modo · F2: Listar · F5: Sync · ESC: Clear

### CLI
```bash
$ ./lirio_dos_vales --list-patients
Página 1 - Pacientes:
1. João Silva - 12345678901
2. Maria Santos - 98765432100

$ ./lirio_dos_vales --search-patient maria
Resultados para 'maria':
1. Maria Silva - 12345678901
2. Maria Santos - 98765432100

$ ./lirio_dos_vales --select-patient 1
Paciente 1 selecionado.
```

Este documento permite reprodução completa: copie cores, layouts e estilos para ratatui.