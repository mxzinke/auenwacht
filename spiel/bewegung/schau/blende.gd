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
var start: Array[Vector3]
var eng := 10.
var abstand := 10.
var von: String
var nach: String
var n := 0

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
    s.modifier_callback_mode_process=Skeleton3D.MODIFIER_CALLBACK_MODE_PROCESS_MANUAL
    var m=s.get_node("Standbein")
    m.modification_processed.connect(lesen)
    for ziel in m.BERUFE:
      if art+"_"+ziel not in daten: continue
      for phase in [0.,.16,.33,.5,.72,.91]:
        test("gehen",ziel,phase)
        test(ziel,"gehen",phase)
    if art!="kind":
      for kampf in ["schlag","schlag_2","abwehr","getroffen","getroffen_2"]:
        test("kampf_stehen",kampf,.31)
        test(kampf,"kampf_stehen",.98)
        if kampf.begins_with("getroffen"):
          test(kampf,"sturz",.98)
          test(kampf,"sturz_2",.98)
    m.modification_processed.disconnect(lesen)
  print("Übergänge ",testzahl," Messpunkte ",gesehen," Fuß ",maximum," ",schlimm," Rumpf ",eng," ",tief)
  quit(1 if gesehen<testzahl*15 or maximum>.02 or eng<0 else 0)

func test(a:String,b:String,phase:float):
  von=a
  nach=b
  probe=art+" "+a+" → "+b+" "+str(phase)
  var alt=art+"_"+a
  var neu=art+"_"+b
  messung=false
  var m=s.get_node("Standbein")
  m.clip=a
  m.zeit=.28
  sp.stop()
  sp.play(alt,0.)
  sp.seek(phase*daten[alt].dauer,true)
  sp.advance(0)
  s.advance(dt)
  s.notification(Skeleton3D.NOTIFICATION_UPDATE_SKELETON)
  sp.play(neu,.28)
  if daten[neu].schleife and daten[neu].tempo==0:
    sp.seek(phase*.3*daten[neu].dauer)
  schritt=0
  abstand=10.
  messung=true
  start.clear()
  for i in 18:
    n=i
    figur.position.z+=daten[neu].tempo*dt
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
  var j:int=1-m.zuerst if n<8 else m.zuerst
  if von=="kampf_stehen": j=0 if nach=="abwehr" else 1
  if j>=0:
    var p:Vector3=s.global_transform*s.get_bone_global_pose(m.beine[j]).origin
    if n==0 or (n==8 and von!="kampf_stehen"):
      start.assign([p])
    if not start.is_empty():
      var d:=p-start[0]
      schritt=maxf(schritt,Vector2(d.x,d.z).length())
  # Check the forearm centre line against a tapered core of the trunk.
  var unten:=s.get_bone_global_pose(1).origin
  var oben:Vector3=(s.get_bone_global_pose(8).origin+s.get_bone_global_pose(15).origin)*.5
  var mass:float={"mann":1.,"frau":.89,"kind":.665}[art]
  for i in [9,16]:
    var a:=s.get_bone_global_pose(i).origin
    var b:=s.get_bone_global_pose(i+1).origin
    for k in 6:
      var p:=a.lerp(b,k*.2)
      abstand=minf(abstand,p.distance_to(Geometry3D.get_closest_point_to_segment(p,unten,oben))-.145*mass)
