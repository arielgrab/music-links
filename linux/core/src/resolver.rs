use crate::models::{LinkOption, Resolution, ResolveError, ServiceLink};
use crate::parser;
use crate::provider::{PROVIDERS, StreamingProvider};
use crate::settings;
use std::collections::HashMap;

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
    resolve_with(text, country, PROVIDERS).await
}

async fn resolve_with(
    text: &str,
    country: &str,
    providers: &[&dyn StreamingProvider],
) -> Result<Resolution, ResolveError> {
    let (origin, link) = parser::identify(text, providers).ok_or(ResolveError::UnsupportedUrl)?;
    let source = origin.source(&link, country).await?;
    let info = source.info;
    let option = |url| LinkOption { url, title: info.title.clone(), artist: info.artist.clone() };
    let mut options: HashMap<_, _> = source.urls.into_iter().map(|(s, url)| (s, vec![option(url)])).collect();

    let searches = providers
        .iter()
        .filter(|p| p.services().iter().any(|s| !options.contains_key(s)))
        .map(|p| p.search(&info, country));
    for (service, found) in futures::future::join_all(searches).await.into_iter().flatten().flatten() {
        if !found.is_empty() {
            options.entry(service).or_insert(found);
        }
    }
    let query = info.search_query();
    let mut links = Vec::new();
    for provider in providers {
        for &service in provider.services() {
            let found = options.remove(&service);
            links.push(ServiceLink {
                service,
                index: 0,
                is_search_fallback: found.is_none(),
                options: found
                    .map(unique)
                    .unwrap_or_else(|| vec![option(provider.search_url(service, &query, country))]),
            });
        }
    }
    Ok(Resolution { info, links })
}

fn unique(options: Vec<LinkOption>) -> Vec<LinkOption> {
    let mut seen = std::collections::HashSet::new();
    options.into_iter().filter(|o| seen.insert(o.url.clone())).take(MAX_ALTERNATIVES).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Service;
    use crate::models::{MediaInfo, MediaKind, Service::*};
    use crate::parser::ParsedLink;
    use crate::provider::{Metadata, Search, Source};

    struct Stub(&'static [Service], Vec<(Service, String)>);

    impl StreamingProvider for Stub {
        fn services(&self) -> &[Service] {
            self.0
        }
        fn parse(&self, _: &url::Url) -> Option<ParsedLink> {
            (!self.1.is_empty()).then(|| ParsedLink::YouTubeVideo { id: "original".into(), from_music: false })
        }
        fn source<'a>(&'a self, _: &'a ParsedLink, _: &'a str) -> Metadata<'a> {
            Box::pin(async {
                let info = MediaInfo {
                    kind: MediaKind::Song,
                    title: "Creep".into(),
                    artist: "Radiohead".into(),
                    album: None,
                    year: None,
                };
                Ok(Source { info, urls: self.1.clone() })
            })
        }
        fn search<'a>(&'a self, info: &'a MediaInfo, _: &'a str) -> Search<'a> {
            Box::pin(async move {
                assert!(self.1.len() < self.0.len(), "busca duplicada");
                if self.0 == [Spotify] {
                    return Err("timeout".into());
                }
                if self.0 == [AppleMusic] {
                    return Ok(vec![]);
                }
                let items: Vec<_> = std::iter::once(0)
                    .chain(0..10)
                    .map(|i| LinkOption { url: i.to_string(), title: info.title.clone(), artist: info.artist.clone() })
                    .collect();
                Ok(vec![(YouTube, items.clone()), (YouTubeMusic, items)])
            })
        }
        fn search_url(&self, _: Service, query: &str, _: &str) -> String {
            query.into()
        }
    }

    #[test]
    fn registry_matches_services() {
        assert_eq!(PROVIDERS.iter().flat_map(|p| p.services().iter().copied()).collect::<Vec<_>>(), Service::ALL);
        assert_eq!(
            crate::parse("spotify:track:abc"),
            Some(ParsedLink::Spotify { kind: MediaKind::Song, id: "abc".into() })
        );
    }

    #[tokio::test]
    async fn partial_source_failures_and_alternatives() {
        let source = Stub(&[YouTube, YouTubeMusic], vec![(YouTube, "original".into())]);
        let links = resolve_with(
            "https://example.org",
            "BR",
            &[&source, &Stub(&[Spotify], vec![]), &Stub(&[AppleMusic], vec![])],
        )
        .await
        .unwrap()
        .links;
        assert_eq!(links[0].url(), "original");
        assert_eq!(links[1].options.len(), 8);
        assert_eq!(links[1].options[7].url, "7");
        assert!(links[2].is_search_fallback && links[3].is_search_fallback);
        assert_eq!(links[2].url(), "Radiohead Creep");
    }

    #[tokio::test]
    async fn complete_source_skips_search() {
        let source = Stub(&[YouTube, YouTubeMusic], vec![(YouTube, "a".into()), (YouTubeMusic, "b".into())]);
        assert_eq!(resolve_with("https://example.org", "BR", &[&source]).await.unwrap().links.len(), 2);
    }
}
