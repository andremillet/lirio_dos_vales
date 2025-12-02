# LAYOUT.md - Especificações Detalhadas da TUI "Zen Mode" para Lirio dos Vales

Este documento descreve completamente o layout da Terminal User Interface (TUI) em "Zen Mode" para o programa Lirio dos Vales, um CLI para gerenciamento de pacientes. O design é inspirado no OpenCode, adaptado para produtividade em contexto médico, com foco em minimalismo, indicadores visuais claros e syntax highlighting semântico. Permite reprodução completa em sessões futuras.

## 1. Visão Geral do Layout

### Paradigma
- **Full-screen vertical stack (pilha vertical)**: Componentes empilhados verticalmente, ocupando toda a tela do terminal.
- **Margens e Padding**: Conteúdo não encosta nas bordas; padding horizontal de ~2 caracteres (margem leve) ou contêiner central flutuante. Padding vertical mínimo entre componentes.
- **Fonte e Legibilidade**: Monospaced (ex.: JetBrains Mono ou Fira Code com Nerd Fonts). Boa legibilidade para texto denso (códigos, listas).
- **Tema**: Dark/Dracula-like, focado em produtividade para devs/médicos.

### Estrutura de Componentes (De Cima para Baixo)
1. **Header Block** (Bloco de Cabeçalho) - Informativo/passivo.
2. **Viewport de Conteúdo** (Chat/Log) - Principal, scrollable.
3. **Divisor de Estado** (The Divider) - Separador efêmero.
4. **Input Box** (Caixa de Entrada) - Ativa/em foco.
5. **Rodapé** (Status Bar) - Metadados e atalhos.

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
- **Linha 1 (Título)**: Texto em negrito: "# Gerenciamento de Pacientes". Cor #D4D4D4. Alinhado esquerda.
- **Linha 2 (Subtítulo/Comando)**: Texto dimmed: "Lista e detalhes de pacientes". Cor #6272A4. Alinhado esquerda.
- **Direita (Metadados)**: Alinhado à direita na linha do título. Formato: "[Nome do Usuario] [@username] [Funcao]". Exemplo: "[Andre Millet] [@andremillet] [Medico]". Cor #BD93F9 (roxo). Espaçamento monospaced fixo para alinhamento.
- **Estilo Geral**: Fundo #1E1E1E, sem bordas extras. Padding interno 1 char horizontal.
- **Adaptação**: Em largura <100, trunca metadados; título sempre visível.

### B. Viewport de Conteúdo (Chat/Log)
- **Altura**: 50-70% da tela, scrollable verticalmente.
- **Conteúdo**: Mensagens de chat/respostas de comandos. Cada mensagem é um bloco com timestamp implícito (não exibido), role (ex.: "Sistema", "Usuário"), e texto.
- **Syntax Highlighting Semântico**:
  - **Keys/Labels**: Palavras-chave como "Paciente:", "CPF:", "Diagnósticos:", "Medicamentos:", "Atendimentos:", "Solicitacoes:" renderizadas em #FFD700 (ouro).
  - **Headers**: Títulos de seção como "1. Nome do Paciente", "Dados Clínicos" em #BD93F9 (roxo).
  - **Listas**: Hífens (-) simples para itens; numeração para pacientes (1., 2.).
  - **Dados Clínicos**: JSON pretty-printed com indentação 2 espaços; campos destacados em ouro; valores em #D4D4D4.
  - **Mensagens de Sistema**: "Comando executado com sucesso" em #50FA7B (verde); "Erro: Comando inválido" em #FF5555 (vermelho).
- **Espaçamento**:
  - Linhas em branco entre parágrafos/mensagens para "respiro".
  - Indentação suave (2 espaços) para sub-itens (ex.: medicamentos em lista).
  - Margem interna 1 char.
- **Scroll**: Sempre ativo; setas up/down rolam 1 linha, page up/down rolam página (altura do viewport). Indicador visual: scrollbar à direita se ratatui suportar.
- **Adaptação**: Em altura pequena, viewport mínimo 10 linhas; texto quebra linhas naturalmente.

