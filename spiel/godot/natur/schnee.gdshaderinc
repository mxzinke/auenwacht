#include "res://natur/stand.gdshaderinc"
// Snow is darker by day than one thinks: the sun does the rest. Everything that lies white takes it from here.
vec3 schneeton() { return vec3(.60,.66,.76)*mix(vec3(1.),vec3(.66,.705,.79),tageslicht); }
// What a roof must offer for a full cover to stay on it (haus.gdshader, schneesaum.gdshader). Higher, and more of it has slid off.
const float HALT=.335;
