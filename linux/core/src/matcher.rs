use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::models::MediaInfo;

#[derive(Debug, Clone)]
pub struct Candidate {
    pub title: String,
    pub artist: String,
    pub url: String,
    pub extra_url: Option<String>,
    pub album: Option<String>,
    pub year: Option<String>,
}

static BRACKETS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*[\(\[][^\)\]]*[\)\]]").unwrap());
static VIDEO_NOISE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\s*[\(\[][^\)\]]*(official|video|audio|lyric|lyrics|letra|visualizer|remaster|remastered|hd|4k|mv|clipe)[^\)\]]*[\)\]]",
    )
    .unwrap()
});

const VARIANT_KEYWORDS: [&str; 19] = [
    "version", "versao", "remix", "mix", "live", "ao vivo", "acoustic", "acustico", "instrumental", "karaoke",
    "cover", "sped up", "slowed", "edit", "mandarin", "spanish", "english", "demo", "reprise",
];
static VARIANT_REGEXES: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    VARIANT_KEYWORDS.iter().map(|k| (*k, Regex::new(&format!(r"\b{k}\b")).unwrap())).collect()
});

pub fn best<'a>(candidates: &'a [Candidate], info: &MediaInfo) -> Option<&'a Candidate> {
    ranked(candidates, info).into_iter().next()
}

// Exige que o artista bata: sem isso a busca traz covers e karaokês com o mesmo título.
// Mesmo álbum e mesmo ano desempatam a favor da versão original (estúdio x ao vivo, remaster etc.).
pub fn ranked<'a>(candidates: &'a [Candidate], info: &MediaInfo) -> Vec<&'a Candidate> {
    let artist = normalize(primary_artist(&info.artist));
    let title = normalize(&base_title(&info.title));
    let variants = variant_words(&info.title);
    if artist.is_empty() {
        return Vec::new();
    }

    let mut scored: Vec<(&Candidate, i32)> = Vec::new();
    for candidate in candidates {
        let candidate_artist = normalize(&candidate.artist);
        if candidate_artist.is_empty() || !(candidate_artist.contains(&artist) || artist.contains(&candidate_artist)) {
            continue;
        }
        let candidate_title = normalize(&base_title(&candidate.title));
        let mut score = if candidate_title == title {
            3
        } else if candidate_title.contains(&title) || title.contains(&candidate_title) {
            2
        } else {
            continue;
        };
        if normalize(&candidate.title) == normalize(&info.title) {
            score += 1;
        }
        if let (Some(album), Some(candidate_album)) = (&info.album, &candidate.album) {
            if normalize(&base_title(album)) == normalize(&base_title(candidate_album)) {
                score += 1;
            }
        }
        if info.year.is_some() && info.year == candidate.year {
            score += 1;
        }
        let mut candidate_variants = variant_words(&candidate.title);
        candidate_variants.extend(variant_words(candidate.album.as_deref().unwrap_or_default()));
        score -= 2 * candidate_variants.difference(&variants).count() as i32;
        scored.push((candidate, score));
    }
    // sort_by é estável: empates mantêm a ordem da busca original.
    scored.sort_by(|a, b| b.1.cmp(&a.1));
    scored.into_iter().map(|(c, _)| c).collect()
}

pub fn year(date: Option<&str>) -> Option<String> {
    let year: String = date?.chars().take(4).collect();
    (year.len() == 4 && year.chars().all(|c| c.is_ascii_digit())).then_some(year)
}

pub fn normalize(text: &str) -> String {
    text.replace('&', " and ")
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn fold(text: &str) -> String {
    text.nfd().filter(|c| !is_combining_mark(*c)).flat_map(char::to_lowercase).collect()
}

pub fn base_title(title: &str) -> String {
    let mut result = BRACKETS.replace_all(title, "").to_string();
    for suffix in [" - Single", " - EP"] {
        if let Some(stripped) = result.strip_suffix(suffix) {
            result = stripped.to_string();
        }
    }
    if let Some(index) = result.find(" - ") {
        result.truncate(index);
    }
    result.trim().to_string()
}

pub fn primary_artist(artist: &str) -> &str {
    let separators = [", ", " & ", " feat. ", " Feat. ", " ft. ", " Ft. ", " x ", " X ", " e "];
    let end = separators.iter().filter_map(|s| artist.find(s)).min().unwrap_or(artist.len());
    &artist[..end]
}

// Palavras que indicam outra versão da mesma faixa; só penalizam se o título de origem não as tiver.
fn variant_words(title: &str) -> HashSet<&'static str> {
    let folded = fold(title);
    VARIANT_REGEXES.iter().filter(|(_, re)| re.is_match(&folded)).map(|(k, _)| *k).collect()
}

pub fn clean_video_title(title: &str, author: &str) -> String {
    let mut result = VIDEO_NOISE.replace_all(title, "").to_string();
    if let Some(index) = result.find(" - ") {
        let left = normalize(&result[..index]);
        let author = normalize(author);
        if left.contains(&author) || author.contains(&left) {
            result = result[index + 3..].to_string();
        }
    }
    result.trim().to_string()
}

pub fn clean_channel_name(author: &str) -> String {
    author.replace(" - Topic", "").replace("VEVO", "").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::MediaKind;

    fn candidate(title: &str, artist: &str, url: &str) -> Candidate {
        Candidate { title: title.into(), artist: artist.into(), url: url.into(), extra_url: None, album: None, year: None }
    }

    fn song(title: &str, artist: &str) -> MediaInfo {
        MediaInfo { kind: MediaKind::Song, title: title.into(), artist: artist.into(), album: None, year: None }
    }

    #[test]
    fn prefers_studio_version_from_same_album_and_year() {
        let info = MediaInfo { album: Some("Arthur Verocai".into()), year: Some("1972".into()), ..song("Na boca do sol", "Arthur Verocai") };
        let candidates = vec![
            Candidate { album: Some("Timeless (Live)".into()), year: Some("2010".into()), ..candidate("Na Boca Do Sol (Live)", "Arthur Verocai", "live") },
            Candidate { album: Some("Arthur Verocai".into()), year: Some("1972".into()), ..candidate("Na Boca do Sol", "Arthur Verocai", "studio") },
        ];
        let urls: Vec<&str> = ranked(&candidates, &info).iter().map(|c| c.url.as_str()).collect();
        assert_eq!(urls, ["studio", "live"]);
    }

    #[test]
    fn prefers_original_over_translated_version() {
        let info = song("Despacito", "Luis Fonsi, Daddy Yankee");
        let candidates = vec![
            candidate("Despacito (Mandarin Version) [feat. JJ Lin]", "Luis Fonsi", "mandarin"),
            candidate("Despacito (feat. Daddy Yankee)", "Luis Fonsi", "original"),
        ];
        assert_eq!(best(&candidates, &info).unwrap().url, "original");
    }

    #[test]
    fn rejects_other_artists() {
        let info = song("Never Gonna Give You Up", "Rick Astley");
        let candidates = vec![candidate("Never Gonna Give You Up", "Karaoke Band", "karaoke")];
        assert!(best(&candidates, &info).is_none());
    }

    #[test]
    fn cleans_youtube_titles() {
        assert_eq!(
            clean_video_title("Rick Astley - Never Gonna Give You Up (Official Video) (4K Remaster)", "Rick Astley"),
            "Never Gonna Give You Up"
        );
        assert_eq!(normalize("Águas de Março"), "aguasdemarco");
    }
}
