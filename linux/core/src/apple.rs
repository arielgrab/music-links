use serde_json::Value;

use crate::http::{self, HttpResult};
use crate::matcher::{self, Candidate};
use crate::models::{MediaInfo, MediaKind, ResolveError};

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

pub async fn find(info: &MediaInfo, country: &str) -> HttpResult<Vec<String>> {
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
                album: (info.kind == MediaKind::Song).then(|| item["collectionName"].as_str().map(String::from)).flatten(),
                year: matcher::year(item["releaseDate"].as_str()),
            })
        })
        .collect();
    Ok(matcher::ranked(&candidates, info).into_iter().map(|c| c.url.clone()).collect())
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
