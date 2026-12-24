extends "res://schau.gd"

func _initialize() -> void:
  pfad=ProjectSettings.globalize_path("res://leute/")
  aus=ProjectSettings.globalize_path("res://../")
  super()

func einlesen(datei: String) -> Node:
  return load("res://leute/"+datei+".glb").instantiate()

func reihe() -> void:
  for titel in OS.get_cmdline_user_args():
    var alt:=titel.get_slice("_zu_",0)
    var art:=alt.get_slice("_",0)
    var neu:=art+"_"+titel.get_slice("_zu_",1)
    if not alt in daten or not neu in daten:
      push_error(titel)
      quit(1)
      return
    var tier:=art not in ["mann","frau","kind"]
    if tier and not tiere: tiere=einlesen("tiere")
    var varianten: Array=[]
    var aufnahme:=Node3D.new()
    root.add_child(aufnahme)
    kamera.size=2.61 if art!="kind" else 1.65
    if tier: kamera.size={"hund":1.73,"katze":1.21,"schaf":1.91,"ochse":3.92,"schwein":1.88,"reh":2.52,"huhn":.91,"kraehe":1.69}[art]
    kamera.position.y=kamera.size*(.30 if tier else .45)+.35
    for seite in [false,true]:
      var achse:=Node3D.new()
      aufnahme.add_child(achse)
      achse.position.x=(.32 if seite else -.44)*kamera.size
      if seite: achse.rotation.y=PI/2
      if tier and seite: achse.position.x=.43*kamera.size
      if not tier: platz(achse,neu,seite,{"mann":1.,"frau":.89,"kind":.665}[art])
      var v:=figur(achse,art+("_0" if tier else "0_0"),neu,tier)
      var sp: AnimationPlayer=v[0]
      var s: Skeleton3D=v[1]
      s.modifier_callback_mode_process=Skeleton3D.MODIFIER_CALLBACK_MODE_PROCESS_MANUAL
      for name in [alt,neu]:
        if daten[name].schleife: sp.get_animation(name).loop_mode=Animation.LOOP_LINEAR
      sp.play(alt,0.)
      sp.seek((.33 if daten[alt].schleife else .98)*daten[alt].dauer,true)
      v.append(achse)
      varianten.append(v)
    DirAccess.make_dir_recursive_absolute(aus+titel)
    for i in 19:
      for v in varianten:
        var sp: AnimationPlayer=v[0]
        if i==1: sp.play(neu,.30 if tier else .28)
        if i: v[4].translate_object_local(Vector3.BACK*daten[neu].tempo/60.)
        sp.advance(1./60. if i else 0.)
        v[1].advance(1./60.)
        for g in v[2]:
          g[0].visible=i>0 or daten[alt].geraet==daten[neu].geraet
          g[0].transform=v[1].get_bone_global_pose(g[1])*g[2]
      await RenderingServer.frame_post_draw
      root.get_texture().get_image().save_jpg(aus+titel+"/%04d.jpg"%i,.96)
    aufnahme.free()
  if tiere: tiere.free()
  leute.free()
  werkzeug.free()
  quit()
