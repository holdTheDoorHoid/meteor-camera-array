#!/usr/bin/env bash
# Export each OpenSCAD file to STL with OpenSCAD, and check the result.
#
#   scripts/check-openscad.sh runs/nose-8mm/*.scad
#
# For every FILE.scad this writes FILE.stl and FILE.openscad.log next to it,
# and fails if:
#   - OpenSCAD exits with an error, or
#   - its log contains a WARNING or ERROR line, or
#   - its log does not report "Simple: yes" (CGAL's test for a valid solid), or
#   - `skyplan stl-info` does not find exactly one closed solid in the STL.
#
# OpenSCAD is not needed by `cargo test`; this script is the separate check.
# It uses the OpenSCAD flatpak (org.openscad.OpenSCAD) unless OPENSCAD is set
# to another command. Exports take from about one to several minutes each.
set -u

here="$(cd "$(dirname "$0")/.." && pwd)"
root="$(cd "$here/../.." && pwd)"
skyplan="$here/target/release/skyplan"
if [ ! -x "$skyplan" ]; then
    echo "Build skyplan first: (cd $here && cargo build --release)" >&2
    exit 2
fi
openscad=${OPENSCAD:-"flatpak run --filesystem=$root org.openscad.OpenSCAD"}

if [ "$#" -eq 0 ]; then
    echo "usage: $0 FILE.scad [FILE.scad ...]" >&2
    exit 2
fi

status=0
for scad in "$@"; do
    scad="$(cd "$(dirname "$scad")" && pwd)/$(basename "$scad")"
    stl="${scad%.scad}.stl"
    log="${scad%.scad}.openscad.log"
    echo "== $scad"
    start=$(date +%s)
    if ! $openscad -o "$stl" "$scad" >"$log" 2>&1; then
        echo "   FAIL: OpenSCAD exited with an error; see $log"
        status=1
        continue
    fi
    echo "   OpenSCAD took $(( $(date +%s) - start )) s"
    if grep -E "WARNING|ERROR" "$log" >/dev/null; then
        echo "   FAIL: OpenSCAD reported:"
        grep -E "WARNING|ERROR" "$log" | sed 's/^/     /'
        status=1
    fi
    if grep -q "Simple: *yes" "$log"; then
        echo "   OpenSCAD: Simple: yes"
    else
        echo "   FAIL: OpenSCAD did not report 'Simple: yes'"
        status=1
    fi
    grep -E "Volumes:|Facets:" "$log" | sed 's/^/   OpenSCAD: /'
    if ! "$skyplan" stl-info "$stl" | sed 's/^/   /'; then
        status=1
    fi
done
exit $status
