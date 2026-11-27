use std::sync::LazyLock;
use std::time::Duration;

use regex::Regex;
use serde_json::Value;

const BROWSER_UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";

pub static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .user_agent(BROWSER_UA)
        .timeout(Duration::from_secs(15))
        .build()
        .expect("cliente HTTP")
});

pub type HttpResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub fn build_url(base: &str, params: &[(&str, &str)]) -> String {
    url::Url::parse_with_params(base, params).expect("URL base válida").to_string()
}

pub async fn get_text(url: &str, user_agent: Option<&str>) -> HttpResult<String> {
    let mut request = CLIENT.get(url);
    if let Some(ua) = user_agent {
        request = request.header(reqwest::header::USER_AGENT, ua);
    }
    Ok(request.send().await?.error_for_status()?.text().await?)
}

pub async fn get_json(url: &str) -> HttpResult<Value> {
    Ok(CLIENT.get(url).send().await?.error_for_status()?.json().await?)
}

pub fn meta_content(name: &str, html: &str) -> Option<String> {
    let pattern = format!(r#"<meta (?:property|name)="{}" content="([^"]*)""#, regex::escape(name));
    let captures = Regex::new(&pattern).ok()?.captures(html)?;
    Some(decode_entities(captures.get(1)?.as_str()))
}

fn decode_entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut result = text.to_string();
    for (entity, char) in [("&quot;", "\""), ("&#x27;", "'"), ("&#39;", "'"), ("&lt;", "<"), ("&gt;", ">"), ("&amp;", "&")] {
        result = result.replace(entity, char);
    }
    result
}

pub fn objects_with_key<'a>(key: &str, value: &'a Value) -> Vec<&'a Value> {
    let mut found = Vec::new();
    collect(key, value, &mut found);
    found
}

fn collect<'a>(key: &str, value: &'a Value, found: &mut Vec<&'a Value>) {
    match value {
        Value::Object(map) => {
            if let Some(child @ Value::Object(_)) = map.get(key) {
                found.push(child);
            }
            for child in map.values() {
                collect(key, child, found);
            }
        }
        Value::Array(items) => items.iter().for_each(|child| collect(key, child, found)),
        _ => {}
    }
}