### C. Divisor de Estado (The Divider)
- **Altura**: 1 linha.
- **Ícone**: Quadrado pequeno com contorno (▣) na cor #BD93F9 (roxo), alinhado centro-esquerda.
- **Conteúdo**: "Gerenciamento · lirio_dos_vales · 15.3s". Separador ponto (·) com espaços generosos. Cor #6272A4 (cinza claro). Indica metadados efêmeros do processo atual (ex.: "Listando Pacientes" durante comando).
- **Estilo**: Fundo #1E1E1E, linha horizontal sutil (─) acima/abaixo se necessário.
- **Adaptação**: Centralizado; trunca se largura <50.

### D. Input Box (Caixa de Entrada Ativa)
- **Altura**: 3-5 linhas.
- **Indicador Visual (Foco)**: Barra vertical grossa (┃) na extrema esquerda, cor #BD93F9 (roxo vibrante), largura 1 char, altura full. Indica bloco ativo/em foco.
- **Cursor**: Block Cursor (█) sólido, cor #BD93F9, estático (não piscante para foco zen).
- **Prompt/Contexto (Breadcrumbs)**: Texto acima da linha de digitação: "List OpenCode Zen Pacientes Fast 1". "List" em #BD93F9 (roxo ativo), resto em #6272A4 (cinza). Sugere "breadcrumbs" ou tags de modo (ex.: "List" para listar pacientes).
- **Linha de Digitação**: Input editável com histórico (setas up/down navegam comandos anteriores).
- **Estilo**: Fundo #1E1E1E, borda sutil se ratatui permitir.
- **Adaptação**: Breadcrumbs truncam em largura pequena; input mínimo 20 chars.

### E. Rodapé (Status Bar)
- **Altura**: 1 linha.
- **Esquerda**: Caminho do diretório atual "~/lirio_dos_vales" em #6272A4 (cinza).
- **Direita (Shortcuts & LSP)**:
  - "tab switch mode" ("tab" brilhante #FFD700, resto #6272A4).
  - "ctrl+p pacientes" ("ctrl+p" brilhante #FFD700, resto #6272A4).
  - "• 1 LSP" (ponto • verde #50FA7B indicando online, "1 LSP" #6272A4).
  - "/help" no canto inferior direito extremo, #6272A4.
- **Separadores**: Espaços ou · entre itens.
- **Estilo**: Fundo #1E1E1E, alinhamento justificado.
- **Adaptação**: Trunca direita se largura <80; esquerda sempre "~/lirio_dos_vales".

## 4. Funcionalidades e Interações
- **Navegação**: Setas up/down no viewport rolam; no input, navegam histórico.
- **Eventos**: Enter envia comando; Esc sai; mouse ignorado.
- **Syntax Parsing**: Simples para highlighting (regex para keys/headers).
- **Histórico**: Vec<String> em memória; setas editam input.
- **Scroll**: Sempre ativo no viewport; manual no terminal para overflow.

## 5. Implementação Técnica (Ratatui)
- **Dependências**: ratatui, crossterm, tui-textarea (para input).
- **Widgets**: Paragraph para header/viewport/footer, custom para divider/input.
- **Layout**: Vertical com `Layout::default().direction(Direction::Vertical)`.
- **Styling**: Aplicar cores via `Style::default().fg(Color::Rgb(r,g,b)).bg(Color::Rgb(30,30,30))`.
- **Event Loop**: Crossterm para keys; redraw frame em cada evento.

## 6. Exemplos de Renderização
- **Header**: ┃ # Gerenciamento de Pacientes  
  Lista e detalhes de pacientes                          [Andre Millet @andremillet Medico]
- **Viewport**: Paciente: João Silva (ouro)  
  CPF: 12345678901 (ouro)  
  Dados Clínicos: {  
    "diagnosticos": [],  
    "medicamentos": []  
  }
- **Divider**: ▣ Gerenciamento · lirio_dos_vales · 15.3s
- **Input**: List OpenCode Zen Pacientes Fast 1  
  > /list-patients█
- **Footer**: ~/lirio_dos_vales                          tab switch mode  ctrl+p pacientes  • 1 LSP  /help

Este documento permite reprodução completa: copie cores, layouts e estilos para ratatui.