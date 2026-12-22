{
  "format":"solidcraft/63",
  "format_pending":["bounding-solid-contents","freeform-chain-offsets","link-inherited-metadata","sheet-rule-material","sweep-path-across-sketches"],
  "name":"Axial bore at a stepped coplanar source face","units":"mm","params":[],
  "features":[
    {"id":1,"name":"Lower step","suppressed":false,"type":"box","corner":[0,0,0],"length":"40","width":"30","height":"15","operation":"new_body","body_names":["STEPPED-RECESS"]},
    {"id":2,"name":"Upper step","suppressed":false,"type":"box","corner":[0,0,14],"length":"20","width":"30","height":"16","operation":"join"},
    {"id":3,"name":"Bore on step plane","suppressed":false,"type":"cylinder","base":[10,-1,15],"axis":[0,1,0],"radius":"3","height":"32","operation":"cut"}
  ],"next_id":4,"next_component_color_index":0
}
