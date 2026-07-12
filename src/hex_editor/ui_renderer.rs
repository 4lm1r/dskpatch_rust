use crate::hex_editor::{EditMode, HexEditor};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};
use std::time::Duration;

pub struct UIRenderer {
    // Vetores utilitários de strings para cabeçalhos (equivalentes a list e head)
    headers: Vec<String>,
}

impl UIRenderer {
    pub fn new() -> Self {
        Self {
            headers: (0..16).map(|i| format!("{:02X}", i)).collect(),
        }
    }

    /// Formata o endereço hexadecimal com preenchimento de zeros à esquerda (Substitui format_address)
    fn format_address(&self, addr: u64) -> String {
        format!("{:08X}", addr)
    }

    /// Orquestra o desenho completo da tela a cada ciclo (Substitui o fluxo do fillBoard/displayHeaders)
    pub fn render_layout(&self, frame: &mut Frame, editor: &HexEditor) {
        // 1. DIVISÃO VERTICAL EM 4 PARTES: Título, Corpo, Painel de Atalhos Fixo, e Barra de Status/Prompt
        let chunks_verticais = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // 1. BARRA DE TÍTULO
                Constraint::Min(16),   // 2. ÁREA CENTRAL DOS DADOS (HEX/ASCII)
                Constraint::Length(5), // 3. NOVO: PAINEL FIXO DE ATALHOS (MULTILINHA)
                Constraint::Length(3), // 4. BARRA DE STATUS / PROMPT DE INPUT
            ])
            .split(frame.size());

        // --- RENDERIZANDO A BARRA DE TÍTULO ---
        let texto_titulo = if editor.arquivo_carregado {
            format!(
                "DSKPATCH | Tamanho do Arquivo: {} bytes",
                editor.tamanho_arquivo
            )
        } else {
            "DSKPATCH".to_string()
        };
        let widget_titulo = Paragraph::new(Span::styled(
            texto_titulo,
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ))
        .alignment(ratatui::layout::Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
        frame.render_widget(widget_titulo, chunks_verticais[0]);

        // 2. DIVISÃO HORIZONTAL DO CORPO CENTRAL (Ajustado o tamanho para comportar caixas completas)
        let chunks_horizontais = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(12), // Offset (Aumentado de 10 para 12)
                Constraint::Length(52), // Hex View (Aumentado de 50 para 52)
                Constraint::Length(20), // ASCII (Aumentado de 18 para 20)
                Constraint::Min(0),     // Resto
            ])
            .split(chunks_verticais[1]); // Usa a área central para desenhar as tabelas

        if editor.arquivo_carregado {
            // --- COMPONENTE 1: COLUNA DE ENDEREÇOS ---
            let mut linhas_endereco = Vec::new();
            linhas_endereco.push(Line::from(""));

            for row in 0..16 {
                let offset_linha = editor.address + (row * 16) as u64;
                let texto_offset = self.format_address(offset_linha);
                linhas_endereco.push(Line::from(Span::styled(
                    texto_offset,
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                )));
            }
            // A caixa do Offset permanece estática na cor amarela
            let widget_endereco = Paragraph::new(linhas_endereco)
                .block(Block::default().borders(Borders::ALL).title(" Offset "));
            frame.render_widget(widget_endereco, chunks_horizontais[0]);

            // --- COMPONENTE 2: PAINEL HEXADECIMAL COM BORDA DINÂMICA ---
            let mut linhas_hex = Vec::new();
            let cabecalho_hex: Vec<Span> = self
                .headers
                .iter()
                .map(|h| {
                    Span::styled(
                        format!("{} ", h),
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    )
                })
                .collect();
            linhas_hex.push(Line::from(cabecalho_hex));

            for row in 0..16 {
                let mut spans_linha = Vec::new();
                for col in 0..16 {
                    let byte = editor.data[row][col];
                    let texto_byte = format!("{:02X} ", byte);

                    if row == editor.i && col == editor.k {
                        let cor_cursor = if editor.edit_mode == EditMode::Hex {
                            Color::Magenta
                        } else {
                            Color::DarkGray
                        };
                        spans_linha.push(Span::styled(
                            texto_byte,
                            Style::default()
                                .bg(cor_cursor)
                                .fg(Color::White)
                                .add_modifier(Modifier::BOLD),
                        ));
                    } else {
                        spans_linha.push(Span::from(texto_byte));
                    }
                }
                linhas_hex.push(Line::from(spans_linha));
            }

            // NOVO: Define a cor da borda do Hex baseada no foco ativo
            let estilo_borda_hex = if editor.edit_mode == EditMode::Hex {
                Style::default()
                    .fg(Color::Magenta)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            };

            let widget_hex = Paragraph::new(linhas_hex).block(
                Block::default()
                    .borders(Borders::ALL) // Borda completa para contornar o painel
                    .title(" Hex View ")
                    .border_style(estilo_borda_hex), // Aplica o destaque
            );
            frame.render_widget(widget_hex, chunks_horizontais[1]);

            // --- COMPONENTE 3: PAINEL ASCII COM BORDA DINÂMICA ---
            let mut lines_ascii = Vec::new();
            lines_ascii.push(Line::from(Span::styled(
                "0123456789ABCDEF",
                Style::default().fg(Color::Yellow),
            )));

            for row in 0..16 {
                let mut spans_linha = Vec::new();
                for col in 0..16 {
                    let byte = editor.data[row][col];
                    let c = if (32..=126).contains(&byte) {
                        byte as char
                    } else {
                        '.'
                    };
                    let texto_char = format!("{}", c);

                    if row == editor.i && col == editor.k {
                        let cor_cursor = if editor.edit_mode == EditMode::Ascii {
                            Color::Magenta
                        } else {
                            Color::DarkGray
                        };
                        spans_linha.push(Span::styled(
                            texto_char,
                            Style::default()
                                .bg(cor_cursor)
                                .fg(Color::White)
                                .add_modifier(Modifier::BOLD),
                        ));
                    } else {
                        spans_linha.push(Span::from(texto_char));
                    }
                }
                lines_ascii.push(Line::from(spans_linha));
            }

            // NOVO: Define a cor da borda do ASCII baseada no foco ativo
            let estilo_borda_ascii = if editor.edit_mode == EditMode::Ascii {
                Style::default()
                    .fg(Color::Magenta)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            };

            let widget_ascii = Paragraph::new(lines_ascii).block(
                Block::default()
                    .borders(Borders::ALL) // Borda completa para contornar o painel
                    .title(" ASCII ")
                    .border_style(estilo_borda_ascii), // Aplica o destaque
            );
            frame.render_widget(widget_ascii, chunks_horizontais[2]);
        } else {
            // TELA SE NENHUM ARQUIVO ESTIVER ABERTO
            let tela_vazia = Paragraph::new(vec![
                Line::from(""),
                Line::from("  Nenhum arquivo carregado no momento."),
                Line::from("  Pressione [Ctrl + O] para abrir um arquivo do sistema."),
            ])
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Editor Vazio "),
            );
            frame.render_widget(tela_vazia, chunks_verticais[1]);
        }

        // --- COMPONENTE 4: NOVO PAINEL MULTILINHA DE ATALHOS FIXO ---
        // Ele exibe todos os comandos organizados por colunas de texto virtuais
        let linhas_guia = vec![
            Line::from(vec![
                Span::styled(" [Setas]   ", Style::default().fg(Color::Cyan)),
                Span::from("Mover Cursor       "),
                Span::styled(" [TAB]      ", Style::default().fg(Color::Cyan)),
                Span::from("Alternar Foco (Hex/ASCII)"),
            ]),
            Line::from(vec![
                Span::styled(" [PgUp/dn] ", Style::default().fg(Color::Cyan)),
                Span::from("Mudar Bloco (256b) "),
                Span::styled(" [Ctrl + S] ", Style::default().fg(Color::Cyan)),
                Span::from("Salvar Modificações em Disco"),
            ]),
            Line::from(vec![
                Span::styled(" [Ctrl + O]", Style::default().fg(Color::Cyan)),
                Span::from("Abrir Arquivo      "),
                Span::styled(" [Ctrl + H] ", Style::default().fg(Color::Cyan)),
                Span::from("Manual de Ajuda | "),
                Span::styled("[Ctrl + Q] ", Style::default().fg(Color::Red)),
                Span::from("Sair"),
            ]),
        ];
        let widget_guia = Paragraph::new(linhas_guia).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Guia Rápido de Atalhos "),
        );
        frame.render_widget(widget_guia, chunks_verticais[2]);

        // --- COMPONENTE 5: BARRA DE STATUS / PROMPT DINÂMICA (CHUNK FINAL [3]) ---
        let mut estilo_barra = Style::default();
        let mut exibir_mensagem = false;

        if let (Some(_msg), Some(tempo_criacao)) = (&editor.status_message, editor.message_time) {
            if tempo_criacao.elapsed() < Duration::from_secs(3) {
                exibir_mensagem = true;
            }
        }

        let texto_status = if exibir_mensagem {
            let msg = editor.status_message.as_ref().unwrap();
            if msg.contains("Error") {
                estilo_barra = estilo_barra.fg(Color::Red).add_modifier(Modifier::BOLD);
            } else {
                estilo_barra = estilo_barra.fg(Color::Green).add_modifier(Modifier::BOLD);
            }
            format!(" NOTIFICAÇÃO: {}", msg)
        } else {
            " Pronto.".to_string()
        };

        let widget_status = Paragraph::new(texto_status).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Status / Prompt ")
                .border_style(estilo_barra),
        );
        frame.render_widget(widget_status, chunks_verticais[3]);

        // --- COMPONENTE 6: POP-UP DE AJUDA SOBREPOSTO (SOBRE TUDO SE ATIVO) ---
        if editor.mostrando_ajuda {
            let area = frame.size();
            let largura = 70;
            let altura = 13;
            let popup_area = Rect::new(
                (area.width.saturating_sub(largura)) / 2,
                (area.height.saturating_sub(altura)) / 2,
                largura.min(area.width),
                altura.min(area.height),
            );

            let texto_ajuda = vec![
                Line::from(Span::styled(
                    " COMANDOS COMPLETOS DO DSKPATCH",
                    Style::default()
                        .add_modifier(Modifier::BOLD)
                        .fg(Color::Yellow),
                )),
                Line::from(""),
                Line::from(vec![
                    Span::styled(" [Setas]             ", Style::default().fg(Color::Cyan)),
                    Span::from("Mover o cursor entre os bytes"),
                ]),
                Line::from(vec![
                    Span::styled(" [TAB]               ", Style::default().fg(Color::Cyan)),
                    Span::from("Alternar foco de digitação (HEX / ASCII)"),
                ]),
                Line::from(vec![
                    Span::styled(" [+/-] ou [PgUp/Dn]  ", Style::default().fg(Color::Cyan)),
                    Span::from("Avançar / Retroceder blocos (paginação)"),
                ]),
                Line::from(vec![
                    Span::styled(" [0-9, A-F]          ", Style::default().fg(Color::Cyan)),
                    Span::from("Editar byte selecionado (no modo HEX)"),
                ]),
                Line::from(vec![
                    Span::styled(" [Caractere Legível] ", Style::default().fg(Color::Cyan)),
                    Span::from("Editar byte via caractere (no modo ASCII)"),
                ]),
                Line::from(vec![
                    Span::styled(" [Ctrl + O]          ", Style::default().fg(Color::Cyan)),
                    Span::from("Abrir novo arquivo por nome"),
                ]),
                Line::from(vec![
                    Span::styled(" [Ctrl + S]          ", Style::default().fg(Color::Cyan)),
                    Span::from("Gravar alterações atuais e atualizar tamanho"),
                ]),
                Line::from(vec![
                    Span::styled(" [Ctrl + H]          ", Style::default().fg(Color::Cyan)),
                    Span::from("Abrir / Fechar esta tela de ajuda"),
                ]),
                Line::from(vec![
                    Span::styled(" [Ctrl + Q]          ", Style::default().fg(Color::Cyan)),
                    Span::from("Encerrar o programa com segurança"),
                ]),
                Line::from(""),
                Line::from(Span::styled(
                    " Pressione [ESC] ou [Ctrl+H] para retornar ao editor",
                    Style::default()
                        .add_modifier(Modifier::ITALIC)
                        .fg(Color::DarkGray),
                )),
            ];
            let widget_ajuda = Paragraph::new(texto_ajuda).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" MANUAL DE AJUDA ")
                    .border_style(Style::default().fg(Color::Yellow)),
            );
            frame.render_widget(Clear, popup_area);
            frame.render_widget(widget_ajuda, popup_area);
        }
        // --- NOVO COMPONENTE 7: POP-UP SOBREPOSTO PARA ABRIR ARQUIVO ---
        if editor.digitando_nome_arquivo {
            let area = frame.size();
            let largura = 60;
            let altura = 5; // Altura menor ideal para apenas uma linha de digitação
            let popup_area = Rect::new(
                (area.width.saturating_sub(largura)) / 2,
                (area.height.saturating_sub(altura)) / 2,
                largura.min(area.width),
                altura.min(area.height),
            );

            // Monta o visual interno do campo de texto com um cursor simulado '█'
            let texto_input = vec![
                Line::from(""),
                Line::from(vec![
                    Span::styled(
                        " Caminho: ",
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::from(format!("{}█", editor.input_buffer)),
                ]),
            ];

            let widget_abrir = Paragraph::new(texto_input).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" ABRIR ARQUIVO ")
                    .border_style(
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
            );

            frame.render_widget(Clear, popup_area); // Apaga os bytes que ficariam atrás da janela
            frame.render_widget(widget_abrir, popup_area); // Desenha o pop-up centralizado
        }
        // --- NOVO COMPONENTE 8: POP-UP DE CONFIRMAÇÃO DE SAÍDA ---
        if editor.perguntando_sair {
            let area = frame.size();
            let largura = 55;
            let altura = 7;
            let popup_area = Rect::new(
                (area.width.saturating_sub(largura)) / 2,
                (area.height.saturating_sub(altura)) / 2,
                largura.min(area.width),
                altura.min(area.height),
            );

            let texto_sair = vec![
                Line::from(""),
                Line::from(Span::styled(
                    "  O arquivo atual possui alterações não salvas!",
                    Style::default().fg(Color::White),
                )),
                Line::from(""),
                Line::from(vec![
                    Span::from("  Deseja salvar antes de fechar? ("),
                    Span::styled(
                        "Y",
                        Style::default()
                            .fg(Color::Green)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::from(")es / ("),
                    Span::styled(
                        "N",
                        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                    ),
                    Span::from(")o / ("),
                    Span::styled(
                        "ESC",
                        Style::default()
                            .fg(Color::DarkGray)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::from(") Cancelar"),
                ]),
            ];

            let widget_sair = Block::default()
                .borders(Borders::ALL)
                .title(" MODIFICAÇÕES NÃO SALVAS ")
                .border_style(Style::default().fg(Color::Red).add_modifier(Modifier::BOLD));

            frame.render_widget(Clear, popup_area); // Limpa o fundo de bytes
            frame.render_widget(Paragraph::new(texto_sair).block(widget_sair), popup_area);
        }
    } // Fim da função render_layout

    /// Exibe uma tela de pop-up centralizada para erros (Substitui mensagens no screen 3)
    #[allow(dead_code)]
    pub fn render_error_screen(&self, frame: &mut Frame, mensagem: &str) {
        let area = frame.size();
        // Cria um retângulo centralizado menor para o pop-up
        let popup_area = Rect::new(area.width / 4, area.height / 2 - 2, area.width / 2, 5);

        let widget_erro = Paragraph::new(format!("\n  {}", mensagem))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Erro Ocorreu ")
                    .border_style(Style::default().fg(Color::Red)),
            )
            .style(Style::default().fg(Color::Red).add_modifier(Modifier::BOLD));

        frame.render_widget(Clear, popup_area); // Limpa o fundo atrás do pop-up
        frame.render_widget(widget_erro, popup_area);
    }
}
