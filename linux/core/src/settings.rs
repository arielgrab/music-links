//! Preferências simples guardadas em `~/.config/musiclinks/` (respeita XDG_CONFIG_HOME).

use std::path::PathBuf;

/// País da loja escolhido pelo usuário (ex.: "BR"), se houver.
pub fn store_country() -> Option<String> {
    let code = std::fs::read_to_string(path("country")?).ok()?;
    let code = code.trim().to_uppercase();
    is_valid_country(&code).then_some(code)
}

/// Salva o país da loja; texto vazio volta a usar o locale do sistema.
pub fn set_store_country(code: &str) -> Result<(), String> {
    let file = path("country").ok_or("pasta de configuração não encontrada")?;
    let code = code.trim().to_uppercase();
    if code.is_empty() {
        return match std::fs::remove_file(&file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    if !is_valid_country(&code) {
        return Err("use o código de duas letras do país, como BR ou US".into());
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(file, code).map_err(|e| e.to_string())
}

pub fn is_valid_country(code: &str) -> bool {
    code.len() == 2 && code.chars().all(|c| c.is_ascii_alphabetic())
}

fn path(name: &str) -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("musiclinks").join(name))
}
