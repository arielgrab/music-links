# Music Links

App de barra de menus do macOS que recebe um link de música ou álbum do **Apple Music**, **Spotify**, **YouTube**, **YouTube Music** ou **Qobuz** e devolve o link correspondente nos outros serviços.

O [Qobuz](../README.md#qobuz) funciona sem credenciais e usa as sugestões de busca do site para músicas e álbuns.

## Como usar

1. Copie um link de música ou álbum.
2. Clique no ícone ♫ na barra de menus. O app lê a área de transferência e converte sozinho. Colar um link válido no campo também inicia a busca automaticamente. Enter antecipa ou repete a busca.
3. Cada serviço mostra "título - artista" do resultado encontrado. Quando o texto não cabe, ele rola em loop. Passe o mouse sobre o texto para ver o link. Cada serviço tem botões para copiar, trocar para **outra versão** (⟳) e abrir o link. O ⟳ alterna entre os outros resultados encontrados, como remaster, ao vivo ou outro álbum. Também há um botão para copiar todos de uma vez.

Quando o app não encontra a música num serviço, ele mostra um link de busca nesse serviço.

O app prefere a versão do mesmo álbum e ano do link original. Na engrenagem dá para escolher o **país da loja**: use o mesmo da sua conta, porque o catálogo do Apple Music, do Spotify e do Qobuz muda de um país para outro. Sem escolha, o app usa a região do Mac.

## Instalar pelo Release

1. Baixe o `Music-Links-macOS-<versão>.zip` na página de Releases do repositório e descompacte.
2. Arraste o **Music Links.app** para a pasta Aplicativos.
3. Na primeira vez, o macOS bloqueia o app porque ele não tem assinatura de desenvolvedor da Apple. Abra **Ajustes do Sistema → Privacidade e Segurança**, role até a mensagem sobre o Music Links e clique em **Abrir Mesmo Assim**.

## Compilar e instalar

Na pasta `macos/`:

```bash
./scripts/build-app.sh
```

```bash
cp -R "build.noindex/Music Links.app" /Applications/
```

Para abrir junto com o Mac: Ajustes do Sistema → Geral → Itens de Início → adicionar "Music Links".

Requer macOS 13 ou mais recente e as Command Line Tools do Xcode.

### Ícones

As artes originais ficam em `Resources/IconSources/`. Depois de trocar alguma delas, regenere os ícones:

```bash
swift scripts/make-icons.swift "$PWD"
```

```bash
iconutil -c icns build.noindex/AppIcon.iconset -o Resources/AppIcon.icns
```

## Spotify (opcional)

O Spotify não oferece busca sem credencial. Sem ela, os links do Spotify **de entrada** funcionam normalmente, mas o link **de saída** para o Spotify aparece como busca.

Para ter o link direto:

1. Crie um app em https://developer.spotify.com/dashboard com a **Web API** marcada (o Spotify exige conta Premium para isso). Pode colocar qualquer Redirect URI, por exemplo `http://127.0.0.1/callback`.
2. No Music Links, clique na engrenagem para abrir as configurações, cole o Client ID e o Client Secret e clique em Salvar. As credenciais ficam guardadas no Keychain.

Na primeira leitura, o macOS pede a senha para liberar o acesso ao Keychain. Clique em **Permitir Sempre**. Como o app é assinado localmente, cada versão nova pede essa autorização uma vez.

## Como funciona

- **Leitura do link:** iTunes Lookup API (Apple Music), meta tags e oEmbed da página (Spotify), oEmbed e a API interna do YouTube Music (YouTube).
- **Busca nos outros serviços:** iTunes Search API, Spotify Web API (com credencial) e a busca interna do YouTube Music, que também gera o link do YouTube.
- **Escolha do resultado:** o artista precisa bater, e versões alternativas como remixes ou gravações ao vivo recebem uma pontuação menor quando o link original não indica essa versão.

A busca do YouTube Music usa uma API não documentada e pode quebrar se o Google mudar algo.

Para testar pelo terminal (o país da loja é opcional):

```bash
swift run MusicLinks --resolve "https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT" BR
```

Para testar sem consultar o chaveiro, acrescente `--no-keychain`. O Spotify continua disponível como entrada e usa um link de busca como destino.

```bash
swift run MusicLinks --resolve "https://open.qobuz.com/album/eeoc0adqjm94a" BR --no-keychain
```
