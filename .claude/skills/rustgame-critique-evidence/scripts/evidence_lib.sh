# Helpers of evidence.sh, sourced by it and by evidence_test.sh (which
# checks them without cargo). Plain functions, no side effects.

# The full name of the test whose last path segment is $1, read from a
# cargo test list on stdin (`cargo test -- --list --format terse`, lines
# `<path>: test`); nothing when there is none. Asking cargo, not grepping
# the sources, means a file the crate does not build (an untracked
# kit.rs with no `mod kit;`) never counts.
find_test() {
    awk -v want="$1" '
        / test$/ && sub(/: test$/, "") {
            n = split($0, part, "::")
            if (part[n] == want) { print; exit }
        }'
}

# The contact sheet group of the picture file $2 of game $1: its layout
# (`landscape` or `portrait`), after its input (`keys`, `touch` or
# `mouse`) when its name has one, or nothing when it is no screen (a
# sheet, a strip, a contact sheet, an @3x copy, or no layout word). The
# words may come in any order after the game's name, so
# `<game>-<layout>-*`, `<game>-<input>-<layout>-*` and
# `<game>-<layout>-<input>-*` all find their sheet.
contact_group() {
    local game=$1 name=${2##*/}
    case $name in *@3x.png) return 0 ;; esac
    name=${name%.png}
    case $name in "$game"-*) ;; *) return 0 ;; esac
    local rest=${name#"$game"-}
    case $rest in sheet-* | strip-* | contact-*) return 0 ;; esac
    local layout="" input="" word words
    IFS=- read -ra words <<< "$rest"
    for word in "${words[@]}"; do
        case $word in
            landscape | portrait) [ -n "$layout" ] || layout=$word ;;
            keys | touch | mouse) [ -n "$input" ] || input=$word ;;
        esac
    done
    [ -n "$layout" ] || return 0
    echo "${input:+$input-}$layout"
}
