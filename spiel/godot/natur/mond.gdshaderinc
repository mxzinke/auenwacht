global uniform float tageslicht;
vec3 mond(vec3 c) {
    // At night the eye loses the colours: everything leans to a soft blue.
    float wert=dot(c,vec3(.27,.59,.14));
    return mix(vec3(wert)*vec3(.64,.95,1.36),c,.72+.28*tageslicht);
}
