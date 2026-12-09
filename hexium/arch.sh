#!/bin/sh
# Builds, tests and publishes the Arch package hexium-bin (a pacman package
# from hexium/arch/PKGBUILD) from a published Hexium release. The Hexium Arch
# workflow stages and tests it on Arch without secrets, then signs it into
# Hexium's pacman repositories and pushes its PKGBUILD to the AUR.
#
#   hexium/arch.sh stage <version> <tag> <x64 executable> <arm64 executable> <dir>
#   hexium/arch.sh test <dir>   # makepkg both architectures and check them (non-root)
#   hexium/arch.sh repo <dir> <out> <key>  # sign them into pacman repos out/<arch>
#   hexium/arch.sh push <dir>   # needs AUR_SSH_PRIVATE_KEY
#
# The pacman repos (one per architecture, named hexium) are what the
# Hexium Arch workflow publishes on the arch-x86_64 and arch-aarch64 releases.
set -eu

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
package=hexium-bin
icon_sizes='16 24 32 48 64 128 256 512'
usage() {
  echo "Usage: $0 stage <version> <tag> <x64 executable> <arm64 executable> <dir> | test <dir> | repo <dir> <out> <key> | push <dir>" >&2
  exit 1
}
sha256_of() { sha256sum < "$1" | awk '{ print $1 }'; }
files() {
  echo PKGBUILD .SRCINFO anomaly.hex.desktop hex.service LICENSE "$package.install"
  for size in $icon_sizes; do echo "anomaly.hex-$size.png"; done
}
[ $# -ge 2 ] || usage
mode=$1
shift

case "$mode" in
  stage)
    [ $# -eq 5 ] || usage
    version=$1 tag=$2 x64=$3 arm64=$4 dir=$5
    printf '%s\n' "$version" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+-hexium\.[0-9]+$'
    printf '%s\n' "$tag" | grep -Eq "^v$version-[0-9a-f]{7}\$"
    for executable in "$x64" "$arm64"; do
      test "$(head -c 4 "$executable" | od -An -tx1 | tr -d ' ')" = 7f454c46
    done
    # pkgver may not contain hyphens: 3.7.0-hexium.36 is 3.7.0_hexium.36,
    # which pacman orders by Hex's version, then the release number.
    pkgver=$(printf '%s' "$version" | tr - _)
    mkdir -p "$dir"
    sed 's#@HEX_BIN@#/usr/bin/hex#g' "$root/packaging/anomaly.hex.desktop" > "$dir/anomaly.hex.desktop"
    cp "$root/packaging/hex.service" "$root/hexium/arch/$package.install" "$root/LICENSE" "$dir/"
    icon_sums=
    for size in $icon_sizes; do
      cp "$root/packaging/linux/icons/hicolor/${size}x${size}/apps/anomaly.hex.png" "$dir/anomaly.hex-$size.png"
      icon_sums="$icon_sums '$(sha256_of "$dir/anomaly.hex-$size.png")'"
    done
    # makepkg uses a source already present under its file name, so `test`
    # downloads nothing.
    cp "$x64" "$dir/hexium-$version-linux-x64"
    cp "$arm64" "$dir/hexium-$version-linux-arm64"
    sed -e "s/@PKGVER@/$pkgver/" \
      -e "s/@VERSION@/$version/g" \
      -e "s/@TAG@/$tag/" \
      -e "s/@SHA256_X64@/$(sha256_of "$x64")/" \
      -e "s/@SHA256_ARM64@/$(sha256_of "$arm64")/" \
      -e "s/@DESKTOP_SHA256@/$(sha256_of "$dir/anomaly.hex.desktop")/" \
      -e "s/@SERVICE_SHA256@/$(sha256_of "$dir/hex.service")/" \
      -e "s/@LICENSE_SHA256@/$(sha256_of "$dir/LICENSE")/" \
      -e "s/@ICON_SHA256S@/${icon_sums# }/" \
      "$root/hexium/arch/PKGBUILD" > "$dir/PKGBUILD"
    if grep -q '@[A-Z0-9_]*@' "$dir/PKGBUILD"; then
      echo "PKGBUILD has an unfilled placeholder." >&2
      exit 1
    fi
    (cd "$dir" && makepkg --printsrcinfo > .SRCINFO)
    echo "$dir"
    ;;
  test)
    dir=$(realpath "$1")
    # The package only repackages a prebuilt executable, so both
    # architectures build here; aarch64 through a makepkg.conf naming it.
    sed -e 's/^CARCH=.*/CARCH="aarch64"/' -e 's/^CHOST=.*/CHOST="aarch64-unknown-linux-gnu"/' \
      /etc/makepkg.conf > "$dir/makepkg-aarch64.conf"
    for carch in x86_64 aarch64; do
      if [ "$carch" = x86_64 ]; then conf=/etc/makepkg.conf; else conf=$dir/makepkg-aarch64.conf; fi
      (cd "$dir" && MAKEPKG_CONF=$conf makepkg --force --nodeps --noconfirm)
      built=$(cd "$dir" && MAKEPKG_CONF=$conf makepkg --packagelist)
      test -f "$built"
      bsdtar -xOf "$built" .PKGINFO | grep -qx "arch = $carch"
      for path in usr/bin/hex usr/lib/systemd/user/hex.service usr/share/applications/anomaly.hex.desktop; do
        bsdtar -tf "$built" | grep -qx "$path"
      done
      for size in $icon_sizes; do
        bsdtar -tf "$built" | grep -qx "usr/share/icons/hicolor/${size}x${size}/apps/anomaly.hex.png"
      done
      echo "$built"
    done
    ;;
  repo)
    [ $# -eq 3 ] || usage
    dir=$1 out=$2 key=$3
    for carch in x86_64 aarch64; do
      mkdir -p "$out/$carch"
      for built in "$dir"/$package-*-"$carch".pkg.tar.zst; do
        cp "$built" "$out/$carch/"
        gpg --batch --yes --detach-sign --no-armor --local-user "$key" "$out/$carch/$(basename "$built")"
      done
      (cd "$out/$carch" && repo-add --sign --key "$key" hexium.db.tar.gz $package-*.pkg.tar.zst)
      # GitHub release assets can't be links: pacman reads hexium.db and
      # hexium.files, so they are copies.
      for name in db files; do
        rm -f "$out/$carch/hexium.$name" "$out/$carch/hexium.$name.sig"
        cp "$out/$carch/hexium.$name.tar.gz" "$out/$carch/hexium.$name"
        cp "$out/$carch/hexium.$name.tar.gz.sig" "$out/$carch/hexium.$name.sig"
      done
      ls "$out/$carch"
    done
    ;;
  push)
    dir=$(realpath "$1")
    : "${AUR_SSH_PRIVATE_KEY:?Set AUR_SSH_PRIVATE_KEY to the AUR SSH private key}"
    for file in $(files); do
      [ -f "$dir/$file" ] || { echo "The staged package lacks $file." >&2; exit 1; }
    done
    temporary=$(mktemp -d)
    trap 'rm -rf "$temporary"' EXIT
    (umask 077 && printf '%s\n' "$AUR_SSH_PRIVATE_KEY" > "$temporary/key")
    # aur.archlinux.org's published ED25519 host key.
    echo 'aur.archlinux.org ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIEuBKrPzbawxA/k2g6NcyV5jmqwJ2s+zpgZGZ7tpLIcN' > "$temporary/known_hosts"
    export GIT_SSH_COMMAND="ssh -i $temporary/key -o IdentitiesOnly=yes -o UserKnownHostsFile=$temporary/known_hosts -o StrictHostKeyChecking=yes"
    # Cloning a package nobody owns yet gives an empty repository; the
    # first push creates it on the AUR.
    git clone -q "ssh://aur@aur.archlinux.org/$package.git" "$temporary/aur"
    for file in $(files); do cp "$dir/$file" "$temporary/aur/$file"; done
    cd "$temporary/aur"
    git add $(files)
    if git diff --cached --quiet; then
      echo "The AUR already has this $package." >&2
      exit 0
    fi
    version=$(sed -n 's/^pkgver=//p' PKGBUILD)
    git -c user.name='Hexium release' -c user.email='hexium@users.noreply.github.com' \
      commit -qm "Update to $version"
    git push -q origin HEAD:master
    echo "https://aur.archlinux.org/packages/$package"
    ;;
  *) usage ;;
esac
