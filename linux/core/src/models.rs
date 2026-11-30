use std::fmt;

use crate::matcher;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Service {
    AppleMusic,
    Spotify,
    YouTube,
    YouTubeMusic,
}

impl Service {
    pub const ALL: [Service; 4] = [Service::AppleMusic, Service::Spotify, Service::YouTube, Service::YouTubeMusic];

    pub fn display_name(self) -> &'static str {
        match self {
            Service::AppleMusic => "Apple Music",
            Service::Spotify => "Spotify",
            Service::YouTube => "YouTube",
            Service::YouTubeMusic => "YouTube Music",
        }
    }

    pub fn search_url(self, query: &str, country: &str) -> String {
        let q = urlencoding::encode(query);
        match self {
            Service::AppleMusic => format!("https://music.apple.com/{}/search?term={q}", country.to_lowercase()),
            Service::Spotify => format!("https://open.spotify.com/search/{q}"),
            Service::YouTube => format!("https://www.youtube.com/results?search_query={q}"),
            Service::YouTubeMusic => format!("https://music.youtube.com/search?q={q}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Song,
    Album,
}

impl MediaKind {
    pub fn display_name(self) -> &'static str {
        match self {
            MediaKind::Song => "Música",
            MediaKind::Album => "Álbum",
        }
    }
}

#[derive(Debug, Clone)]
pub struct MediaInfo {
    pub kind: MediaKind,
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub year: Option<String>,
}

impl MediaInfo {
    pub fn search_query(&self) -> String {
        format!("{} {}", matcher::primary_artist(&self.artist), matcher::base_title(&self.title))
    }
}

#[derive(Debug, Clone)]
pub struct LinkOption {
    pub url: String,
    pub title: String,
    pub artist: String,
}

impl LinkOption {
    pub fn label(&self) -> String {
        format!("{} - {}", self.title, self.artist)
    }
}

#[derive(Debug, Clone)]
pub struct ServiceLink {
    pub service: Service,
    /// Resultados ordenados do mais provável para o menos; "outra versão" avança `index`.
    pub options: Vec<LinkOption>,
    pub index: usize,
    pub is_search_fallback: bool,
}

impl ServiceLink {
    pub fn option(&self) -> &LinkOption {
        &self.options[self.index]
    }

    pub fn url(&self) -> &str {
        &self.option().url
    }

    pub fn has_alternatives(&self) -> bool {
        self.options.len() > 1
    }

    pub fn next_alternative(&mut self) {
        if self.has_alternatives() {
            self.index = (self.index + 1) % self.options.len();
        }
    }
}

#[derive(Debug, Clone)]
pub struct Resolution {
    pub info: MediaInfo,
    pub links: Vec<ServiceLink>,
}

#[derive(Debug, Clone)]
pub enum ResolveError {
    UnsupportedUrl,
    MetadataUnavailable,
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResolveError::UnsupportedUrl => {
                write!(f, "Link não reconhecido. Use um link do Apple Music, Spotify, YouTube ou YouTube Music.")
            }
            ResolveError::MetadataUnavailable => write!(f, "Não consegui ler as informações desse link."),
        }
    }
}

impl std::error::Error for ResolveError {}
