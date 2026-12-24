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
  var stand:=Node3D.new()
  root.add_child(stand)
  kamera.size=1.41
  kamera.look_at_from_position(Vector3(0,1.61,4),Vector3(0,.67,0))
  var auswahl:={
    "schild_alt":Vector3(-.84,.93,0),"laterne":Vector3(-.37,1.12,0),
    "koecher":Vector3(0,.89,0),"horn":Vector3(.32,.88,0),"floete":Vector3(.72,.86,0),
    "apfel":Vector3(-.99,.18,0),"ball_rot":Vector3(-.81,.24,0),
    "ball_gelb":Vector3(-.66,.24,0),"ball_blau":Vector3(-.51,.24,0),
    "wasserjoch":Vector3(.26,.555,0)}
  for name in auswahl:
    var ding:=werkzeug.find_child(name,true,false).duplicate() as Node3D
    stand.add_child(ding)
    ding.position=auswahl[name]
    ding.rotation.y=-.36 if name!="horn" else 1.24
    if name=="wasserjoch":
      ding.scale=Vector3.ONE*.57
      for x in [-.32,.94]:
        var eimer:=werkzeug.find_child("haengeeimer",true,false).duplicate() as Node3D
        ding.add_child(eimer)
        eimer.position=Vector3(x,0,-.127)
  await RenderingServer.frame_post_draw
  root.get_texture().get_image().save_jpg(aus+"ausruestung.jpg",.97)
  stand.free()
  werkzeug.free()
  quit()
