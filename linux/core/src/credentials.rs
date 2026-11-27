//! Credenciais do Spotify guardadas no chaveiro do sistema (Secret Service).
//! As variáveis SPOTIFY_CLIENT_ID e SPOTIFY_CLIENT_SECRET têm prioridade, para testes pelo terminal.

#[derive(Debug, Clone, Default)]
pub struct SpotifyCredentials {
    pub client_id: String,
    pub client_secret: String,
}

impl SpotifyCredentials {
    pub fn is_complete(&self) -> bool {
        !self.client_id.is_empty() && !self.client_secret.is_empty()
    }
}

// Lido uma vez por execução; o chaveiro pode estar travado e pedir senha a cada acesso.
static CACHE: std::sync::Mutex<Option<SpotifyCredentials>> = std::sync::Mutex::new(None);

pub fn load() -> SpotifyCredentials {
    if let (Ok(client_id), Ok(client_secret)) = (std::env::var("SPOTIFY_CLIENT_ID"), std::env::var("SPOTIFY_CLIENT_SECRET")) {
        return SpotifyCredentials { client_id, client_secret };
    }
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    cache.get_or_insert_with(keychain::load).clone()
}

pub fn save(credentials: &SpotifyCredentials) -> Result<(), String> {
    let trimmed = SpotifyCredentials {
        client_id: credentials.client_id.trim().to_string(),
        client_secret: credentials.client_secret.trim().to_string(),
    };
    keychain::save(&trimmed)?;
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(trimmed);
    Ok(())
}

#[cfg(target_os = "linux")]
mod keychain {
    use super::SpotifyCredentials;

    const SERVICE: &str = "local.musiclinks";
    const CLIENT_ID: &str = "spotifyClientID";
    const CLIENT_SECRET: &str = "spotifyClientSecret";

    pub fn load() -> SpotifyCredentials {
        SpotifyCredentials { client_id: get(CLIENT_ID), client_secret: get(CLIENT_SECRET) }
    }

    pub fn save(credentials: &SpotifyCredentials) -> Result<(), String> {
        set(CLIENT_ID, credentials.client_id.trim())?;
        set(CLIENT_SECRET, credentials.client_secret.trim())
    }

    fn get(key: &str) -> String {
        keyring::Entry::new(SERVICE, key).and_then(|e| e.get_password()).unwrap_or_default()
    }

    fn set(key: &str, value: &str) -> Result<(), String> {
        let entry = keyring::Entry::new(SERVICE, key).map_err(|e| e.to_string())?;
        if value.is_empty() {
            return match entry.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
                Err(e) => Err(e.to_string()),
            };
        }
        entry.set_password(value).map_err(|e| e.to_string())
    }
}

// Fora do Linux o core só roda pelo terminal em desenvolvimento; credenciais vêm das variáveis de ambiente.
#[cfg(not(target_os = "linux"))]
mod keychain {
    use super::SpotifyCredentials;

    pub fn load() -> SpotifyCredentials {
        SpotifyCredentials::default()
    }

    pub fn save(_credentials: &SpotifyCredentials) -> Result<(), String> {
        Err("chaveiro disponível só no Linux".into())
    }
}
