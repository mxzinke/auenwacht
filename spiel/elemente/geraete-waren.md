# Geräte und Waren

## Was es ist
Alles, was jemand in der Hand hält, trägt, stapelt oder fährt: 20 Waren als Korb, Sack, Fass, Ballen, Bündel oder Kiste, dazu die Werkzeuge aller Berufe und die Requisiten der Geschichten. Alles ist in Metern gebaut, damit eine Hand den Griff wirklich umschließt und ein Mensch die Last tragen kann.
Umfasst: `Geraet::*`, `Ware::*`, geraete.glb, waren.glb, geraetschaft.rs, ding.gdshader.

Wo die Haufen liegen, wie Regale voll werden und wann Planen darüber gehen, steht in [lager.md](lager.md).

## Wo im Code
| Datei | Was |
|---|---|
| `bewegung/waren.py` | `ware`: 15 Waren, je höchstens 1000 Dreiecke und 0,36 bis 0,57 m groß. `sack`, `fass` |
| `bewegung/geraete.py` | `handgeraet`, `ausruestung` (Tabelle `ZUSATZ`), `auslage` (Tabelle `AUSLAGE`). Bausteine: `stiel`, `flechtkorb`, `eimerform`, `laib`, `fisch`, `aehren`. `gurt` spannt ein Seil um alles, was schon da ist, `schnur` legt eines auf eine feste Bahn |
| `bewegung/requisiten.py` | `requisit` (Tabelle `REQUISITEN`): Hüte, Töpfe, Schneemann, Schnecken und was sonst die Vorfälle brauchen |
| `bewegung/werk.py` | `Werk`: Haut, Profil, Rohr, Brett, Kissen. Rechnet auch die Schatten in den Fugen |
| `bewegung/oberflaeche.py` | 21 gemalte Oberflächen für `stoffe/ding.png` und `ding_n.png`, eine Funktion je Stoff |
| `zimmerei/src/kirche/geruest.rs` | `glaskiste` |
| `bild/src/haeuser/waren.rs` | `warenbild` (Ware zu Form), `geraet` (Form nach Name), `in_reihe` (Haufen), `auf_dem_wagen` (Ladung), `lagenhoehe` |
| `bild/src/karren.rs` | `laden`: füllt Handkarren und Ochsenkarren. `auslegen`: der Wagen der Händler |
| `bild/src/leute/geraete.rs` | Was in der Hand liegt, `IM_ARM`, `auf_der_schulter`, Wechsel zum Gürtel und zurück |
| `bild/src/geraetschaft.rs` | Was am Arbeitsplatz wartet, bis es jemand nimmt |
| `godot/shader/ding.gdshader` | Stoffe, Rinde je Baumart, Nässe, Schnee, Glut |
| `regeln/src/welt/waren.rs` | `legeplatz`: wohin fällt, was jemand ablegt. Nie ins Wasser, nie aufs Eis. `lege_dazu`: Gleiches kommt auf einen Haufen, anderes stellt sich daneben |

Gemeinsam genutzt: `ding.png` hängt auch an den Requisiten der Tiere und an allem, was `geraet` holt. `in_reihe` benutzen auch die Backstube, die Salzerei und der Holzfäller.

## Weitere Art hinzufügen
- **Neue Ware:** eine Form in `ware` (Name in die Liste von `waren`), eine Zeile in `warenbild`, wenn sie sich anders stapelt eine in `lagenhoehe`. Im Karren richtet sie sich nach ihrem Maß selbst ein. Regal und Plane: siehe lager.md.
- **Neues Werkzeug:** eine Zeile in `ZUSATZ` (Name und Lage in der Hand) und ein Zweig in `ausruestung`. Ursprung am Griff.
- **Neue Requisite:** ebenso in `REQUISITEN`.
- **Neuer Stoff:** eine Funktion in `oberflaeche.py`, ihr Name ans Ende von `LAGEN` (der Leuchtstoff liegt immer eine dahinter, `LICHT` im Shader mitziehen). Dann `oberflaeche.py` von Hand laufen lassen.

Danach `werkzeug/figuren`, `werkzeug/dran bau godot/einlesen.sh`, `werkzeug/bau` und die Form von vorn und hinten ansehen: `live "stand hand; uhr 1 11 1; trocken; ohne; tempo 0; leg NAME -70 -4 25 .1 .9; sicht -70 -4 25 2 .4 .12"`, für hinten `sicht … 205`.

