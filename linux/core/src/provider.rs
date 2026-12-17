use futures::future::BoxFuture;
use url::Url;

use crate::http::HttpResult;
use crate::matcher::Candidate;
use crate::models::{LinkOption, MediaInfo, ResolveError, Service};
use crate::parser::ParsedLink;
use crate::{apple, spotify, youtube};

pub struct Source {
    pub info: MediaInfo,
    pub urls: Vec<(Service, String)>,
}

pub type Results = Vec<(Service, Vec<LinkOption>)>;
pub type Metadata<'a> = BoxFuture<'a, Result<Source, ResolveError>>;
pub type Search<'a> = BoxFuture<'a, HttpResult<Results>>;

pub trait StreamingProvider: Sync {
    fn services(&self) -> &[Service];
    fn parse(&self, url: &Url) -> Option<ParsedLink>;
    fn source<'a>(&'a self, link: &'a ParsedLink, country: &'a str) -> Metadata<'a>;
    fn search<'a>(&'a self, info: &'a MediaInfo, country: &'a str) -> Search<'a>;
    fn search_url(&self, service: Service, query: &str, country: &str) -> String;
}

pub const PROVIDERS: &[&dyn StreamingProvider] =
    &[&apple::Apple, &spotify::Spotify, &youtube::YouTube, &crate::qobuz::Qobuz];

pub fn options(items: Vec<Candidate>) -> Vec<LinkOption> {
    items.into_iter().map(|c| LinkOption { url: c.url, title: c.title, artist: c.artist }).collect()
}
