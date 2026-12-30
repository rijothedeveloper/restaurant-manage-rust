#!/bin/sh
# Candidate identity for one LogicShades task.
#
#   candidate-tree.sh <review-report> [<new-export-dir>]
#       Build the Git tree of HEAD plus exactly the candidate files of the
#       review report, without touching the repository's index, branches or
#       object database. With a directory, also write that tree there and
#       prove the directory holds exactly that tree.
#   candidate-tree.sh --commit <commit> <new-export-dir>
#       Export a commit's tree and prove the directory holds exactly it.
#   candidate-tree.sh --check <tree-ish> <dir>
#       Prove an existing directory holds exactly a tree that the repository has.
#
# The candidate files are the paths that the report names with a line
# "Candidate path: <path>". Each must be in the report's reviewed-state block and
# must still have the fingerprint recorded there. No other path enters the tree,
# so a file the review does not name is left out, never taken in.
# Nothing is printed from a file's content.
# Exit status: 0 identity established, 1 it is not, 2 wrong use.
set -eu
LC_ALL=C; export LC_ALL
GIT_OPTIONAL_LOCKS=0; export GIT_OPTIONAL_LOCKS

die() { printf 'candidate-tree: %s\n' "$1" >&2; exit "${2:-1}"; }
usage() { die 'use: candidate-tree.sh <review-report> [<new-dir>] | --commit <commit> <new-dir> | --check <tree-ish> <dir>' 2; }

