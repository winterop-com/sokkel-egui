#!/usr/bin/env bash
# Cut release VERSION (X.Y.Z), its minor the sokkel-design contract's: the workspace's version set,
# the CHANGELOG's Unreleased section dated as it, the gates run, a signed commit and a signed tag
# vVERSION naming the sokkel-design commit it draws. It pushes nothing: it prints the push that
# publishes it (the release workflow then checks it and makes the GitHub Release).
#
# The contract is sokkel-design at SOKKEL_DESIGN_REF (origin/main by default, or its tag vX.Y.0),
# as make tokens-check reads it: the resolved tokens must be that commit's, and its index.json's
# minor must be VERSION's.
set -euo pipefail

version="${1:-}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "usage: make release VERSION=X.Y.Z" >&2; exit 2; }
tag="v$version"

[[ -z "$(git status --porcelain)" ]] || { echo "the tree is not clean" >&2; exit 1; }
[[ "$(git branch --show-current)" == "main" ]] || { echo "not on main" >&2; exit 1; }
git fetch -q origin main
[[ "$(git rev-parse HEAD)" == "$(git rev-parse origin/main)" ]] || { echo "main is not origin/main" >&2; exit 1; }
git rev-parse -q --verify "refs/tags/$tag" >/dev/null && { echo "$tag exists" >&2; exit 1; }
grep -q '^## Unreleased$' CHANGELOG.md || { echo "CHANGELOG.md has no Unreleased section" >&2; exit 1; }

# One release train: the minor is the contract's (CLAUDE.md, Releases). A tag made since the clone
# was last fetched is fetched first, so SOKKEL_DESIGN_REF may name it.
design=.parity/sokkel-design
if [[ -d "$design" ]]; then git -C "$design" fetch -q --tags origin; fi
make -s tokens-check
contract="$(python3 -c "import json;print(json.load(open('$design/index.json'))['version'])")"
pin="$(git -C "$design" rev-parse HEAD)"
[[ "${version%.*}" == "${contract%.*}" ]] || {
    echo "$version is not on the contract's train: sokkel-design is $contract at ${SOKKEL_DESIGN_REF:-origin/main} (${pin:0:7})" >&2
    exit 1
}

# The version, and Cargo.lock with it.
sed -i.bak -E "/^\[workspace.package\]/,/^\[/ s/^version = \".*\"/version = \"$version\"/" Cargo.toml
rm -f Cargo.toml.bak
cargo check -q --workspace

# The Unreleased section becomes this version's, a new empty one over it.
date="$(date +%Y-%m-%d)"
awk -v v="$version" -v d="$date" '
    /^## Unreleased$/ && !done { print "## Unreleased\n\n## " v " (" d ")"; done = 1; next }
    { print }
' CHANGELOG.md > CHANGELOG.md.new
mv CHANGELOG.md.new CHANGELOG.md

# The gates, the screens included: GitHub's release job runs none of them.
make all

git add Cargo.toml Cargo.lock CHANGELOG.md
git commit -S -q -m "chore: release $tag"
git tag -s "$tag" -m "sokkel-egui $version (${pin:0:7} of sokkel-design)"

echo "Release $tag is ready, committed and tagged (signed), on sokkel-design $contract (${pin:0:7}). To publish it:"
echo "    git push origin main $tag"
