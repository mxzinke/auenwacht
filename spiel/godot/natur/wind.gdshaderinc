// One wind for everything it moves, see landschaft/src/wind.rs. Included by whoever needs any of it, as often as he likes.
#ifndef WIND
#define WIND
// Where it blows and how hard: .6 a breeze, 2.2 a storm.
global uniform vec2 wind;
// How far it has carried the air since the start, its sum over time. Whatever drifts goes by this and never by wind*TIME:
// that would sweep the whole valley along as soon as the wind turns or freshens.
global uniform vec2 windweg;
// Metres for each unit of it: how fast gusts run over the land, the shadows of the clouds, rain, and flakes.
const float BOENZUG=3.;
const float WOLKENZUG=1.2;
const float REGENZUG=2.4;
const float FLOCKENZUG=1.4;
// The clouds themselves, in heights of their layer.
const float HIMMELSZUG=.025;
// The gusts, patches of some thirty metres: 0 in the lull, 1 where it takes hold. wind.rs reckons the same for what is heard.
float stoss(vec2 p){
    vec2 q=(p-windweg*BOENZUG)*.11;
    float a=sin(q.x+1.4*sin(q.y*.63+1.))*sin(q.y*1.17+1.2*sin(q.x*.57));
    return clamp(.5+.62*a+.22*sin(q.x*2.3-q.y*1.1+a)*sin(q.y*2.9+q.x*.7),0.,1.);
}
// The wind at this place, at this moment.
vec2 brise(vec2 p){
    return wind*(.6+.8*stoss(p));
}
// How something rooted at p goes with it: it leans away, further in a gust, and swings around that. The waves run before the wind.
// takt: how fast it swings, welle: how close the waves follow each other.
vec2 wiegt(vec2 p,float takt,float welle){
    float a=TIME*takt-dot(p,wind)/max(length(wind),.05)*welle+.7*sin(p.x*.9-p.y*1.3);
    vec2 w=brise(p);
    return w*(.62+.55*sin(a)+.14*sin(a*3.1))+vec2(-w.y,w.x)*.16*sin(a*1.7+1.);
}
#endif
