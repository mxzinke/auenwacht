#include "schnee.gdshaderinc"
vec3 mond(vec3 c) {
    // At night the eye loses the colours: everything leans to a soft blue.
    // Red goes first: an orange crown turns brown, never pink.
    c.r-=max(c.r-max(c.g,c.b),0.)*.55*(1.-tageslicht);
    float wert=dot(c,vec3(.27,.59,.14));
    return mix(vec3(wert)*vec3(.64,.95,1.36),c,.79+.21*tageslicht);
}
