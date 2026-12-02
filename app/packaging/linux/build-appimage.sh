#!/bin/bash
# The AppImage of the nsh app: the packaged app (nsh package --target linux) with an AppRun, the
# desktop file, the icon, and THIRD-PARTY-NOTICES.md in usr/share/doc/stellarator. It uses the
# computer's GTK 4 (4.14 or later: Ubuntu 24.04, Debian 13, Fedora 40 and newer), as the .deb does;
# GTK is not bundled.
#
# The file starts with the AppImage runtime, pinned below: THIRD-PARTY-NOTICES.md lists it and the
# libraries it links statically (tools/notices/notices.py, APPIMAGE_RUNTIME, fails when the pin
# here differs from what it describes). After the build, check-runtime.py checks that the AppImage
# starts with that runtime. With a third argument the script also writes the source of the runtime
# and of libfuse (LGPL-2.1, linked into it), which each release carries beside the AppImage.
#
#   app/packaging/linux/build-appimage.sh <app dir (.nsh/out/Stellarator)> <out .AppImage> [<out source .tar.gz>]
set -euo pipefail
app=$1 out=$2 source_out=${3:-}
# type2-runtime's release, its commit and the sha256 of its runtime-x86_64.
runtime_tag=20251108
runtime_commit=dd6cebedcbddde9c82f89b011e8e1d40b6e43868
runtime_sha256=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
# The libfuse that runtime links: type2-runtime's scripts/common/install-dependencies.sh builds it
# from this tarball (and checks this sha256).
fuse_url=https://github.com/libfuse/libfuse/releases/download/fuse-3.15.0/fuse-3.15.0.tar.xz
fuse_sha256=70589cfd5e1cff7ccd6ac91c86c01be340b227285c5e200baa284e401eea2ca0
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../../.." && pwd)
id=com.thekozugroup.stellarator
work=$(mktemp -d)
dir="$work/Stellarator.AppDir"
mkdir -p "$dir/usr/lib/stellarator" "$dir/usr/share/metainfo" "$dir/usr/share/doc/stellarator"
cp -a "$app/." "$dir/usr/lib/stellarator/"
rm -f "$dir/usr/lib/stellarator/$id.desktop" "$dir/usr/lib/stellarator/$id.png"
cat > "$dir/AppRun" <<'RUN'
#!/bin/sh
here=$(dirname "$(readlink -f "$0")")
exec "$here/usr/lib/stellarator/Stellarator" "$@"
RUN
chmod +x "$dir/AppRun"
sed 's/^Exec=.*/Exec=stellarator %U/' "$here/$id.desktop" > "$dir/$id.desktop"
convert "$repo/app/icons/icon.png" -resize 256x256 "$dir/$id.png"
cp "$dir/$id.png" "$dir/.DirIcon"
cp "$repo/store/linux/$id.metainfo.xml" "$dir/usr/share/metainfo/$id.appdata.xml"
cp "$repo/LICENSE" "$repo/THIRD-PARTY-NOTICES.md" "$dir/usr/share/doc/stellarator/"
runtime="$work/runtime-x86_64"
curl -fsSL --retry 5 --retry-delay 10 --retry-all-errors -o "$runtime" \
  "https://github.com/AppImage/type2-runtime/releases/download/$runtime_tag/runtime-x86_64"
echo "$runtime_sha256  $runtime" | sha256sum -c -
tool="$work/appimagetool"
curl -fsSL --retry 5 --retry-delay 10 --retry-all-errors -o "$tool" \
  https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
chmod +x "$tool"
# No FUSE on the build machine: the tool runs from its extracted self. --runtime-file: the pinned
# runtime, not the one appimagetool would download (type2-runtime's "continuous", which changes).
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$tool" --no-appstream --runtime-file "$runtime" "$dir" "$out"
python3 "$here/check-runtime.py" "$out" "$runtime"
if [ -n "$source_out" ]; then
  src="$work/source"
  mkdir -p "$src"
  git -c advice.detachedHead=false clone --quiet --depth 1 --branch "$runtime_tag" https://github.com/AppImage/type2-runtime "$work/type2-runtime"
  test "$(git -C "$work/type2-runtime" rev-parse HEAD)" = "$runtime_commit"
  git -C "$work/type2-runtime" archive --format=tar --prefix="type2-runtime-$runtime_tag/" HEAD | tar -x -C "$src"
  curl -fsSL --retry 5 --retry-delay 10 --retry-all-errors -o "$src/fuse-3.15.0.tar.xz" "$fuse_url"
  echo "$fuse_sha256  $src/fuse-3.15.0.tar.xz" | sha256sum -c -
  cat > "$src/README.txt" <<README
The source of the AppImage runtime at the start of Stellarator's AppImage, and of libfuse, which
that runtime links statically under the GNU Lesser General Public License 2.1.

- type2-runtime-$runtime_tag/: github.com/AppImage/type2-runtime at tag $runtime_tag (commit
  $runtime_commit). Its release asset runtime-x86_64 (sha256 $runtime_sha256) is the runtime the
  AppImage starts with. src/runtime/ is its source (MIT, LICENSE); scripts/ build it on Alpine 3.21
  (scripts/docker/build-with-docker.sh), and scripts/common/install-dependencies.sh builds libfuse
  from fuse-3.15.0.tar.xz with patches/libfuse/mount.c.diff before it links the runtime.
- fuse-3.15.0.tar.xz: libfuse 3.15.0 as published (sha256 $fuse_sha256).

To run the app with a changed libfuse: change it in that build, build the runtime again, and give it
to appimagetool (--runtime-file) with the AppImage's contents (./Stellarator_*.AppImage
--appimage-extract writes them to squashfs-root/). THIRD-PARTY-NOTICES.md (in the AppImage at
usr/share/doc/stellarator/) lists the runtime's other libraries and their licenses.
README
  tar -C "$src" --sort=name --owner=0 --group=0 --numeric-owner -czf "$source_out" .
  ls -la "$source_out"
fi
rm -rf "$work"
ls -la "$out"
