# dskpatch-rust

Um editor hexadecimal robusto desenvolvido em Rust, focado em manipulação de arquivos binários e imagens de disco. Este projeto é uma evolução de uma ferramenta clássica escrita originalmente em C++ com ncurses, agora modernizada para o ecossistema Rust.

## 🚀 Funcionalidades

- **Edição Hexadecimal**: Visualização e modificação de bytes em tempo real.
- **Modo ASCII**: Alternância rápida entre visualização Hex e ASCII para facilitar a leitura de strings.
- **Interface TUI**: Interface de terminal moderna e responsiva utilizando **Ratatui** e **Crossterm**.
- **Gerenciamento de Janelas**: Layout flexível para visualização de dados e mensagens de status.
- **Carregamento Dinâmico**: Suporte para abrir arquivos via argumentos de linha de comando.

## 🛠️ Tecnologias Utilizadas

- [Rust](https://rust-lang.org) (Edição 2024)
- [Ratatui](https://ratatui.rs) - Para a interface de usuário (TUI).
- [Crossterm](https://github.com) - Para manipulação de eventos de terminal e modo raw.

## 📂 Estrutura do Projeto

O programa é dividido em módulos para garantir manutenibilidade:

- `file_manager`: Gerencia a leitura/escrita e mapeamento de memória dos arquivos.
- `input_handler`: Processa as entradas do teclado e estados do editor.
- `ui_renderer`: Responsável por desenhar a interface no terminal.
- `window_manager`: Controla o ciclo de vida do terminal (modo raw, tela alternativa).
- `mod`: Core do editor, contendo o loop principal (`run`) e inicialização.

## 📥 Instalação e Compilação

Como você está no **Arch Linux**, certifique-se de ter o Rust instalado (`sudo pacman -S rust`).

1. Clone o repositório:
   ```bash
   git clone https://github.com
   cd dskpatch_rust
   ```

2. Compile e execute:
   ```bash
   cargo run -- <caminho_do_arquivo>
   ```

## 🎮 Como Usar

- Utilize as setas ou teclas de navegação para mover o cursor.
- Alterne entre os modos Hex e ASCII conforme a necessidade.
- O programa gerencia automaticamente a limpeza do terminal ao sair, retornando ao estado original do seu shell.

## 📝 Licença

Este projeto é de uso pessoal. Sinta-se à vontade para explorar e modificar.

---
*Desenvolvido como um hobby técnico para modernizar ferramentas legadas de C++ para Rust.*

