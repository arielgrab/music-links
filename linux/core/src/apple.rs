use serde_json::Value;

use crate::http::{self, HttpResult};
use crate::matcher::{self, Candidate};
use crate::models::{MediaInfo, MediaKind, ResolveError, Service};
use crate::parser::ParsedLink;
use crate::provider::{Metadata, Search, Source, StreamingProvider, options};

pub struct Apple;

impl StreamingProvider for Apple {
    fn services(&self) -> &[Service] {
        &[Service::AppleMusic]
    }

    fn parse(&self, url: &url::Url) -> Option<ParsedLink> {
        if !matches!(url.host_str()?, "music.apple.com" | "itunes.apple.com" | "geo.music.apple.com") {
            return None;
        }
        let path: Vec<_> = url.path_segments()?.filter(|s| !s.is_empty()).collect();
        let segment = path.iter().find(|&&s| s == "album" || s == "song")?;
        let id = path.last()?.to_string();
        if !id.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let track = url.query_pairs().find(|(key, _)| key == "i");
        let (kind, id) = match (*segment, track) {
            ("song", _) => (MediaKind::Song, id),
            (_, Some((_, track))) => (MediaKind::Song, track.into_owned()),
            _ => (MediaKind::Album, id),
        };
        Some(ParsedLink::AppleMusic { kind, id })
    }

    fn source<'a>(&'a self, link: &'a ParsedLink, country: &'a str) -> Metadata<'a> {
        Box::pin(async move {
            let ParsedLink::AppleMusic { kind, id } = link else { return Err(ResolveError::UnsupportedUrl) };
            Ok(Source {
                info: metadata(*kind, id, country).await?,
                urls: vec![(Service::AppleMusic, url(*kind, id, country))],
            })
        })
    }

    fn search<'a>(&'a self, info: &'a MediaInfo, country: &'a str) -> Search<'a> {
        Box::pin(async move { Ok(vec![(Service::AppleMusic, options(find(info, country).await?))]) })
    }

    fn search_url(&self, _service: Service, query: &str, country: &str) -> String {
        let q = urlencoding::encode(query);
        format!("https://music.apple.com/{}/search?term={q}", country.to_lowercase())
    }
}

pub async fn metadata(kind: MediaKind, id: &str, country: &str) -> Result<MediaInfo, ResolveError> {
    let url = http::build_url("https://itunes.apple.com/lookup", &[("id", id), ("country", country)]);
    let json = http::get_json(&url).await.map_err(|_| ResolveError::MetadataUnavailable)?;
    let item = json["results"].get(0).ok_or(ResolveError::MetadataUnavailable)?;
    let artist = item["artistName"].as_str().ok_or(ResolveError::MetadataUnavailable)?.to_string();
    let album = item["collectionName"].as_str().map(matcher::base_title);
    let year = matcher::year(item["releaseDate"].as_str());
    match kind {
        MediaKind::Song => {
            let title = item["trackName"].as_str().ok_or(ResolveError::MetadataUnavailable)?.to_string();
            Ok(MediaInfo { kind, title, artist, album, year })
        }
        MediaKind::Album => {
            let title = album.ok_or(ResolveError::MetadataUnavailable)?;
            Ok(MediaInfo { kind, title, artist, album: None, year })
        }
    }
}

pub async fn find(info: &MediaInfo, country: &str) -> HttpResult<Vec<Candidate>> {
    let (entity, title_key, url_key) = match info.kind {
        MediaKind::Song => ("song", "trackName", "trackViewUrl"),
        MediaKind::Album => ("album", "collectionName", "collectionViewUrl"),
    };
    let query = info.search_query();
    let url = http::build_url(
        "https://itunes.apple.com/search",
        &[("term", &query), ("entity", entity), ("country", country), ("limit", "15")],
    );
    let json = http::get_json(&url).await?;
    let candidates: Vec<Candidate> = json["results"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item: &Value| {
            Some(Candidate {
                title: item[title_key].as_str()?.to_string(),
                artist: item["artistName"].as_str()?.to_string(),
                url: without_tracking(item[url_key].as_str()?),
                extra_url: None,
                album: (info.kind == MediaKind::Song)
                    .then(|| item["collectionName"].as_str().map(String::from))
                    .flatten(),
                year: matcher::year(item["releaseDate"].as_str()),
            })
        })
        .collect();
    Ok(matcher::ranked(&candidates, info).into_iter().cloned().collect())
}

pub fn url(kind: MediaKind, id: &str, country: &str) -> String {
    let path = if kind == MediaKind::Song { "song" } else { "album" };
    format!("https://music.apple.com/{}/{path}/{id}", country.to_lowercase())
}

fn without_tracking(link: &str) -> String {
    let Ok(mut url) = url::Url::parse(link) else { return link.to_string() };
    let pairs: Vec<(String, String)> =
        url.query_pairs().filter(|(k, _)| k != "uo").map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    if pairs.is_empty() {
        url.set_query(None);
    } else {
        url.query_pairs_mut().clear().extend_pairs(pairs);
    }
    url.to_string()
}
