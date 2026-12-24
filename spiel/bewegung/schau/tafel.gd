extends "res://schau.gd"

func reihe() -> void:
  var waren := einlesen("waren")
  kamera.size = 1.96
  kamera.look_at_from_position(Vector3(0,4.14,5),Vector3(0,.14,0))
  root.add_child(waren)
  var i := 0
  for ware in waren.get_children():
    ware.position = Vector3((i%5-2)*.643,0,(floori(i/5.)-1)*.787)
    ware.rotation.y = -.34
    i+=1
  await RenderingServer.frame_post_draw
  root.get_texture().get_image().save_jpg(aus+"waren.jpg",.97)
  waren.free()
  kamera.size = 2.26
  kamera.look_at_from_position(Vector3(0,1.37,5),Vector3(0,.90,0))
  root.add_child(leute)
  var spieler: AnimationPlayer = leute.find_children("*","AnimationPlayer",true,false)[0]
  spieler.callback_mode_process = AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
  for art in ["mann","frau","kind"]:
    spieler.play(art+"_stehen")
    spieler.seek(0,true)
  for gruppe in [["mann0","mann1","mann2","mann3","kind0","kind1"],["frau0","frau1","frau2","frau3"],["mann_wache","mann_raeuber","mann_haendler","frau_haendler"]]:
    for figur in leute.find_children("*","MeshInstance3D",true,false):
      figur.visible = false
    for j in gruppe.size():
      var figur = leute.find_child(gruppe[j]+"_0",true,false)
      if not figur: continue
      figur.visible = true
      figur.position.x = (float(j)-(gruppe.size()-1)*.5)*3.94/gruppe.size()
    await RenderingServer.frame_post_draw
    root.get_texture().get_image().save_jpg(aus+gruppe[0]+".jpg",.97)
  leute.free()
  werkzeug.free()
  quit()
