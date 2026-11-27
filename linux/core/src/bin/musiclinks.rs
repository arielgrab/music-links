use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(link) = args.next() else {
        eprintln!("Uso: musiclinks <link do Apple Music, Spotify, YouTube ou YouTube Music> [país da loja, ex.: BR]");
        return ExitCode::FAILURE;
    };
    let country = args.next().map(|c| c.to_uppercase()).unwrap_or_else(musiclinks_core::default_country);
    match musiclinks_core::resolve(&link, &country).await {
        Ok(result) => {
            let year = result.info.year.as_ref().map(|y| format!(" ({y})")).unwrap_or_default();
            println!("{}: {} — {}{year}", result.info.kind.display_name(), result.info.title, result.info.artist);
            for item in result.links {
                let suffix = if item.is_search_fallback { " (busca)" } else { "" };
                println!("{}{suffix}: {}", item.service.display_name(), item.url());
                for alternative in item.urls.iter().skip(1) {
                    println!("    alternativa: {alternative}");
                }
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Erro: {error}");
            ExitCode::FAILURE
        }
    }
}
