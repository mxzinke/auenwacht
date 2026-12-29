extends SceneTree

const PAARE := {
  "hund":[["stehen","gehen"],["sitzen","liegen"],["stehen","liegen"],["gehen","liegen"]],
  "fuchs":[["stehen","gehen"],["gehen","rennen"],["sitzen","lesen"]],
  "katze":[["gehen","liegen"],["sitzen","liegen"]],
  "schaf":[["stehen","geschoren_werden"],["gehen","geschoren_werden"],["stehen","grasen"],["gehen","grasen"]],
  "schwein":[["stehen","wuehlen"],["gehen","grasen"]],
  "ochse":[["stehen","grasen"],["gehen","grasen"],["stehen","liegen"],["gehen","ziehen"]],
  "reh":[["stehen","aesen"],["gehen","aesen"]],
  "huhn":[["stehen","picken"],["gehen","picken"],["gehen","rennen"],["rennen","flattern"]],
  "kraehe":[["sitzen","gehen"],["gehen","huepfen"],["huepfen","gehen"],["gehen","picken"],["picken","auffliegen"],
            ["sitzen","auffliegen"],["auffliegen","fliegen"],["fliegen","gleiten"],["gleiten","fliegen"],
            ["gleiten","landen"],["fliegen","landen"],["landen","sitzen"]]
}

const EINMAL := ["kraehe_auffliegen", "kraehe_landen"]
var tief:=1.
var fall:=""
var paarname:=""
var gemessen:=0

# Match the blends from tiere/sorte.rs for these pairs, including the slow rise of the ox.
func dauer(art:String,von:String,zu:String)->float:
  if zu in ["fliehen","geschoren_werden"]: return .25
  if art=="kraehe": return .075 if zu in ["auffliegen","fliegen","gleiten","landen","huepfen"] or von=="huepfen" else .16
  if art=="huhn": return .22
  if art=="ochse" and "liegen" in [von,zu]: return 1.7
  if art=="hund" and von=="stehen" and zu=="gehen": return .18
  var gang:=["gehen","ziehen","traben","rennen"]
  if von in gang and zu in gang: return .30
  if art in ["hund","katze","fuchs"]:
    var ruhe:=["sitzen","liegen"]
    if (von in ruhe)!=(zu in ruhe): return .45 if zu in gang else .75
    return .8 if von in ruhe else .4
  return .45 if von in gang or zu in gang else .7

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
  var erwartet:=0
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
          sp.get_animation(a).loop_mode=Animation.LOOP_NONE if a in EINMAL else Animation.LOOP_LINEAR
          sp.get_animation(b).loop_mode=Animation.LOOP_NONE if b in EINMAL else Animation.LOOP_LINEAR
          sp.play(a,0.)
          sp.seek(sp.current_animation_length*(.999 if a in EINMAL else phase),true)
          var sekunden:=dauer(art,paar[richtung],paar[1-richtung])
          sp.play(b,sekunden)
          if art!="kraehe": sp.seek(sp.current_animation_length*phase)
          var bilder:=ceili(sekunden*60)+1
          erwartet+=bilder
          for n in bilder:
            sp.advance(1./60.)
            paarname=a+" → "+b+" "+str(phase)+" "+str(n)
            s.advance(1./60.)
            s.notification(Skeleton3D.NOTIFICATION_UPDATE_SKELETON)
          zahl+=1
  print("Tierwechsel ",zahl," Messpunkte ",gemessen," tiefstes Zehengelenk ",tief," ",fall)
  quit(1 if gemessen!=erwartet or tief<0 else 0)
