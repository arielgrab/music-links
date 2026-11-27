#!/bin/bash
# Gera o pacote .deb. Precisa rodar num Ubuntu 24.04 (base do Pop!_OS 24.04, mesma glibc):
# direto numa máquina/CI com Ubuntu 24.04, ou pela imagem de packaging/Dockerfile, a partir da pasta linux/:
#   docker build -t musiclinks-deb-build packaging
#   docker run --rm -v "$PWD":/src musiclinks-deb-build packaging/build-deb.sh
# (sem --platform: a imagem já é amd64, e com a opção o Docker Desktop não a encontra localmente)
# VERSION=x.y.z sobrescreve a versão do Cargo.toml (o workflow de release passa a da tag).
set -euo pipefail

cd "$(dirname "$0")/.."
appid=io.musiclinks.Applet
version=${VERSION:-$(grep -m1 '^version' applet/Cargo.toml | cut -d'"' -f2)}
arch=$(dpkg --print-architecture)
target=${CARGO_TARGET_DIR:-target}

cargo build --release

stage=$(mktemp -d)/music-links
install -Dm0755 "$target/release/cosmic-applet-musiclinks" "$stage/usr/bin/cosmic-applet-musiclinks"
install -Dm0755 "$target/release/musiclinks" "$stage/usr/bin/musiclinks"
install -Dm0644 "applet/resources/$appid.desktop" "$stage/usr/share/applications/$appid.desktop"
install -Dm0644 "applet/resources/icons/hicolor/256x256/apps/$appid.png" "$stage/usr/share/icons/hicolor/256x256/apps/$appid.png"
install -Dm0644 "applet/resources/icons/hicolor/symbolic/apps/$appid-symbolic.svg" "$stage/usr/share/icons/hicolor/symbolic/apps/$appid-symbolic.svg"

# dpkg-shlibdeps só roda dentro de algo com cara de pacote-fonte (debian/control).
shlib=$(mktemp -d)
mkdir -p "$shlib/debian"
printf 'Source: music-links\n\nPackage: music-links\nArchitecture: any\n' > "$shlib/debian/control"
depends=$(cd "$shlib" && dpkg-shlibdeps -O "$stage/usr/bin/cosmic-applet-musiclinks" "$stage/usr/bin/musiclinks" | sed 's/^shlibs:Depends=//')

mkdir -p "$stage/DEBIAN"
cat > "$stage/DEBIAN/control" <<EOF
Package: music-links
Version: $version
Architecture: $arch
Maintainer: Music Links <music-links@localhost>
Depends: $depends
Recommends: gnome-keyring | kwalletmanager
Section: utils
Priority: optional
Description: Applet do painel COSMIC que converte links de música
 Recebe um link de música ou álbum do Apple Music, Spotify, YouTube ou
 YouTube Music e mostra o link correspondente nos outros serviços.
EOF

mkdir -p dist
dpkg-deb --root-owner-group --build "$stage" "dist/music-links_${version}_${arch}.deb"
echo "Pacote gerado: dist/music-links_${version}_${arch}.deb"
echo "Depends: $depends"
