#!/bin/sh
# Starts the app for `pnpm dev`. Cargo runs this script with the path of the built executable, followed by the app's
# arguments (see build.runner in src-tauri/tauri.dev.conf.json).
#
# macOS names an app's data folders after the identifier of the bundle the app runs from. A bare executable has no
# bundle identifier, so WebKit would name the folders after the executable. This script puts the executable in a small
# app bundle with the development identifier and runs it from there.
set -eu

executable=$1
shift

config="$(cd "$(dirname "$0")/../src-tauri" && pwd)"
identifier=$(plutil -extract identifier raw -o - "$config/tauri.dev.conf.json")
name=$(plutil -extract productName raw -o - "$config/tauri.conf.json")
version=$(plutil -extract version raw -o - "$config/tauri.conf.json")
executable_name=$(basename "$executable")

contents="$(dirname "$executable")/$name Dev.app/Contents"
mkdir -p "$contents/MacOS"

info="$contents/Info.plist"
rm -f "$info"
plutil -create xml1 "$info"
plutil -insert CFBundleIdentifier -string "$identifier" "$info"
plutil -insert CFBundleExecutable -string "$executable_name" "$info"
plutil -insert CFBundleName -string "$name" "$info"
plutil -insert CFBundleDisplayName -string "$name" "$info"
plutil -insert CFBundlePackageType -string APPL "$info"
plutil -insert CFBundleInfoDictionaryVersion -string 6.0 "$info"
plutil -insert CFBundleShortVersionString -string "$version" "$info"
plutil -insert CFBundleVersion -string "$version" "$info"
plutil -insert NSHighResolutionCapable -bool YES "$info"

# Link again on every run: when cargo rebuilds, it replaces the executable with a new file.
bundled="$contents/MacOS/$executable_name"
rm -f "$bundled"
ln "$executable" "$bundled"

exec "$bundled" "$@"
