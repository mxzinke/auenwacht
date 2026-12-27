// Where the sun or the moon stands, how much of it is day, and what the weather does.
#ifndef STAND
#define STAND
global uniform vec3 sonnenlicht;
#ifdef TAG
const float tageslicht=1.;
#else
global uniform float tageslicht;
#endif
#ifdef TROCKEN
const float schnee=0.;
const float nass=0.;
const float regen=0.;
const float flocken=0.;
#else
global uniform float schnee;
global uniform float nass;
global uniform float regen;
global uniform float flocken;
#endif
// Sun and moon stand behind a grey lid: nothing glitters, and no single cloud throws a shadow.
#define TRUEB max(regen,flocken)
#endif
