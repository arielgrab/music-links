use serde_json::{Value, json};

use crate::http::{self, HttpResult};
use crate::matcher::{self, Candidate};
use crate::models::{MediaInfo, MediaKind, ResolveError, Service};
use crate::parser::ParsedLink;
use crate::provider::{Metadata, Search, Source, StreamingProvider, options};

pub struct YouTube;

impl StreamingProvider for YouTube {
    fn services(&self) -> &[Service] {
        &[Service::YouTube, Service::YouTubeMusic]
    }

    fn parse(&self, url: &url::Url) -> Option<ParsedLink> {
        let host = url.host_str()?;
        if !matches!(host, "youtu.be" | "youtube.com" | "www.youtube.com" | "m.youtube.com" | "music.youtube.com") {
            return None;
        }
        let path: Vec<_> = url.path_segments()?.filter(|s| !s.is_empty()).collect();
        if host == "youtu.be" {
            return Some(ParsedLink::YouTubeVideo { id: path.first()?.to_string(), from_music: false });
        }
        let from_music = host == "music.youtube.com";
        let query = |name: &str| url.query_pairs().find(|(k, _)| k == name).map(|(_, v)| v.into_owned());
        if let Some(id) = query("v") {
            return Some(ParsedLink::YouTubeVideo { id, from_music });
        }
        match path.as_slice() {
            ["shorts", id, ..] => Some(ParsedLink::YouTubeVideo { id: id.to_string(), from_music: false }),
            ["playlist", ..] => Some(ParsedLink::YouTubePlaylist { id: query("list")?, from_music }),
            _ => None,
        }
    }

    fn source<'a>(&'a self, link: &'a ParsedLink, country: &'a str) -> Metadata<'a> {
        Box::pin(async move {
            match link {
                ParsedLink::YouTubeVideo { id, from_music } => {
                    let links = video_links(id);
                    let known = if *from_music {
                        (Service::YouTubeMusic, links.youtube_music)
                    } else {
                        (Service::YouTube, links.youtube)
                    };
                    Ok(Source { info: video_metadata(id, country).await?, urls: vec![known] })
                }
                ParsedLink::YouTubePlaylist { id, .. } => {
                    let links = playlist_links(id);
                    Ok(Source {
                        info: playlist_metadata(id, country).await?,
                        urls: vec![(Service::YouTube, links.youtube), (Service::YouTubeMusic, links.youtube_music)],
                    })
                }
                _ => Err(ResolveError::UnsupportedUrl),
            }
        })
    }

    fn search<'a>(&'a self, info: &'a MediaInfo, country: &'a str) -> Search<'a> {
        Box::pin(async move {
            let items = find(info, country).await?;
            let videos = items
                .iter()
                .filter_map(|c| {
                    Some(crate::models::LinkOption {
                        url: c.extra_url.clone()?,
                        title: c.title.clone(),
                        artist: c.artist.clone(),
                    })
                })
                .collect();
            Ok(vec![(Service::YouTube, videos), (Service::YouTubeMusic, options(items))])
        })
    }

    fn search_url(&self, service: Service, query: &str, _country: &str) -> String {
        let q = urlencoding::encode(query);
        if service == Service::YouTube {
            format!("https://www.youtube.com/results?search_query={q}")
        } else {
            format!("https://music.youtube.com/search?q={q}")
        }
    }
}

// Parâmetros de filtro da busca do YouTube Music ("Músicas" e "Álbuns").
const SONGS_FILTER: &str = "EgWKAQIIAWoKEAkQBRAKEAMQBA==";
const ALBUMS_FILTER: &str = "EgWKAQIYAWoKEAkQAxAEEAUQCg==";

pub struct YouTubeLinks {
    pub youtube: String,
    pub youtube_music: String,
}

pub fn video_links(id: &str) -> YouTubeLinks {
    YouTubeLinks {
        youtube: format!("https://www.youtube.com/watch?v={id}"),
        youtube_music: format!("https://music.youtube.com/watch?v={id}"),
    }
}

pub fn playlist_links(id: &str) -> YouTubeLinks {
    YouTubeLinks {
        youtube: format!("https://www.youtube.com/playlist?list={id}"),
        youtube_music: format!("https://music.youtube.com/playlist?list={id}"),
    }
}

pub async fn video_metadata(id: &str, country: &str) -> Result<MediaInfo, ResolveError> {
    let watch = format!("https://www.youtube.com/watch?v={id}");
    let oembed_url = http::build_url("https://www.youtube.com/oembed", &[("url", &watch), ("format", "json")]);
    let oembed = http::get_json(&oembed_url).await.map_err(|_| ResolveError::MetadataUnavailable)?;
    let raw_title = oembed["title"].as_str().ok_or(ResolveError::MetadataUnavailable)?;
    let raw_author = oembed["author_name"].as_str().ok_or(ResolveError::MetadataUnavailable)?;
    let author = matcher::clean_channel_name(raw_author);
    let title = matcher::clean_video_title(raw_title, &author);
    let guess = MediaInfo { kind: MediaKind::Song, title, artist: author, album: None, year: None };

    // Troca o título "de vídeo" pelos dados canônicos da faixa no YouTube Music, quando bate.
    if let Ok(results) = search_songs(&guess.search_query(), country).await {
        if let Some((info, _)) =
            results.into_iter().find(|(_, c)| matcher::best(std::slice::from_ref(c), &guess).is_some())
        {
            return Ok(info);
        }
    }
    Ok(guess)
}

