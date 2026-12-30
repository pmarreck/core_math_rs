#!/usr/bin/env bash
# Rebuild the proof in a private Bazel workspace, including the core theorem.
# From the project root, run bash tests/rattle/verdict.sh ../rattle.
set -euo pipefail
umask 077
rev=e36d480ec3905cafe985665574a33b5cd3d78e05
repo=$(realpath "${1:-../rattle}")
mkdir -p .evidence
work=$(mktemp -d "$PWD/.evidence/quadrant.XXXXXXXX")
echo "Rattle evidence in $work"
git -C "$repo" archive "$rev" rattle antt x86-model | tar -x -C "$work"
cp -r --no-preserve=mode tests/rattle/quadrant "$work/rattle/"
ref="git+file://$repo?rev=$rev"
for tool in rattle antt bazel; do
    nix build --no-update-lock-file --no-link --print-out-paths --max-jobs 1 --cores 2 \
        "$ref#$tool" > "$work/$tool.path"
    bin=$(cat "$work/$tool.path")
    PATH="$bin/bin:$PATH"
done
mkdir "$work/rattle/build"
ln -s "$(cat "$work/rattle.path")/bin/rattle" "$work/rattle/build/rattle"
cd "$work/rattle"
export ANTT_CACHE_DIR="$work/cache"
build() {
    bazel --batch --nosystem_rc --nohome_rc --output_user_root="$work/root" \
        --host_jvm_args=-XX:ActiveProcessorCount=2 build --jobs=2 --lockfile_mode=error \
        --define=checked=off --color=no --curses=no --subcommands //quadrant:quadrant
}
build > "$work/verdict.log" 2>&1 || { tail -40 "$work/verdict.log" >&2; exit 1; }
grep -F 'rattle verdict ' "$work/verdict.log" | grep -F -- '--crate-name quadrant ' > "$work/action"
grep -qw -- '--no-fallback' "$work/action"
if grep -Eq -- '--(axiom|unproved|mir)( |$)' "$work/action"; then
    echo 'Unexpected verdict option' >&2
    exit 1
fi
[[ ! -s bazel-bin/quadrant/quadrant.verdict.axioms ]]
bazel-bin/quadrant/quadrant
echo 'Linked quadrant verdict passed.'

# Only change the private copy. A failed build counts only for its own goal.
cp quadrant/src/main.rt "$work/good.rt"
reject() {
    sed "s/2048 - t/$1 - t/" "$work/good.rt" > quadrant/src/main.rt
    if build > "$work/$1.log" 2>&1; then
        echo "Incorrect fold $1 was accepted" >&2
        exit 1
    fi
    grep -Fq "$2" "$work/$1.log"
    echo "Rejected $1 at $2"
}
reject 2047 indices-returns-clause-unnamed-7-goal
reject 2080 indices-overflow_sub-ic-goal
cp "$work/good.rt" quadrant/src/main.rt
