global uniform float tageslicht;
vec3 mond(vec3 c) {
    // At night even warm foliage catches the blue rim light.
    float wert=dot(c,vec3(.27,.59,.14));
    return mix(vec3(wert)*vec3(.77,.85,1.52),c,.08+.92*tageslicht);
}
