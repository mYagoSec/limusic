#!/usr/bin/env bash
# Install the fork beside the upstream Limusic package. Package name, library folder, executable
# link, desktop IDs, icon and URI scheme are fork-specific; no files owned by upstream are replaced.
set -euo pipefail
[ $# = 2 ] || { echo "usage: $0 <bin folder> <out folder>" >&2; exit 2; }
BIN="$(cd "$1" && pwd)"
mkdir -p "$2"
OUT="$(cd "$2" && pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
ICONS="$HERE/../../../assets/icons"
VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$HERE/../../Cargo.toml" | head -n 1)"
PV="${VERSION/-/\~}"
SUMMARY="Desktop YouTube Music client"
ABOUT="A desktop YouTube Music client fork with its own profile and system integration."

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
root="$work/root"
LIBDIR="/usr/lib/limusic-myagosec"
DESKTOP="limusic-myagosec.desktop"
HIDDEN_DESKTOP="limusic-myagosec-hidden.desktop"
ICON="limusic-myagosec.png"

install -Dm755 "$BIN/limusic-native" "$root$LIBDIR/limusic-native"
install -Dm755 "$BIN/limusic-login" "$root$LIBDIR/limusic-login"
mkdir -p "$root/usr/bin"
ln -s ../lib/limusic-myagosec/limusic-native "$root/usr/bin/limusic-myagosec"

# The package's command name is unique; the AppImage keeps its own internal binary name.
sed 's/^Exec=limusic-native /Exec=limusic-myagosec /' "$HERE/limusic-native.desktop" \
  > "$work/$DESKTOP"
install -Dm644 "$work/$DESKTOP" "$root/usr/share/applications/$DESKTOP"
sed -e 's/^StartupWMClass=.*/NoDisplay=true/' -e '/^MimeType=/d' "$work/$DESKTOP" \
  > "$root/usr/share/applications/$HIDDEN_DESKTOP"

for icon in 32:32x32 64:64x64 128:128x128 256:128x128@2x 512:icon; do
  install -Dm644 "$ICONS/${icon#*:}.png" \
    "$root/usr/share/icons/hicolor/${icon%%:*}x${icon%%:*}/apps/$ICON"
done

# Vulkan is opened at run time; it remains a recommendation, not a hard package dependency.
mkdir -p "$work/debian" "$root/DEBIAN"
printf 'Source: limusic-myagosec\n\nPackage: limusic-myagosec\nArchitecture: amd64\n' > "$work/debian/control"
depends="$(cd "$work" && dpkg-shlibdeps -O \
  -e"root$LIBDIR/limusic-native" -e"root$LIBDIR/limusic-login" \
  | sed -n 's/^shlibs:Depends=//p')"
[ -n "$depends" ] || { echo "dpkg-shlibdeps found no dependencies" >&2; exit 1; }
cat > "$root/DEBIAN/control" <<EOF
Package: limusic-myagosec
Version: $PV
Architecture: amd64
Maintainer: mYagoSec (GitHub: https://github.com/mYagoSec/limusic)
Installed-Size: $(du -sk --exclude=DEBIAN "$root" | cut -f1)
Depends: $depends
Recommends: libvulkan1
Section: sound
Priority: optional
Homepage: https://github.com/mYagoSec/limusic
Description: $SUMMARY
 $ABOUT
EOF
dpkg-deb --root-owner-group -Zxz --build "$root" "$OUT/limusic-native-x86_64.deb" >/dev/null
rm -r "$root/DEBIAN"

cat > "$work/limusic-myagosec.spec" <<EOF
Name: limusic-myagosec
Version: $PV
Release: 1
Summary: $SUMMARY
License: GPL-3.0-or-later
URL: https://github.com/mYagoSec/limusic
Recommends: libvulkan.so.1()(64bit)
%global debug_package %{nil}
%global _build_id_links none
%global __os_install_post %{nil}
%global _binary_payload w19.zstdio

%description
$ABOUT

%install
cp -a "$root/." "%{buildroot}/"

%files
/usr/bin/limusic-myagosec
$LIBDIR
/usr/share/applications/$DESKTOP
/usr/share/applications/$HIDDEN_DESKTOP
/usr/share/icons/hicolor/*/apps/$ICON
EOF
rpmbuild --quiet -bb --target x86_64 --define "_topdir $work/rpm" "$work/limusic-myagosec.spec"
mv "$work"/rpm/RPMS/x86_64/limusic-myagosec-*.rpm "$OUT/limusic-native-x86_64.rpm"

grep -x NoDisplay=true "$root/usr/share/applications/$HIDDEN_DESKTOP" >/dev/null \
  || { echo "$HIDDEN_DESKTOP is not hidden" >&2; exit 1; }
[ "$(grep -lx 'MimeType=x-scheme-handler/limusic-myagosec;' "$root"/usr/share/applications/*.desktop)" = \
  "$root/usr/share/applications/$DESKTOP" ] \
  || { echo "$DESKTOP alone should register limusic-myagosec://" >&2; exit 1; }
dpkg-deb -f "$OUT/limusic-native-x86_64.deb" Package | grep -x limusic-myagosec >/dev/null \
  || { echo "the deb package is not uniquely named" >&2; exit 1; }
dpkg-deb -c "$OUT/limusic-native-x86_64.deb" | grep -F "$LIBDIR/limusic-native" >/dev/null \
  || { echo "the deb has no fork-native executable" >&2; exit 1; }
dpkg-deb -f "$OUT/limusic-native-x86_64.deb" Depends | grep libmpv2 >/dev/null \
  || { echo "the .deb does not depend on libmpv2" >&2; exit 1; }
rpm -qp --qf '%{NAME}\n' "$OUT/limusic-native-x86_64.rpm" | grep -x limusic-myagosec >/dev/null \
  || { echo "the rpm package is not uniquely named" >&2; exit 1; }
rpm -qlp "$OUT/limusic-native-x86_64.rpm" | grep -x "$LIBDIR/limusic-native" >/dev/null \
  || { echo "the .rpm holds no fork-native executable" >&2; exit 1; }
rpm -qRp "$OUT/limusic-native-x86_64.rpm" | grep -x "libmpv.so.2()(64bit)" >/dev/null \
  || { echo "the .rpm does not require libmpv.so.2" >&2; exit 1; }
ls -l "$OUT"/limusic-native-x86_64.{deb,rpm}
