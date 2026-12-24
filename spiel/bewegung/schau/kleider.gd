extends "res://schau.gd"

func reihe() -> void:
  root.add_child(leute)
  var spieler: AnimationPlayer = leute.find_children("*","AnimationPlayer",true,false)[0]
  spieler.callback_mode_process = AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
  for art in ["mann","frau","kind"]:
    spieler.play(art+"_stehen")
    spieler.seek(0,true)
  var figuren := leute.find_children("*","MeshInstance3D",true,false)
  for figur in figuren:
    figur.visible = false
  kamera.projection=Camera3D.PROJECTION_PERSPECTIVE
  kamera.fov=38.
  if OS.get_environment("KOPF")=="1":
    kamera.fov=17.
    for ziel in OS.get_cmdline_user_args():
      var figur=leute.find_child(ziel+"_0",true,false)
      figur.visible=true
      var h:=1.57 if ziel.begins_with("mann") else 1.41
      if ziel.begins_with("kind"): h=1.04
      kamera.look_at_from_position(Vector3(.29,h+.025,2.),Vector3(0,h,0))
      await RenderingServer.frame_post_draw
      var bild:=root.get_texture().get_image()
      bild.get_region(Rect2i(320,0,640,720)).save_jpg(aus+ziel+"-kopf.jpg",.97)
      figur.visible=false
    quit()
    return
  for gruppe in OS.get_cmdline_user_args():
    var liste := gruppe.split(",")
    for ort in [3.,12.]:
      kamera.look_at_from_position(Vector3(0,1.19,ort),Vector3(0,.91,0))
      for seite in 3:
        for i in liste.size():
          var figur = leute.find_child(liste[i]+"_0",true,false)
          figur.visible = true
          figur.position.x=(float(i)-(liste.size()-1)*.5)*.81
          figur.rotation.y=seite*PI*.5
        await RenderingServer.frame_post_draw
        var bild:=root.get_texture().get_image()
        if ort>4:
          bild=bild.get_region(Rect2i(bild.get_width()/3,bild.get_height()/3,bild.get_width()/3,bild.get_height()/3))
        bild.save_jpg(aus+liste[0]+"-"+str(int(ort))+"-"+str(seite)+".jpg",.97)
      for figur in figuren:
        figur.visible=false
  leute.free()
  werkzeug.free()
  quit()
