extends SceneTree

var sp: AnimationPlayer
var s: Skeleton3D
var figur: Node3D
var art: String
var daten: Dictionary
var schritt: float
var maximum := 0.
var testzahl := 0
var schlimm := ""
var tief := ""
var probe: String
var dt := 1./60.
var messung := false
var gesehen := 0
var start: Vector3
var sprossenfehler:=0.
var handweg := 0.
var haende: Array[int]
var letzte: Array[Vector3]
var eng := 10.
var abstand := 10.
var von: String
var nach: String
var n := 0
var mitte := 0
var erwartet := 0
var vorher: Array[Vector3]

func _initialize():
  daten = JSON.parse_string(FileAccess.get_file_as_string("res://leute/clips.json")).clips
  call_deferred("messen")

func messen():
  figur = load("res://leute/leute.glb").instantiate()
  root.add_child(figur)
  sp=figur.find_children("*","AnimationPlayer",true,false)[0]
  sp.callback_mode_process=AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
  for k in sp.get_animation_list():
    if k in daten and daten[k].schleife: sp.get_animation(k).loop_mode=Animation.LOOP_LINEAR
  for typ in ["mann","frau","kind"]:
    art=typ
    s=figur.get_node(art).find_children("*","Skeleton3D",true,false)[0]
    haende.assign([s.find_bone(art+"_hand_l"),s.find_bone(art+"_hand_r")])
    s.modifier_callback_mode_process=Skeleton3D.MODIFIER_CALLBACK_MODE_PROCESS_MANUAL
    var m=s.get_node("Standbein")
    if typ!="kind":
      for name in ["steigen","absteigen","steigen_last"]: sprossen(name)
    m.modification_processed.connect(lesen)
    for ziel in m.BERUFE:
      if art+"_"+ziel not in daten: continue
      for tempo in [.8,1.,1.2]:
        for phase in [0.,.08,.16,.25,.33,.42,.5,.6,.72,.8,.91,.98]:
          test("gehen",ziel,phase,tempo)
          test(ziel,"gehen",phase,tempo)
    for phase in [0.,.31,.65,.98]:
      test("sitzen","aufstehen",phase)
      test("stehen","hinsetzen",phase)
      test("stehen","kind_an_hand",phase)
      test("kind_an_hand","stehen",phase)
      if art!="kind":
        for sitz in ["sitzen_trinken","sitzen_reden"]:
          test("sitzen",sitz,phase)
          test(sitz,"sitzen",phase)
        test("decken","decken_2",phase)
        test("decken_2","decken",phase)
        test("bogen_stehen","schuss",phase)
        for halt in ["wache_stehen","bogen_stehen"]:
          test(halt,"wachgang",phase)
          test("wachgang",halt,phase)
        for last in ["bretter","schulter","arme"]:
          var endung:String="" if last=="arme" else "_"+last
          for ziel in ["halten","ablegen"]:
            test("gehen_"+last,ziel+endung,phase)
          test("halten"+endung,"gehen_"+last,phase)
          test("heben"+endung,"gehen_"+last,.998)
        test("tragen_eimer","stehen",phase)
        test("stehen","tragen_eimer",phase)
    test("aufstehen","stehen",.998)
    test("hinsetzen","sitzen",.998)
    if art!="kind":
      test("schuss","bogen_stehen",.998)
      for kampf in ["schlag","schlag_2","stoss","abwehr","abwehr_stoss","getroffen","getroffen_2"]:
        test("kampf_stehen",kampf,.31)
        test(kampf,"kampf_stehen",.98)
        if kampf.begins_with("getroffen"):
          test(kampf,"sturz",.98)
          test(kampf,"sturz_2",.98)
    m.modification_processed.disconnect(lesen)
  print("Übergänge ",testzahl," Messpunkte ",gesehen," Fuß ",maximum," ",schlimm," Rumpf ",eng," ",tief)
  print("Bogen, größter Handweg pro Bild ",handweg)
  print("Größter Abstand zur Sprosse [mm] ",sprossenfehler*1000.)
  quit(1 if sprossenfehler>.02 or handweg>.02 or gesehen!=erwartet or erwartet==0 or maximum>.02 or eng<0 else 0)

