use url::Url;

use crate::models::MediaKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedLink {
    AppleMusic { kind: MediaKind, id: String },
    Qobuz { kind: MediaKind, id: String },
    Spotify { kind: MediaKind, id: String },
    YouTubeVideo { id: String, from_music: bool },
    YouTubePlaylist { id: String, from_music: bool },
}

pub fn parse(text: &str) -> Option<ParsedLink> {
    identify(text, crate::provider::PROVIDERS).map(|(_, link)| link)
}

pub fn identify<'a>(
    text: &str,
    providers: &[&'a dyn crate::provider::StreamingProvider],
) -> Option<(&'a dyn crate::provider::StreamingProvider, ParsedLink)> {
    let url = Url::parse(text.trim()).ok()?;
    providers.iter().find_map(|&provider| provider.parse(&url).map(|link| (provider, link)))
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
