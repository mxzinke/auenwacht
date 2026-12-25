extends SceneTree
# Everybody in a row, front and back: godot --path . --script anprobe.gd -- OUT.png mann|frau|kind [trades...]

func _initialize() -> void:
  var w := OS.get_cmdline_user_args()
  var doc := GLTFDocument.new()
  var state := GLTFState.new()
  doc.append_from_file(ProjectSettings.globalize_path("res://ausgabe/daten/leute.glb"), state)
  var leute: Node3D = doc.generate_scene(state, 60, false, false)
  root.add_child(leute)
  var k := Camera3D.new()
  k.projection = Camera3D.PROJECTION_ORTHOGONAL
  root.add_child(k)
  var u := Environment.new()
  u.background_mode = Environment.BG_COLOR
  u.background_color = Color(.42,.47,.36)
  u.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
  u.ambient_light_color = Color(.8,.88,1)
  u.ambient_light_energy = .7
  u.tonemap_mode = Environment.TONE_MAPPER_FILMIC
  k.environment = u
  var l := DirectionalLight3D.new()
  root.add_child(l)
  l.look_at_from_position(Vector3(3,5,4), Vector3.ZERO)
  l.light_color = Color(1,.9,.75)
  l.light_energy = 1.7
  l.shadow_enabled = true
  var spieler: AnimationPlayer = leute.find_children("*","AnimationPlayer",true,false)[0]
  spieler.play(w[1]+"_stehen")
  spieler.seek(.3,true)
  spieler.pause()
  var namen: Array = Array(w.slice(2))
  if namen.is_empty(): namen = range(6 if w[1]=="kind" else 8).map(str)
  for f in leute.find_children("*","MeshInstance3D",true,false): f.visible = false
  var n := namen.size()
  for i in n:
    var koepfe := []
    var eigen: String = w[1]+"_k_"+namen[i]
    for teil in [w[1]+namen[i] if namen[i].is_valid_int() else w[1]+"_"+namen[i], eigen if leute.find_child(eigen+"_0",true,false) else w[1]+"_k"+(namen[i] if namen[i].is_valid_int() else str((i*3+1)%8))]:
      var f := leute.find_child(teil+"_0",true,false) as MeshInstance3D
      if f: koepfe.append(f)
    # The watch wears iron on a head with room for it, and stripes once it is well trained.
    if namen[i] in ["wache","ruestung","verband"]:
      koepfe[-1] = leute.find_child(w[1]+"_h"+str((i*3+1)%8)+"_0",true,false)
      for teil in ["_hut_"+namen[i]] + (["_rang"] if i%2 else []):
        koepfe.append(leute.find_child(w[1]+teil+"_0",true,false))
    for f in koepfe:
      for seite in 2:
        var g := f if seite==0 else f.duplicate() as MeshInstance3D
        if seite==1: f.get_parent().add_child(g)
        g.visible = true
        g.position = Vector3((i-(n-1)*.5)*.86, 0, 0)
        g.skeleton = g.get_path_to(f.get_node(f.skeleton)) if seite==1 else g.skeleton
        if seite==1:
          g.rotation.y = PI * .7
          g.position.y = -2.0
          g.position.z = 0
  k.size = 4.1
  k.look_at_from_position(Vector3(0,.15,8), Vector3(0,-.1,0))
  for i in 6: await process_frame
  await RenderingServer.frame_post_draw
  root.get_texture().get_image().save_png(w[0])
  quit()
