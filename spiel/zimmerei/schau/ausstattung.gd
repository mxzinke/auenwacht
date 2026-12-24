extends Node3D
# Sample inventory is kept separate from the building meshes.
const RINDE = Color("694023")
const KERN = Color("d79d59")
const HOLZ = Color("bd7e49")

func teil(form:PrimitiveMesh,ort:Vector3,farbe:Color):
  var ding := MeshInstance3D.new()
  var stoff := StandardMaterial3D.new()
  stoff.albedo_color=farbe
  stoff.roughness=0.88
  ding.mesh=form
  ding.material_override=stoff
  ding.position=ort
  add_child(ding)
  return ding

func brett(ort:Vector3,mass:Vector3,farbe:Color):
  var kiste:=BoxMesh.new()
  kiste.size=mass
  return teil(kiste,ort,farbe)

func stamm(ort:Vector3,r:float,t:float):
  for j in [0,1]:
    var form:=CylinderMesh.new()
    form.radial_segments=9
    form.top_radius=r*(1.-0.16*j)
    form.bottom_radius=form.top_radius
    form.height=t+j*0.012
    teil(form,ort,[RINDE,KERN][j]).rotation.x=PI/2.

func beladen(art:String):
  var daten=JSON.parse_string(FileAccess.get_file_as_string("res://aus/"+art.trim_suffix("-fern")+".json"))
  for licht in daten.lichter:
    var lampe:=OmniLight3D.new()
    lampe.position=Vector3(licht[0],licht[1],licht[2])
    lampe.light_color=Color("f9a04b")
    lampe.omni_range=4.75
    lampe.light_energy=3.
    add_child(lampe)
  for stelle in daten.plaetze:
    var name_gut=stelle[0]
    var p=stelle[1]
    var ort=Vector3(p[0],p[1],p[2])
    if art=="Lager" and ort.y>1.8 and ort.x>0: continue
    match name_gut:
      "holz","stapel","brennholz":
        var n=12 if name_gut=="stapel" else 5
        var m=6 if name_gut=="stapel" else 3
        var r=0.122 if name_gut=="stapel" else 0.097
        for j in m:
          for i in n-j%2:
            var x=(2*i-n+1+j%2)*r
            var o=ort+Vector3(x,r*(1+1.79*j),0)
            if name_gut=="holz": o=ort+Vector3(0,r*(1+1.79*j),x)
            if name_gut=="holz":
              var k=get_child_count()
              stamm(o,r,0.613)
              for l in [k,k+1]:get_child(l).rotation.y=PI/2.
            else: stamm(o,r,0.74+0.044*sin(i*7+j))
      "stamm":
        if art=="Lager":
          for i in 3:stamm(ort+Vector3((i-1)*0.378,0.172,0),0.17,1.157)
        else:
          var k=get_child_count()
          stamm(ort+Vector3.UP*0.215,0.215,2.833)
          for l in [k,k+1]:get_child(l).rotation.y=PI/2.
      "bretter":
        for i in 5:
          brett(ort+Vector3(0.043*sin(i*3),0.097*i+0.046,0),Vector3(1.194 if art=="Lager" else 3.05,0.089,0.623),HOLZ.lightened(0.098*(i%3)))
      "stein":
        if art.begins_with("Burg"):
          for i in 3:
            for j in 2:
              brett(ort+Vector3((j-0.5)*0.511,0.226*i+0.108,0),Vector3(0.481,0.216,0.741),Color("ad9980").lightened(0.036*(i+j)))
      "kohl","fisch":
        var p_mitte=ort+Vector3.UP*0.16
        brett(p_mitte,Vector3(1.205,0.312,0.83),HOLZ)
        for r in [-1,1]:
          brett(p_mitte+Vector3.UP*(r*0.093),Vector3(1.238,0.051,0.864),RINDE)
        for i in 5:
          var form:=SphereMesh.new()
          form.radial_segments=7
          form.rings=4
          var gut=teil(form,p_mitte+Vector3((i-2)*0.21,0.181,0),Color("89a145") if name_gut=="kohl" else Color("7794a1"))
          gut.scale=Vector3(0.24,0.221,0.24 if name_gut=="kohl" else 0.716)
