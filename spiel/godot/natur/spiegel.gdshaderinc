// The sky as water shows it, painted once for lake, brook and puddle: pale at the rim, deep overhead, gold only where a low sun
// goes down, grey in the rain. r leads away from the surface; `p_wolke` says how much of a cloud hangs there.
float zur_sonne(vec3 r,vec3 sonne) {
    return smoothstep(.30,1.02,dot(normalize(r.xz+vec2(1e-4)),normalize(sonne.xz+vec2(1e-4))));
}
float abendhimmel(vec3 sonne) { return 1.-smoothstep(.07,.50,sonne.y); }
vec3 himmelsbild(vec3 r,vec3 sonne,float tag,float grau,float p_wolke) {
    // Snow falls out of the same grey as rain.
    grau=max(grau,flocken);
    float abend=abendhimmel(sonne), zur=zur_sonne(r,sonne);
    // Warm is only what the wave turns to the low sky over the sun. Whoever looks down from above sees the cool one overhead.
    vec3 rand=mix(vec3(.193,.325,.410),mix(vec3(.137,.240,.304),vec3(.735,.470,.190),zur),abend*.9);
    vec3 oben=mix(vec3(.092,.235,.397),vec3(.053,.165,.195),abend);
    vec3 c=mix(rand,oben,smoothstep(.05,mix(.8,.55,abend),r.y));
    c=mix(c,mix(vec3(.368,.459,.512),mix(vec3(.168,.23,.295),vec3(.588,.42,.228),zur*smoothstep(.75,.25,r.y)),abend),p_wolke*.28);
    c=mix(c,vec3(.205,.240,.268)*(1.15-.45*max(r.y,0.)),grau*.8);
    return mix(vec3(.044,.064,.100),c,tag);
}
