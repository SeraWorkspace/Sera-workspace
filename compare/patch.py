import sys
from pathlib import Path

PAIRS = [
("""var FACE_CONTEXTS = [
  { antialias: true, depth: false, failIfMajorPerformanceCaveat: true },
  { antialias: false, depth: false }
];
""","""var FACE_CONTEXT = {
  antialias: true,
  depth: false,
  failIfMajorPerformanceCaveat: true
};
"""),
("""  this.smooth = gl.getContextAttributes().antialias;
""",""),
("""  var canvas = document.createElement("canvas");

  var gl = FACE_CONTEXTS.reduce(function (found, options) {
    return found || canvas.getContext("webgl", options);
  }, null);
""","""  var canvas = document.createElement("canvas");
  var gl = canvas.getContext("webgl", FACE_CONTEXT);
"""),
("""function plainAtRest() {
  var labeled = typeof ALWAYSLABEL !== "undefined" && ALWAYSLABEL;
  var hatched = typeof PAT !== "undefined" && PAT;

  return LODB > 1 && !labeled && !hatched;
}

function chooseBatch() {
  if (MOTION.faces <= FACES_IN_MOTION || !(MOTION.active || plainAtRest())) {
    return null;
  }

  var batch = faceBatch();

  return batch && (MOTION.active || batch.smooth) ? batch : null;
}
""","""function chooseBatch() {
  return MOTION.active && MOTION.faces > FACES_IN_MOTION ? faceBatch() || null : null;
}
"""),
("var MARKS=markCount(),LODB=MARKS>2500?2:(MARKS>500?1:0),QP=0,SLOW=0;",
 "var LODB=typeof BN!=='undefined'?(BN>2500?2:(BN>500?1:0)):0,QP=0,SLOW=0;"),
("fillFace(a,b,c,d,col,LODB>1?2:0);","fillFace(a,b,c,d,col,0);"),
]

pages = Path(sys.argv[1])
fixed = pages / "fixed"
fixed.mkdir(exist_ok=True)
count = 0

for path in (pages / "scene").glob("*.html"):
    html = path.read_text(encoding="utf-8")

    for before, after in PAIRS:
        assert html.count(before) == 1, (path.name, before[:60])
        html = html.replace(before, after)

    (fixed / path.name).write_bytes(html.encode("utf-8"))
    count += 1

print(count, "pages corrected")
