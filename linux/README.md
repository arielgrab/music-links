# Music Links para Linux

Recebe um link de música ou álbum do **Apple Music**, **Spotify**, **YouTube**, **YouTube Music** ou **Qobuz** e mostra o link correspondente nos outros serviços.

Há três programas, cada um no seu pacote:

| Pacote | O que é | Onde funciona |
|---|---|---|
| `music-links` | **App Music Links** (GTK4), com janela e ícone na bandeja | Qualquer desktop: GNOME, KDE, COSMIC, Hyprland, XFCE… |
| `music-links-cosmic-applet` | **Applet** no painel do COSMIC | Só no desktop COSMIC (Pop!_OS 24.04, Fedora COSMIC…) |
| `music-links-cli` | Comando de terminal `musiclinks` | Qualquer Linux |

Instale só o que for usar. No COSMIC dá para ter o app e o applet juntos.

O código tem três partes:

- `core/`: a lógica de conversão, compartilhada, mais o comando de terminal `musiclinks`.
- `gtk/`: o app GTK4 + libadwaita, com ícone na bandeja via StatusNotifierItem.
- `cosmic-applet/`: o applet do painel do COSMIC, feito com a [libcosmic](https://github.com/pop-os/libcosmic).

O [Qobuz](../README.md#qobuz) funciona sem credenciais e usa as sugestões de busca do site para músicas e álbuns.

## Instalar (Ubuntu, Pop!_OS, Debian e derivados)

1. Baixe na página de Releases o `.deb` de cada programa que quiser: `music-links_<versão>_amd64.deb`, `music-links-cosmic-applet_<versão>_amd64.deb` e/ou `music-links-cli_<versão>_amd64.deb`.
2. Instale pelo terminal, na pasta onde os arquivos foram salvos. Por exemplo, o app:

   ```bash
   sudo apt install ./music-links_0.3.1_amd64.deb
   ```

   Também dá para dar dois cliques no arquivo e instalar pela loja de apps do sistema.

Os pacotes são para PCs x86_64 (Intel/AMD) e precisam de uma base igual ou mais nova que o Ubuntu 24.04 (GTK 4.14 e libadwaita 1.5). Em outras distros (Fedora, Arch…), compile pelo código: veja [Compilar e instalar](#compilar-e-instalar).

Para desinstalar: `sudo apt remove music-links` (ou `music-links-cosmic-applet` / `music-links-cli`).

Até a versão 0.3.0 era um pacote só, `music-links`, com os três programas. Ao atualizar, instale também os pacotes do applet e do terminal se usava esses programas. O `apt` troca os arquivos de pacote sem conflito.

## Usar o app (qualquer desktop)

Abra **Music Links** pelo menu de aplicativos. Para abrir mais rápido, crie um atalho de teclado que rode o comando `music-links`:

- **GNOME:** Configurações → Teclado → Atalhos de teclado → Atalhos personalizados.
- **KDE:** Configurações do Sistema → Atalhos → Adicionar comando.
- **COSMIC:** Configurações → Teclado → Atalhos de teclado → Atalhos personalizados.
- **Hyprland / Omarchy:** no `hyprland.conf`, `bind = SUPER, M, exec, music-links`. Para a janela abrir flutuante: `windowrule = float, class:io.musiclinks.MusicLinks`.

Como funciona:

- Rodar `music-links` com o app já aberto só traz a janela de volta, sem abrir outra cópia. Por isso o atalho reabre a janela na hora.
- Fechar a janela não encerra o app: ele continua em segundo plano, com o ícone na bandeja. Para encerrar, use o botão **Sair** ou o menu do ícone.
- O **ícone na bandeja** aparece no KDE, no COSMIC, na Waybar (Hyprland/Omarchy), no XFCE e no Cinnamon. No GNOME, só com a extensão [AppIndicator](https://extensions.gnome.org/extension/615/appindicator-support/) (o Ubuntu já vem com ela). Sem bandeja, o app funciona normalmente pelo atalho.

## Usar o applet (desktop COSMIC)

Adicione ao painel: **Configurações → Área de Trabalho → Painel → Applets → Adicionar applet → Music Links**. Se ele não aparecer na lista, saia da sessão e entre de novo.

## Como funciona a conversão

1. Copie um link de música ou álbum.
2. Abra o app ou clique no applet. Ele lê a área de transferência e converte sozinho. Ao colar ou editar um link válido no campo, a busca começa 350 ms após a última alteração. Enter e o botão **Colar** iniciam a busca imediatamente.
3. Cada serviço mostra "título - artista" do resultado encontrado. Quando o texto não cabe, ele rola em loop. Passe o mouse sobre o texto para ver o link.
4. Cada serviço tem botões para copiar, trocar para **outra versão** (⟳) e abrir. O ⟳ alterna entre os outros resultados encontrados, como remaster, ao vivo ou outro álbum. Também há um botão para copiar todos de uma vez.

O app prefere a versão do mesmo álbum e ano do link original. Quando não encontra a música num serviço, mostra um link de busca nesse serviço.

Na engrenagem dá para escolher o **país da loja**: use o mesmo da sua conta, porque o catálogo do Apple Music, do Spotify e do Qobuz muda de um país para outro. Sem escolha, o app usa o idioma do sistema (`pt_BR` → BR). A escolha fica em `~/.config/musiclinks/country` e vale para o app, o applet e o terminal.

### Spotify

O Spotify só tem busca com credencial, e a Web API exige conta Premium. Crie um app em https://developer.spotify.com/dashboard com a **Web API** marcada. Depois, na engrenagem, cole o Client ID e o Client Secret e clique em Salvar. As credenciais ficam no chaveiro do sistema (Secret Service: GNOME Keyring ou KWallet).

Sem credencial, links do Spotify colados como entrada funcionam normalmente, mas o link de saída para o Spotify aparece como busca.

## Pelo terminal

O pacote `music-links-cli` instala o comando `musiclinks`. O país da loja é opcional:

```bash
musiclinks "https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT" BR
```

As variáveis `SPOTIFY_CLIENT_ID` e `SPOTIFY_CLIENT_SECRET`, se definidas, têm prioridade sobre o chaveiro.

## Compilar e instalar

1. Instale as dependências de compilação:

   - **Ubuntu / Pop!_OS / Debian:**

     ```bash
     sudo apt install cargo cmake just pkgconf libexpat1-dev libfontconfig-dev libfreetype-dev libxkbcommon-dev libgtk-4-dev libadwaita-1-dev
     ```

   - **Fedora:**

     ```bash
     sudo dnf install cargo cmake just pkgconf expat-devel fontconfig-devel freetype-devel libxkbcommon-devel gtk4-devel libadwaita-devel
     ```

   - **Arch / Omarchy:**

     ```bash
     sudo pacman -S --needed rust cmake just pkgconf expat fontconfig freetype2 libxkbcommon gtk4 libadwaita
     ```

   O `cargo` das distros pode ser antigo demais para a `libcosmic`. Se a compilação reclamar da versão do Rust, instale pelo [rustup](https://rustup.rs).

2. Compile e instale. Rode a partir desta pasta (`linux/`); a primeira compilação demora alguns minutos:

   ```bash
   just build-release
   ```

   ```bash
   sudo just install
   ```

   O `just install` instala os três programas. Para instalar só um, use `sudo just install-app`, `sudo just install-applet` ou `sudo just install-cli`.

Para remover: `sudo just uninstall`.

## Gerar o pacote .deb

O pacote é compilado num container Ubuntu 24.04, então dá para gerar de qualquer máquina com Docker (num Mac com Apple Silicon a emulação de x86 deixa a compilação lenta). Na pasta `linux/`:

```bash
docker build -t musiclinks-deb-build packaging
```

```bash
docker run --rm -v "$PWD":/src musiclinks-deb-build packaging/build-deb.sh
```

O arquivo sai em `dist/`. O workflow de releases faz o mesmo num runner Ubuntu 24.04 a cada tag.

## Observações

- A busca do YouTube Music usa uma API não documentada do Google e pode quebrar se o Google mudar algo.
- No Wayland, o app não consegue escolher onde a janela abre, então ela não aparece colada ao ícone da bandeja.
