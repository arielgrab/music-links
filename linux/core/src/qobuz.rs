use serde_json::Value;
use url::Url;

use crate::http::{self, HttpResult};
use crate::matcher::{self, Candidate};
use crate::models::{MediaInfo, MediaKind, ResolveError, Service};
use crate::parser::ParsedLink;
use crate::provider::{Metadata, Search, Source, StreamingProvider, options};

pub struct Qobuz;

fn market(country: &str) -> String {
    let code = country.to_ascii_lowercase();
    let language = match code.as_str() {
        "br" | "pt" => "pt",
        "ar" | "cl" | "co" | "es" | "mx" => "es",
        "at" | "ch" | "de" => "de",
        "be" | "fr" | "lu" => "fr",
        "it" => "it",
        "jp" => "ja",
        "au" | "ca" | "dk" | "fi" | "gb" | "ie" | "nl" | "no" | "nz" | "se" | "us" => "en",
        _ => return "us-en".into(),
    };
    format!("{code}-{language}")
}

fn valid(id: &str, kind: MediaKind) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit() || (kind == MediaKind::Album && b.is_ascii_alphabetic()))
}

async fn fetch(query: &str, region: &str) -> HttpResult<Value> {
    let url = http::build_url(
        &format!("https://www.qobuz.com/v4/{region}/catalog/search/autosuggest"),
        &[("q", query), ("limit", "10")],
    );
    Ok(http::CLIENT
        .get(url)
        .header("X-Requested-With", "XMLHttpRequest")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}

fn rows(json: &Value) -> Vec<&Value> {
    match json {
        Value::Object(map) => map.values().collect(),
        Value::Array(items) => items.iter().collect(),
        _ => vec![],
    }
}

fn candidate(row: &Value, kind: MediaKind, from_track: bool) -> Option<Candidate> {
    let title = row[if from_track { "album" } else { "title" }].as_str().filter(|s| !s.is_empty())?.to_owned();
    let artist = row["artist"].as_str().filter(|s| !s.is_empty())?.to_owned();
    let id = if from_track {
        let url = Url::parse(row["url"].as_str()?).ok()?;
        let ParsedLink::Qobuz { kind: MediaKind::Album, id } = Qobuz.parse(&url)? else { return None };
        id
    } else {
        match &row["id"] {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.as_u64()?.to_string(),
            _ => return None,
        }
    };
    if !valid(&id, kind) {
        return None;
    }
    let (segment, album) = match kind {
        MediaKind::Song => ("track", row["album"].as_str().map(String::from)),
        MediaKind::Album => ("album", None),
    };
    Some(Candidate {
        title,
        artist,
        url: format!("https://open.qobuz.com/{segment}/{id}"),
        album,
        extra_url: None,
        year: None,
    })
}

fn candidates(json: &Value, kind: MediaKind) -> Vec<Candidate> {
    let mut found = Vec::new();
    if kind == MediaKind::Album {
        found.extend(rows(&json["albums"]).into_iter().filter_map(|row| candidate(row, kind, false)));
    }
    // Algumas lojas só informam o álbum nos resultados de faixas.
    found.extend(rows(&json["tracks"]).into_iter().filter_map(|row| candidate(row, kind, kind == MediaKind::Album)));
    found
}

fn exact(json: &Value, kind: MediaKind, id: &str) -> Option<Candidate> {
    candidates(json, kind).into_iter().find(|item| item.url.rsplit('/').next() == Some(id))
}

impl StreamingProvider for Qobuz {
    fn services(&self) -> &[Service] {
        &[Service::Qobuz]
    }

    fn parse(&self, url: &Url) -> Option<ParsedLink> {
        if !matches!(url.scheme(), "https" | "http") {
            return None;
        }
        let path: Vec<_> = url.path_segments()?.filter(|s| !s.is_empty()).collect();
        let (kind, id) = match (url.host_str()?, path.as_slice()) {
            ("open.qobuz.com" | "play.qobuz.com", ["track", id]) => (MediaKind::Song, *id),
            ("open.qobuz.com" | "play.qobuz.com", ["album", id])
            | ("www.qobuz.com" | "qobuz.com", [_, "album", _, id]) => (MediaKind::Album, *id),
            _ => return None,
        };
        valid(id, kind).then(|| ParsedLink::Qobuz { kind, id: id.into() })
    }

    fn source<'a>(&'a self, link: &'a ParsedLink, country: &'a str) -> Metadata<'a> {
        Box::pin(async move {
            let ParsedLink::Qobuz { kind, id } = link else { return Err(ResolveError::UnsupportedUrl) };
            let local = market(country);
            let mut markets = vec![local.as_str()];
            if *kind == MediaKind::Album && local != "us-en" {
                markets.push("us-en");
            }
            for region in markets {
                let Ok(json) = fetch(id, region).await else { continue };
                if let Some(item) = exact(&json, *kind, id) {
                    let info = MediaInfo {
                        kind: *kind,
                        title: item.title,
                        artist: item.artist,
                        album: item.album,
                        year: None,
                    };
                    return Ok(Source { info, urls: vec![(Service::Qobuz, item.url)] });
                }
            }
            Err(ResolveError::MetadataUnavailable)
        })
    }

    fn search<'a>(&'a self, info: &'a MediaInfo, country: &'a str) -> Search<'a> {
        Box::pin(async move {
            let json = fetch(&info.search_query(), &market(country)).await?;
            let items = candidates(&json, info.kind);
            let ranked = matcher::ranked(&items, info).into_iter().cloned().collect();
            Ok(vec![(Service::Qobuz, options(ranked))])
        })
    }

    fn search_url(&self, _: Service, query: &str, country: &str) -> String {
        http::build_url(&format!("https://www.qobuz.com/{}/search", market(country)), &[("q", query)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn tracks() -> Value {
        json!({"tracks":[
            {"id":339336807,"title":"Here We Go","artist":"Carl Money Moss"},
            {"id":33933680,"title":"Creep","artist":"Radiohead","album":"Pablo Honey",
             "url":"https://www.qobuz.com/br-pt/album/pablo-honey-radiohead/0634904077969"}
        ]})
    }

    #[test]
    fn parses_supported_links() {
        for (url, kind, id) in [
            ("https://open.qobuz.com/track/33933680?x=1", MediaKind::Song, "33933680"),
            ("https://play.qobuz.com/album/a123", MediaKind::Album, "a123"),
            ("https://www.qobuz.com/br-pt/album/example/001", MediaKind::Album, "001"),
        ] {
            assert_eq!(crate::parse(url), Some(ParsedLink::Qobuz { kind, id: id.into() }));
        }
        for url in [
            "https://open.qobuz.com/track/abc",
            "https://open.qobuz.com/playlist/123",
            "https://open.qobuz.com.example.org/album/123",
        ] {
            assert!(crate::parse(url).is_none());
        }
    }

    #[test]
    fn exact_track_uses_track_id_instead_of_album_url() {
        let item = exact(&tracks(), MediaKind::Song, "33933680").unwrap();
        assert_eq!(item.url, "https://open.qobuz.com/track/33933680");
        assert_eq!(item.title, "Creep");
        assert!(exact(&tracks(), MediaKind::Song, "3393368").is_none());
        assert!(exact(&tracks(), MediaKind::Album, "33933680").is_none());
    }

    #[test]
    fn albums_from_tracks_arrays_and_objects() {
        let item = exact(&tracks(), MediaKind::Album, "0634904077969").unwrap();
        assert_eq!(item.title, "Pablo Honey");
        assert_eq!(item.url, "https://open.qobuz.com/album/0634904077969");
        let row = json!({"id":"a12","title":"Album","artist":"Artist"});
        for albums in [json!([row]), json!({"a12":row})] {
            assert_eq!(exact(&json!({"albums":albums}), MediaKind::Album, "a12").unwrap().title, "Album");
        }
        assert!(candidates(&json!({"tracks":[null,{}]}), MediaKind::Song).is_empty());
    }

    #[test]
    fn market_and_search_fallback() {
        assert_eq!(market("BR"), "br-pt");
        assert_eq!(market("GB"), "gb-en");
        assert_eq!(market("XX"), "us-en");
        let url = Url::parse(&Service::Qobuz.search_url("A & B", "BR")).unwrap();
        assert_eq!(url.query_pairs().next().unwrap().1, "A & B");
    }
}
