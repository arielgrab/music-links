use std::collections::HashMap;

use url::Url;

use crate::models::MediaKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedLink {
    AppleMusic { kind: MediaKind, id: String },
    Spotify { kind: MediaKind, id: String },
    YouTubeVideo { id: String, from_music: bool },
    YouTubePlaylist { id: String, from_music: bool },
}

pub fn parse(text: &str) -> Option<ParsedLink> {
    let trimmed = text.trim();

    if let Some(rest) = trimmed.strip_prefix("spotify:") {
        let parts: Vec<&str> = rest.split(':').collect();
        if parts.len() == 2 {
            return Some(ParsedLink::Spotify { kind: spotify_kind(parts[0])?, id: parts[1].to_string() });
        }
        return None;
    }

    let url = Url::parse(trimmed).ok()?;
    let host = url.host_str()?.to_lowercase();
    let path: Vec<String> = url.path_segments()?.filter(|s| !s.is_empty()).map(String::from).collect();
    let mut query: HashMap<String, String> = HashMap::new();
    for (key, value) in url.query_pairs() {
        query.entry(key.into_owned()).or_insert_with(|| value.into_owned());
    }

    match host.as_str() {
        "music.apple.com" | "itunes.apple.com" | "geo.music.apple.com" => parse_apple(&path, &query),
        "open.spotify.com" | "play.spotify.com" => {
            let index = path.iter().position(|s| spotify_kind(s).is_some())?;
            let id = path.get(index + 1)?;
            Some(ParsedLink::Spotify { kind: spotify_kind(&path[index])?, id: id.clone() })
        }
        "youtu.be" => path.first().map(|id| ParsedLink::YouTubeVideo { id: id.clone(), from_music: false }),
        "youtube.com" | "www.youtube.com" | "m.youtube.com" | "music.youtube.com" => {
            let from_music = host == "music.youtube.com";
            if let Some(v) = query.get("v") {
                return Some(ParsedLink::YouTubeVideo { id: v.clone(), from_music });
            }
            if path.first().map(String::as_str) == Some("shorts") && path.len() > 1 {
                return Some(ParsedLink::YouTubeVideo { id: path[1].clone(), from_music: false });
            }
            if path.first().map(String::as_str) == Some("playlist") {
                return query.get("list").map(|list| ParsedLink::YouTubePlaylist { id: list.clone(), from_music });
            }
            None
        }
        _ => None,
    }
}

fn spotify_kind(segment: &str) -> Option<MediaKind> {
    match segment {
        "track" => Some(MediaKind::Song),
        "album" => Some(MediaKind::Album),
        _ => None,
    }
}

fn parse_apple(path: &[String], query: &HashMap<String, String>) -> Option<ParsedLink> {
    let type_index = path.iter().position(|s| s == "album" || s == "song")?;
    let id = path.last()?;
    if !id.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if path[type_index] == "song" {
        return Some(ParsedLink::AppleMusic { kind: MediaKind::Song, id: id.clone() });
    }
    if let Some(track_id) = query.get("i") {
        return Some(ParsedLink::AppleMusic { kind: MediaKind::Song, id: track_id.clone() });
    }
    Some(ParsedLink::AppleMusic { kind: MediaKind::Album, id: id.clone() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_each_service() {
        assert_eq!(
            parse("https://music.apple.com/br/album/x/1624945511?i=1624945512"),
            Some(ParsedLink::AppleMusic { kind: MediaKind::Song, id: "1624945512".into() })
        );
        assert_eq!(
            parse("https://open.spotify.com/intl-pt/album/5Z9iiGl2FcIfa3BMiv6OIw?si=x"),
            Some(ParsedLink::Spotify { kind: MediaKind::Album, id: "5Z9iiGl2FcIfa3BMiv6OIw".into() })
        );
        assert_eq!(
            parse("https://youtu.be/kJQP7kiw5Fk"),
            Some(ParsedLink::YouTubeVideo { id: "kJQP7kiw5Fk".into(), from_music: false })
        );
        assert_eq!(
            parse("https://music.youtube.com/playlist?list=OLAK5uy_x"),
            Some(ParsedLink::YouTubePlaylist { id: "OLAK5uy_x".into(), from_music: true })
        );
        assert_eq!(parse("https://example.com/foo"), None);
    }
}
