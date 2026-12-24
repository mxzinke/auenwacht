extends SceneTree

const PAARE := {
  "hund":[["stehen","gehen"],["sitzen","liegen"],["stehen","liegen"],["gehen","liegen"]],
  "katze":[["gehen","liegen"],["sitzen","liegen"]],
  "schaf":[["stehen","geschoren_werden"],["gehen","geschoren_werden"],["stehen","grasen"],["gehen","grasen"]],
  "schwein":[["stehen","wuehlen"],["gehen","grasen"]],
  "ochse":[["stehen","grasen"],["gehen","grasen"]],
  "reh":[["stehen","aesen"],["gehen","aesen"]],
  "huhn":[["stehen","picken"],["gehen","picken"]],
  "kraehe":[["sitzen","auffliegen"],["auffliegen","fliegen"]]
}

var tief:=1.
var fall:=""
var paarname:=""
var gemessen:=0

func messen_zehen(s:Skeleton3D,beine:Array):
  gemessen+=1
  for j in beine:
    var p:=s.get_bone_global_pose(j).origin
    assert(p.is_finite())
    if p.y<tief:
      tief=p.y
      fall=paarname

func _initialize():
  call_deferred("messen")

func messen():
  var figur:Node=load("res://leute/tiere.glb").instantiate()
  root.add_child(figur)
  var sp:AnimationPlayer=figur.find_children("*","AnimationPlayer",true,false)[0]
  sp.callback_mode_process=AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
  var zahl:=0
  for art in PAARE:
    var s:Skeleton3D=figur.get_node(art).find_children("*","Skeleton3D",true,false)[0]
    var beine: Array=[]
    for i in s.get_bone_count():
      if s.get_bone_name(i).get_slice("_",1) in ["hoof","toe","zehen"]: beine.append(i)
    assert(beine.size()==(2 if art in ["huhn","kraehe"] else 4))
    s.modifier_callback_mode_process=Skeleton3D.MODIFIER_CALLBACK_MODE_PROCESS_MANUAL
    s.get_node("Pfote").modification_processed.connect(messen_zehen.bind(s,beine))
    for paar in PAARE[art]:
      for richtung in (1 if art=="kraehe" else 2):
        var a:String=art+"_"+paar[richtung]
        var b:String=art+"_"+paar[1-richtung]
        for phase in [0.,.26,.56,.81]:
          sp.stop()
          sp.get_animation(a).loop_mode=Animation.LOOP_NONE if a.ends_with("auffliegen") else Animation.LOOP_LINEAR
          sp.get_animation(b).loop_mode=Animation.LOOP_NONE if b.ends_with("auffliegen") else Animation.LOOP_LINEAR
          sp.play(a,0.)
          sp.seek(sp.current_animation_length*(.999 if a.ends_with("auffliegen") else phase),true)
          sp.play(b,.30)
          if art!="kraehe": sp.seek(sp.current_animation_length*phase)
          for n in 19:
            sp.advance(1./60.)
            paarname=a+" → "+b+" "+str(phase)+" "+str(n)
            s.advance(1./60.)
            s.notification(Skeleton3D.NOTIFICATION_UPDATE_SKELETON)
          zahl+=1
  print("Tierwechsel ",zahl," Messpunkte ",gemessen," tiefstes Zehengelenk ",tief," ",fall)
  quit(1 if gemessen!=zahl*19 or tief<0 else 0)
