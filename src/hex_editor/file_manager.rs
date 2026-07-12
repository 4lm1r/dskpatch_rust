use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::fs::FileExt; // Necessário para usar o equivalente ao `pwrite` do Linux
use std::path::PathBuf;

pub struct FileManager {
    pub path: PathBuf,
}

impl FileManager {
    pub fn new(filename: &str) -> Self {
        Self {
            path: PathBuf::from(filename),
        }
    }

    /// Mapeia a memória lendo os blocos (Substitui mapMemory)
    /// Retorna uma string de debug em caso de sucesso, para que a UI possa exibir.
       pub fn map_memory(
        &self,
        offset: u64,
        mut len: u64,
        data: &mut [[u8; 16]; 16],
    ) -> Result<String, String> {
        // Primeiro de tudo: limpa a matriz inteira com zeros para garantir
        // que blocos vazios ou além do fim do arquivo não exibam lixo ou o bloco anterior
        for row in 0..16 {
            for col in 0..16 {
                data[row][col] = 0;
            }
        }

        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.path)
            .map_err(|e| format!("Cannot open file: {}", e))?;

        let file_size = file
            .metadata()
            .map_err(|e| format!("Failed to get file size: {}", e))?
            .len();

        if file_size == 0 {
            return Err("File is empty".to_string());
        }

        // SE O USUÁRIO AVANÇOU ALÉM DO TAMANHO DO ARQUIVO:
        // Retornamos um aviso de Fim de Arquivo com sucesso, mantendo a tela zerada.
        if offset >= file_size {
            return Ok("Fim do Arquivo Alcançado (Exibindo bloco vazio)".to_string());
        }

        if offset + len > file_size {
            len = file_size - offset;
        }

        file.seek(SeekFrom::Start(offset))
            .map_err(|e| format!("Failed to seek to offset 0x{:x}: {}", offset, e))?;

        let mut buffer = vec![0u8; len as usize];
        let bytes_read = file
            .read(&mut buffer)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        // Copia os dados lidos para a matriz 16x16
        for i in 0..bytes_read {
            let lin = i / 16;
            let col = i % 16;
            data[lin][col] = buffer[i];
        }

        let debug_msg = format!("Loaded {} bytes at 0x{:x}", bytes_read, offset);
        Ok(debug_msg)
    }

    /// Cria a cópia de segurança (Substitui createBackup)
    pub fn create_backup(&self) -> Result<(), String> {
        let mut backup_path = self.path.clone();
        
        // Adiciona .bak ao nome do arquivo
        if let Some(ext) = backup_path.extension() {
            let mut new_ext = ext.to_os_string();
            new_ext.push(".bak");
            backup_path.set_extension(new_ext);
        } else {
            backup_path.set_extension("bak");
        }

        fs::copy(&self.path, backup_path)
            .map(|_| ())
            .map_err(|e| format!("Failed to create backup: {}", e))
    }

    /// Salva as edições atuais no arquivo de disco (Substitui saveToFile)
    pub fn save_to_file(&self, address: u64, data: &[[u8; 16]; 16]) -> Result<String, String> {
        // Primeiro executa o backup interno
        self.create_backup()?;

        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.path)
            .map_err(|e| format!("Cannot open file for writing: {}", e))?;

        // Transforma a matriz 16x16 em um vetor contíguo de 256 bytes
        let mut buffer = [0u8; 256];
        let mut idx = 0;
        for row in data.iter() {
            for &byte in row.iter() {
                buffer[idx] = byte;
                idx += 1;
            }
        }

        let required_size = address + 256;

        // Equivalente ao ftruncate do C++: Redimensiona o arquivo se necessário
        let current_size = file.metadata().map_err(|e| e.to_string())?.len();
        if required_size > current_size {
            file.set_len(required_size)
                .map_err(|e| format!("Failed to extend file: {}", e))?;
        }

        // Equivalente exato ao `pwrite` do Unix em C (Grava direto em um offset sem mover o cursor global)
        file.write_all_at(&buffer, address)
            .map_err(|e| format!("Failed to write to file: {}", e))?;

        Ok("Saved successfully".to_string())
    }
}

