use std::io::{self, stdout, Stdout};
use crossterm::{
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{backend::CrosstermBackend, Terminal};

pub struct WindowManager {
    // Mantemos uma instância oculta do Terminal do Ratatui apenas se necessário,
    // mas a prática idiomática é que ele viva no escopo do loop do seu `run()`.
}

impl WindowManager {
    pub fn new() -> Self {
        Self {}
    }

    /// Inicializa o terminal de forma segura (Substitui o initscr / createWindows)
    /// Habilita o modo raw (captura teclas imediatamente) e limpa a tela em modo alternativo
    pub fn init_terminal(&self) -> io::Result<Terminal<CrosstermBackend<Stdout>>> {
        enable_raw_mode()?;
        stdout().execute(EnterAlternateScreen)?;
        
        let backend = CrosstermBackend::new(stdout());
        let terminal = Terminal::new(backend)?;
        
        Ok(terminal)
    }

    // Nota: O método de destruição (~WindowManager / cleanup) foi substituído por uma função estática
    // auxiliar. No Rust, o terminal é restaurado chamando isso antes de sair do programa.
    /// Restaura o terminal ao seu estado original (Substitui o ~WindowManager e endwin)
    pub fn restore_terminal() -> io::Result<()> {
        disable_raw_mode()?;
        stdout().execute(LeaveAlternateScreen)?;
        Ok(())
    }
    
    // Os métodos handleResize(), handleSigwinch() e as flags estáticas de redimensionamento
    // foram totalmente eliminados porque o Crossterm faz isso de forma transparente em segundo plano.
}

/// Implementamos a trait Drop do Rust (O destruidor/finalizador nativo da linguagem).
/// Se o objeto WindowManager sair de escopo por qualquer motivo (término do programa ou erro catastrófico/panic),
/// o terminal do Linux será restaurado automaticamente, evitando que o terminal do usuário fique quebrado.
impl Drop for WindowManager {
    fn drop(&mut self) {
        let _ = Self::restore_terminal();
    }
}

