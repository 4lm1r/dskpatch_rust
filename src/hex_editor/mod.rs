use std::io;
use std::time::{Duration, Instant};
use crossterm::event::{self, Event};

pub mod window_manager;
pub mod ui_renderer;
pub mod file_manager;
pub mod input_handler;

use window_manager::WindowManager;
use ui_renderer::UIRenderer;
use file_manager::FileManager;
use input_handler::InputHandler;

pub const ROWS: usize = 16;
pub const COLS: usize = 16;
pub const BLOCK_SIZE: u64 = 256;

#[derive(PartialEq)]
pub enum EditMode {
    Hex,
    Ascii,
}

pub struct HexEditor {
    pub data: [[u8; COLS]; ROWS],
    pub address: u64,
    pub pp: i32,
    pub i: usize, 
    pub k: usize,
    pub status_message: Option<String>,
    pub message_time: Option<Instant>,
    pub edit_mode: EditMode,
    pub mostrando_ajuda: bool,
    
    // Controle do arquivo dinâmico
    pub arquivo_carregado: bool,       
    pub digitando_nome_arquivo: bool,  
    pub input_buffer: String,
    pub tamanho_arquivo: u64,
    pub perguntando_sair: bool,
    pub deseja_sair: bool,
    
    pub bloco_modificado: bool,
    pub arquivo_modificado: bool,

    // Encapsulado em Option de forma explícita
    pub file_manager: Option<FileManager>, 
    window_manager: WindowManager, 
    ui_renderer: UIRenderer,
}

impl HexEditor {
    pub fn new(filename: Option<String>) -> Self {
        // Inicializa as variáveis dependendo se o nome foi passado ou não
        let (fm_opt, carregado) = match filename {
            Some(name) => (Some(FileManager::new(&name)), true),
            None => (None, false),
        };

        Self {
            data: [[0u8; COLS]; ROWS],
            address: 0,
            pp: 1,
            i: 0,
            k: 0,
            status_message: None,
            message_time: None,
            edit_mode: EditMode::Hex,
            mostrando_ajuda: false,
            arquivo_carregado: carregado,
            digitando_nome_arquivo: false,
            input_buffer: String::new(),
            tamanho_arquivo: 0,
            perguntando_sair: false,
            deseja_sair: false,
            bloco_modificado: false,
            arquivo_modificado: false,
            file_manager: fm_opt, // Atribui corretamente o Option<FileManager>
            window_manager: WindowManager::new(),
            ui_renderer: UIRenderer::new(),
        }
    }

    pub fn initialize(&mut self) -> io::Result<()> {
        if self.arquivo_carregado {
            if let Some(fm) = &self.file_manager {
                let _ = fm.map_memory(self.address, BLOCK_SIZE, &mut self.data);
                
                if let Ok(metadata) = std::fs::metadata(&fm.path) {
                    self.tamanho_arquivo = metadata.len();
                }
            }
        }
        Ok(())
    }
        pub fn run(&mut self) -> io::Result<()> {
        let mut terminal = self.window_manager.init_terminal()?;

        loop {
            // Renderiza o layout da tela a cada iteração
            terminal.draw(|f| {
                self.ui_renderer.render_layout(f, self);
            })?;

            // Escuta eventos de teclado e redimensionamento
            if event::poll(Duration::from_millis(16))? {
                match event::read()? {
                    Event::Resize(_, _) => {
                        terminal.autoresize()?;
                    }
                    Event::Key(key_event) => {
                        // Passa o teclado para o handler processar os estados
                        InputHandler::new().handle_input(key_event, self);
                    }
                    _ => {}
                } // Fim do match event::read()
            } // Fim do if event::poll

              // CORRIGIDO: Agora a checagem é direta e imutável via booleano dedicado!
            if self.deseja_sair {
                break;
            }
        } // Fim do loop principal
        
        // NOVO: Força o Crossterm a devolver o terminal para o estado normal do Linux
        // Isso desativa o modo Raw e fecha a tela alternativa de forma limpa!
        let _ = WindowManager::restore_terminal();

        Ok(())
    } // Fim da função run
} // Fim do bloco impl HexEditor


   

