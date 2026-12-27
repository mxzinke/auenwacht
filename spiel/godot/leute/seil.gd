extends MeshInstance3D

# Resolve both endpoints after the animated attachments have moved.
var gruppe: StringName
var skelett: Skeleton3D
var teile: Array[MeshInstance3D]=[]
var rechts: int
var links: int
var kork: Mesh
var boje: MeshInstance3D
var schwimmt:=Vector3.INF
var uhr:=0.

func _ready() -> void:
  if not skelett and gruppe in ["fang","brunnen","krone"]:
    skelett=get_parent().get_parent().get_parent() as Skeleton3D
  if skelett:
    var art:=skelett.get_bone_name(0).get_slice("_",0)
    rechts=skelett.find_bone(art+"_eimer_r")
    links=skelett.find_bone(art+"_eimer_l")
  top_level=true
  teile.append(self)
  var anzahl:=4 if gruppe in ["brunnen","krone"] else 3 if str(gruppe).begins_with("strick_") else 2 if str(gruppe).begins_with("joch_") else 1
  for i in range(1,anzahl):
    var teil:=MeshInstance3D.new()
    teil.mesh=mesh
    teil.top_level=true
    teil.visibility_range_end=45.
    add_child(teil)
    teile.append(teil)
  if kork:
    boje=MeshInstance3D.new()
    boje.mesh=kork
    boje.top_level=true
    boje.visibility_range_end=60.
    add_child(boje)
    boje.add_to_group("schwimmer")
    uhr=get_instance_id()%97
  RenderingServer.frame_pre_draw.connect(spannen)

func stueck(i:int,a:Vector3,b:Vector3,dicke:float)->void:
  var k:=teile[i]
  var v:=b-a
  if v.length_squared()<.0001:
    k.hide()
    return
  var r:=Basis(Quaternion(Vector3.UP,v.normalized()))
  k.global_transform=Transform3D(r*Basis.from_scale(Vector3(dicke,v.length(),dicke)),a)
  k.show()

# The float lags behind the tip of the rod, bobs, and now and then something nibbles.
func schwimmer(spitze:Vector3)->Vector3:
  var dt:=get_process_delta_time()
  uhr+=dt
  var ziel:=Vector3(spitze.x,0.,spitze.z)
  # Through the ice it goes down in the middle of its hole.
  var loch:=eisloch(ziel)
  if loch.is_finite():
    ziel=loch
    schwimmt=loch
  schwimmt=ziel if schwimmt.distance_squared_to(ziel)>2. or not schwimmt.is_finite() else schwimmt.lerp(ziel,1.-exp(-2.*dt))
  var zupft:=pow(maxf(0.,sin(uhr*.61)*sin(uhr*.173)),12.)*(.5+.5*sin(uhr*9.))
  var y:=.012+.009*sin(uhr*2.1)+.005*sin(uhr*4.7)-.075*zupft
  boje.global_transform=Transform3D(Basis.from_euler(Vector3(.13*sin(uhr*1.7),0.,.13*sin(uhr*1.3+1.))),schwimmt+Vector3.UP*y)
  return schwimmt+Vector3.UP*(y+.12)

func eisloch(o:Vector3)->Vector3:
  var bei:=Vector3.INF
  var weit:=2.
  for l:Node3D in get_tree().get_nodes_in_group("eisloch"):
    var d:=l.global_position.distance_squared_to(o)
    if d<weit:
      weit=d
      bei=l.global_position
  return bei

func punkt(i:int)->Vector3:
  return skelett.to_global(skelett.get_bone_global_pose(i).origin)

func spannen()->void:
  if not is_inside_tree():return
  var wurzel:=get_parent() as Node3D
  if not wurzel.is_visible_in_tree():return
  if gruppe=="brunnen":
    var winde:=skelett.to_global(Vector3(0,1.942,1.53))
    var l:=punkt(links)
    var r:=punkt(rechts)
    stueck(0,wurzel.global_position,winde,1.26)
    stueck(1,winde,l,1.26)
    stueck(2,l,r,1.26)
    stueck(3,r,r-Vector3.UP*.26,1.26)
  elif gruppe=="krone":
    # Over the wheel in the head of the post, see erntekrone() in zimmerei. The end hangs down.
    var l:=punkt(links)
    var r:=punkt(rechts)
    mesh=null
    stueck(1,skelett.to_global(Vector3(0,3.68,1.53)),l,1.)
    stueck(2,l,r,1.)
    stueck(3,r,Vector3(r.x,skelett.global_position.y+.02,r.z),1.)
  elif gruppe in ["angel","fang"]:
    var spitze:=wurzel.to_global(Vector3(0,1.848,.242))
    stueck(0,spitze,schwimmer(spitze) if boje else punkt(rechts),.39)
  elif str(gruppe).begins_with("joch_"):
    # From the ends of the yoke along both flanks to the bar of the wagon.
    var joch:=get_tree().get_first_node_in_group(gruppe) as Node3D
    var holz:=joch.get_child(0) as Node3D if joch and joch.get_child_count()>0 else null
    var da:=holz!=null and holz.visible
    for i in range(teile.size()):
      var s:=float(i)*2.-1.
      if da:
        stueck(i,joch.to_global(Vector3(.515*s,.035,-.075)),wurzel.to_global(Vector3(.405*s,.65,.985)),1.25)
      else:
        teile[i].hide()
  else:
    var hand:=get_tree().get_first_node_in_group(gruppe) as Node3D
    if not hand or not hand.is_visible_in_tree():
      hide()
      return
    var anfang:=wurzel.to_global(Vector3(-.34,.005,.02))
    var griff:=hand.global_position
    var ende:=griff
    # A hand held before the body leads the rope round the hip, not through it.
    var k:=hand.get_parent().get_parent() as Skeleton3D
    if k:
      var leib:=k.to_global(k.get_bone_global_pose(k.find_bone(k.get_bone_name(0).get_slice("_",0)+"_pelvis")).origin)
      var vor:=k.global_basis.z.normalized()
      var quer:=k.global_basis.x.normalized()
      var ab:=griff-leib
      if ab.dot(vor)>-.05 and (anfang-leib).dot(vor)<0.:
        ende=leib+quer*(signf(ab.dot(quer))*maxf(.235,absf(ab.dot(quer))))-vor*.03
        ende.y=lerpf(griff.y,leib.y,.35)
    var mitte:=(anfang+ende)*.5-Vector3.UP*clampf(.27-.14*anfang.distance_to(ende),.041,.175)
    stueck(0,anfang,mitte,1.)
    stueck(1,mitte,ende,1.)
    stueck(2,ende,griff,1.)
