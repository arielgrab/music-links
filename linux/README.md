# Music Links para Linux (applet do COSMIC)

Versão para o **Pop!_OS 24.04 (COSMIC)** do Music Links: um applet no painel que recebe um link de música ou álbum do **Apple Music**, **Spotify**, **YouTube** ou **YouTube Music** e mostra o link correspondente nos outros serviços.

Tem duas partes:

- `core/`: a lógica de conversão, mais o comando de terminal `musiclinks`.
- `applet/`: o applet do painel, feito com a [libcosmic](https://github.com/pop-os/libcosmic).

## Instalar no Pop!_OS (jeito simples)

1. Baixe o arquivo `music-links_<versão>_amd64.deb`.
2. Instale pelo terminal, na pasta onde o arquivo foi salvo:

   ```bash
   sudo apt install ./music-links_0.2.0_amd64.deb
   ```

   Também dá para dar dois cliques no arquivo e instalar pela COSMIC Store.
3. Adicione ao painel: **Configurações → Área de Trabalho → Painel → Applets → Adicionar applet → Music Links**. Se ele não aparecer na lista, saia da sessão e entre de novo.

Para desinstalar: `sudo apt remove music-links`.

O pacote é para PCs x86_64 (Intel/AMD) com Pop!_OS 24.04.

## Gerar o pacote .deb

O pacote é compilado num container Ubuntu 24.04, então dá para gerar de qualquer máquina com Docker (num Mac com Apple Silicon a emulação de x86 deixa a compilação lenta). Na pasta `linux/`:

```bash
docker build -t musiclinks-deb-build packaging
```

```bash
docker run --rm -v "$PWD":/src musiclinks-deb-build packaging/build-deb.sh
```

O arquivo sai em `dist/`.

## Compilar e instalar direto no Pop!_OS

1. Instale as dependências de compilação:

   ```bash
   sudo apt install cargo cmake just libexpat1-dev libfontconfig-dev libfreetype-dev libxkbcommon-dev pkgconf
   ```

   O pacote `cargo` do apt pode ser antigo demais para a `libcosmic`. Se a compilação reclamar da versão do Rust, instale pelo [rustup](https://rustup.rs) e rode `rustup update`.

2. Compile e instale. Rode a partir desta pasta (`linux/`); a primeira compilação demora alguns minutos:

   ```bash
   just build-release
   ```

   ```bash
   sudo just install
   ```

3. Adicione ao painel: **Configurações → Área de Trabalho → Painel → Applets → Adicionar applet → Music Links**.

Para remover: `sudo just uninstall`.

## Como usar

1. Copie um link de música ou álbum.
2. Clique no ícone do applet no painel. Ele tenta ler a área de transferência e converter sozinho. Se não converter, clique em **Colar** ou cole o link no campo e aperte Enter.
3. Cada serviço tem botões para copiar, abrir e trocar para **outra versão** (⟳). Esse último alterna entre os outros resultados encontrados, como remaster, ao vivo ou outro álbum. Também há um botão para copiar todos de uma vez.

O app prefere a versão do mesmo álbum e ano do link original. Na engrenagem dá para escolher o **país da loja**: use o mesmo da sua conta, porque o catálogo do Apple Music e do Spotify muda de um país para outro. Sem escolha, o app usa o idioma do sistema (`pt_BR` → BR). A escolha fica em `~/.config/musiclinks/country`.

Quando o app não encontra a música num serviço, ele mostra um link de busca nesse serviço.

### Spotify

O Spotify só tem busca com credencial, e a Web API exige conta Premium. Crie um app em https://developer.spotify.com/dashboard com a **Web API** marcada. Depois, no applet, clique na engrenagem, cole o Client ID e o Client Secret e clique em Salvar. As credenciais ficam no chaveiro do sistema (Secret Service).

Sem credencial, links do Spotify colados como entrada funcionam normalmente, mas o link de saída para o Spotify aparece como busca.

## Pelo terminal

`just install` também instala o comando `musiclinks`:

```bash
musiclinks "https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT"
```

As variáveis `SPOTIFY_CLIENT_ID` e `SPOTIFY_CLIENT_SECRET`, se definidas, têm prioridade sobre o chaveiro.

## Observações

- A busca do YouTube Music usa uma API não documentada do Google e pode quebrar se o Google mudar algo.
- O país da loja vem do locale do sistema (`pt_BR` → BR).
