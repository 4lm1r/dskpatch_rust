use crossterm::event::{KeyCode, KeyEvent};
use std::time::Instant;
use crate::hex_editor::{HexEditor, EditMode, BLOCK_SIZE};
use crate::hex_editor::file_manager::FileManager;

pub struct InputHandler;

impl InputHandler {
    pub fn new() -> Self {
        Self
    }

    pub fn handle_input(&self, key_event: KeyEvent, editor: &mut HexEditor) {
        // 1. SE ESTIVER PERGUNTANDO SE DESEJA SAIR ANTES DE SALVAR
        if editor.perguntando_sair {
            match key_event.code {
                KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Char('s') | KeyCode::Char('S') => {
                    if let Some(fm) = &editor.file_manager {
                        // Salva a tela ATUAL que está na memória antes de fechar tudo
                        let _ = fm.save_to_file(editor.address, &editor.data);
                    }
                    editor.perguntando_sair = false;
                    editor.bloco_modificado = false;
                    editor.arquivo_modificado = false;
                    editor.deseja_sair = true;
                }
                KeyCode::Char('n') | KeyCode::Char('N') => {
                    editor.perguntando_sair = false;
                    editor.deseja_sair = true; // Fecha ignorando qualquer alteração
                }
                KeyCode::Esc => {
                    editor.perguntando_sair = false;
                }
                _ => {}
            }
            return;
        }

        // 2. SE ESTIVER NO MODO DE DIGITAÇÃO DO NOME DO ARQUIVO
        if editor.digitando_nome_arquivo {
            match key_event.code {
                KeyCode::Enter => {
                    if !editor.input_buffer.trim().is_empty() {
                        let nome_arquivo = editor.input_buffer.clone();
                        let fm = FileManager::new(&nome_arquivo);
                        
                        match fm.map_memory(editor.address, BLOCK_SIZE, &mut editor.data) {
                            Ok(msg) => {
                                if let Ok(metadata) = std::fs::metadata(&fm.path) {
                                    editor.tamanho_arquivo = metadata.len();
                                }
                                editor.file_manager = Some(fm);
                                editor.arquivo_carregado = true;
                                editor.status_message = Some(msg);
                                editor.bloco_modificado = false;
                                editor.arquivo_modificado = false;
                            }
                            Err(e) => {
                                editor.status_message = Some(format!("Error: {}", e));
                            }
                        }
                        editor.message_time = Some(Instant::now());
                    }
                    editor.digitando_nome_arquivo = false;
                    editor.input_buffer.clear();
                }
                KeyCode::Esc => {
                    editor.digitando_nome_arquivo = false;
                    editor.input_buffer.clear();
                }
                KeyCode::Backspace => {
                    editor.input_buffer.pop();
                }
                KeyCode::Char(c) => {
                    editor.input_buffer.push(c);
                }
                _ => {}
            }
            return;
        }

        // 3. SE A TELA DE AJUDA ESTIVER ABERTA
        if editor.mostrando_ajuda {
            match key_event.code {
                KeyCode::Esc => { editor.mostrando_ajuda = false; }
                KeyCode::Char('h') | KeyCode::Char('H') if key_event.modifiers.contains(crossterm::event::KeyModifiers::CONTROL) => {
                    editor.mostrando_ajuda = false;
                }
                _ => {}
            }
            return;
        }

        // 4. COMANDOS GLOBAIS COM A TECLA CTRL
        if key_event.modifiers.contains(crossterm::event::KeyModifiers::CONTROL) {
            match key_event.code {
                // CTRL + Q: Avalia se o ARQUIVO INTEIRO foi alterado (mesmo em outras telas!)
                KeyCode::Char('q') | KeyCode::Char('Q') => {
                    if editor.arquivo_modificado {
                        editor.perguntando_sair = true; // Dispara a pergunta se houver modificações pendentes globais
                    } else {
                        editor.deseja_sair = true; // Sai direto se nada foi mexido
                    }
                }
                // CTRL + S: Gravação Manual (Zera todas as flags, pois o arquivo está 100% atualizado)
                KeyCode::Char('s') | KeyCode::Char('S') if editor.arquivo_carregado => {
                    if let Some(fm) = &editor.file_manager {
                        match fm.save_to_file(editor.address, &editor.data) {
                            Ok(msg) => { 
                                editor.status_message = Some(msg); 
                                editor.bloco_modificado = false;   // Reseta a tela atual
                                editor.arquivo_modificado = false; // Reseta o arquivo global
                                if let Ok(metadata) = std::fs::metadata(&fm.path) {
                                    editor.tamanho_arquivo = metadata.len();
                                }
                            }
                            Err(e) => { editor.status_message = Some(format!("Error: {}", e)); }
                        }
                        editor.message_time = Some(Instant::now());
                    }
                }
                KeyCode::Char('o') | KeyCode::Char('O') => {
                    editor.digitando_nome_arquivo = true;
                    editor.status_message = None;
                }
                KeyCode::Char('h') | KeyCode::Char('H') => {
                    editor.mostrando_ajuda = true;
                    editor.status_message = None;
                }
                _ => {}
            }
            return; 
        }

        // 5. COMANDOS NORMAIS E DIGITAÇÃO (Sem modificadores)
        match key_event.code {
            KeyCode::Up if editor.arquivo_carregado => { if editor.i > 0 { editor.i -= 1; } }
            KeyCode::Down if editor.arquivo_carregado => { if editor.i < 15 { editor.i += 1; } }
            KeyCode::Left if editor.arquivo_carregado => { if editor.k > 0 { editor.k -= 1; } }
            KeyCode::Right if editor.arquivo_carregado => { if editor.k < 15 { editor.k += 1; } }
            
            // Avança o endereço (Com Auto-Save de Bloco)
            KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::PageDown if editor.arquivo_carregado => {
                if let Some(fm) = &editor.file_manager {
                    if editor.bloco_modificado {
                        let _ = fm.save_to_file(editor.address, &editor.data);
                        editor.bloco_modificado = false; // Reseta apenas a flag local do bloco!
                    }

                    editor.address += BLOCK_SIZE;
                    match fm.map_memory(editor.address, BLOCK_SIZE, &mut editor.data) {
                        Ok(msg) => {
                            editor.status_message = Some(msg);
                            editor.message_time = Some(Instant::now());
                        }
                        Err(e) => {
                            editor.status_message = Some(format!("Error: {}", e));
                            editor.message_time = Some(Instant::now());
                        }
                    }
                }
            }
            // Retrocede o endereço (Com Auto-Save de Bloco)
            KeyCode::Char('-') | KeyCode::PageUp if editor.arquivo_carregado => {
                if editor.address >= BLOCK_SIZE {
                    if let Some(fm) = &editor.file_manager {
                        if editor.bloco_modificado {
                            let _ = fm.save_to_file(editor.address, &editor.data);
                            editor.bloco_modificado = false; // Reseta apenas a flag local do bloco!
                        }

                        editor.address -= BLOCK_SIZE;
                        match fm.map_memory(editor.address, BLOCK_SIZE, &mut editor.data) {
                            Ok(msg) => {
                                editor.status_message = Some(msg);
                                editor.message_time = Some(Instant::now());
                            }
                            Err(e) => {
                                editor.status_message = Some(format!("Error: {}", e));
                                editor.message_time = Some(Instant::now());
                            }
                        }
                    }
                }
            }

            KeyCode::Tab if editor.arquivo_carregado => {
                editor.edit_mode = match editor.edit_mode {
                    EditMode::Hex => EditMode::Ascii,
                    EditMode::Ascii => EditMode::Hex,
                };
                editor.pp = 1;
            }

            // DIGITAÇÃO (Sinaliza modificação nas duas frentes!)
            KeyCode::Char(c) if editor.arquivo_carregado => {
                match editor.edit_mode {
                    EditMode::Ascii => {
                        editor.data[editor.i][editor.k] = c as u8;
                        editor.bloco_modificado = true;   // Tela atual está suja
                        editor.arquivo_modificado = true; // Arquivo inteiro está sujo
                        if editor.k < 15 { editor.k += 1; } else if editor.i < 15 { editor.i += 1; editor.k = 0; }
                    }
                    EditMode::Hex => {
                        if c.is_ascii_hexdigit() {
                            if let Some(val) = c.to_digit(16) {
                                let byte_atual = editor.data[editor.i][editor.k];
                                if editor.pp == 1 {
                                    editor.data[editor.i][editor.k] = (byte_atual & 0x0F) | ((val as u8) << 4);
                                    editor.pp = 2;
                                    editor.bloco_modificado = true;
                                    editor.arquivo_modificado = true;
                                } else {
                                    editor.data[editor.i][editor.k] = (byte_atual & 0xF0) | (val as u8);editor.pp = 1;
                                    editor.bloco_modificado = true;
                                    editor.arquivo_modificado = true;
                                    if editor.k < 15 { 
                                        editor.k += 1; 
                                    } else if editor.i < 15 {
                                        editor.i += 1;
                                        editor.k = 0;
                                        }
                                    }
                                    }
                                    }
                                    }
                                    }
                                    }
                                    _ => {}
                             }
                           }
                        }

