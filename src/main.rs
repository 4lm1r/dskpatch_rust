use std::env;
use std::io;
use std::process;

// Declaração do módulo hex_editor (que contém a pasta hex_editor com mod.rs)
mod hex_editor;

use hex_editor::HexEditor;

fn main() -> io::Result<()> {
    // 1. Coleta os argumentos da linha de comando
    let args: Vec<String> = env::args().collect();

    // 2. Determina se um nome de arquivo foi fornecido
    // dskpatch <arquivo>
    let filename = if args.len() > 1 {
        Some(args[1].clone())
    } else {
        None
    };

    // 3. Instancia o editor. 
    // O seu mod.rs define: pub fn new(filename: Option<String>) -> Self
    let mut editor = HexEditor::new(filename);

    // 4. Inicializa o programa (mapeamento de memória, metadados, etc.)
    if let Err(e) = editor.initialize() {
        eprintln!("Erro ao inicializar o editor: {}", e);
        process::exit(1);
    }

    // 5. Executa o loop principal do programa
    // O seu mod.rs já cuida de iniciar o terminal, desenhar e restaurar ao sair
    if let Err(e) = editor.run() {
        // Caso ocorra um erro crítico durante a execução, 
        // garantimos que o terminal volte ao estado normal antes de mostrar o erro.
        let _ = hex_editor::window_manager::WindowManager::restore_terminal();
        eprintln!("Erro durante a execução: {}", e);
        process::exit(1);
    }

    Ok(())
}