root=$(git rev-parse --show-toplevel) || die 'not inside a Git checkout' 2
cd "$root"
gitdir=$(git rev-parse --absolute-git-dir)
objects=$(git rev-parse --path-format=absolute --git-path objects)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/ls-candidate.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
case "$tmp/" in "$root"/*) die 'the temporary directory is inside the checkout' 2 ;; esac
mkdir "$tmp/objects"

# Every Git command that writes goes through here. It writes only under $tmp: a
# private index, and a private object store that reads the repository's objects
# as an alternate. Settings that could write beside the real index are off.
tgit() {
    index=$1; shift
    GIT_INDEX_FILE="$tmp/$index" GIT_OBJECT_DIRECTORY="$tmp/objects" \
        GIT_ALTERNATE_OBJECT_DIRECTORIES="$objects" \
        git -c core.splitIndex=false -c core.fsmonitor=false -c core.untrackedCache=false "$@"
}

outside() { case "$1/" in "$root"/*) die 'the export directory must be outside the checkout' 2 ;; esac; }
new_dir() {
    case "$1" in /*) ;; *) die 'the export directory must be an absolute path' 2 ;; esac
    outside "$1"
    if [ -e "$1" ] || [ -L "$1" ]; then
        [ -d "$1" ] && [ ! -L "$1" ] && [ -z "$(ls -A "$1")" ] || die 'the export directory must be new or empty' 2
    else
        mkdir -p "$1"
    fi
    dir=$(cd "$1" && pwd -P)
    outside "$dir"
}

# Write the tree held in private index $1 into directory $2.
write_export() {
    if tgit "$1" ls-files -s | grep -q '^160000 '; then
        die 'the tree holds a submodule entry, which cannot be exported'
    fi
    tgit "$1" checkout-index -a --prefix="$2/"
}

# Prove directory $2 holds exactly tree $1: every path, content, executable
# mode and symbolic link, nothing missing and nothing extra.
check_export() {
    [ -d "$2" ] && [ ! -L "$2" ] || die 'the export is not a directory'
    odd=$(find "$2" ! -type f ! -type d ! -type l | head -n 1)
    [ -z "$odd" ] || die 'the export holds a file that is not a regular file, a directory or a symbolic link'
    (cd "$2" && GIT_DIR=$gitdir && GIT_WORK_TREE=$2 && export GIT_DIR GIT_WORK_TREE && tgit check add -A -f .) ||
        die 'the export could not be read back'
    got=$(tgit check write-tree)
    if [ "$got" != "$1" ]; then
        printf 'Expected tree: %s\nExport tree:   %s\nDifferences (expected, then export):\n' "$1" "$got"
        tgit check diff-tree -r --no-renames --no-ext-diff "$1" "$got" | cut -f2- | sed 's/^/  /' | head -n 40
        die 'the export does not hold the expected tree'
    fi
    printf 'Export check tree: %s\n' "$got"
}

case "${1:-}" in
--check)
    [ $# -eq 3 ] || usage
    want=$(git rev-parse --verify --quiet "$2^{tree}") || die 'no such tree'
    dir=$(cd "$3" 2>/dev/null && pwd -P) || die 'no such directory' 2
    outside "$dir"
    printf 'Expected tree: %s\n' "$want"
    check_export "$want" "$dir"
    exit 0 ;;
--commit)
    [ $# -eq 3 ] || usage
    commit=$(git rev-parse --verify --quiet "$2^{commit}") || die 'no such commit'
    want=$(git rev-parse "$commit^{tree}")
    new_dir "$3"
    tgit index read-tree "$want"
    write_export index "$dir"
    printf 'Commit: %s\nTree: %s\nExport: %s\n' "$commit" "$want" "$dir"
    check_export "$want" "$dir"
    exit 0 ;;
-*|'') usage ;;
esac

[ $# -eq 1 ] || [ $# -eq 2 ] || usage
report=${1#./}
[ -f "$report" ] && [ ! -L "$report" ] || die 'the review report is not a regular file'
case "$report" in /*) ;; *) report=$root/$report ;; esac
report_rel=${report#"$root"/}

head=$(git rev-parse HEAD)
branch=$(git branch --show-current)
[ "$(sed -n 1p "$report")" = '<!-- logicshades-implementation-review-v1 -->' ] || die 'the file is not an implementation review report'
[ "$(grep -c '^HEAD: ' "$report")" = 1 ] && grep -qx "HEAD: $head" "$report" || die 'the review is for another commit'
[ "$(grep -c '^Branch: ' "$report")" = 1 ] && grep -qx "Branch: $branch" "$report" || die 'the review is for another branch'
if ! git diff --cached --quiet; then die 'the index holds staged changes; a candidate is built from unstaged work only'; fi

# The reviewed state is the report's one fenced block.
[ "$(grep -c '^```' "$report")" = 2 ] && [ "$(grep -cx '```' "$report")" = 2 ] ||
    die 'the review must hold exactly one fenced block, the reviewed state'
awk '/^```$/ { f = !f; next } f' "$report" > "$tmp/block"
[ -s "$tmp/block" ] || die 'the review has no reviewed-state lines'
sed 's/^[^ ]*  //' "$tmp/block" | sort > "$tmp/reviewed"
[ -z "$(uniq -d "$tmp/reviewed")" ] || die 'the reviewed state names a path twice'
sed -n 's/^Candidate path: //p' "$report" | sort > "$tmp/candidate"
[ -s "$tmp/candidate" ] || die 'the review names no candidate path'
[ -z "$(uniq -d "$tmp/candidate")" ] || die 'the review names a candidate path twice'
[ -z "$(comm -23 "$tmp/candidate" "$tmp/reviewed")" ] || die 'a candidate path is not in the reviewed state'

tgit index read-tree "$head"
files=0; others=0
while IFS= read -r line; do
    value=${line%%  *}; path=${line#*  }
    [ "$value  $path" = "$line" ] && [ -n "$path" ] || die 'a reviewed-state line is malformed'
    if ! grep -qxF -e "$path" "$tmp/candidate"; then
        others=$((others + 1)); continue
    fi
    files=$((files + 1))
    case "$value" in
    missing)
        [ ! -e "$path" ] && [ ! -L "$path" ] || die "changed since the review: $path"
        tgit index update-index --force-remove -- "$path" ;;
    symlink:*)
        [ -L "$path" ] && [ "symlink:$(readlink "$path")" = "$value" ] || die "changed since the review: $path"
        tgit index --literal-pathspecs add -- "$path" ;;
    withheld)
        die "a withheld path cannot be part of a candidate: $path" ;;
    *)
        [ -f "$path" ] && [ ! -L "$path" ] || die "changed since the review: $path"
        [ "$(shasum -a 256 < "$path" | cut -c1-64)" = "$value" ] || die "changed since the review: $path"
        tgit index --literal-pathspecs add -- "$path" ;;
    esac
done < "$tmp/block"

tree=$(tgit index write-tree)
base_tree=$(git rev-parse "$head^{tree}")
[ "$tree" != "$base_tree" ] || die 'the candidate is the same as the base: nothing to verify'
printf 'Review SHA-256: %s\n' "$(shasum -a 256 < "$report" | cut -c1-64)"
printf 'Branch: %s\nBase: %s\nBase tree: %s\nCandidate tree: %s\n' "$branch" "$head" "$base_tree" "$tree"
printf 'Candidate entries: %s\n' "$(tgit index ls-files -s | wc -l | tr -d ' ')"
printf 'Candidate files: %s\nReviewed paths outside the candidate: %s\n' "$files" "$others"
comm -13 "$tmp/candidate" "$tmp/reviewed" | sed 's/^/  /'
printf 'Changes from base (old mode, new mode, old object, new object, status, path):\n'
tgit index diff-tree -r --no-renames --no-ext-diff "$base_tree" "$tree"

# Paths that differ from HEAD now and that the review does not name at all. They
# are not in the candidate. They are listed so that a stray file is seen.
git -c core.quotePath=false ls-files --modified --others --exclude-standard | sort -u > "$tmp/now"
grep -vxF -e "$report_rel" "$tmp/now" | comm -13 "$tmp/reviewed" - > "$tmp/unreviewed" || true
printf 'Changed paths the review does not name: %s\n' "$(wc -l < "$tmp/unreviewed" | tr -d ' ')"
sed 's/^/  /' "$tmp/unreviewed"

if [ $# -eq 2 ]; then
    new_dir "$2"
    write_export index "$dir"
    printf 'Export: %s\n' "$dir"
    check_export "$tree" "$dir"
fi