func test(a:String,b:String,phase:float,tempo:=1.):
  von=a
  nach=b
  probe=art+" "+a+" → "+b+" "+str(phase)+" x "+str(tempo)
  var alt=art+"_"+a
  var neu=art+"_"+b
  messung=false
  var m=s.get_node("Standbein")
  m.clip=a
  m.zeit=.28
  figur.position=Vector3.ZERO
  sp.stop()
  sp.speed_scale=tempo
  sp.play(alt,0.)
  sp.seek(phase*daten[alt].dauer,true)
  sp.advance(0)
  s.advance(dt)
  s.notification(Skeleton3D.NOTIFICATION_UPDATE_SKELETON)
  letzte.assign([s.get_bone_global_pose(haende[0]).origin,s.get_bone_global_pose(haende[1]).origin])
  vorher.assign([m.stand[0].origin,m.stand[1].origin])
  sp.play(neu,.28)
  if daten[neu].schleife and daten[neu].tempo==0:
    sp.seek(phase*.3*daten[neu].dauer)
  schritt=0
  abstand=10.
  messung=true
  mitte=floori(.14/(tempo*dt))
  var proben:=ceili(.28/(tempo*dt))
  erwartet+=proben
  for i in proben:
    n=i
    figur.position.z+=daten[neu].tempo*dt*tempo
    sp.advance(dt)
    s.advance(dt)
    s.notification(Skeleton3D.NOTIFICATION_UPDATE_SKELETON)
  messung=false
  testzahl+=1
  if schritt>.02 or abstand<.001: print("!",probe," ",schritt," ",abstand)
  if schritt>maximum:
    maximum=schritt
    schlimm=probe
  if abstand<eng:
    eng=abstand
    tief=probe

func lesen():
  if not messung: return
  gesehen+=1
  var m=s.get_node("Standbein")
  var j:int=1-m.zuerst if n<mitte else m.zuerst
  if von=="kampf_stehen": j=0 if nach.begins_with("abwehr") else 1
  if nach=="aufstehen": j=1
  if j>=0:
    var p:Vector3=s.global_transform*s.get_bone_global_pose(m.beine[j]).origin
    if n==0: start=vorher[j]
    if n==mitte and von!="kampf_stehen" and nach!="aufstehen": start=p
    var d:=p-start
    schritt=maxf(schritt,Vector2(d.x,d.z).length())
  if von=="schuss" or nach=="schuss":
    for hand in 2:
      var punkt:=s.get_bone_global_pose(haende[hand]).origin
      handweg=maxf(handweg,letzte[hand].distance_to(punkt))
      letzte[hand]=punkt
  # Sample arm axes from halfway down the upper arm to the wrist.
  var unten:=s.get_bone_global_pose(1).origin
  var oben:Vector3=(s.get_bone_global_pose(haende[0]-2).origin+s.get_bone_global_pose(haende[1]-2).origin)*.5
  var mass:float={"mann":1.,"frau":.89,"kind":.665}[art]
  for i in [haende[0]-1,haende[1]-1]:
    var a:=s.get_bone_global_pose(i).origin
    var b:=s.get_bone_global_pose(i+1).origin
    var c:=s.get_bone_global_pose(i-1).origin
    for k in range(-3,6):
      var p:=a.lerp(b,k*.2) if k>=0 else a.lerp(c,-k/6.)
      abstand=minf(abstand,p.distance_to(Geometry3D.get_closest_point_to_segment(p,unten,oben))-.145*mass)

func sprossen(name: String) -> void:
  var clip:=art+"_"+name
  var holm:=Vector3(0,sin(deg_to_rad(72.)),cos(deg_to_rad(72.)))
  var sohle:=Vector3(0,-.08672-.018,.117) if art=="mann" else Vector3(0,-.08062-.018,.117*.89)
  sp.play(clip,0.)
  for i in 241:
    var t:float=daten[clip].dauer*i/240.
    var weg:float=t*daten[clip].tempo*(-1 if name=="absteigen" else 1)
    sp.seek(t,true)
    for seite in ["l","r"]:
      var griff:Array=daten[art+("_essen" if seite=="l" else "_haemmern")].ort
      for bein in [false,true]:
        var phase:=fposmod(weg/.6+(.5 if (seite=="l")!=bein else 0.),1.)
        if phase>.58: continue
        var k:=s.find_bone(art+("_foot_" if bein else "_hand_")+seite)
        var ort:=sohle if bein else Vector3(griff[0],griff[1],griff[2])
        var punkt:=s.get_bone_global_pose(k)*ort+holm*weg
        punkt.x=0.
        var ziel:=holm*roundf(punkt.dot(holm)/.30)*.30
        sprossenfehler=maxf(sprossenfehler,punkt.distance_to(ziel))
  sp.stop()
