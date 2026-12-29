extends SceneTree
# For waechterbild.py. Seek the actual patrol clip, independently of the clock and the simulation.
const ZAHL := 48
const HOCH := 256
const SCHRITT := "mann_wachgang"
var ordner := OS.get_cmdline_user_args()[0]
var mann: Node3D
var gestell: Skeleton3D
var spieler: AnimationPlayer
var auge: Camera3D
var werkzeug := []
var messung := []
var tafel := Image.create_empty(HOCH * 4, HOCH * 6, false, Image.FORMAT_RGBA8)

func _initialize():
    aufnahme.call_deferred()

func aufnahme():
    root.transparent_bg = true
    root.msaa_3d = Viewport.MSAA_4X
    var welt := Environment.new()
    welt.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
    welt.ambient_light_color = Color(.76, .83, 1)
    welt.ambient_light_energy = .42
    auge = Camera3D.new()
    auge.environment = welt
    auge.projection = Camera3D.PROJECTION_ORTHOGONAL
    auge.size = 2.8
    root.add_child(auge)
    # His path runs a little to the left, away from the title camera.
    var ziel := Vector3.ZERO
    auge.position = Vector3(.308, .687, -.9514) * 8.
    auge.look_at(ziel)
    auge.position += auge.basis.y * 1.18
    var licht := DirectionalLight3D.new()
    licht.rotation = Vector3(-1., .48, .1)
    licht.light_color = Color(.85, .91, 1.)
    licht.light_energy = .78
    root.add_child(licht)
    mann = load("res://leute/leute.glb").instantiate()
    for teil in mann.find_children("*", "MeshInstance3D", true, false):
        teil.visible = teil.name in ["mann_wache_0", "mann_hut_wache_0", "mann_h2_0"]
    for s in mann.find_children("*", "Skeleton3D", true, false):
        if s.find_bone("mann_hand_l") != -1:
            gestell = s
            break
    root.add_child(mann)
    spieler = mann.find_children("*","AnimationPlayer", true, false)[0]
    spieler.callback_mode_process = AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
    spieler.play(SCHRITT)
    var clip = JSON.parse_string(FileAccess.get_file_as_string("res://leute/clips.json")).clips[SCHRITT]
    var dinge = load("res://leute/geraete.glb").instantiate()
    for griff in [clip,clip.zusatz]:
        var ding = dinge.find_child(griff.geraet, true, false).duplicate()
        var q = griff.drehung
        var ort = griff.ort
        var tr = Transform3D(Basis(Quaternion(q[0],q[1],q[2],q[3])), Vector3(ort[0],ort[1],ort[2]))
        root.add_child(ding)
        werkzeug.append([ding, gestell.find_bone(griff.knochen), tr])
    dinge.free()
    for i in ZAHL:
        spieler.seek(clip.dauer * i / ZAHL, true)
        gestell.force_update_all_bone_transforms()
        for w in werkzeug:
            w[0].transform = gestell.global_transform * gestell.get_bone_global_pose(w[1]) * w[2]
        var zeile := {}
        for name in ["foot_l","foot_r","toes_l","toes_r","pelvis"]:
            var v := gestell.global_transform * gestell.get_bone_global_pose(gestell.find_bone("mann_"+name)).origin
            zeile[name] = [v.x,v.y,v.z]
        var lampe: Vector3 = werkzeug[1][0].transform * Vector3(0,-.24,0)
        zeile["flamme"] = [lampe.dot(auge.basis.x),lampe.dot(auge.basis.y)]
        messung.append(zeile)
        await RenderingServer.frame_post_draw
        var bild = root.get_texture().get_image()
        bild.convert(Image.FORMAT_RGBA8)
        bild.fix_alpha_edges()
        bild.resize(HOCH/2,HOCH,Image.INTERPOLATE_LANCZOS)
        tafel.blit_rect(bild,Rect2i(0,0,HOCH/2,HOCH),Vector2i((i%8)*HOCH/2,(i/8)*HOCH))
    tafel.save_png(ordner+"/gang.png")
    FileAccess.open(ordner+"/gang.json", FileAccess.WRITE).store_string(JSON.stringify(messung))
    quit()
