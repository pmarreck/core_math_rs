# The static checks of check.sh, sourced by it from the copy of the crate: formatting, lints,
# the single fused multiply-add, the package, the libm features.
cargo fmt --check
cargo clippy --offline --frozen --all-targets -- -D warnings
# The binary16 functions are behind the `f16` feature: lint them too.
cargo clippy --offline --frozen --all-targets --features f16 -- -D warnings
# fused_multiply_adds DIR: the files under DIR/src other than src/fma.rs that
# call mul_add, one per line (nothing when the crate keeps every fused
# multiply-add in src/fma.rs).
fused_multiply_adds() { grep -rlE '\bmul_add\b' "$1/src" | grep -vx "$1/src/fma.rs" || true; }
stray=$(fused_multiply_adds "$work/crate")
[[ -z $stray ]] || die "mul_add outside src/fma.rs: $stray"
# Its control: a mul_add added elsewhere must be found.
mkdir -p "$work/control-fma-scan/src"
printf 'fn f(a: f64) -> f64 { a.mul_add(a, a) }\n' >"$work/control-fma-scan/src/stray.rs"
stray=$(fused_multiply_adds "$work/control-fma-scan")
[[ -n $stray ]] || die 'control fma-scan: a stray mul_add went unnoticed'
printf 'control fma-scan fails as it should: %s\n' "${stray#"$work/control-fma-scan/"}"
# The crate's package carries LICENSE and NOTICE (the CORE-MATH notices,
# checked by notices.sh), which a program linking the crate must ship. Cargo
# packages top-level files unless the manifest's include or exclude drops them.
# unpackaged DIR: those of LICENSE and NOTICE that the package of the crate in
# DIR leaves out, one per line.
unpackaged() {
    local listed
    listed=$(cd "$1" && cargo package --list --offline --frozen --allow-dirty) || die "cargo package --list failed in $1"
    for file in LICENSE NOTICE; do grep -qxF "$file" <<<"$listed" || printf '%s\n' "$file"; done
}
missing=$(unpackaged "$work/crate")
[[ -z $missing ]] || die "the package leaves out $missing"
# Its control: a manifest that excludes NOTICE.
cp -r "$work/crate" "$work/control-package"
sed -i 's/^publish = false$/&\nexclude = ["NOTICE"]/' "$work/control-package/Cargo.toml"
cmp -s "$work/control-package/Cargo.toml" "$work/crate/Cargo.toml" && die 'control package-notice changed nothing'
missing=$(unpackaged "$work/control-package")
[[ $missing == NOTICE ]] || die "control package-notice: a manifest that excludes NOTICE left out '$missing'"
printf 'control package-notice fails as it should: the package leaves out %s\n' "$missing"
# libm keeps its `arch` feature: with it, libm::fma detects the FMA
# instruction at run time on x86-64, so a build without FMA (src/fma.rs) still
# computes fused multiply-adds in hardware where the processor has them.
# libm_features DIR: the features of libm that the crate in DIR enables, one
# per line.
libm_features() {
    (cd "$1" && cargo tree --offline --frozen -e features -i libm --prefix none) |
        sed -nE 's/^libm feature "([^"]+)".*/\1/p' | sort -u
}
features=$(libm_features "$work/crate")
grep -qx arch <<<"$features" || die "libm is built without its arch feature (features: ${features:-none})"
# Its control: libm without its default features.
cp -r "$work/crate" "$work/control-libm"
sed -i 's/^libm = "\(=[0-9.]*\)"$/libm = { version = "\1", default-features = false }/' "$work/control-libm/Cargo.toml"
cmp -s "$work/control-libm/Cargo.toml" "$work/crate/Cargo.toml" && die 'control libm-without-arch changed nothing'
features=$(libm_features "$work/control-libm")
grep -qx arch <<<"$features" && die 'control libm-without-arch: libm without its default features still has arch'
printf 'control libm-without-arch fails as it should: libm is built with %s\n' "${features:-no feature}"
