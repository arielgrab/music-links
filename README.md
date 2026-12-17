# Music Links

Cole um link de música ou álbum do **Apple Music**, **Spotify**, **YouTube**, **YouTube Music** ou **Qobuz** e receba o link correspondente nos outros serviços.

| Plataforma | Como aparece | Pasta | Stack |
|---|---|---|---|
| macOS 13+ (Apple Silicon) | Ícone na barra de menus | [`macos/`](macos/README.md) | Swift + SwiftUI |
| Linux, qualquer desktop | Janela, atalho de teclado e ícone na bandeja | [`linux/gtk`](linux/README.md) | Rust + GTK4/libadwaita |
| Linux com COSMIC | Applet no painel | [`linux/cosmic-applet`](linux/README.md) | Rust + libcosmic |

Todas as versões fazem a mesma coisa:

- leem a área de transferência ao abrir e convertem sozinhas;
- mostram "título - artista" do resultado de cada serviço (rolando em loop quando não cabe), com botões para copiar, abrir e trocar para outra versão (remaster, ao vivo, outro álbum);
- preferem a versão do mesmo álbum e ano do link original;
- deixam escolher o país da loja e guardar as credenciais do Spotify nas configurações.

## Instalar

Baixe a versão mais recente na página de **Releases** do repositório:

- **macOS:** `Music-Links-macOS-<versão>.zip`. Veja as instruções em [macos/README.md](macos/README.md#instalar-pelo-release).
- **Linux (x86_64), Ubuntu 24.04 / Pop!_OS 24.04 ou mais novos e derivados:** um `.deb` por programa, para instalar só o que for usar:
  - `music-links_<versão>_amd64.deb`: o app GTK, para qualquer desktop.
  - `music-links-cosmic-applet_<versão>_amd64.deb`: o applet do painel do COSMIC.
  - `music-links-cli_<versão>_amd64.deb`: o comando de terminal.

  Em outras distros, compile pelo código. Veja as instruções em [linux/README.md](linux/README.md).

## Spotify

A busca no Spotify exige credenciais da Web API, e o Spotify só libera a Web API para contas Premium. Cada pessoa cadastra as próprias credenciais nas configurações do app. Elas ficam no chaveiro do sistema. Sem credenciais, links do Spotify colados como entrada funcionam normalmente, mas o link de saída para o Spotify aparece como busca.

## Qobuz

A conversão de músicas e álbuns usa as sugestões de busca do site do Qobuz, sem login ou chave de API. Aceita links de `open.qobuz.com` e `play.qobuz.com`, além dos links regionais de álbuns da loja. Por exemplo, [Águas de Março](https://open.qobuz.com/track/54392683) e [Elis & Tom](https://www.qobuz.com/br-pt/album/elis-tom-antonio-carlos-jobim-elis-regina/sgrejjl1zcgab).

A leitura exige que o ID e o tipo coincidam. Se a loja local não identificar um álbum de entrada, o app tenta os metadados da loja americana. Países sem mapeamento usam `us-en`. Para encontrar álbuns de destino, o app também aproveita os links de álbum nas sugestões de faixas. A disponibilidade e as edições variam entre lojas. O endpoint é interno e pode mudar sem aviso.

## Estratégias e testes

Cada implementação de `StreamingProvider` reconhece os próprios links, lê metadados, busca candidatos e cria links de busca. O registro fica em [Swift](macos/Sources/MusicLinks/StreamingProvider.swift) e [Rust](linux/core/src/provider.rs). O resolver consulta em paralelo as estratégias com destinos pendentes, preserva os links de origem e reúne até oito alternativas distintas por serviço. YouTube e YouTube Music compartilham uma estratégia.

Execute `swift test` em `macos/` e `cargo test --locked -p musiclinks-core` em `linux/`. Os testes de conversão usam respostas locais e estratégias simuladas. Para validar também uma faixa e um álbum reais do Qobuz, execute `MUSICLINKS_LIVE=1 swift test --filter LiveTests` em `macos/`.

## Publicar uma versão

1. Atualize a versão em `macos/Resources/Info.plist`, `linux/core/Cargo.toml`, `linux/cosmic-applet/Cargo.toml` e `linux/gtk/Cargo.toml`. Os arquivos gerados usam sempre a versão da tag, mas assim o build local fica igual.
2. Crie e envie a tag:

   ```bash
   git tag v0.4.0
   ```

   ```bash
   git push origin v0.4.0
   ```

O workflow [`release.yml`](.github/workflows/release.yml) compila o app do Mac num runner macOS, gera os `.deb` num Ubuntu 24.04 e publica o Release com todos os arquivos e as notas geradas a partir dos commits.

## Observações

- A conversão usa a iTunes Search/Lookup API, a Spotify Web API, os metadados da página do Spotify, o oEmbed do YouTube e as buscas internas do YouTube Music e do Qobuz.
- A lógica de conversão existe em Swift (Mac) e em Rust (Linux, compartilhada pelo app GTK e pelo applet). Mudanças em alguma API precisam ser feitas nos dois lugares. Mudanças na interface do Linux precisam ser feitas no app GTK e no applet.
