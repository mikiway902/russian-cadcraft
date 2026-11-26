{
  "format":"solidcraft/63",
  "format_pending":["bounding-solid-contents","freeform-chain-offsets","link-inherited-metadata","sheet-rule-material","sweep-path-across-sketches"],
  "name":"Trimmed shaft with an open curved restored chain","units":"mm","params":[],
  "features":[
    {"id":1,"name":"Round shaft","suppressed":false,"type":"cylinder","base":[0,0,0],"axis":[1,0,0],"radius":"15","height":"80","operation":"new_body","body_names":["OPEN-CURVED-SHAFT"]},
    {"id":2,"name":"Flat along shaft","suppressed":false,"type":"box","corner":[-1,-30,-30],"length":"82","width":"60","height":"20","operation":"cut"},
    {"id":3,"name":"Transverse through bore","suppressed":false,"type":"cylinder","base":[40,-20,0],"axis":[0,1,0],"radius":"4","height":"40","operation":"cut"}
  ],"next_id":4,"next_component_color_index":0
}