## Ansichten
```
waren1    | hand        | uhr 1 11 1; trocken; warte 5; tempo 0; leg stein,korn,mehl,korb_brot,kohl -70 -4 25 .06 .9; sicht -70 -4 25 2.3 .4 .12
waren2    | hand        | uhr 1 11 1; trocken; warte 5; tempo 0; leg salzfisch,fass,wolle,eisen,werkzeug -70 -4 25 .06 .9; sicht -70 -4 25 2.3 .4 .12
waren3    | hand        | uhr 1 11 1; trocken; warte 5; tempo 0; leg waffen,salz,tuch,wein,kohle -70 -4 25 .06 .9; sicht -70 -4 205 2.3 .4 .12
langes    | hand        | uhr 1 11 1; trocken; warte 5; tempo 0; leg saegestamm,brennholz,brett -70 -4 25 .15 .9; sicht -70 -4 25 4.8 .4 .12
werkzeug  | hand        | uhr 1 11 1; trocken; warte 5; tempo 0; leg axt,hammer,spaten,hacke,spitzhacke,kelle,kluepfel,stemmeisen -70 -4 25 .1 .9; sicht -70 -4 25 3 .2 .7
stroh     | hand        | uhr 1 11 1; trocken; warte 5; tempo 0; leg strohbund,garben_lose,strohlage,maische -70 -4 25 .06 .9; sicht -70 -4 25 5 .4 .12
kram      | hand        | uhr 1 11 1; trocken; warte 5; tempo 0; leg flickzeug,schmiertopf,ruebenbund,beutel,kissen,hemd -70 -4 25 .1 .9; sicht -70 -4 25 2.6 .35 .12
boden     | waren-boden | uhr 1 11 1; trocken; warte 5; tempo 0; sicht -64 -4 0 13 .7
nacht     | waren-boden | uhr 1 22.5 1; trocken; warte 5; tempo 0; sicht -64 -4 0 13 .7
regen     | waren-boden | uhr 1 14 1; regen; warte 5; tempo 0; sicht -64 -4 0 13 .7
schnee    | waren-boden | uhr 3 12 1; schnee 1; warte 5; tempo 0; sicht -64 -4 0 13 .7
hand      | waren-hand  | uhr 1 11 1; trocken; warte 5; tempo 0; sicht -72 -4 0 9 .4
karren1   | waren-karre | uhr 1 11 1; trocken; warte 30; tempo 0; sicht -78 -4 40 7 .5
karren2   | waren-karre | uhr 1 11 1; trocken; warte 30; tempo 0; sicht -70 -4 40 7 .5
ochsen    | waren-ochse | uhr 1 11 1; trocken; warte 30; tempo 0; sicht -61 -7 90 9 .5
```

Die Stände entstehen aus `hand`, im Ordner der Stände:
```
python3 -c "
import json
W='Stamm Brennholz Bretter Stein Korn Mehl Brot Kohl Fisch Salzfisch Bier Wolle Eisen Werkzeug Waffen Salz Tuch Wein Kohle Glas'.split()
last=dict(Stamm=1,Stein=1,Bier=1,Wein=1,Brot=4,Kohl=4,Fisch=4,Werkzeug=4)
lies=lambda: json.load(open('hand.json'))
def leute(name,fuhre,weit,x0,z0,n,W=W):
    w=lies(); m=[m for m in w['leute'] if m['wer']!='Kind' and m['rolle']=='Dorf' and not m['krank'] and m['tot'] is None]
    for i,a in enumerate(W):
        o=[x0+(i%10-4.5)*weit,z0+i//10*3.2]
        m[i].update(ort=o,blick=0.,drin=None,traegt=[a,n or last.get(a,2)*4],fuhre=fuhre,seit=1.,sitzt=False,eimer=False,hand=None,gegner=None,posten=None,haltung='Stehen',tempo=0.,plan=[{'Tu':['Stehen',1000.,'Nichts']}],pfad=[])
    json.dump(w,open(name+'.json','w'))
leute('waren-hand','Hand',1.3,-72,-4,1)
leute('waren-karre','Karre',2.2,-72,-4,0)
leute('waren-ochse','Ochse',3.2,-52,-4,8,W[:8])
w=lies()
for i,a in enumerate(W):
    for k in (0,1): w['dinge'].append(dict(id=90000+2*i+k,ort=[-73+i%10*1.9-.6*(i==0),-8+i//10*5+2*k],dreh=0.,ware=a,menge=[6,1][k]))
json.dump(w,open('waren-boden.json','w'))"
```

## Bewegung
- Von selbst bewegt sich keine Ware. Beim Tragen, Heben und Absetzen führt sie der Knochen der Hand (`_ladung` für beide Arme, `stamm` für die Schulter), in 0,28 s von Griff zu Griff.
- Werkzeug, das im Gürtel bleibt, wandert dorthin statt zu verschwinden. An Säge, Amboss, Steg und Ofen liegt es an seinem Platz (`Ruhe`).
- Der Karren kippt beim Abladen, die Ladung rutscht vorn hinaus (`rutscht`).
- Baumelndes hat seine eigene Rechnung: Eimer am Joch, Seile, Laterne.

## Zusammenspiel
| | Antwort | Ansicht |
|---|---|---|
| Wetter | Im Freien wird alles dunkler und glänzt, unter Dach nicht. Eisen und Stahl spiegeln den Himmel | regen |
| Wind | nichts, die Lasten sind schwer. Planen: lager.md | |
| Jahreszeit | Schnee legt sich auf, was nach oben zeigt, nicht unter Dach und nicht auf das, was jemand trägt oder fährt | schnee |
| Uhrzeit | Nur Glut und Laterne leuchten, stärker bei Nacht. Alles andere nimmt Mond und Lampen an | nacht |
| Nachbarn | Haufen folgen dem Hang, Langes liegt schräg mit. Im Karren steht alles zwischen den Wänden, zu Langes liegt auf den Stirnbrettern. Vom Ufer rollt Abgelegtes ins Trockene, und kein Haufen steht in einem anderen | boden, karren1, ochsen |

## Offen
- Die Seitenbretter von Hand- und Ochsenkarren zeigen ein Raster wie Mauersteine (`zier.rs::wagen`, gehört zu den Karren).
- Über die Höhe der Ladewand hinaus wird nicht gestapelt: 16 Brote zeigen im Handkarren sechs. Die Zahl steht nur in der Karte des Trägers.
- Ein Haufen am Boden zeigt höchstens sechs Stück, auch wenn 23 Körbe Kohl darin liegen.
- Stämme tief im Wald warten oft Tage auf jemanden, weil die Stapel im Dorf voll sind. Das ist die Regel, nicht die Form.
- Bei manchem Vorfall geht ein Fass oder Brot im Haus vom Bestand ab, ohne dass jemand danach greift (`nimm_irgendwo`, `vorfall/ausgang.rs`). Zu sehen ist nur, dass im Regal eines fehlt.
- Schnee liegt nie auf dem, was jemand trägt oder fährt, auch wenn der Karren den ganzen Tag draußen steht.
