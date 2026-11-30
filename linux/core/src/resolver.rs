use std::collections::HashMap;

use crate::credentials;
use crate::matcher::Candidate;
use crate::models::{LinkOption, MediaInfo, Resolution, ResolveError, Service, ServiceLink};
use crate::parser::{self, ParsedLink};
use crate::{apple, settings, spotify, youtube};

const MAX_ALTERNATIVES: usize = 8;

/// País da loja: o escolhido nas configurações ou, sem escolha, o do locale (`pt_BR.UTF-8` → `BR`); cai em BR.
pub fn default_country() -> String {
    settings::store_country().unwrap_or_else(locale_country)
}

pub fn locale_country() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|var| std::env::var(var).ok())
        .find_map(|locale| {
            let region = locale.split(['.', '@']).next()?.split('_').nth(1)?;
            (region.len() == 2).then(|| region.to_uppercase())
        })
        .unwrap_or_else(|| "BR".to_string())
}

pub async fn resolve(text: &str, country: &str) -> Result<Resolution, ResolveError> {
    let parsed = parser::parse(text).ok_or(ResolveError::UnsupportedUrl)?;
    let mut known: HashMap<Service, Vec<String>> = HashMap::new();

    let info: MediaInfo = match &parsed {
        ParsedLink::AppleMusic { kind, id } => {
            known.insert(Service::AppleMusic, vec![apple::url(*kind, id, country)]);
            apple::metadata(*kind, id, country).await?
        }
        ParsedLink::Spotify { kind, id } => {
            known.insert(Service::Spotify, vec![spotify::url(*kind, id)]);
            spotify::metadata(*kind, id).await?
        }
        ParsedLink::YouTubeVideo { id, from_music } => {
            let links = youtube::video_links(id);
            if *from_music {
                known.insert(Service::YouTubeMusic, vec![links.youtube_music]);
            } else {
                known.insert(Service::YouTube, vec![links.youtube]);
            }
            youtube::video_metadata(id, country).await?
        }
        ParsedLink::YouTubePlaylist { id, .. } => {
            let links = youtube::playlist_links(id);
            known.insert(Service::YouTube, vec![links.youtube]);
            known.insert(Service::YouTubeMusic, vec![links.youtube_music]);
            youtube::playlist_metadata(id, country).await?
        }
    };

    // O chaveiro usa uma API bloqueante que precisa do contexto do tokio, mas não pode rodar numa task async.
    let credentials = tokio::task::spawn_blocking(credentials::load).await.unwrap_or_default();
    let apple_search = async {
        if known.contains_key(&Service::AppleMusic) {
            return Vec::new();
        }
        apple::find(&info, country).await.unwrap_or_default()
    };
    let spotify_search = async {
        if known.contains_key(&Service::Spotify) || !credentials.is_complete() {
            return Vec::new();
        }
        spotify::find(&info, &credentials, country).await.unwrap_or_default()
    };
    let youtube_search = async {
        if known.contains_key(&Service::YouTube) && known.contains_key(&Service::YouTubeMusic) {
            return Vec::new();
        }
        youtube::find(&info, country).await.unwrap_or_default()
    };
    let (apple_found, spotify_found, youtube_found) = futures::join!(apple_search, spotify_search, youtube_search);

    // O link colado vale como única opção do seu serviço, com título e artista lidos dele.
    let source = |url: String| LinkOption { url, title: info.title.clone(), artist: info.artist.clone() };
    let mut options: HashMap<Service, Vec<LinkOption>> =
        known.into_iter().map(|(service, urls)| (service, urls.into_iter().map(source).collect())).collect();

    let youtube_options: Vec<LinkOption> = youtube_found
        .iter()
        .filter_map(|c| Some(LinkOption { url: c.extra_url.clone()?, title: c.title.clone(), artist: c.artist.clone() }))
        .collect();
    for (service, found) in [
        (Service::AppleMusic, to_options(apple_found)),
        (Service::Spotify, to_options(spotify_found)),
        (Service::YouTube, youtube_options),
        (Service::YouTubeMusic, to_options(youtube_found)),
    ] {
        if !found.is_empty() {
            options.entry(service).or_insert(found);
        }
    }

    let query = info.search_query();
    let links = Service::ALL
        .iter()
        .map(|&service| match options.remove(&service) {
            Some(found) => ServiceLink { service, options: unique(found), index: 0, is_search_fallback: false },
            None => ServiceLink {
                service,
                options: vec![source(service.search_url(&query, country))],
                index: 0,
                is_search_fallback: true,
            },
        })
        .collect();
    Ok(Resolution { info, links })
}

fn to_options(candidates: Vec<Candidate>) -> Vec<LinkOption> {
    candidates.into_iter().map(|c| LinkOption { url: c.url, title: c.title, artist: c.artist }).collect()
}

fn unique(options: Vec<LinkOption>) -> Vec<LinkOption> {
    let mut seen = std::collections::HashSet::new();
    options.into_iter().filter(|o| seen.insert(o.url.clone())).take(MAX_ALTERNATIVES).collect()
}
