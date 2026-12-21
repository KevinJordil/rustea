#!/usr/bin/env bash
# Release notes for a v* tag (build.yml, release job): usage release_notes.sh <tag> <git-cliff binary>.
# Every release has the same shape:
#   nightly:            one line, "## All changes" open, full changelog link
#   release:            "## Highlights" from the chore(release) commit, "All changes" folded, full changelog link
#   release, no bullets: "## All changes" open, full changelog link
set -euo pipefail

tag="$1"
cliff="$2"

# Only the bullet lines of the release commit: trailers (Co-Authored-By, Claude-Session, ...) never reach users.
highlights="$(git log -1 --format=%b "$tag" | grep -E '^- ' | grep -v -e 'Workspace version' || true)"

# The previous release, never a nightly: a nightly lists everything since the last release.
# A fork release (v0.10.1+kj.3) counts as a release too.
previous="$(git -c versionsort.suffix=- tag --merged "$tag^" --sort=-v:refname |
  grep -E '^v[0-9]+\.[0-9]+\.[0-9]+((-rc|\+kj)\.[0-9]+)?$' | head -n 1 || true)"

# git-cliff reads the range as revisions and cannot parse a `+` in a tag name: give it commits.
commit() { git rev-parse "$1^{commit}"; }
changes="$("$cliff" --config cliff.toml --tag "$tag" --strip all "${previous:+$(commit "$previous")..}$(commit "$tag")")"

if [[ "$tag" == *-nightly.* ]]; then
  printf 'Nightly build of main at %s. Not a release.\n\n' "$(git rev-parse --short "$tag^{commit}")"
fi

if [[ -n "$highlights" && "$tag" != *-nightly.* ]]; then
  printf '## Highlights\n\n%s\n\n<details>\n<summary>All changes</summary>\n\n%s\n\n</details>\n' "$highlights" "$changes"
else
  printf '## All changes\n\n%s\n' "$changes"
fi

if [[ -n "$previous" ]]; then
  printf '\n**Full changelog**: https://github.com/%s/compare/%s...%s\n' \
    "${GITHUB_REPOSITORY:-KevinJordil/rustea}" "$previous" "$tag"
fi
