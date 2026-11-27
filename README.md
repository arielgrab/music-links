# Music Links

Cole um link de música ou álbum do **Apple Music**, **Spotify**, **YouTube** ou **YouTube Music** e receba o link correspondente nos outros serviços.

| Plataforma | Como aparece | Pasta | Stack |
|---|---|---|---|
| macOS 13+ | Ícone na barra de menus | [`macos/`](macos/README.md) | Swift + SwiftUI |
| Pop!_OS 24.04 (COSMIC) | Applet no painel | [`linux/`](linux/README.md) | Rust + libcosmic |

As duas versões fazem a mesma coisa:

- leem a área de transferência ao abrir e convertem sozinhas;
- mostram um link por serviço, com botões para copiar, abrir e trocar para outra versão (remaster, ao vivo, outro álbum);
- preferem a versão do mesmo álbum e ano do link original;
- deixam escolher o país da loja e guardar as credenciais do Spotify nas configurações.

## Instalar

Baixe a versão mais recente na página de **Releases** do repositório:

- **macOS:** `Music-Links-macOS-<versão>.zip`. Veja as instruções em [macos/README.md](macos/README.md#instalar-pelo-release).
- **Pop!_OS 24.04 (x86_64):** `music-links_<versão>_amd64.deb`. Veja as instruções em [linux/README.md](linux/README.md#instalar-no-popos-jeito-simples).

## Spotify

A busca no Spotify exige credenciais da Web API, e o Spotify só libera a Web API para contas Premium. Cada pessoa cadastra as próprias credenciais nas configurações do app. Elas ficam no chaveiro do sistema. Sem credenciais, links do Spotify colados como entrada funcionam normalmente, mas o link de saída para o Spotify aparece como busca.

## Publicar uma versão

1. Atualize a versão em `macos/Resources/Info.plist`, `linux/core/Cargo.toml` e `linux/applet/Cargo.toml`. Os arquivos gerados usam sempre a versão da tag, mas assim o build local fica igual.
2. Crie e envie a tag:

   ```bash
   git tag v0.2.0
   ```

   ```bash
   git push origin v0.2.0
   ```

O workflow [`release.yml`](.github/workflows/release.yml) compila o app do Mac num runner macOS, gera o `.deb` num Ubuntu 24.04 e publica o Release com os dois arquivos e as notas geradas a partir dos commits.

## Observações

- A conversão usa a iTunes Search/Lookup API, a Spotify Web API, o oEmbed do Spotify e do YouTube e a API interna do YouTube Music. Esta última não é documentada e pode mudar sem aviso.
- A lógica de conversão existe em Swift (Mac) e em Rust (Linux). Mudanças em alguma API precisam ser feitas nos dois lugares.
