#!/bin/bash
# Turns seven CC0 scans into painterly cells for scripts/art/scans.webp and
# scans-relief.webp, which scripts/atlas.mjs lays over the painted atlas. Sources and names in docs/ASSETS.md. Needs ImageMagick 7.
# Usage: scripts/surfaces.sh <folder with one folder per scan> <output folder>
# The oak's maps are expected as ph_rough_wood_x/x_Color.jpg and so on.

S=$1; O=$2; mkdir -p $O/cells
W=$O/work; mkdir -p $W
# geometry: name src-prefix transform
# transform: function that turns an input map into a 512x512 cell; $2=1 when map is a normal map
prep() { # in out kind(normal|plain) recipe
  local in=$1 out=$2 kind=$3 recipe=$4
  case $recipe in
    wood) # rotate grain horizontal; 1024 px of length (0.5 m) over a 1.5 m cell, 300 rows over 0.44 m
      if [ $kind = normal ]; then
        magick $in -rotate 90 -channel-fx 'red<=>green' -channel G -negate +channel -gravity center -crop 1024x300+0+60 +repage -resize 512x512! $out
      else
        magick $in -rotate 90 -gravity center -crop 1024x300+0+60 +repage -resize 512x512! $out
      fi ;;
    vtile) # 2:1 image tiled twice vertically with a mirror
      if [ $kind = normal ]; then
        magick $in \( $in -flip -channel G -negate +channel \) -append -resize 512x512! $out
      else
        magick $in \( $in -flip \) -append -resize 512x512! $out
      fi ;;
    quad) # 2x2 tiles, finer weave
      magick $in -resize 256x256! \( +clone \) +append \( +clone \) -append $out ;;
    *) magick $in -resize 512x512! $out ;;
  esac
}
cell() { # name dir prefix recipe painterly(k) target chroma
  local n=$1 d=$2 p=$3 r=$4 k=$5 tgt=$6 chroma=$7
  local f=$S/$d/$p
  prep ${f}_Color.jpg $W/$n-c.png plain $r; magick $W/$n-c.png -colorspace sRGB -type TrueColor PNG24:$W/$n-c.png
  # painterly: calm the finest speckle, keep shapes
  if [ "$k" = 0 ]; then cp $W/$n-c.png $W/$n-k.png; else magick $W/$n-c.png -kuwahara $k $W/$n-k.png; fi
  # keep only the deviation of hue around the mean, at a fixed brightness
  read mr mg mb < <(magick $W/$n-k.png -format "%[fx:mean.r] %[fx:mean.g] %[fx:mean.b]" info:)
  magick $W/$n-k.png -channel R -evaluate multiply $(python3 -c "print($tgt/$mr)") -channel G -evaluate multiply $(python3 -c "print($tgt/$mg)") -channel B -evaluate multiply $(python3 -c "print($tgt/$mb)") +channel -modulate 100,$chroma $O/cells/$n-albedo.png
  prep ${f}_NormalGL.jpg $W/$n-n.png normal $r
  prep ${f}_Roughness.jpg $W/$n-r.png plain $r
  if [ -f ${f}_AmbientOcclusion.jpg ]; then prep ${f}_AmbientOcclusion.jpg $W/$n-a.png plain $r
  else
    prep ${f}_Displacement.jpg $W/$n-d.png plain $r
    magick $W/$n-d.png \( +clone -blur 0x6 \) -compose minus_src -composite -negate -level 80%,100% $W/$n-a.png
  fi
  # cavity: AO, darker where the height dips below its surroundings
  prep ${f}_Displacement.jpg $W/$n-h.png plain $r
  magick $W/$n-h.png \( +clone -blur 0x3 \) -compose minus_dst -composite -level 0,25% -negate $W/$n-cv.png
  magick $W/$n-a.png $W/$n-cv.png -compose multiply -composite -colorspace gray $W/$n-ao.png
  magick $W/$n-n.png -channel B -separate +channel $W/$n-nb.png
  magick $W/$n-n.png -channel R -separate $W/$n-nr.png
  magick $W/$n-n.png -channel G -separate $W/$n-ng.png
  magick $W/$n-nr.png $W/$n-ng.png $W/$n-ao.png -colorspace gray $W/$n-r.png -colorspace gray -channel RGBA -combine $O/cells/$n-relief.png
}
cell wood ph_rough_wood_x x wood 1 0.74 55 || true
cell board Planks039 Planks039_1K-JPG vtile 1 0.76 45
cell plaster Plaster007 Plaster007_1K-JPG plain 2 0.84 40
cell stone Bricks102 Bricks102_1K-JPG vtile 1 0.78 50
cell rock Rock030 Rock030_1K-JPG plain 1 0.74 40
cell straw ThatchedRoof001A ThatchedRoof001A_1K-JPG plain 1 0.78 45
cell fabric Fabric019 Fabric019_1K-JPG quad 0 0.84 30
# Limewash: brighter, 45 % calmer than the scan
magick $O/cells/plaster-albedo.png \( +clone -fill 'rgb(222,216,204)' -colorize 100 \) -compose blend -define compose:args=45 -composite $O/cells/plaster-albedo.png
# sheets: [wood board plaster stone / rock straw fabric -]
cd $O/cells
magick wood-albedo.png board-albedo.png plaster-albedo.png stone-albedo.png +append $W/row1.png
magick rock-albedo.png straw-albedo.png fabric-albedo.png -size 512x512 xc:white +append $W/row2.png
magick $W/row1.png $W/row2.png -append -quality 82 $O/scans.webp
magick wood-relief.png board-relief.png plaster-relief.png stone-relief.png +append $W/rrow1.png
magick rock-relief.png straw-relief.png fabric-relief.png \( -size 512x512 xc:'rgb(128,128,255)' \) +append $W/rrow2.png
magick $W/rrow1.png $W/rrow2.png -append -alpha off -quality 90 $O/scans-relief.webp
