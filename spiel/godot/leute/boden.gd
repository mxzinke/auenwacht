extends SkeletonModifier3D

# During the 280 ms crossfade, transfer support one foot at a time.
const DAUER := .28
const GEHEN := ["gehen","wachgang","tragen_eimer","kind_an_hand","schlafwandeln","gehen_schulter","gehen_bretter","gehen_arme","fuehren"]
const BERUFE := ["halten","halten_schulter","halten_bretter","heben_schulter","ablegen_schulter","heben_bretter","ablegen_bretter","stehen","stehen_2","faellen","hacken","saegen","haemmern","schmieden","graben","angeln","heben","ablegen","jaeten","kneten","schoepfen","saeen","sicheln","fegen","verkaufen","verbeugen","schlafhalt","staunen","suchen","strecken","anstossen","musizieren","jonglieren"]
var spieler: AnimationPlayer
var art: String
var clip := ""
var zeit := DAUER
var beine := PackedInt32Array()
var stand: Array[Transform3D] = []
var pfade := {}
var zuerst := 0
var vorher := Transform3D.IDENTITY
var schritt := false

func _ready() -> void:
  var s := get_skeleton()
  art = s.get_bone_name(0).get_slice("_",0)
  spieler = s.get_parent().get_parent().find_children("*","AnimationPlayer",true,false)[0]
  for seite in ["l","r"]:
    beine.append(s.find_bone(art+"_foot_"+seite))

func _process_modification_with_delta(delta: float) -> void:
  if not is_instance_valid(spieler) or not spieler.is_playing(): return
  if not spieler.current_animation.begins_with(art+"_"): return
  var s := get_skeleton()
  var name := spieler.current_animation.trim_prefix(art+"_")
  var welt := s.global_transform
  if name!=clip:
    schritt = name in GEHEN
    var laufen := (schritt and clip in BERUFE) or (clip in GEHEN and name in BERUFE)
    laufen = laufen or (clip=="wachgang" and name in ["wache_stehen","bogen_stehen"]) or (name=="wachgang" and clip in ["wache_stehen","bogen_stehen"])
    var kampf := (name=="kampf_stehen" and clip in ["abwehr","abwehr_stoss","schlag","schlag_2","stoss","getroffen","getroffen_2"]) or (clip.begins_with("getroffen") and name.begins_with("sturz"))
    zeit = DAUER
    if (laufen or kampf) and stand.size()==2 and vorher.origin.distance_to(welt.origin)<.25:
      zeit = 0.
      zuerst = 0 if schritt or stand[0].origin.y>stand[1].origin.y else 1
      pfade.clear()
    clip=name
  vorher=welt
  if zeit < DAUER:
    zeit=minf(DAUER,zeit+delta*absf(spieler.get_playing_speed()))
    var u := zeit/DAUER
    var an := spieler.get_animation(spieler.current_animation)
    var ziele: Array[Transform3D]=[]
    var senke:=0.
    for j in 2:
      var i:=beine[j]
      var start: Transform3D=welt.affine_inverse()*stand[j]
      var ziel:=pose(s,an,i,spieler.current_animation_position)
      var teil:=clampf(2*u-(0 if j==zuerst else 1),0,1)
      var ort:=start.interpolate_with(ziel,smoothstep(0.,1.,teil))
      var weg:=start.origin.distance_to(ziel.origin)
      ort.origin.y+=.084*sin(PI*teil)*smoothstep(.015,.18,weg)
      ziele.append(ort)
      var d:=ort.origin-s.get_bone_global_pose(i-2).origin
      var l:=s.get_bone_rest(i).origin.length()+s.get_bone_rest(i-1).origin.length()
      senke=maxf(senke,-d.y-sqrt(maxf(0,l*l*.998-d.x*d.x-d.z*d.z)))
    if senke>0.:
      var h:=s.get_bone_global_pose(1)
      h.origin.y-=senke
      s.set_bone_global_pose(1,h)
    for j in 2: stelle(s,beine[j],ziele[j])
  if zeit>=DAUER:
    stand.assign([welt*s.get_bone_global_pose(beine[0]),welt*s.get_bone_global_pose(beine[1])])

func pose(s: Skeleton3D,an: Animation,i: int,t: float) -> Transform3D:
  var lage:=Transform3D.IDENTITY
  while i>=0:
    if not pfade.has(i):
      var pfad:=NodePath(str(spieler.get_node(spieler.root_node).get_path_to(s))+":"+s.get_bone_name(i))
      pfade[i]=[an.find_track(pfad,Animation.TYPE_POSITION_3D),an.find_track(pfad,Animation.TYPE_ROTATION_3D)]
    var k: Array=pfade[i]
    var lokal:=s.get_bone_rest(i)
    if k[0]>=0: lokal.origin=an.position_track_interpolate(k[0],t)
    if k[1]>=0: lokal.basis=Basis(an.rotation_track_interpolate(k[1],t))
    lage=lokal*lage
    i=s.get_bone_parent(i)
  return lage

static func stelle(s: Skeleton3D,i:int,ziel:Transform3D) -> void:
  var oben:=s.get_bone_global_pose(i-2)
  var knie:=s.get_bone_global_pose(i-1)
  var fuss:=s.get_bone_global_pose(i)
  var a:=knie.origin-oben.origin
  var b:=fuss.origin-knie.origin
  var v:=ziel.origin-oben.origin
  var d:=clampf(v.length(),absf(a.length()-b.length())+.0001,a.length()+b.length()-.0001)
  v=v.normalized()
  var pol:=a.slide(v)
  if pol.length_squared()<.001: pol=Vector3.BACK.slide(v)
  var l:=(a.length_squared()-b.length_squared()+d*d)/(2*d)
  var k:=v*l+pol.normalized()*sqrt(maxf(0,a.length_squared()-l*l))
  oben.basis=Basis(Quaternion(a.normalized(),k.normalized()))*oben.basis
  knie.basis=Basis(Quaternion(b.normalized(),(v*d-k).normalized()))*knie.basis
  knie.origin=oben.origin+k
  ziel.origin=oben.origin+v*d
  s.set_bone_global_pose(i-2,oben)
  s.set_bone_global_pose(i-1,knie)
  s.set_bone_global_pose(i,ziel)
