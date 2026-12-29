#!/bin/sh
# Builds helios-ts for wasm32-unknown-unknown (release) and packages it with wasm-bindgen.
#
# Every path comes from an environment variable. Required:
#   RUSTUP_HOME   a rustup install whose `stable` toolchain has the wasm32-unknown-unknown std
#   CARGO_HOME    cargo's home (registry cache)
#   WASM_BINDGEN  the wasm-bindgen command line tool, at the version Cargo.lock pins for wasm-bindgen
#   WASM_OPT      binaryen's wasm-opt
# Optional:
#   CARGO_TARGET_DIR   default <repository>/target
#   OUT_DIR            default <repository>/dist
#   CARGO_JOBS         default 2
#   SOURCE_DATE_EPOCH  default the commit time of tag 0.12.0, as in the recorded build
#
# The recorded hash belongs to rustc 1.98.1, wasm-bindgen 0.2.100 and wasm-opt version_133, so the
# script refuses any other version of the three. The output is
#   $OUT_DIR/pkg/    index.js, index_bg.wasm, index.d.ts, index_bg.wasm.d.ts  (wasm-bindgen --target web)
#   $OUT_DIR/lib.ts  the EIP-1193 provider that imports ./pkg
#   $OUT_DIR/LICENSE
#   $OUT_DIR/SHA256SUMS
set -eu

: "${RUSTUP_HOME:?set RUSTUP_HOME}"
: "${CARGO_HOME:?set CARGO_HOME}"
: "${WASM_BINDGEN:?set WASM_BINDGEN}"
: "${WASM_OPT:?set WASM_OPT}"

HERE="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
REPO="$(dirname -- "$HERE")"
CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$REPO/target}"
OUT_DIR="${OUT_DIR:-$REPO/dist}"
CARGO_JOBS="${CARGO_JOBS:-2}"
SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-1791236881}"

export CARGO_TARGET_DIR SOURCE_DATE_EPOCH
export PATH="$RUSTUP_HOME/toolchains/stable-x86_64-unknown-linux-gnu/bin:$PATH"

need() { # need <what> <expected start of its --version line> <command...>
  what="$1"; want="$2"; shift 2
  got="$("$@" --version 2>/dev/null | head -n 1)"
  case "$got" in
    "$want"*) ;;
    *) echo "build.sh: $what is '$got', the recorded build used '$want'" >&2; exit 1 ;;
  esac
}
need rustc "rustc 1.98.1 " rustc
need wasm-bindgen "wasm-bindgen 0.2.100" "$WASM_BINDGEN"
need wasm-opt "wasm-opt version 133 " "$WASM_OPT"
# The published files must not carry the builder's directories: every local path is mapped to a
# fixed name, and symbol names are stripped. A RUSTFLAGS variable replaces the target's flags in
# .cargo/config.toml, so the getrandom backend that file sets is repeated here.
export RUSTFLAGS="--cfg getrandom_backend=\"wasm_js\" -C strip=symbols --remap-path-prefix=$CARGO_HOME=/cargo --remap-path-prefix=$RUSTUP_HOME=/rustup --remap-path-prefix=$REPO=/src"

( cd "$REPO" && cargo build --locked --target wasm32-unknown-unknown -p helios-ts --lib --release -j "$CARGO_JOBS" )

WASM="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/helios_ts.wasm"
[ -f "$WASM" ] || { echo "build.sh: $WASM was not produced" >&2; exit 1; }

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR/pkg"
"$WASM_BINDGEN" --target web --out-name index --out-dir "$OUT_DIR/pkg" "$WASM"
# The same optimisation level wasm-pack runs for a release build. rustc enables these WebAssembly
# features for the target, and wasm-opt only accepts a module that uses a feature it is told about.
"$WASM_OPT" -O --enable-bulk-memory --enable-bulk-memory-opt --enable-nontrapping-float-to-int \
  --enable-sign-ext --enable-reference-types --enable-multivalue --enable-mutable-globals \
  "$OUT_DIR/pkg/index_bg.wasm" -o "$OUT_DIR/pkg/index_bg.wasm"

cp "$REPO/helios-ts/lib.ts" "$OUT_DIR/lib.ts"
cp "$REPO/LICENSE" "$OUT_DIR/LICENSE"
( cd "$OUT_DIR" && sha256sum pkg/index_bg.wasm pkg/index.js pkg/index.d.ts pkg/index_bg.wasm.d.ts lib.ts LICENSE > SHA256SUMS )

echo "build.sh: $OUT_DIR written"
cat "$OUT_DIR/SHA256SUMS"
