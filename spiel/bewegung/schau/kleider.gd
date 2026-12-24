extends "res://schau.gd"

func reihe() -> void:
  root.add_child(leute)
  var spieler: AnimationPlayer = leute.find_children("*","AnimationPlayer",true,false)[0]
  spieler.callback_mode_process = AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
  for art in ["mann","frau","kind"]:
    spieler.play(art+"_stehen")
    spieler.seek(0,true)
  var figuren := leute.find_children("*","MeshInstance3D",true,false)
  # Same cloth shader as in the game.
  var stoff := ShaderMaterial.new()
  stoff.shader = Shader.new()
  RenderingServer.global_shader_parameter_add("tageslicht",RenderingServer.GLOBAL_VAR_TYPE_FLOAT,1.)
  RenderingServer.global_shader_parameter_add("sonnenlicht",RenderingServer.GLOBAL_VAR_TYPE_VEC3,Vector3(.5,.7,.5))
  stoff.shader.code = FileAccess.get_file_as_string(ProjectSettings.globalize_path("res://")+"../../godot/shader/kleid.gdshader")
  for figur in figuren:
    figur.visible = false
    var alt = figur.mesh.surface_get_material(0)
    if alt is BaseMaterial3D and alt.albedo_texture:
      stoff.set_shader_parameter("tuch",alt.albedo_texture)
      stoff.set_shader_parameter("relief",alt.normal_texture)
      figur.material_override = stoff
  kamera.projection=Camera3D.PROJECTION_PERSPECTIVE
  kamera.fov=38.
  if OS.get_environment("HAND")=="1":
    kamera.fov=14.
    for ziel in OS.get_cmdline_user_args():
      for teil in ziel.split("+"): leute.find_child(teil+"_0",true,false).visible=true
      for i in 2:
        var h:=.93
        kamera.look_at_from_position(Vector3([.9,-1.9][i],h+.1,[1.7,.9][i]),Vector3(.3 if i==0 else -.3,h,.15))
        await RenderingServer.frame_post_draw
        root.get_texture().get_image().save_jpg(aus+"hand-"+ziel.get_slice("+",0)+str(i)+".jpg",.97)
      for teil in ziel.split("+"): leute.find_child(teil+"_0",true,false).visible=false
    quit()
    return
  if OS.get_environment("OBEN")=="1":
    kamera.fov=17.
    for ziel in OS.get_cmdline_user_args():
      for teil in ziel.split("+"): leute.find_child(teil+"_0",true,false).visible=true
      kamera.look_at_from_position(Vector3(.6,3.1,1.3),Vector3(0,1.5,0))
      await RenderingServer.frame_post_draw
      root.get_texture().get_image().get_region(Rect2i(320,0,640,720)).save_jpg(aus+"oben-"+ziel.replace("+","_")+".jpg",.97)
      for teil in ziel.split("+"): leute.find_child(teil+"_0",true,false).visible=false
    quit()
    return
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
          # "body+head+hat" stands as one figure.
          for teil in liste[i].split("+"):
            var figur = leute.find_child(teil+"_0",true,false)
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
