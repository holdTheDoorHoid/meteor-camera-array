#!/usr/bin/env bash
# Pictures of a nose file made by `skyplan nose`:
#
#   scripts/render-pictures.sh runs/nose-8mm/nose.scad [CAMERA]
#
# Writes next to the file:
#   NAME-front.png      the nose seen from in front (looking at the windows)
#   NAME-back.png       seen from behind (inside the enclosure)
#   NAME-assembly.png   from above and to one side, with lenses, boards and
#                       windows shown in colour
#   NAME-section-C1.png cut through one camera's centre line (default C1),
#                       showing lens, datum face, board, window and ring
#
# Uses OpenSCAD's preview renderer (colours are kept for the parts). If
# NAME.stl exists (made by check-openscad.sh) it is used for the nose itself,
# which is much faster than recomputing the solid for every picture. Same
# OpenSCAD as check-openscad.sh; set OPENSCAD to use another command.
set -u
here="$(cd "$(dirname "$0")/.." && pwd)"
root="$(cd "$here/../.." && pwd)"
openscad=${OPENSCAD:-"flatpak run --filesystem=$root org.openscad.OpenSCAD"}

if [ "$#" -lt 1 ]; then
    echo "usage: $0 FILE.scad [CAMERA]" >&2
    exit 2
fi
scad="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
cam="${2:-C1}"
base="${scad%.scad}"
size="--imgsize=1200,1000"
common="--autocenter --viewall --colorscheme=Tomorrow"
status=0
stl_opt=()
if [ -f "$base.stl" ]; then
    stl_opt=(-D "nose_stl=\"$base.stl\"")
fi

shot() {
    out="$1"; shift
    if ! $openscad -o "$out" $size "${stl_opt[@]}" "$@" "$scad" >"$out.log" 2>&1; then
        echo "FAIL: $out (see $out.log)"; status=1
    else
        echo "wrote $out"; rm -f "$out.log"
    fi
}

# Front and back are seen slightly from the side and above, so that faces
# square to the view still show their depth.
shot "$base-front.png" $common --camera=-200,900,200,0,0,0
shot "$base-back.png" $common --camera=250,-900,200,0,0,0
shot "$base-assembly.png" $common --camera=500,700,450,0,0,0 -D 'part="assembly"'
view=$(grep -E "^// section-view $cam: " "$scad" | sed 's/.*: //')
if [ -z "$view" ]; then
    echo "no camera called $cam in $scad" >&2
    exit 2
fi
# No --viewall here: the cut is made with a large box, which would make the
# view zoom out to the box. The camera in the file is 520 mm from the cut.
shot "$base-section-$cam.png" --colorscheme=Tomorrow $view -D 'part="assembly"' -D "section=\"$cam\""
exit $status
