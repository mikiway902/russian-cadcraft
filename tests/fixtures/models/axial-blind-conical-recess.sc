{
  "format":"solidcraft/63",
  "format_pending":["bounding-solid-contents","freeform-chain-offsets","link-inherited-metadata","sheet-rule-material","sweep-path-across-sketches"],
  "name":"Blind bore with a conical bottom","units":"mm","params":[],
  "features":[
    {"id":1,"name":"Box","suppressed":false,"type":"box","corner":[-20,-15,-15],"length":"40","width":"30","height":"30","operation":"new_body","body_names":["BLIND-RECESS"]},
    {"id":2,"name":"Blind cylindrical recess","suppressed":false,"type":"cylinder","base":[0,-16,0],"axis":[0,1,0],"radius":"4","height":"12","operation":"cut"},
    {"id":3,"name":"Conical drill bottom","suppressed":false,"type":"cone","base":[0,-4,0],"axis":[0,1,0],"radius":"4","top_radius":"0","height":"4","operation":"cut"}
  ],"next_id":4,"next_component_color_index":0
}
