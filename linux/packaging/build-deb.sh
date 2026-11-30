#!/bin/bash
# Gera os pacotes .deb. Precisa rodar num Ubuntu 24.04 (base do Pop!_OS 24.04, mesma glibc):
# direto numa máquina/CI com Ubuntu 24.04, ou pela imagem de packaging/Dockerfile, a partir da pasta linux/:
#   docker build -t musiclinks-deb-build packaging
#   docker run --rm -v "$PWD":/src musiclinks-deb-build packaging/build-deb.sh
# (sem --platform: a imagem já é amd64, e com a opção o Docker Desktop não a encontra localmente)
# VERSION=x.y.z sobrescreve a versão do Cargo.toml (o workflow de release passa a da tag).
#
# Pacotes:
#   music-links                app GTK4 (qualquer desktop)
#   music-links-cosmic-applet  applet do painel do COSMIC
#   music-links-cli            comando de terminal musiclinks
set -euo pipefail

cd "$(dirname "$0")/.."
version=${VERSION:-$(grep -m1 '^version' gtk/Cargo.toml | cut -d'"' -f2)}
arch=$(dpkg --print-architecture)
target=${CARGO_TARGET_DIR:-target}
icon_png=resources/icons/hicolor/256x256/apps/io.musiclinks.MusicLinks.png
icon_svg=resources/icons/hicolor/symbolic/apps/io.musiclinks.MusicLinks-symbolic.svg

cargo build --release

# Instala um ícone com o nome dado; app e applet usam o mesmo desenho com nomes próprios,
# porque dois pacotes não podem instalar o mesmo arquivo.
install_icons() {
    local stage=$1 name=$2
    install -Dm0644 "$icon_png" "$stage/usr/share/icons/hicolor/256x256/apps/$name.png"
    install -Dm0644 "$icon_svg" "$stage/usr/share/icons/hicolor/symbolic/apps/$name-symbolic.svg"
}

# Até a 0.3.0 tudo vinha no pacote music-links; os pacotes que herdaram arquivos dele precisam
# declarar isso para o apt aceitar a atualização sem conflito.
takes_over_old_package="Breaks: music-links (<< 0.3.1)
Replaces: music-links (<< 0.3.1)"

# build_deb <pacote> <resumo> <descrição longa> <linhas extras do control> <binários...>;
# o conteúdo já está em $stage.
build_deb() {
    local package=$1 summary=$2 description=$3 extra=$4
    shift 4
    local binaries=()
    for bin in "$@"; do binaries+=("$stage/usr/bin/$bin"); done

    # dpkg-shlibdeps só roda dentro de algo com cara de pacote-fonte (debian/control).
    local shlib
    shlib=$(mktemp -d)
    mkdir -p "$shlib/debian"
    printf 'Source: music-links\n\nPackage: %s\nArchitecture: any\n' "$package" > "$shlib/debian/control"
    local depends
    depends=$(cd "$shlib" && dpkg-shlibdeps -O "${binaries[@]}" | sed 's/^shlibs:Depends=//')

    mkdir -p "$stage/DEBIAN"
    {
        echo "Package: $package"
        echo "Version: $version"
        echo "Architecture: $arch"
        echo "Maintainer: Music Links <music-links@localhost>"
        echo "Depends: $depends"
        echo "Recommends: gnome-keyring | kwalletmanager"
        if [ -n "$extra" ]; then echo "$extra"; fi
    } > "$stage/DEBIAN/control"
    cat >> "$stage/DEBIAN/control" <<EOF
Section: utils
Priority: optional
Description: $summary
 Recebe um link de música ou álbum do Apple Music, Spotify, YouTube ou
 YouTube Music e mostra o link correspondente nos outros serviços.
 .
 $description
EOF

    mkdir -p dist
    dpkg-deb --root-owner-group --build "$stage" "dist/${package}_${version}_${arch}.deb"
    echo "Pacote gerado: dist/${package}_${version}_${arch}.deb ($(stat -c %s "dist/${package}_${version}_${arch}.deb") bytes)"
    echo "  Depends: $depends"
}

stage=$(mktemp -d)/music-links
install -Dm0755 "$target/release/music-links" "$stage/usr/bin/music-links"
install -Dm0644 resources/io.musiclinks.MusicLinks.desktop "$stage/usr/share/applications/io.musiclinks.MusicLinks.desktop"
install_icons "$stage" io.musiclinks.MusicLinks
build_deb music-links \
    "Converte links de música entre Apple Music, Spotify e YouTube" \
    "App em GTK4 para qualquer desktop, com ícone na bandeja." \
    "" \
    music-links

stage=$(mktemp -d)/music-links-cosmic-applet
install -Dm0755 "$target/release/cosmic-applet-musiclinks" "$stage/usr/bin/cosmic-applet-musiclinks"
install -Dm0644 resources/io.musiclinks.Applet.desktop "$stage/usr/share/applications/io.musiclinks.Applet.desktop"
install_icons "$stage" io.musiclinks.Applet
build_deb music-links-cosmic-applet \
    "Applet do painel COSMIC que converte links de música" \
    "Applet para o painel do desktop COSMIC (Pop!_OS 24.04 e outros)." \
    "$takes_over_old_package" \
    cosmic-applet-musiclinks

stage=$(mktemp -d)/music-links-cli
install -Dm0755 "$target/release/musiclinks" "$stage/usr/bin/musiclinks"
build_deb music-links-cli \
    "Comando de terminal que converte links de música" \
    "Comando musiclinks, para converter links pelo terminal." \
    "$takes_over_old_package" \
    musiclinks
