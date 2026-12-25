#!/bin/sh
# Builds the stress test for the TrimUI Smart Pro on any machine with Rust, and puts the folder for
# the SD card into the folder that is given. Pack the art first: see tools/assets/README.md.
# The pak has no list of third-party licences, so it is for the boss's own device, not for a release.
set -eu

[ $# = 1 ] || { echo "usage: pack.sh <new folder>" >&2; exit 2; }
mkdir -p "$1"
card="$(cd "$1" && pwd)"
cd "$(dirname "$0")"
root="$(cd ../.. && pwd)"
[ -d "$root/assets/build" ] || { echo "the art is not packed" >&2; exit 1; }

target=aarch64-unknown-linux-musl
rustup target add "$target"
# Rust's own linker. The target brings its C library, so nothing else is needed.
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld \
	cargo build --locked --release --target "$target" --target-dir "$root/target/stress"

pak="$card/Tools/tg5040/Tumblekin Stress Test.pak"
rm -rf "$pak"
mkdir -p "$pak/assets/build"
built="$root/target/stress/$target/release"
cp launch.sh "$built/stress" "$built/screen" "$pak/"
cp "$root/packaging/trimui/common.sh" "$root/packaging/trimui/"*.txt "$pak/"
chmod +x "$pak/launch.sh" "$pak/stress" "$pak/screen"
cp "$root/LICENSE" "$pak/LICENSE.txt"
# Without the sound.
(cd "$root/assets/build" && find . -name '*.png' -o -name '*.json') | while read -r art; do
	mkdir -p "$pak/assets/build/$(dirname "$art")"
	cp "$root/assets/build/$art" "$pak/assets/build/$art"
done
commit="$(git -C "$root" rev-parse --short HEAD)"
[ -z "$(git -C "$root" status --porcelain)" ] || commit="$commit with changes"
echo "Tumblekin stress test, built locally on $(date -u +%Y-%m-%d) from $commit" >"$pak/build.txt"
# The start script checks these before it measures.
(cd "$pak" && find . -type f ! -name files.sha256 | sort | tr '\n' '\0' | xargs -0 sha256sum >"$root/target/stress/files.sha256")
mv "$root/target/stress/files.sha256" "$pak/"
(cd "$card" && find Tools -type f | sort | tr '\n' '\0' | xargs -0 sha256sum >checksums.txt)
