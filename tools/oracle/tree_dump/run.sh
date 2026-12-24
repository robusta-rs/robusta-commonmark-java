#!/usr/bin/env bash
# Rewrites the trees in tests/fixtures/ with the ones commonmark-java builds.
#
# Usage: tools/oracle/tree_dump/run.sh <commonmark-java checkout at the pinned commit>
# Needs JDK 17 or later.
set -euo pipefail

java_ref=$1
repo=$(cd "$(dirname "$0")/../../.." && pwd)
commit=$(sed -n 's/^commit = "\(.*\)"$/\1/p' "$repo/Cargo.toml")
if [[ $(git -C "$java_ref" rev-parse HEAD) != "$commit" ]]; then
  echo "$java_ref is not at the pinned commit $commit" >&2
  exit 1
fi

classes="$repo/target/oracle/tree_dump"
rm -rf "$classes"
mkdir -p "$classes"
find "$java_ref"/commonmark{,-ext-gfm-alerts,-ext-gfm-strikethrough,-ext-gfm-tables}/src/main/java -name '*.java' ! -name module-info.java -exec \
  javac -d "$classes" -encoding UTF-8 \
  "$java_ref"/commonmark-test-util/src/main/java/org/commonmark/testutil/example/Example{,Reader}.java \
  "$repo/tools/oracle/tree_dump/TreeDump.java" {} +

dump() {
  java -cp "$classes:$java_ref/commonmark/src/main/resources" TreeDump \
    "$repo/tests/fixtures/$1.txt" "${@:2}" >"$repo/tests/fixtures/$1${2:+.$2}.tree.txt"
}
for name in spec cmark-regression commonmark.js-regression; do
  dump "$name"
done
dump gfm-spec table
dump gfm-spec strikethrough
dump alerts-spec alert
