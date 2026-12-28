#ifndef SEITEN
#define SEITEN
#include "weite.gdshaderinc"
// Where a place lies on the maps, see karte.rs. The coarse ones (wege, garten, ufer, erze, verzug) cover the whole land, however wide it is.
#define LANDORT(P) (((P)-landecke)/landweite)
// The fine ones (grund, strassen, lichtkarte, liegt) have four points a metre and pages of 32 metres, only where something is to be seen.
// The same page holds the same tile on all four of them. The table names it for each tile: column and row.
global uniform sampler2D seitentafel : repeat_disable,filter_nearest;
global uniform vec2 seitenmass;
// For all of one tile it is the same, so whoever has corners in one tile only asks once: points from a place to its page.
vec2 seite_der_kachel(vec2 k) {
    vec2 s=floor(texelFetch(seitentafel,ivec2(k),0).rg*255.+.5);
    return s*136.+4.-landecke*4.-k*128.;
}
vec2 seite_bei(vec2 p) { return seite_der_kachel(clamp(floor((p-landecke)/32.),vec2(0.),vec2(landweite/32.-1.))); }
#define FEINORT(P,S) (((P)*4.+(S))*seitenmass)
#endif
