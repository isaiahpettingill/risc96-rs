#!/usr/bin/env bash
set -euo pipefail

manifest_path="${1:?usage: publish_crate_if_version_incremented.sh <Cargo.toml>}"
before_sha="${BEFORE_SHA:-${GITHUB_EVENT_BEFORE:-}}"

manifest_value() {
    local key="$1"
    local file="$2"

    awk -v key="$key" '
        /^\[package\][[:space:]]*$/ { in_package = 1; next }
        /^\[/ && in_package { exit }
        in_package {
            pattern = "^[[:space:]]*" key "[[:space:]]*="
            if ($0 ~ pattern) {
                value = $0
                sub(/^[^=]*=[[:space:]]*/, "", value)
                sub(/[[:space:]]+#.*$/, "", value)
                gsub(/^[[:space:]]*"/, "", value)
                gsub(/"[[:space:]]*$/, "", value)
                print value
                exit
            }
        }
    ' "$file"
}

version_core() {
    local version="${1%%+*}"
    version="${version%%-*}"

    local major minor patch extra
    IFS=. read -r major minor patch extra <<< "$version"
    if [[ -n "${extra:-}" || ! "$major" =~ ^[0-9]+$ || ! "$minor" =~ ^[0-9]+$ || ! "$patch" =~ ^[0-9]+$ ]]; then
        echo "unsupported semantic version: $1" >&2
        return 1
    fi

    printf '%s %s %s\n' "$major" "$minor" "$patch"
}

version_gt() {
    local current_major current_minor current_patch
    local previous_major previous_minor previous_patch
    read -r current_major current_minor current_patch < <(version_core "$1")
    read -r previous_major previous_minor previous_patch < <(version_core "$2")

    if (( current_major != previous_major )); then
        (( current_major > previous_major ))
        return
    fi
    if (( current_minor != previous_minor )); then
        (( current_minor > previous_minor ))
        return
    fi
    (( current_patch > previous_patch ))
}

is_zero_sha() {
    [[ "$1" =~ ^0+$ ]]
}

if [[ ! -f "$manifest_path" ]]; then
    echo "$manifest_path is missing; skipping publish."
    exit 0
fi

if [[ -z "$before_sha" ]]; then
    if before_sha="$(git rev-parse HEAD^ 2>/dev/null)"; then
        :
    else
        echo "No previous commit is available; skipping publish."
        exit 0
    fi
fi

if is_zero_sha "$before_sha"; then
    echo "Push has no previous commit; skipping publish."
    exit 0
fi

if ! git cat-file -e "$before_sha^{commit}" 2>/dev/null; then
    git fetch --no-tags --depth=1 origin "$before_sha" || true
fi

if ! git cat-file -e "$before_sha^{commit}" 2>/dev/null; then
    echo "Previous commit $before_sha is unavailable; skipping publish."
    exit 0
fi

previous_manifest="$(mktemp)"
trap 'rm -f "$previous_manifest"' EXIT

if ! git show "${before_sha}:${manifest_path}" > "$previous_manifest" 2>/dev/null; then
    echo "$manifest_path did not exist at $before_sha; skipping publish."
    exit 0
fi

package_name="$(manifest_value name "$manifest_path")"
current_version="$(manifest_value version "$manifest_path")"
previous_version="$(manifest_value version "$previous_manifest")"

if [[ -z "$package_name" || -z "$current_version" || -z "$previous_version" ]]; then
    echo "Could not read package name or versions from $manifest_path; skipping publish."
    exit 0
fi

if ! version_gt "$current_version" "$previous_version"; then
    echo "$package_name version did not increment ($previous_version -> $current_version); skipping publish."
    exit 0
fi

publish_token="${CRATES_IO_TOKEN:-${CARGO_REGISTRY_TOKEN:-}}"
if [[ -z "$publish_token" ]]; then
    echo "CRATES_IO_TOKEN or CARGO_REGISTRY_TOKEN is required to publish $package_name $current_version." >&2
    exit 1
fi

echo "$package_name version incremented ($previous_version -> $current_version); publishing."
cargo publish --locked --manifest-path "$manifest_path" --token "$publish_token"
