mod apple;
pub mod credentials;
mod http;
mod matcher;
mod models;
mod parser;
mod provider;
mod qobuz;
mod resolver;
mod search_input;
pub mod settings;
mod spotify;
mod youtube;

pub use models::{LinkOption, MediaInfo, MediaKind, Resolution, ResolveError, Service, ServiceLink};
pub use parser::{parse, ParsedLink};
pub use resolver::{default_country, locale_country, resolve};
pub use search_input::{SearchInput, AUTO_SEARCH_DELAY};
