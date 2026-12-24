extends SceneTree

# Isolate one colour pass. No ground, lights, shadows, props or animation.
func _initialize() -> void:
  call_deferred("messen")

func messen() -> void:
  var kamera := Camera3D.new()
  kamera.projection=Camera3D.PROJECTION_ORTHOGONAL
  kamera.size=24
  root.add_child(kamera)
  kamera.position.z=30
  for i in 4: await RenderingServer.frame_post_draw
  var vorher := RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TEXTURE_MEM_USED)
  var szene: Node=load("res://leute/leute.glb").instantiate()
  var netze := {}
  for k in szene.find_children("*","MeshInstance3D",true,false): netze[str(k.name)]=k.mesh
  for stufe in 3:
    var gruppe := Node3D.new()
    root.add_child(gruppe)
    var dreiecke:=0
    var anzahl:=0
    var namen := OS.get_cmdline_user_args()
    for i in 150:
      for name in namen[i%namen.size()].split("+"):
        var n := name+"_"+str(stufe)
        if not n in netze:
          if name.contains("kopf"): continue
          push_error(n)
          quit(1)
          return
        var k:=MeshInstance3D.new()
        k.mesh=netze[n]
        dreiecke+=k.mesh.surface_get_array_index_len(0)/3
        k.lod_bias=100.
        k.position=Vector3((i%15-7)*1.4,(i/15-5)*2.,0)
        gruppe.add_child(k)
        anzahl+=1
    for i in 5: await RenderingServer.frame_post_draw
    print("Stufe ",stufe," Dreiecke ",dreiecke," Netze ",anzahl," Zeichenaufrufe ",root.get_render_info(Viewport.RENDER_INFO_TYPE_VISIBLE,Viewport.RENDER_INFO_DRAW_CALLS_IN_FRAME)," Texturen in Byte ",RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TEXTURE_MEM_USED)-vorher)
    gruppe.free()
  szene.free()
  quit()