pub async fn playlist_metadata(id: &str, country: &str) -> Result<MediaInfo, ResolveError> {
    let json = post("browse", json!({ "browseId": format!("VL{id}") }), country)
        .await
        .map_err(|_| ResolveError::MetadataUnavailable)?;
    for item in http::objects_with_key("musicResponsiveListItemRenderer", &json) {
        let columns = columns(item);
        if columns.len() >= 3 && !columns[1].is_empty() && !columns[2].is_empty() {
            return Ok(MediaInfo {
                kind: MediaKind::Album,
                title: columns[2].clone(),
                artist: columns[1].clone(),
                album: None,
                year: None,
            });
        }
    }
    Err(ResolveError::MetadataUnavailable)
}

/// Candidatos ordenados: `url` é o link do YouTube Music e `extra_url` o do YouTube.
pub async fn find(info: &MediaInfo, country: &str) -> HttpResult<Vec<Candidate>> {
    let candidates: Vec<Candidate> = match info.kind {
        MediaKind::Song => search_songs(&info.search_query(), country).await?.into_iter().map(|(_, c)| c).collect(),
        MediaKind::Album => search_albums(&info.search_query(), country).await?,
    };
    Ok(matcher::ranked(&candidates, info).into_iter().filter(|c| c.extra_url.is_some()).cloned().collect())
}

async fn search_songs(query: &str, country: &str) -> HttpResult<Vec<(MediaInfo, Candidate)>> {
    let json = post("search", json!({ "query": query, "params": SONGS_FILTER }), country).await?;
    Ok(http::objects_with_key("musicResponsiveListItemRenderer", &json)
        .into_iter()
        .filter_map(|item| {
            let video_id = item["playlistItemData"]["videoId"].as_str()?;
            let title = columns(item).into_iter().next().unwrap_or_default();
            let item_runs = runs(item, 1);
            let artist = run_texts(&item_runs, "MUSIC_PAGE_TYPE_ARTIST").join(", ");
            let album = run_texts(&item_runs, "MUSIC_PAGE_TYPE_ALBUM").into_iter().next();
            if title.is_empty() || artist.is_empty() {
                return None;
            }
            let links = video_links(video_id);
            let info = MediaInfo {
                kind: MediaKind::Song,
                title: title.clone(),
                artist: artist.clone(),
                album: album.clone(),
                year: None,
            };
            let candidate = Candidate {
                title,
                artist,
                url: links.youtube_music,
                extra_url: Some(links.youtube),
                album,
                year: None,
            };
            Some((info, candidate))
        })
        .collect())
}

async fn search_albums(query: &str, country: &str) -> HttpResult<Vec<Candidate>> {
    let json = post("search", json!({ "query": query, "params": ALBUMS_FILTER }), country).await?;
    Ok(http::objects_with_key("musicResponsiveListItemRenderer", &json)
        .into_iter()
        .filter_map(|item| {
            let playlist_id = http::objects_with_key("watchPlaylistEndpoint", item).first()?["playlistId"].as_str()?;
            let title = columns(item).into_iter().next().unwrap_or_default();
            let item_runs = runs(item, 1);
            let artist = run_texts(&item_runs, "MUSIC_PAGE_TYPE_ARTIST").join(", ");
            if title.is_empty() || artist.is_empty() {
                return None;
            }
            // A segunda coluna termina no ano: "Album • Artista • 1987".
            let year = matcher::year(item_runs.last().and_then(|r| r["text"].as_str()));
            let links = playlist_links(playlist_id);
            Some(Candidate {
                title,
                artist,
                url: links.youtube_music,
                extra_url: Some(links.youtube),
                album: None,
                year,
            })
        })
        .collect())
}

async fn post(endpoint: &str, mut body: Value, country: &str) -> HttpResult<Value> {
    body["context"] = json!({ "client": {
        "clientName": "WEB_REMIX", "clientVersion": "1.20251101.01.00", "hl": "en", "gl": country,
    }});
    Ok(http::CLIENT
        .post(format!("https://music.youtube.com/youtubei/v1/{endpoint}?prettyPrint=false"))
        .header("Origin", "https://music.youtube.com")
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}

fn runs(item: &Value, column: usize) -> Vec<Value> {
    item["flexColumns"][column]["musicResponsiveListItemFlexColumnRenderer"]["text"]["runs"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

fn columns(item: &Value) -> Vec<String> {
    let count = item["flexColumns"].as_array().map_or(0, Vec::len);
    (0..count).map(|i| runs(item, i).iter().filter_map(|r| r["text"].as_str()).collect::<String>()).collect()
}

fn run_texts(runs: &[Value], page_type: &str) -> Vec<String> {
    runs.iter()
        .filter(|run| {
            http::objects_with_key("browseEndpointContextMusicConfig", run)
                .iter()
                .any(|c| c["pageType"].as_str() == Some(page_type))
        })
        .filter_map(|run| run["text"].as_str().map(String::from))
        .collect()
}
