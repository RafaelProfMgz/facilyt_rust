#!/usr/bin/env bash
set -euo pipefail

root="$(cd -- "$(dirname -- "$0")/.." && pwd)"
mode="${1:-}"
source_path="${2:-}"
output="${3:-}"
if [[ -z "$source_path" || -z "$output" || ( "$mode" != facilyt && "$mode" != narrar ) ]]; then
    echo "Uso: $0 facilyt CAMINHO_DO_BINÁRIO SAÍDA.AppImage" >&2
    echo "     $0 narrar PASTA_DA_DISTRIBUIÇÃO SAÍDA.AppImage" >&2
    exit 2
fi
tool="${APPIMAGETOOL:-appimagetool}"
arch="${ARCH:-$(uname -m)}"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
appdir="$tmp/$mode.AppDir"
mkdir -p "$appdir/usr/bin"

if [[ "$mode" == facilyt ]]; then
    name="Facilyt Rust"
    command_name=facilyt-rust
    install -m 755 -- "$source_path" "$appdir/usr/bin/$command_name"
    ln -s "usr/bin/$command_name" "$appdir/AppRun"
    install -Dm644 "$root/LICENSE" "$appdir/usr/share/licenses/$command_name/LICENSE"
    install -m644 "$root/LICENSE.installer" "$appdir/usr/share/licenses/$command_name/LICENSE.installer"
    cp -- "$root/assets/facilyt-rust.svg" "$appdir/$command_name.svg"
else
    name=Narrar
    command_name=narrar
    install -m755 "$root/examples/narrar/AppRun" "$appdir/AppRun"
    bundle="$appdir/usr/lib/narrar"
    mkdir -p "$bundle"/{config,vozes}
    install -m755 "$source_path/narrar" "$source_path/narrar-ui" "$bundle/"
    install -m644 "$source_path/VERSION" "$source_path/LICENSE" "$bundle/"
    install -m644 "$source_path/config/pronuncia.json" "$bundle/config/"
    install -m644 "$source_path"/vozes/*.onnx "$source_path"/vozes/*.onnx.json "$bundle/vozes/"
    (cd "$bundle" && sha256sum narrar narrar-ui VERSION config/pronuncia.json vozes/* > .bundle-id)
    cp -- "$source_path/narrar.svg" "$appdir/$command_name.svg"
fi

cat > "$appdir/$command_name.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=$name
Exec=$command_name
Icon=$command_name
Terminal=false
Categories=Utility;
DESKTOP
ln -s "$command_name.svg" "$appdir/.DirIcon"
if command -v desktop-file-validate >/dev/null; then
    desktop-file-validate "$appdir/$command_name.desktop"
fi
mkdir -p -- "$(dirname -- "$output")"
args=(--no-appstream)
if [[ -n "${APPIMAGETOOL_RUNTIME_FILE:-}" ]]; then
    args+=(--runtime-file "$APPIMAGETOOL_RUNTIME_FILE")
fi
ARCH="$arch" APPIMAGE_EXTRACT_AND_RUN=1 "$tool" "${args[@]}" "$appdir" "$output"
