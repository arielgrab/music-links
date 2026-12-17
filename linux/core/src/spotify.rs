use base64::Engine;

use crate::credentials::SpotifyCredentials;
use crate::http::{self, HttpResult};
use crate::matcher::{self, Candidate};
use crate::models::{MediaInfo, MediaKind, ResolveError, Service};
use crate::parser::ParsedLink;
use crate::provider::{Metadata, Search, Source, StreamingProvider, options};

pub struct Spotify;

impl StreamingProvider for Spotify {
    fn services(&self) -> &[Service] {
        &[Service::Spotify]
    }

    fn parse(&self, url: &url::Url) -> Option<ParsedLink> {
        fn spotify_kind(segment: &str) -> Option<MediaKind> {
            match segment {
                "track" => Some(MediaKind::Song),
                "album" => Some(MediaKind::Album),
                _ => None,
            }
        }

        if url.scheme() == "spotify" {
            let (kind, id) = url.path().split_once(':')?;
            if id.is_empty() || id.contains(':') {
                return None;
            }
            return Some(ParsedLink::Spotify { kind: spotify_kind(kind)?, id: id.into() });
        }
        if !matches!(url.host_str()?, "open.spotify.com" | "play.spotify.com") {
            return None;
        }
        let path: Vec<_> = url.path_segments()?.filter(|s| !s.is_empty()).collect();
        let index = path.iter().position(|s| spotify_kind(s).is_some())?;
        Some(ParsedLink::Spotify { kind: spotify_kind(path[index])?, id: path.get(index + 1)?.to_string() })
    }

    fn source<'a>(&'a self, link: &'a ParsedLink, _country: &'a str) -> Metadata<'a> {
        Box::pin(async move {
            let ParsedLink::Spotify { kind, id } = link else { return Err(ResolveError::UnsupportedUrl) };
            Ok(Source { info: metadata(*kind, id).await?, urls: vec![(Service::Spotify, url(*kind, id))] })
        })
    }

    fn search<'a>(&'a self, info: &'a MediaInfo, country: &'a str) -> Search<'a> {
        Box::pin(async move {
            let credentials = tokio::task::spawn_blocking(crate::credentials::load).await?;
            if !credentials.is_complete() {
                return Ok(vec![]);
            }
            Ok(vec![(Service::Spotify, options(find(info, &credentials, country).await?))])
        })
    }

    fn search_url(&self, _service: Service, query: &str, _country: &str) -> String {
        let q = urlencoding::encode(query);
        format!("https://open.spotify.com/search/{q}")
    }
}

// Com UA de navegador o Spotify devolve a SPA sem as meta tags; UA de preview de link recebe o HTML completo.
const PREVIEW_UA: &str = "facebookexternalhit/1.1";

pub async fn metadata(kind: MediaKind, id: &str) -> Result<MediaInfo, ResolveError> {
    let page_url = url(kind, id);
    let html = http::get_text(&page_url, Some(PREVIEW_UA)).await.map_err(|_| ResolveError::MetadataUnavailable)?;
    // og:description vem como "Artista · Álbum · Song · Ano" (música) ou "Artista · album · Ano · N songs".
    let description = http::meta_content("og:description", &html).unwrap_or_default();
    let parts: Vec<&str> = description.split(" · ").collect();
    let artist = http::meta_content("music:musician_description", &html)
        .or_else(|| parts.first().map(|s| s.to_string()))
        .filter(|a| !a.is_empty())
        .ok_or(ResolveError::MetadataUnavailable)?;
    let year = matcher::year(http::meta_content("music:release_date", &html).as_deref());

    match kind {
        MediaKind::Song => {
            let title = http::meta_content("og:title", &html).ok_or(ResolveError::MetadataUnavailable)?;
            Ok(MediaInfo { kind, title, artist, album: parts.get(1).map(|s| s.to_string()), year })
        }
        MediaKind::Album => {
            let oembed_url = http::build_url("https://open.spotify.com/oembed", &[("url", &page_url)]);
            let oembed = http::get_json(&oembed_url).await.map_err(|_| ResolveError::MetadataUnavailable)?;
            let title = oembed["title"].as_str().ok_or(ResolveError::MetadataUnavailable)?.to_string();
            Ok(MediaInfo { kind, title, artist, album: None, year })
        }
    }
}

pub async fn find(info: &MediaInfo, credentials: &SpotifyCredentials, country: &str) -> HttpResult<Vec<Candidate>> {
    let token = access_token(credentials).await?;
    let kind = if info.kind == MediaKind::Song { "track" } else { "album" };
    let query = info.search_query();
    let search_url = http::build_url(
        "https://api.spotify.com/v1/search",
        &[("q", &query), ("type", kind), ("market", country), ("limit", "10")],
    );
    let json: serde_json::Value =
        http::CLIENT.get(search_url).bearer_auth(token).send().await?.error_for_status()?.json().await?;
    let candidates: Vec<Candidate> = json[format!("{kind}s")]["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let artists: Vec<&str> = item["artists"].as_array()?.iter().filter_map(|a| a["name"].as_str()).collect();
            let album = if info.kind == MediaKind::Song { &item["album"] } else { item };
            Some(Candidate {
                title: item["name"].as_str()?.to_string(),
                artist: artists.join(", "),
                url: item["external_urls"]["spotify"].as_str()?.to_string(),
                extra_url: None,
                album: (info.kind == MediaKind::Song).then(|| album["name"].as_str().map(String::from)).flatten(),
                year: matcher::year(album["release_date"].as_str()),
            })
        })
        .collect();
    Ok(matcher::ranked(&candidates, info).into_iter().cloned().collect())
}

pub fn url(kind: MediaKind, id: &str) -> String {
    let path = if kind == MediaKind::Song { "track" } else { "album" };
    format!("https://open.spotify.com/{path}/{id}")
}

async fn access_token(credentials: &SpotifyCredentials) -> HttpResult<String> {
    let basic = base64::engine::general_purpose::STANDARD
        .encode(format!("{}:{}", credentials.client_id, credentials.client_secret));
    let json: serde_json::Value = http::CLIENT
        .post("https://accounts.spotify.com/api/token")
        .header(reqwest::header::AUTHORIZATION, format!("Basic {basic}"))
        .header(reqwest::header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body("grant_type=client_credentials")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(json["access_token"].as_str().ok_or("resposta sem access_token")?.to_string())
}
