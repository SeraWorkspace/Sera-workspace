use super::content_id::ContentId;
use crate::plot::interaction::emphasis::EMPHASIS_JS;
use crate::plot::statistical::common::{escape_xml_s, push_b, push_f2, push_i, PALETTE};

fn js_esc(buf: &mut Vec<u8>, s: &str) {
    for ch in s.chars() {
        match ch {
            '\'' => push_b(buf, b"\\'"),
            '\\' => push_b(buf, b"\\\\"),
            '\n' => push_b(buf, b"\\n"),
            c => {
                let mut tmp = [0u8; 4];
                buf.extend_from_slice(c.encode_utf8(&mut tmp).as_bytes());
            }
        }
    }
}

#[cfg_attr(feature = "audit", crate::sera_audit(phase = Emit))]
pub(crate) fn render_3d_html_impl(
    mode: u8,
    title: &str,
    x: &[f64],
    y: &[f64],
    z: &[f64],
    axis_labels: (&str, &str, &str),
    colors: &[f64],
    color_labels: &[String],
    w: i32,
    h: i32,
    bg_color: Option<&str>,
    scene: &str,
    extra_js: &[u8],
) -> String {
    let n = x.len().min(y.len()).min(z.len());
    if n == 0 {
        return String::new();
    }

    let id = ContentId::new("scene")
        .whole(mode.into())
        .text(title)
        .numbers(x)
        .numbers(y)
        .numbers(z)
        .texts(&[axis_labels.0, axis_labels.1, axis_labels.2])
        .numbers(colors)
        .texts(color_labels)
        .whole(w as u64)
        .whole(h as u64)
        .text(bg_color.unwrap_or(""))
        .text(scene)
        .bytes(extra_js);
    let cid = format!("c3d{id}");

    let uc = !colors.is_empty() && colors.len() >= n;
    let (xl, yl, zl) = axis_labels;

    let cap = n * 40 + 24000;
    let mut buf: Vec<u8> = Vec::with_capacity(cap);

    let scene = crate::plot::scene3d::Scene3DVariant::from_str(scene).name();
    let (auto_cmap, auto_ccat, auto_bg) = match scene {
        "tower" | "radial" | "podium" => ("jet", true, None),
        _ => ("jet", false, None),
    };
    let bg = match bg_color {
        Some(c) if !c.is_empty() && c != "transparent" && c != "none" => c,
        _ => auto_bg.unwrap_or("transparent"),
    };

    push_b(
        &mut buf,
        b"<!DOCTYPE html><html><head><meta charset=\"utf-8\"><style>",
    );
    push_b(
        &mut buf,
        b"body{margin:0;background:transparent;display:flex;justify-content:center;padding:16px 0}",
    );
    push_b(&mut buf, b".c3w{position:relative;display:inline-block;user-select:none;cursor:grab;border-radius:12px;overflow:hidden;background:");
    buf.extend_from_slice(bg.as_bytes());
    push_b(&mut buf, b"}");
    push_b(&mut buf, b".c3w:active{cursor:grabbing}");
    push_b(&mut buf, b".c3x{position:absolute;top:8px;right:8px;z-index:101;width:28px;height:28px;border-radius:8px;border:none;cursor:pointer;display:none;align-items:center;justify-content:center;background:rgba(15,23,42,.55);color:#cbd5e1;opacity:.45;transition:opacity .15s,background .15s;font-size:14px}");
    push_b(&mut buf, b".c3x.v{display:flex}");
    push_b(&mut buf, b".c3x:hover{opacity:1;background:rgba(15,23,42,.85);color:#f1f5f9}");
    push_b(&mut buf, b".c3z{left:8px;right:auto}");
    push_b(
        &mut buf,
        b".c3t{position:absolute;z-index:99;pointer-events:none;opacity:0;",
    );
    push_b(
        &mut buf,
        b"transition:opacity .15s,transform .15s;transform:translateY(4px) scale(.97);",
    );
    push_b(
        &mut buf,
        b"background:rgba(11,14,24,.92);color:#f1f5f9;-webkit-backdrop-filter:blur(8px);backdrop-filter:blur(8px);",
    );
    push_b(&mut buf, b"font:12px -apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;border-radius:10px;");
    push_b(&mut buf, b"padding:10px 14px;min-width:140px;box-shadow:0 8px 24px rgba(0,0,0,.5),0 0 0 1px rgba(255,255,255,.08)}");
    push_b(&mut buf, b".c3t.v{opacity:1;transform:translateY(0) scale(1)}.c3t.p{pointer-events:auto;cursor:default}");
    push_b(
        &mut buf,
        b".c3t b{font-size:13px;display:block;margin-bottom:6px;color:#e2e8f0}",
    );
    push_b(
        &mut buf,
        b".c3t span{color:#64748b;margin-right:6px;font-size:11px}",
    );
    push_b(&mut buf, b".c3t .tv{color:#f8fafc;font-weight:600}");
    push_b(&mut buf, b"</style></head><body>");

    push_b(&mut buf, b"<div id=\"");
    buf.extend_from_slice(cid.as_bytes());
    push_b(&mut buf, b"\" class=\"c3w\" style=\"width:");
    push_i(&mut buf, w);
    push_b(&mut buf, b"px;max-width:100%;aspect-ratio:");
    push_i(&mut buf, w);
    push_b(&mut buf, b"/");
    push_i(&mut buf, h);
    push_b(&mut buf, b"\">");

    push_b(&mut buf, b"<canvas id=\"");
    buf.extend_from_slice(cid.as_bytes());
    push_b(&mut buf, b"c\" role=\"img\" aria-label=\"");
    let aria_title = if title.is_empty() { "3D chart".to_string() } else { escape_xml_s(title) };
    buf.extend_from_slice(aria_title.as_bytes());
    push_b(&mut buf, b"\" style=\"width:100%;height:100%\"></canvas>");

    push_b(&mut buf, b"<div id=\"");
    buf.extend_from_slice(cid.as_bytes());
    push_b(&mut buf, b"t\" class=\"c3t\"></div>");

    push_b(&mut buf, b"<button id=\"");
    buf.extend_from_slice(cid.as_bytes());
    push_b(&mut buf, b"x\" class=\"c3x\" title=\"Export PNG\">\xe2\xa4\x93</button>");

    push_b(&mut buf, b"<button id=\"");
    buf.extend_from_slice(cid.as_bytes());
    push_b(
        &mut buf,
        b"z\" class=\"c3x c3z\" title=\"Back\">\xe2\xac\x86</button></div>",
    );
    push_b(&mut buf, EMPHASIS_JS.script().as_bytes());

    push_b(&mut buf, b"<script>(function(){var W=");
    push_i(&mut buf, w);
    push_b(&mut buf, b",H=");
    push_i(&mut buf, h);
    push_b(&mut buf, b",cid='");
    buf.extend_from_slice(cid.as_bytes());
    push_b(&mut buf, b"',M=");
    push_i(&mut buf, mode as i32);
    push_b(&mut buf, b",BG='");
    buf.extend_from_slice(bg.as_bytes());
    push_b(&mut buf, b"',SCENE='");
    buf.extend_from_slice(scene.as_bytes());
    push_b(&mut buf, b"',CMAP='");
    buf.extend_from_slice(auto_cmap.as_bytes());
    push_b(&mut buf, b"',CCAT=");
    push_b(&mut buf, if auto_ccat { b"true" } else { b"false" });
    push_b(&mut buf, b";var X=[");
    for i in 0..n {
        if i > 0 {
            buf.push(b',');
        }
        push_f2(&mut buf, x[i]);
    }
    push_b(&mut buf, b"],Y=[");
    for i in 0..n {
        if i > 0 {
            buf.push(b',');
        }
        push_f2(&mut buf, y[i]);
    }
    push_b(&mut buf, b"],Z=[");
    for i in 0..n {
        if i > 0 {
            buf.push(b',');
        }
        push_f2(&mut buf, z[i]);
    }
    push_b(&mut buf, b"],C=[");
    if uc {
        for i in 0..n {
            if i > 0 {
                buf.push(b',');
            }
            push_i(&mut buf, colors[i].round() as i32);
        }
    }
    push_b(&mut buf, b"];");

    push_b(&mut buf, b"var PAL=[");
    let hx = b"0123456789abcdef";
    for (i, &c) in PALETTE.iter().enumerate() {
        if i > 0 {
            buf.push(b',');
        }
        push_b(&mut buf, b"'#");
        buf.extend_from_slice(&[
            hx[((c >> 20) & 0xf) as usize],
            hx[((c >> 16) & 0xf) as usize],
            hx[((c >> 12) & 0xf) as usize],
            hx[((c >> 8) & 0xf) as usize],
            hx[((c >> 4) & 0xf) as usize],
            hx[(c & 0xf) as usize],
        ]);
        buf.push(b'\'');
    }
    push_b(&mut buf, b"];");

    push_b(&mut buf, b"var CL=[");
    for (i, lbl) in color_labels.iter().enumerate() {
        if i > 0 {
            buf.push(b',');
        }
        buf.push(b'\'');
        js_esc(&mut buf, lbl);
        buf.push(b'\'');
    }
    push_b(&mut buf, b"];");

    push_b(&mut buf, b"var xl='");
    js_esc(&mut buf, xl);
    push_b(&mut buf, b"',yl='");
    js_esc(&mut buf, yl);
    push_b(&mut buf, b"',zl='");
    js_esc(&mut buf, zl);
    push_b(&mut buf, b"',ttl='");
    js_esc(&mut buf, title);
    push_b(&mut buf, b"';");

    if !extra_js.is_empty() {
        push_b(&mut buf, extra_js);
    }
    push_b(&mut buf, ENGINE_3D);

    push_b(&mut buf, b"})();</script></body></html>");

    unsafe { String::from_utf8_unchecked(buf) }
}

pub fn render_3d_html(
    mode: u8,
    title: &str,
    x: &[f64],
    y: &[f64],
    z: &[f64],
    axis_labels: (&str, &str, &str),
    colors: &[f64],
    color_labels: &[String],
    w: i32,
    h: i32,
    bg_color: Option<&str>,
    scene: &str,
) -> String {
    render_3d_html_impl(
        mode,
        title,
        x,
        y,
        z,
        axis_labels,
        colors,
        color_labels,
        w,
        h,
        bg_color,
        scene,
        b"",
    )
}

const ENGINE_3D: &[u8] = br##"
var N=X.length,uc=C.length>=N;
var xmn=1e18,xmx=-1e18,ymn=1e18,ymx=-1e18,zmn=1e18,zmx=-1e18;
for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;if(X[i]<xmn)xmn=X[i];if(X[i]>xmx)xmx=X[i];if(Y[i]<ymn)ymn=Y[i];if(Y[i]>ymx)ymx=Y[i];if(Z[i]<zmn)zmn=Z[i];if(Z[i]>zmx)zmx=Z[i];}
var xr=xmx-xmn||1,yr=ymx-ymn||1,zr=zmx-zmn||1;
var yaw=0.785,pitch=typeof IPITCH!=='undefined'?IPITCH:0.6,zoom=1.0,TAU=6.2832,fov=0.8;
var yaw0=yaw,pitch0=pitch,zoom0=1.0;zoom=zoom0;
var dg=false,lx=0,ly=0,mv=false,dwX=0,dwY=0,raf=0;
var cv=document.getElementById(cid+'c'),g=cv.getContext('2d'),wrap=document.getElementById(cid),tip=document.getElementById(cid+'t');
var dpr=window.devicePixelRatio||1;cv.width=W*dpr;cv.height=H*dpr;g.scale(dpr,dpr);
var pin=false,piI=-1,HV=-1,pp=[];
var FAST_SCENE=4,HOVER_PAUSE=[60,300],sceneCost=0,hoverTimer=0;
function hovered(i){
  if(HV===i)return;
  HV=i;
  clearTimeout(hoverTimer);
  if(sceneCost<FAST_SCENE)wake();
  else hoverTimer=setTimeout(wake,Math.min(HOVER_PAUSE[1],Math.max(HOVER_PAUSE[0],sceneCost*8)));
}
function hc(i,col){return i===HV&&window.__spEmphasis?window.__spEmphasis.tone(col):col;}
function hs(i){return i===HV&&window.__spEmphasis?window.__spEmphasis.growth():1;}
var AX='#f472b6',AY='#22d3ee',AZ='#fbbf24';
var autoR=false,velY=0,velP=0,panX=0,panY=0,keys={};
var fric=0.95,kSpd=0.03;
var zvState=null,zvHist=[],zvAnim=null;
var TC=null,SHOWLEG=false,LPOS='right',HIDDEN={},VIS=null,legHit=[],NOTITLE=false,NOAXES=false;
var CMAP=typeof CMAP!=='undefined'&&CMAP?CMAP:'jet',CCAT=typeof CCAT!=='undefined'?CCAT:false;
function recomputeVis(){VIS=new Array(N);for(var vi=0;vi<N;vi++){var vci=uc?C[vi]%PAL.length:vi%PAL.length;VIS[vi]=!HIDDEN[vci];}}
var _rc={};
var _glcv=null,_gl=null,_glP=null,_glB=null;
function hx2rgb(h){if(_rc[h])return _rc[h];var r=[parseInt(h.slice(1,3),16),parseInt(h.slice(3,5),16),parseInt(h.slice(5,7),16)];_rc[h]=r;return r;}
var CAM={ex:0,ey:0,ez:0,fx:0,fy:0,fz:0,rx:0,ry:0,ux:0,uy:0,uz:0,kx:1,ky:1,px:0,py:0};
function camSet(){
  var cp=Math.cos(pitch),ex=zoom*Math.cos(yaw)*cp,ey=zoom*Math.sin(yaw)*cp,ez=zoom*Math.sin(pitch);
  var fl=Math.sqrt(ex*ex+ey*ey+ez*ez),fx=-ex/fl,fy=-ey/fl,fz=-ez/fl;
  var rx=-fy,ry=fx,rl=Math.sqrt(rx*rx+ry*ry)||1e-6;rx/=rl;ry/=rl;
  var th=Math.tan(fov/2),asp=W/H;
  CAM.ex=ex;CAM.ey=ey;CAM.ez=ez;CAM.fx=fx;CAM.fy=fy;CAM.fz=fz;CAM.rx=rx;CAM.ry=ry;
  CAM.ux=-fz*ry;CAM.uy=fz*rx;CAM.uz=fx*ry-fy*rx;
  CAM.kx=1/(th*asp);CAM.ky=1/th;CAM.px=panX/sc;CAM.py=panY/sc;
}
function pj(px,py,pz){var dx=px-CAM.ex,dy=py-CAM.ey,dz=pz-CAM.ez,dp=dx*CAM.fx+dy*CAM.fy+dz*CAM.fz;if(dp<0.001)return null;return{x:(dx*CAM.rx+dy*CAM.ry)*CAM.kx/dp+CAM.px,y:(dx*CAM.ux+dy*CAM.uy+dz*CAM.uz)*CAM.ky/dp+CAM.py,d:dp};}
var LODB=typeof BN!=='undefined'?(BN>2500?2:(BN>500?1:0)):0,QP=0,SLOW=0;
function lod(){return Math.min(3,LODB+QP);}
function adapt(dt){if(dt>32){SLOW++;if(SLOW>=2&&QP<3-LODB){QP++;SLOW=0;}}else{SLOW=0;if(dt<9&&QP>0)QP--;}}
var FCC={},THX={};
function shadeCol(rgb,k){return 'rgb('+Math.max(0,Math.min(255,rgb[0]+k))+','+Math.max(0,Math.min(255,rgb[1]+k))+','+Math.max(0,Math.min(255,rgb[2]+k))+')';}
function faceCols(baseCol){var f=FCC[baseCol];if(f)return f;var rgb=hx2rgb(baseCol);f={top:shadeCol(rgb,45),front:shadeCol(rgb,0),right:shadeCol(rgb,-45),back:shadeCol(rgb,-14),left:shadeCol(rgb,-30),bottom:shadeCol(rgb,-60)};FCC[baseCol]=f;return f;}
function toneHexQ(t){var q=Math.round(Math.max(0,Math.min(1,t))*127),h=THX[q];if(!h){h=cmapHex(q/127,CMAP);THX[q]=h;}return h;}
var ZN={x0:-0.5,x1:0.5,y0:-0.5,y1:0.5,z0:-0.5,z1:0.5},TK={x0:-0.5,x1:0.5,y0:-0.5,y1:0.5,z0:-0.5,z1:0.5},cV=[];
function rebuildCorners(){cV=[[ZN.x0,ZN.y0,ZN.z0],[ZN.x1,ZN.y0,ZN.z0],[ZN.x1,ZN.y1,ZN.z0],[ZN.x0,ZN.y1,ZN.z0],[ZN.x0,ZN.y0,ZN.z1],[ZN.x1,ZN.y0,ZN.z1],[ZN.x1,ZN.y1,ZN.z1],[ZN.x0,ZN.y1,ZN.z1]];}
function zoneDiv(len){var m=Math.max(ZN.x1-ZN.x0,ZN.y1-ZN.y0,ZN.z1-ZN.z0);return Math.max(2,Math.round(10*len/m));}
function zoneAt(a,b,q,n){return a+(b-a)*q/n;}
function applyFit(){
  if(typeof BFIT==='undefined'||isEnvScene())return;
  var P=0.03,e=BFIT.ext;
  ZN={x0:-BFIT.lx/2-P,x1:BFIT.lx/2+P,y0:-BFIT.ly/2-P,y1:BFIT.ly/2+P,z0:-BFIT.dz/2,z1:BFIT.dz/2+P};
  TK={x0:-BFIT.dx/2,x1:BFIT.dx/2,y0:-BFIT.dy/2,y1:BFIT.dy/2,z0:-BFIT.dz/2,z1:BFIT.dz/2};
  xmn=e[0];xr=e[1]-e[0]||1;ymn=e[2];yr=e[3]-e[2]||1;zmn=e[4];zr=e[5]-e[4]||1;
  rebuildCorners();
  zoom0=Math.max(BFIT.zoom,frameZoom());zoom=zoom0;
}
function frameZoom(){
  var scl=Math.min(W,H)*0.34,lim=[W/2/scl*0.88,H/2/scl*0.82],lo=0.4,hi=24,px=panX,py=panY;
  sc=scl;panX=0;panY=0;
  for(var k=0;k<30;k++){
    var mid=(lo+hi)/2,ok=true;
    zoom=mid;camSet();
    for(var i=0;i<8&&ok;i++){var p=pj(cV[i][0],cV[i][1],cV[i][2]);ok=!!p&&Math.abs(p.x)<=lim[0]&&Math.abs(p.y)<=lim[1];}
    if(ok)hi=mid;else lo=mid;
  }
  panX=px;panY=py;
  return hi;
}
rebuildCorners();
applyFit();
if(M===17&&typeof BFIT==='undefined'&&!isEnvScene()){zoom0=Math.max(zoom0,frameZoom());zoom=zoom0;}
var cE=[[0,1],[1,2],[2,3],[3,0],[4,5],[5,6],[6,7],[7,4],[0,4],[1,5],[2,6],[3,7]];
function darkBg(b){
  if(b==='transparent'||b==='#0e1117')return true;
  return b.charAt(0)==='#'&&parseInt(b.slice(1,3),16)<60;
}
var isDark=darkBg(BG);
function drawBG(){
  g.clearRect(0,0,W,H);
  if(BG==='transparent')return;
  if(isDark){
    var gr=g.createRadialGradient(W*0.5,H*0.42,0,W*0.5,H*0.5,Math.max(W,H)*0.75);
    gr.addColorStop(0,'#131c2e');gr.addColorStop(0.55,'#0d1117');gr.addColorStop(1,'#060810');
    g.fillStyle=gr;g.fillRect(0,0,W,H);
    var n1=g.createRadialGradient(W*0.1,H*0.88,0,W*0.1,H*0.88,W*0.48);
    n1.addColorStop(0,'rgba(99,102,241,0.04)');n1.addColorStop(1,'rgba(0,0,0,0)');
    g.fillStyle=n1;g.fillRect(0,0,W,H);
    var n2=g.createRadialGradient(W*0.9,H*0.1,0,W*0.9,H*0.1,W*0.4);
    n2.addColorStop(0,'rgba(20,184,166,0.03)');n2.addColorStop(1,'rgba(0,0,0,0)');
    g.fillStyle=n2;g.fillRect(0,0,W,H);
  } else {
    g.fillStyle=BG;g.fillRect(0,0,W,H);
  }
}
function wireCol(strong){return isDark?('rgba(148,163,184,'+(strong?0.26:0.1)+')'):('rgba(0,0,0,'+(strong?0.13:0.05)+')');}
function strokePoly(pts,strong){
  g.strokeStyle=wireCol(strong);g.lineWidth=strong?0.85:0.55;
  g.beginPath();var started=false;
  for(var i=0;i<pts.length;i++){var p=pts[i];if(!p)continue;var sx=mx+p.x*sc,sy=my-p.y*sc;
    if(!started){g.moveTo(sx,sy);started=true;}else{g.lineTo(sx,sy);}}
  if(started)g.stroke();
}
function strokeSeg(p0,p1,strong){
  if(!p0||!p1)return;
  g.strokeStyle=wireCol(strong);g.lineWidth=strong?0.85:0.55;
  g.beginPath();g.moveTo(mx+p0.x*sc,my-p0.y*sc);g.lineTo(mx+p1.x*sc,my-p1.y*sc);g.stroke();
}
function drawFloor(mx,my,sc){
  var nx=zoneDiv(ZN.x1-ZN.x0),ny=zoneDiv(ZN.y1-ZN.y0);
  for(var q=0;q<=nx;q++){var f=zoneAt(ZN.x0,ZN.x1,q,nx);strokeSeg(pj(f,ZN.y0,ZN.z0),pj(f,ZN.y1,ZN.z0),q%5===0);}
  for(var w=0;w<=ny;w++){var h=zoneAt(ZN.y0,ZN.y1,w,ny);strokeSeg(pj(ZN.x0,h,ZN.z0),pj(ZN.x1,h,ZN.z0),w%5===0);}
  var c0=pj(ZN.x0,ZN.y0,ZN.z0),c1=pj(ZN.x1,ZN.y0,ZN.z0),c2=pj(ZN.x1,ZN.y1,ZN.z0),c3=pj(ZN.x0,ZN.y1,ZN.z0);
  if(c0&&c1&&c2&&c3){
    g.beginPath();g.moveTo(mx+c0.x*sc,my-c0.y*sc);g.lineTo(mx+c1.x*sc,my-c1.y*sc);g.lineTo(mx+c2.x*sc,my-c2.y*sc);g.lineTo(mx+c3.x*sc,my-c3.y*sc);g.closePath();
    var fg=g.createRadialGradient(mx,my,0,mx,my,sc*0.6*Math.max(ZN.x1-ZN.x0,ZN.y1-ZN.y0));
    fg.addColorStop(0,wireCol(false));
    fg.addColorStop(1,'rgba(0,0,0,0)');
    g.fillStyle=fg;g.fill();
  }
}
function drawWallQuad(c0,c1,c2,c3){
  if(c0&&c1&&c2&&c3){
    g.beginPath();g.moveTo(mx+c0.x*sc,my-c0.y*sc);g.lineTo(mx+c1.x*sc,my-c1.y*sc);g.lineTo(mx+c2.x*sc,my-c2.y*sc);g.lineTo(mx+c3.x*sc,my-c3.y*sc);g.closePath();
    g.fillStyle=isDark?'rgba(148,163,184,0.025)':'rgba(0,0,0,0.012)';g.fill();
  }
}
function drawBackWall(mx,my,sc){
  var nx=zoneDiv(ZN.x1-ZN.x0),nz=zoneDiv(ZN.z1-ZN.z0);
  for(var q=0;q<=nx;q++){var f=zoneAt(ZN.x0,ZN.x1,q,nx);strokeSeg(pj(f,ZN.y1,ZN.z0),pj(f,ZN.y1,ZN.z1),q%5===0);}
  for(var w=0;w<=nz;w++){var h=zoneAt(ZN.z0,ZN.z1,w,nz);strokeSeg(pj(ZN.x0,ZN.y1,h),pj(ZN.x1,ZN.y1,h),w%5===0);}
  drawWallQuad(pj(ZN.x0,ZN.y1,ZN.z0),pj(ZN.x1,ZN.y1,ZN.z0),pj(ZN.x1,ZN.y1,ZN.z1),pj(ZN.x0,ZN.y1,ZN.z1));
}
function drawSideWall(mx,my,sc){
  var ny=zoneDiv(ZN.y1-ZN.y0),nz=zoneDiv(ZN.z1-ZN.z0);
  for(var q=0;q<=ny;q++){var f=zoneAt(ZN.y0,ZN.y1,q,ny);strokeSeg(pj(ZN.x0,f,ZN.z0),pj(ZN.x0,f,ZN.z1),q%5===0);}
  for(var w=0;w<=nz;w++){var h=zoneAt(ZN.z0,ZN.z1,w,nz);strokeSeg(pj(ZN.x0,ZN.y0,h),pj(ZN.x0,ZN.y1,h),w%5===0);}
  drawWallQuad(pj(ZN.x0,ZN.y0,ZN.z0),pj(ZN.x0,ZN.y1,ZN.z0),pj(ZN.x0,ZN.y1,ZN.z1),pj(ZN.x0,ZN.y0,ZN.z1));
}
function drawEnvironment(){
  drawBackWall(mx,my,sc);
  drawSideWall(mx,my,sc);
  drawFloor(mx,my,sc);
  for(var e=0;e<12;e++){
    var a=cV[cE[e][0]],b=cV[cE[e][1]];
    strokeSeg(pj(a[0],a[1],a[2]),pj(b[0],b[1],b[2]),false);
  }
}
var CMAPS={
  jet:[[0,0,0,143],[0.25,0,255,255],[0.5,0,255,0],[0.75,255,255,0],[1,255,0,0]],
  viridis:[[0,68,1,84],[0.25,59,82,139],[0.5,33,145,140],[0.75,94,201,98],[1,253,231,37]],
  inferno:[[0,0,0,4],[0.25,87,16,110],[0.5,187,55,84],[0.75,249,142,9],[1,252,255,164]],
  mono:[[0,46,20,6],[0.3,138,53,15],[0.6,214,99,18],[0.8,247,147,30],[1,255,200,90]],
  cyber:[[0,8,247,222],[0.3,33,180,255],[0.6,130,90,255],[0.8,225,60,235],[1,255,30,170]],
  updown:[[0,239,68,68],[0.5,250,204,21],[1,34,197,94]],
  bullet:[[0,220,38,38],[0.1,217,119,6],[0.2,22,163,74],[0.3,71,85,105],[0.4,100,116,139],[0.5,148,163,184],[0.6,51,65,85],[0.7,56,189,248],[0.8,203,213,225],[0.9,250,204,21],[1,239,68,68]],
  dial:[[0,22,163,74],[0.1,217,119,6],[0.2,220,38,38],[0.3,100,116,139],[0.4,15,23,42],[0.5,56,189,248],[1,56,189,248]]
};
function cmap(t,name){
  var stops=CMAPS[name]||CMAPS.jet;
  t=Math.max(0,Math.min(1,t));
  for(var i=0;i<stops.length-1;i++){
    var a=stops[i],b=stops[i+1];
    if(t>=a[0]&&t<=b[0]){
      var f=(t-a[0])/(b[0]-a[0]||1);
      var r=Math.round(a[1]+(b[1]-a[1])*f),gg=Math.round(a[2]+(b[2]-a[2])*f),bl=Math.round(a[3]+(b[3]-a[3])*f);
      return [r,gg,bl];
    }
  }
  var last=stops[stops.length-1];
  return [last[1],last[2],last[3]];
}
function rgbHex(r,gr,b){return '#'+((1<<24)+(r<<16)+(gr<<8)+b).toString(16).slice(1);}
function cmapHex(t,name){var c=cmap(t,name);return rgbHex(c[0],c[1],c[2]);}
function arw(p0,p1,col){
  if(!p0||!p1)return;
  var sx0=mx+p0.x*sc,sy0=my-p0.y*sc,sx1=mx+p1.x*sc,sy1=my-p1.y*sc;
  g.strokeStyle=col;g.lineWidth=1.1;g.globalAlpha=0.55;
  g.beginPath();g.moveTo(sx0,sy0);g.lineTo(sx1,sy1);g.stroke();
  var an=Math.atan2(sy1-sy0,sx1-sx0),al=7;
  g.fillStyle=col;g.globalAlpha=0.7;g.beginPath();
  g.moveTo(sx1,sy1);g.lineTo(sx1-al*Math.cos(an-0.42),sy1-al*Math.sin(an-0.42));
  g.lineTo(sx1-al*Math.cos(an+0.42),sy1-al*Math.sin(an+0.42));
  g.closePath();g.fill();g.globalAlpha=1;
}
var mx,my,sc;
function idwAt(gx,gy,pnx,pny,pnz,vcnt){
  var wsum=0,zsum=0;
  for(var k=0;k<vcnt;k++){
    var dx=gx-pnx[k],dy=gy-pny[k],d2=dx*dx+dy*dy,w=1/(d2+0.0012);
    wsum+=w;zsum+=w*pnz[k];
  }
  return wsum>0?zsum/wsum:0;
}
function buildEnvironmentBars(pnx,pny,pnz,vcnt){
  var bars=[];
  if(SCENE==='radial'){
    var rings=12,wedges=36;
    for(var ri=0;ri<rings;ri++){
      var rad=0.05+ri/(rings-1)*0.44;
      var hd=(0.44/(rings-1))*0.46;
      for(var wi=0;wi<wedges;wi++){
        var ang=wi/wedges*TAU;
        var gx=Math.cos(ang)*rad,gy=Math.sin(ang)*rad;
        var raw=idwAt(gx,gy,pnx,pny,pnz,vcnt);
        var hw=Math.max(0.008,rad*TAU/wedges*0.42);
        bars.push({nx:gx,ny:gy,z0:-0.5,z1:raw-0.5,hw:hw,hd:Math.max(0.008,hd),nzc:raw});
      }
    }
  } else if(SCENE==='podium'){
    var res=26,levels=6;
    for(var iy=0;iy<res;iy++){
      for(var ix=0;ix<res;ix++){
        var gx2=ix/(res-1)-0.5,gy2=iy/(res-1)-0.5;
        var raw2=idwAt(gx2,gy2,pnx,pny,pnz,vcnt);
        var q=Math.round(raw2*levels)/levels;
        var hwp=0.5/res*0.94;
        bars.push({nx:gx2,ny:gy2,z0:-0.5,z1:q-0.5,hw:hwp,hd:hwp,nzc:q});
      }
    }
  } else {
    var res3=SCENE==='tower'?15:28;
    var hw3=SCENE==='tower'?(0.5/res3*0.6):(0.5/res3*0.92);
    for(var iy3=0;iy3<res3;iy3++){
      for(var ix3=0;ix3<res3;ix3++){
        var gx3=ix3/(res3-1)-0.5,gy3=iy3/(res3-1)-0.5;
        var raw3=idwAt(gx3,gy3,pnx,pny,pnz,vcnt);
        bars.push({nx:gx3,ny:gy3,z0:-0.5,z1:raw3-0.5,hw:hw3,hd:hw3,nzc:raw3});
      }
    }
  }
  return bars;
}
function drawContactShadow(nx,ny,hw,hd){
  if(SCENE!=='default'||lod()>0)return;
  var psh=pj(nx,ny,ZN.z0);
  if(!psh)return;
  g.save();
  g.globalAlpha=isDark?0.28:0.16;
  g.fillStyle='#000';
  g.beginPath();g.ellipse(mx+psh.x*sc,my-psh.y*sc+2,hw*sc*1.25,hd*sc*0.55,0,0,TAU);g.fill();
  g.restore();
}
function drawGlowCap(nx,ny,z1,hw,baseCol){
  if(lod()>0)return;
  var p=pj(nx,ny,z1);
  if(!p)return;
  var sx=mx+p.x*sc,sy=my-p.y*sc,r=Math.max(3,hw*sc*0.95);
  var rgb=hx2rgb(baseCol);
  var halo=g.createRadialGradient(sx,sy,0,sx,sy,r*3.4);
  halo.addColorStop(0,'rgba('+rgb[0]+','+rgb[1]+','+rgb[2]+',0.55)');
  halo.addColorStop(0.5,'rgba('+rgb[0]+','+rgb[1]+','+rgb[2]+',0.18)');
  halo.addColorStop(1,'rgba('+rgb[0]+','+rgb[1]+','+rgb[2]+',0)');
  g.fillStyle=halo;g.beginPath();g.arc(sx,sy,r*3.4,0,TAU);g.fill();
  g.fillStyle='rgba(255,255,255,0.92)';g.beginPath();g.arc(sx,sy,r*0.42,0,TAU);g.fill();
}
function fillFace(a,b,c,d,col,lv){
  if((a.x*b.y-b.x*a.y)+(b.x*c.y-c.x*b.y)+(c.x*d.y-d.x*c.y)+(d.x*a.y-a.x*d.y)>=0)return;
  g.beginPath();g.moveTo(mx+a.x*sc,my-a.y*sc);g.lineTo(mx+b.x*sc,my-b.y*sc);g.lineTo(mx+c.x*sc,my-c.y*sc);g.lineTo(mx+d.x*sc,my-d.y*sc);g.closePath();
  g.fillStyle=col;g.fill();
  if(lv<2){g.strokeStyle='rgba(0,0,0,0.18)';g.lineWidth=0.5;g.stroke();}
}
function drawCuboidBar(nx,ny,z0,z1,hw,hd,baseCol,e0,e1){
  var f0=e0===undefined?z0:e0,f1=e1===undefined?z1:e1;
  var a0=pj(nx-hw,ny-hd,z0),a1=pj(nx+hw,ny-hd,f0),a2=pj(nx+hw,ny+hd,f0),a3=pj(nx-hw,ny+hd,z0);
  var b0=pj(nx-hw,ny-hd,z1),b1=pj(nx+hw,ny-hd,f1),b2=pj(nx+hw,ny+hd,f1),b3=pj(nx-hw,ny+hd,z1);
  if(!a0||!a1||!a2||!a3||!b0||!b1||!b2||!b3)return;
  var lv=lod();
  if(Math.min(z0,f0)-ZN.z0<1e-6)drawContactShadow(nx,ny,hw,hd);
  var fc=faceCols(baseCol);
  fillFace(a0,a1,b1,b0,fc.front,lv);
  fillFace(a2,a3,b3,b2,fc.back,lv);
  fillFace(a1,a2,b2,b1,fc.right,lv);
  fillFace(a3,a0,b0,b3,fc.left,lv);
  fillFace(b0,b1,b2,b3,fc.top,lv);
  fillFace(a0,a3,a2,a1,fc.bottom,lv);
  if(SCENE==='default'&&e0===undefined){
    drawGlowCap(nx,ny,z1,Math.min(hw,hd),baseCol);
  }
}
function drawPyramidBar(nx,ny,z0,z1,hw,hd,baseCol,up){
  var baseZ=up?z0:z1,apexZ=up?z1:z0;
  var apex=pj(nx,ny,apexZ);
  var a0=pj(nx-hw,ny-hd,baseZ),a1=pj(nx+hw,ny-hd,baseZ),a2=pj(nx+hw,ny+hd,baseZ),a3=pj(nx-hw,ny+hd,baseZ);
  if(!apex||!a0||!a1||!a2||!a3)return;
  var lv=lod();
  var fc=faceCols(baseCol);
  fillFace(a0,a1,apex,apex,fc.front,lv);
  fillFace(a1,a2,apex,apex,fc.right,lv);
  fillFace(a2,a3,apex,apex,fc.back,lv);
  fillFace(a3,a0,apex,apex,fc.left,lv);
  fillFace(a0,a3,a2,a1,fc.bottom,lv);
}
function drawTowerBar(nx,ny,z0,z1,r,baseCol){
  var segs=10,topPts=[],botPts=[];
  for(var s=0;s<segs;s++){
    var a=s/segs*TAU;
    var px=nx+Math.cos(a)*r,py=ny+Math.sin(a)*r;
    var pt=pj(px,py,z1),pb=pj(px,py,z0);
    if(!pt||!pb)return;
    topPts.push(pt);botPts.push(pb);
  }
  drawContactShadow(nx,ny,r,r);
  var rgb=hx2rgb(baseCol);
  var topRgb=[Math.min(255,rgb[0]+55),Math.min(255,rgb[1]+55),Math.min(255,rgb[2]+55)];
  var sideRgb=[Math.max(0,rgb[0]-35),Math.max(0,rgb[1]-35),Math.max(0,rgb[2]-35)];
  g.beginPath();
  g.moveTo(mx+botPts[0].x*sc,my-botPts[0].y*sc);
  for(var i=1;i<segs;i++)g.lineTo(mx+botPts[i].x*sc,my-botPts[i].y*sc);
  for(var j=segs-1;j>=0;j--)g.lineTo(mx+topPts[j].x*sc,my-topPts[j].y*sc);
  g.closePath();
  g.fillStyle='rgb('+sideRgb[0]+','+sideRgb[1]+','+sideRgb[2]+')';g.fill();
  g.strokeStyle='rgba(0,0,0,0.15)';g.lineWidth=0.5;g.stroke();
  g.beginPath();
  g.moveTo(mx+topPts[0].x*sc,my-topPts[0].y*sc);
  for(var k=1;k<segs;k++)g.lineTo(mx+topPts[k].x*sc,my-topPts[k].y*sc);
  g.closePath();
  g.fillStyle='rgb('+topRgb[0]+','+topRgb[1]+','+topRgb[2]+')';g.fill();
  g.strokeStyle='rgba(0,0,0,0.15)';g.lineWidth=0.5;g.stroke();
  if(SCENE==='default'){
    drawGlowCap(nx,ny,z1,r,baseCol);
  }
}
function drawShapedBar(b,col){
  if(SCENE==='tower'){drawTowerBar(b.nx,b.ny,b.z0,b.z1,Math.max(b.hw,b.hd),col);}
  else{drawCuboidBar(b.nx,b.ny,b.z0,b.z1,b.hw,b.hd,col);}
}
function drawSortedBars(bars,colFn){
  var live=[];
  for(var i=0;i<bars.length;i++){
    var b=bars[i],pTop=pj(b.nx,b.ny,b.z1);
    if(!pTop)continue;
    b.d=pTop.d;b.px=mx+pTop.x*sc;b.py=my-pTop.y*sc;live.push(b);
  }
  live.sort(function(a,c){return c.d-a.d;});
  for(var k=0;k<live.length;k++){
    drawShapedBar(live[k],hc(live[k].i,colFn(live[k])));
    if(live[k].i!==undefined)pp.push({sx:live[k].px,sy:live[k].py,i:live[k].i,r:6});
  }
}
function isEnvScene(){return SCENE==='terrain'||SCENE==='tower'||SCENE==='radial'||SCENE==='podium';}
var BP=null,ENVB=null;
function prepBlocks(){
  var e=BFIT.ext,n=BN,hasEnd=typeof BEZ0!=='undefined',hasTone=typeof BCT!=='undefined';
  BP={nx:new Float64Array(n),ny:new Float64Array(n),z0:new Float64Array(n),z1:new Float64Array(n),e0:new Float64Array(n),e1:new Float64Array(n),hw:new Float64Array(n),hd:new Float64Array(n),col:new Array(n),dep:new Float64Array(n),ord:new Uint32Array(n),psx:new Float32Array(n),psy:new Float32Array(n),live:0,view:null};
  for(var j=0;j<n;j++){
    BP.nx[j]=(BX[j]-BFIT.cx)/BFIT.sx;BP.ny[j]=(BY[j]-BFIT.cy)/BFIT.sy;
    BP.z0[j]=(BZ0[j]-e[4])/BFIT.sz-BFIT.dz/2;BP.z1[j]=(BZ1[j]-e[4])/BFIT.sz-BFIT.dz/2;
    BP.e0[j]=hasEnd?(BEZ0[j]-e[4])/BFIT.sz-BFIT.dz/2:BP.z0[j];BP.e1[j]=hasEnd?(BEZ1[j]-e[4])/BFIT.sz-BFIT.dz/2:BP.z1[j];
    BP.hw[j]=BHW[j]/BFIT.sx;BP.hd[j]=BHD[j]/BFIT.sy;
    BP.col[j]=(hasTone&&BCT[j]>=0)?toneHexQ(BCT[j]):PAL[BCI[j]%PAL.length];
  }
}
function rBlocksFast(){
  if(!BP)prepBlocks();
  var n=BN,dep=BP.dep,ord=BP.ord,live=0,mxm=W*0.25,mym=H*0.25;
  for(var j=0;j<n;j++){
    if(HIDDEN[BCI[j]%PAL.length])continue;
    var p=pj(BP.nx[j],BP.ny[j],(BP.z1[j]+BP.e1[j])/2);
    if(!p)continue;
    var sx=mx+p.x*sc,sy=my-p.y*sc;
    if(sx<-mxm||sx>W+mxm||sy<-mym||sy>H+mym)continue;
    dep[j]=p.d;BP.psx[j]=sx;BP.psy[j]=sy;ord[live++]=j;
  }
  var view=ord.subarray(0,live);
  view.sort(function(a,c){return dep[c]-dep[a];});
  var alwaysLbl=typeof ALWAYSLABEL!=='undefined'&&ALWAYSLABEL&&typeof NM!=='undefined';
  var tipFrom=typeof ARTIP!=='undefined'?n-ARTIP:n;
  var dimmed=typeof BOP!=='undefined';
  for(var k=0;k<live;k++){
    var i=view[k];
    if(dimmed){g.save();g.globalAlpha=BOP;}
    if(i>=tipFrom)drawPyramidBar(BP.nx[i],BP.ny[i],BP.z0[i],BP.z1[i],BP.hw[i]*hs(i),BP.hd[i]*hs(i),hc(i,BP.col[i]),typeof BCT!=='undefined'&&BCT[i]>=0.75);
    else drawCuboidBar(BP.nx[i],BP.ny[i],BP.z0[i],BP.z1[i],BP.hw[i]*hs(i),BP.hd[i]*hs(i),hc(i,BP.col[i]),BP.e0[i],BP.e1[i]);
    if(dimmed)g.restore();
    if(alwaysLbl&&NM[i]!==undefined){
      g.save();g.font='600 9px -apple-system,sans-serif';g.textAlign='center';g.textBaseline='bottom';
      g.strokeStyle='rgba(15,23,42,0.9)';g.lineWidth=3;g.strokeText(NM[i],BP.psx[i],BP.psy[i]-6);
      g.fillStyle='#e2e8f0';g.fillText(NM[i],BP.psx[i],BP.psy[i]-6);
      g.restore();
    }
  }
  BP.live=live;BP.view=view;
  if(typeof TRKZ!=='undefined')drawTrendLine();
}
function drawTrendLine(){
  var e=BFIT.ext,pts=[];
  for(var i=0;i<TRKZ.length;i++){
    var tnz=(TRKZ[i]-e[4])/BFIT.sz-BFIT.dz/2;
    var p=pj(BP.nx[i],BP.ny[i],tnz);
    if(p)pts.push({sx:mx+p.x*sc,sy:my-p.y*sc});
  }
  if(pts.length<2)return;
  for(var pass=0;pass<2;pass++){
    g.save();g.globalAlpha=pass===0?0.3:1;g.lineJoin='round';g.lineCap='round';
    g.lineWidth=pass===0?7:2.4;g.strokeStyle=pass===0?'#ffffff':'#f59e0b';
    g.beginPath();g.moveTo(pts[0].sx,pts[0].sy);
    for(var k=1;k<pts.length;k++)g.lineTo(pts[k].sx,pts[k].sy);
    g.stroke();g.restore();
  }
  for(var k=0;k<pts.length;k++){
    g.beginPath();g.arc(pts[k].sx,pts[k].sy,4,0,TAU);g.fillStyle='#f59e0b';g.fill();
    g.strokeStyle='#fff';g.lineWidth=1.2;g.stroke();
  }
}
var FACES=[[0,1,5,4],[2,3,7,6],[1,2,6,5],[3,0,4,7],[4,5,6,7],[0,3,2,1]];
function inFace(face,at,ex,ey){
  var sign=0;
  for(var k=0;k<4;k++){
    var a=at[face[k]],b=at[face[(k+1)%4]];
    var side=(b[0]-a[0])*(ey-a[1])-(b[1]-a[1])*(ex-a[0]);
    if(side===0)continue;
    if(sign&&side*sign<0)return false;
    sign=side;
  }
  return sign!==0;
}
function covers(i,ex,ey){
  var x=BP.nx[i],y=BP.ny[i],w=BP.hw[i],h=BP.hd[i];
  var at=[[-1,-1,BP.z0[i]],[1,-1,BP.e0[i]],[1,1,BP.e0[i]],[-1,1,BP.z0[i]],[-1,-1,BP.z1[i]],[1,-1,BP.e1[i]],[1,1,BP.e1[i]],[-1,1,BP.z1[i]]].map(function(c){
    var p=pj(x+c[0]*w,y+c[1]*h,c[2]);
    return p?[mx+p.x*sc,my-p.y*sc]:null;
  });
  if(at.indexOf(null)>=0)return false;
  return FACES.some(function(face){return inFace(face,at,ex,ey);});
}
function frontBlock(ex,ey){
  for(var f=BP.live-1;f>=0;f--){if(covers(BP.view[f],ex,ey))return BP.view[f];}
  return -1;
}
function hitBlock(ex,ey){
  if(!BP||!BP.view)return -1;
  var front=frontBlock(ex,ey);
  if(front>=0)return front;
  var best=-1,bd=1e18,v=BP.view;
  for(var k=BP.live-1;k>=0;k--){var i=v[k],dx=BP.psx[i]-ex,dy=BP.psy[i]-ey,d2=dx*dx+dy*dy;if(d2<bd&&d2<256){bd=d2;best=i;}}
  if(best<0)return -1;
  var over=frontBlock(BP.psx[best],BP.psy[best]);
  return over<0||over===best?best:-1;
}
function rBarBlocks(mx,my,sc){
  var e=BFIT.ext;
  pp=[];
  if(isEnvScene()){
    if(!ENVB){
      var bxr=(e[1]-e[0])||1,byr=(e[3]-e[2])||1,bzr=(e[5]-e[4])||1;
      var pnx=new Float64Array(BN),pny=new Float64Array(BN),pnz=new Float64Array(BN);
      for(var ti=0;ti<BN;ti++){
        pnx[ti]=(BX[ti]-e[0])/bxr-0.5;pny[ti]=(BY[ti]-e[2])/byr-0.5;pnz[ti]=(BZ1[ti]-e[4])/bzr;
      }
      ENVB=buildEnvironmentBars(pnx,pny,pnz,BN);
    }
    drawSortedBars(ENVB,function(eb){return cmapHex(eb.nzc,CMAP);});
    return;
  }
  rBlocksFast();
}
function rEnvBars(mx,my,sc){
  pp=[];
  if(isEnvScene()){
    var pnx=new Float64Array(N),pny=new Float64Array(N),pnz=new Float64Array(N),vcnt=0;
    for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;
      pnx[vcnt]=(X[i]-xmn)/xr-0.5;pny[vcnt]=(Y[i]-ymn)/yr-0.5;pnz[vcnt]=(Z[i]-zmn)/zr;vcnt++;
    }
    var ebars=buildEnvironmentBars(pnx,pny,pnz,vcnt);
    drawSortedBars(ebars,function(eb){return cmapHex(eb.nzc,CMAP);});
    return;
  }
  var bars=[];
  var hw2=Math.max(0.012,Math.min(0.4,0.5/Math.sqrt(Math.max(1,N))*0.85));
  for(var i2=0;i2<N;i2++){if(VIS&&!VIS[i2])continue;
    var nx2=(X[i2]-xmn)/xr-0.5,ny2=(Y[i2]-ymn)/yr-0.5,nz2=(Z[i2]-zmn)/zr-0.5;
    bars.push({nx:nx2,ny:ny2,z0:-0.5,z1:nz2,hw:hw2,hd:hw2,nzc:nz2+0.5,i:i2,ci:uc?C[i2]%PAL.length:i2%PAL.length});
  }
  var live=[];
  for(var j=0;j<bars.length;j++){
    var b=bars[j],pTop=pj(b.nx,b.ny,b.z1);
    if(!pTop)continue;
    b.d=pTop.d;live.push(b);
  }
  live.sort(function(a,c){return c.d-a.d;});
  for(var k=0;k<live.length;k++){
    var lb=live[k];
    var bcol=CCAT&&lb.ci!==undefined?PAL[lb.ci]:cmapHex(lb.nzc,CMAP);
    drawShapedBar(lb,hc(lb.i,bcol));
    if(lb.i!==undefined){
      var pTop3=pj(lb.nx,lb.ny,lb.z1);
      if(pTop3)pp.push({sx:mx+pTop3.x*sc,sy:my-pTop3.y*sc,i:lb.i,r:6});
    }
  }
}
function rBb(mx,my,sc){
  var su=typeof S!=='undefined';
  var hollow=typeof HOLLOW!=='undefined'&&HOLLOW;
  var alwaysLbl=typeof ALWAYSLABEL!=='undefined'&&ALWAYSLABEL&&typeof NM!=='undefined';
  var pts=[];
  for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;
    var nx=(X[i]-xmn)/xr-0.5,ny=(Y[i]-ymn)/yr-0.5,nz=(Z[i]-zmn)/zr-0.5;
    var p=pj(nx,ny,nz);if(!p)continue;
    var sf=su&&S[i]!==undefined?S[i]:0.5;
    var wr=0.02+sf*0.09;
    var r=Math.max(2,Math.min(90,wr*CAM.kx*sc/p.d));
    pts.push({sx:mx+p.x*sc,sy:my-p.y*sc,d:p.d,ci:uc?C[i]%PAL.length:i%PAL.length,i:i,r:r});
  }
  pts.sort(function(a,b){return b.d-a.d;});
  var selSx=0,selSy=0,selR=0,selCol='';
  for(var j=0;j<pts.length;j++){
    var p=pts[j],r=p.r*hs(p.i);
    var col=hc(p.i,PAL[p.ci]),rgb=hx2rgb(col);
    g.globalAlpha=isDark?0.15:0.1;
    g.fillStyle='rgba(0,0,0,0.4)';g.beginPath();g.ellipse(p.sx+2,p.sy+r*0.5,r*1.3,r*0.35,0,0,TAU);g.fill();
    g.globalAlpha=1;
    if(hollow){
      g.lineWidth=Math.max(1.5,r*0.32);
      g.strokeStyle=col;
      g.beginPath();g.arc(p.sx,p.sy,r*0.78,0,TAU);g.stroke();
      g.fillStyle='rgba(255,255,255,0.3)';g.beginPath();g.arc(p.sx-r*0.2,p.sy-r*0.26,r*0.12,0,TAU);g.fill();
    } else {
      var lr2=Math.min(255,rgb[0]+80),lg2=Math.min(255,rgb[1]+80),lb2=Math.min(255,rgb[2]+80);
      var cg=g.createRadialGradient(p.sx-r*0.35,p.sy-r*0.35,r*0.05,p.sx,p.sy,r);
      cg.addColorStop(0,'rgba(255,255,255,0.92)');
      cg.addColorStop(0.15,'rgb('+lr2+','+lg2+','+lb2+')');
      cg.addColorStop(0.5,col);
      cg.addColorStop(0.85,'rgba('+Math.max(0,rgb[0]-40)+','+Math.max(0,rgb[1]-40)+','+Math.max(0,rgb[2]-40)+',0.9)');
      cg.addColorStop(1,'rgba('+Math.max(0,rgb[0]-70)+','+Math.max(0,rgb[1]-70)+','+Math.max(0,rgb[2]-70)+',0.6)');
      g.fillStyle=cg;g.beginPath();g.arc(p.sx,p.sy,r,0,TAU);g.fill();
      g.fillStyle='rgba(255,255,255,0.6)';g.beginPath();g.arc(p.sx-r*0.3,p.sy-r*0.35,r*0.2,0,TAU);g.fill();
      g.fillStyle='rgba(255,255,255,0.25)';g.beginPath();g.arc(p.sx-r*0.15,p.sy-r*0.2,r*0.35,0,TAU);g.fill();
    }
    if(alwaysLbl&&NM[p.i]!==undefined){
      g.save();g.font='600 10px -apple-system,sans-serif';g.textAlign='center';g.textBaseline='bottom';
      g.strokeStyle='rgba(15,23,42,0.9)';g.lineWidth=3;g.strokeText(NM[p.i],p.sx,p.sy-r-5);
      g.fillStyle='#e2e8f0';g.fillText(NM[p.i],p.sx,p.sy-r-5);
      g.restore();
    }
    pp.push({sx:p.sx,sy:p.sy,i:p.i,r:r});
    if(p.i===piI){selSx=p.sx;selSy=p.sy;selR=r;selCol=col;}
  }
  if(piI>=0&&selCol)drawHalo(selSx,selSy,selR,selCol);
}
function R(){
  drawBG();
  mx=W/2;my=H/2;sc=Math.min(W,H)*0.34;camSet();
  if(ttl&&!NOTITLE){
    g.textAlign='center';g.textBaseline='top';
    g.font='600 15px -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif';
    g.fillStyle=TC||(isDark?'#ffffff':'#1f2937');
    g.fillText(ttl,W/2,10);
  }
  drawEnvironment();
  var noAxes=M===12||M===15||M===20||NOAXES;
  if(!noAxes){
  var or=pj(ZN.x0,ZN.y0,ZN.z0);
  arw(or,pj(ZN.x1+0.06,ZN.y0,ZN.z0),AX);arw(or,pj(ZN.x0,ZN.y1+0.06,ZN.z0),AY);arw(or,pj(ZN.x0,ZN.y0,ZN.z1+0.06),AZ);
  g.font='8.5px -apple-system,sans-serif';
  for(var k=0;k<=4;k++){var f=k/4;
    var ax0=pj(zoneAt(TK.x0,TK.x1,k,4),ZN.y0,ZN.z0);if(ax0){g.textAlign='center';g.textBaseline='top';g.fillStyle=isDark?'rgba(244,114,182,0.55)':'#6b7280';g.fillText((xmn+xr*f).toFixed(1),mx+ax0.x*sc,my-ax0.y*sc+5);}
    var ay0=pj(ZN.x1,zoneAt(TK.y0,TK.y1,k,4),ZN.z0);if(ay0){g.textAlign='center';g.textBaseline='top';g.fillStyle=isDark?'rgba(34,211,238,0.55)':'#6b7280';g.fillText((ymn+yr*f).toFixed(1),mx+ay0.x*sc,my-ay0.y*sc+5);}
    var az0=pj(ZN.x1,ZN.y0,zoneAt(TK.z0,TK.z1,k,4));if(az0){g.textAlign='left';g.textBaseline='middle';g.fillStyle=isDark?'rgba(251,191,36,0.55)':'#6b7280';g.fillText((zmn+zr*f).toFixed(1),mx+az0.x*sc+6,my-az0.y*sc);}
  }
  g.font='700 10.5px -apple-system,sans-serif';
  var lp=pj((ZN.x0+ZN.x1)/2,ZN.y0,ZN.z0);if(lp){g.textAlign='center';g.textBaseline='top';g.fillStyle=AX;g.fillText(xl,mx+lp.x*sc,my-lp.y*sc+17);}
  lp=pj(ZN.x1,(ZN.y0+ZN.y1)/2,ZN.z0);if(lp){g.textAlign='center';g.textBaseline='top';g.fillStyle=AY;g.fillText(yl,mx+lp.x*sc,my-lp.y*sc+17);}
  lp=pj(ZN.x0,ZN.y0,(ZN.z0+ZN.z1)/2);if(lp){g.textAlign='right';g.textBaseline='middle';g.fillStyle=AZ;g.fillText(zl,mx+lp.x*sc-10,my-lp.y*sc);}
  }
  pp=[];
  if(typeof BN!=='undefined'){rBarBlocks(mx,my,sc);}
  else if(SCENE==='terrain'||SCENE==='tower'||SCENE==='radial'||SCENE==='podium'){rEnvBars(mx,my,sc);}
  else if(M===0)rSgl(mx,my,sc);else if(M===1)rB(mx,my,sc);else if(M===2)rL(mx,my,sc);else if(M===3)rRdr(mx,my,sc);else if(M===4)rLol(mx,my,sc);else if(M===5)rKde(mx,my,sc);else if(M===6)rRdg(mx,my,sc);else if(M===8)rVio(mx,my,sc);else if(M===9)rHm(mx,my,sc);else if(M===10)rCd(mx,my,sc);else if(M===11)rDu(mx,my,sc);else if(M===12)rFn(mx,my,sc);else if(M===14)rStk(mx,my,sc);else if(M===15)rGlb(mx,my,sc);else if(M===16)rBb(mx,my,sc);else if(M===17)rMesh(mx,my,sc);else if(M===18)rWc(mx,my,sc);else if(M===19)rWedgeMesh(mx,my,sc);else if(M===20)rFlatMap(mx,my,sc);
  drawLgd();
  g.font='9.5px -apple-system,sans-serif';g.fillStyle=isDark?'rgba(100,116,139,0.4)':'rgba(0,0,0,0.18)';
  g.textAlign='center';g.textBaseline='bottom';
  g.fillText('drag \xb7 scroll \xb7 dblclick reset \xb7 WASD/arrows \xb7 Q/E zoom \xb7 Space=auto \xb7 shift+drag=pan',W/2,H-5);
  if(autoR){g.fillStyle='#6366F1';g.globalAlpha=0.55;g.fillText('\u27f3 auto',W-45,H-5);g.globalAlpha=1;}
}
function drawLgd(){
  legHit=[];
  if(CL.length===0||!SHOWLEG)return;
  var lh=CL.length*22+16,lw=140;
  var lx2,ly2;
  if(LPOS==='left'){lx2=16;ly2=36;}
  else if(LPOS==='top'){lx2=W/2-lw/2;ly2=36;}
  else if(LPOS==='bottom'){lx2=W/2-lw/2;ly2=H-lh-16;}
  else{lx2=W-150;ly2=36;}
  g.save();
  g.fillStyle=isDark?'rgba(14,18,30,0.88)':'rgba(249,250,251,0.94)';
  var lr=8;g.beginPath();
  g.moveTo(lx2-6+lr,ly2-6);g.arcTo(lx2-6+lw,ly2-6,lx2-6+lw,ly2-6+lh,lr);
  g.arcTo(lx2-6+lw,ly2-6+lh,lx2-6,ly2-6+lh,lr);g.arcTo(lx2-6,ly2-6+lh,lx2-6,ly2-6,lr);
  g.arcTo(lx2-6,ly2-6,lx2-6+lw,ly2-6,lr);g.closePath();g.fill();
  g.strokeStyle=isDark?'rgba(255,255,255,0.07)':'rgba(0,0,0,0.06)';g.lineWidth=1;g.stroke();
  g.restore();
  g.font='11px -apple-system,sans-serif';g.textBaseline='middle';g.textAlign='left';
  for(var li=0;li<CL.length;li++){
    var cy2=ly2+7+li*22,col=PAL[li%PAL.length],dimmed=!!HIDDEN[li];
    g.globalAlpha=dimmed?0.35:1;
    g.fillStyle=col;g.beginPath();g.arc(lx2+9,cy2,5,0,TAU);g.fill();
    g.fillStyle='rgba(255,255,255,0.5)';g.beginPath();g.arc(lx2+7.5,cy2-1.5,1.8,0,TAU);g.fill();
    g.fillStyle=isDark?'#e2e8f0':'#374151';g.fillText(CL[li],lx2+20,cy2);
    g.globalAlpha=1;
    legHit.push({x0:lx2-6,y0:ly2-6+li*22,x1:lx2-6+lw,y1:ly2-6+(li+1)*22,ci:li});
  }
}
function drawHalo(sx,sy,r,col){
  var rgb=hx2rgb(col);
  var og=g.createRadialGradient(sx,sy,r*0.8,sx,sy,r*3.2);
  og.addColorStop(0,'rgba('+rgb[0]+','+rgb[1]+','+rgb[2]+',0.35)');
  og.addColorStop(1,'rgba('+rgb[0]+','+rgb[1]+','+rgb[2]+',0)');
  g.fillStyle=og;g.beginPath();g.arc(sx,sy,r*3.2,0,TAU);g.fill();
  g.strokeStyle='rgba(255,255,255,0.75)';g.lineWidth=1.5;
  g.beginPath();g.arc(sx,sy,r+2.5,0,TAU);g.stroke();
}
function rS(mx,my,sc){
  var pts=[];
  for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;
    var nx=(X[i]-xmn)/xr-0.5,ny=(Y[i]-ymn)/yr-0.5,nz=(Z[i]-zmn)/zr-0.5;
    var p=pj(nx,ny,nz);if(!p)continue;
    pts.push({sx:mx+p.x*sc,sy:my-p.y*sc,d:p.d,ci:uc?C[i]%PAL.length:i%PAL.length,i:i,nz:nz});
  }
  pts.sort(function(a,b){return a.d-b.d;});
  var dlo=pts.length?pts[0].d:1,dhi=pts.length?pts[pts.length-1].d:2,dr=dhi-dlo||1;
  var selSx=0,selSy=0,selR=0,selCol='';
  for(var j=0;j<pts.length;j++){
    var p=pts[j],dn=(p.d-dlo)/dr,r=Math.max(4,Math.min(12,10-dn*6))*hs(p.i);
    var col=hc(p.i,PAL[p.ci]),rgb=hx2rgb(col);
    var lr2=Math.min(255,rgb[0]+70),lg2=Math.min(255,rgb[1]+70),lb2=Math.min(255,rgb[2]+70);
    g.globalAlpha=isDark?0.12:0.08;
    g.fillStyle='rgba(0,0,0,0.5)';g.beginPath();g.ellipse(p.sx+1.5,p.sy+r*0.4,r*1.2,r*0.3,0,0,TAU);g.fill();
    g.globalAlpha=1;
    var cg=g.createRadialGradient(p.sx-r*0.3,p.sy-r*0.3,0,p.sx,p.sy,r);
    cg.addColorStop(0,'rgb('+lr2+','+lg2+','+lb2+')');
    cg.addColorStop(0.5,col);
    cg.addColorStop(1,'rgba('+Math.max(0,rgb[0]-30)+','+Math.max(0,rgb[1]-30)+','+Math.max(0,rgb[2]-30)+',0.8)');
    g.fillStyle=cg;g.beginPath();g.arc(p.sx,p.sy,r,0,TAU);g.fill();
    g.fillStyle='rgba(255,255,255,0.55)';g.beginPath();g.arc(p.sx-r*0.28,p.sy-r*0.28,r*0.25,0,TAU);g.fill();
    g.strokeStyle='rgba(255,255,255,0.1)';g.lineWidth=0.5;g.beginPath();g.arc(p.sx,p.sy,r,0,TAU);g.stroke();
    pp.push({sx:p.sx,sy:p.sy,i:p.i,r:r});
    if(p.i===piI){selSx=p.sx;selSy=p.sy;selR=r;selCol=col;}
  }
  if(piI>=0&&selCol)drawHalo(selSx,selSy,selR,selCol);
}
function _iGL(){
  if(_glcv)return _gl!=null;
  _glcv=document.createElement('canvas');
  _glcv.width=W*dpr;_glcv.height=H*dpr;
  var gl=_glcv.getContext('webgl',{alpha:true,antialias:false,premultipliedAlpha:false})||_glcv.getContext('experimental-webgl',{alpha:true,premultipliedAlpha:false});
  if(!gl)return false;
  var vs=gl.createShader(gl.VERTEX_SHADER);
  gl.shaderSource(vs,'attribute vec3 aP,aC;uniform vec3 uE,uF,uR,uU;uniform float uT,uA,uSX,uSY,uPS;uniform vec2 uPN;varying vec3 vC;void main(){vec3 d=aP-uE;float dp=dot(d,uF);if(dp<0.001){gl_Position=vec4(0,0,9,1);gl_PointSize=1.;vC=aC;return;}float cx=dot(d,uR);float cy=dot(d,uU);float nx=(cx/(dp*uT*uA)+uPN.x)*uSX;float ny=(cy/(dp*uT)+uPN.y)*uSY;gl_Position=vec4(nx,ny,0.,1.);gl_PointSize=clamp(uPS/dp,1.5,20.);vC=aC;}');
  gl.compileShader(vs);
  var fs=gl.createShader(gl.FRAGMENT_SHADER);
  gl.shaderSource(fs,'precision mediump float;varying vec3 vC;void main(){vec2 c=gl_PointCoord-0.5;float d=length(c);float edge=smoothstep(0.5,0.42,d);if(edge<0.001)discard;float h=max(0.,1.-d*2.);gl_FragColor=vec4(vC+vec3(0.22*h*h),edge*(0.88+0.12*h));}');
  gl.compileShader(fs);
  var prog=gl.createProgram();gl.attachShader(prog,vs);gl.attachShader(prog,fs);gl.linkProgram(prog);
  if(!gl.getProgramParameter(prog,gl.LINK_STATUS))return false;
  _gl=gl;_glP=prog;
  var pos=new Float32Array(N*3),col=new Float32Array(N*3);
  for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;
    pos[i*3]=(X[i]-xmn)/xr-0.5;pos[i*3+1]=(Y[i]-ymn)/yr-0.5;pos[i*3+2]=(Z[i]-zmn)/zr-0.5;
    var ci=(uc?C[i]:i)%PAL.length,rgb=hx2rgb(PAL[ci]);
    col[i*3]=rgb[0]/255;col[i*3+1]=rgb[1]/255;col[i*3+2]=rgb[2]/255;
  }
  var pb=gl.createBuffer();gl.bindBuffer(gl.ARRAY_BUFFER,pb);gl.bufferData(gl.ARRAY_BUFFER,pos,gl.STATIC_DRAW);
  var cb=gl.createBuffer();gl.bindBuffer(gl.ARRAY_BUFFER,cb);gl.bufferData(gl.ARRAY_BUFFER,col,gl.STATIC_DRAW);
  _glB={pb:pb,cb:cb,aP:gl.getAttribLocation(prog,'aP'),aC:gl.getAttribLocation(prog,'aC'),
    uE:gl.getUniformLocation(prog,'uE'),uF:gl.getUniformLocation(prog,'uF'),
    uR:gl.getUniformLocation(prog,'uR'),uU:gl.getUniformLocation(prog,'uU'),
    uT:gl.getUniformLocation(prog,'uT'),uA:gl.getUniformLocation(prog,'uA'),
    uSX:gl.getUniformLocation(prog,'uSX'),uSY:gl.getUniformLocation(prog,'uSY'),
    uPS:gl.getUniformLocation(prog,'uPS'),uPN:gl.getUniformLocation(prog,'uPN')};
  return true;
}
function rSgl(mx,my,sc){
  if(!_iGL()){rS(mx,my,sc);return;}
  var gl=_gl,b=_glB;
  gl.viewport(0,0,W*dpr,H*dpr);gl.clearColor(0,0,0,0);gl.clear(gl.COLOR_BUFFER_BIT);
  gl.enable(gl.BLEND);gl.blendFunc(gl.SRC_ALPHA,gl.ONE_MINUS_SRC_ALPHA);
  gl.useProgram(_glP);
  var ex=zoom*Math.cos(yaw)*Math.cos(pitch),ey=zoom*Math.sin(yaw)*Math.cos(pitch),ez=zoom*Math.sin(pitch);
  var fl=Math.sqrt(ex*ex+ey*ey+ez*ez)||1;
  var fx=-ex/fl,fy=-ey/fl,fz=-ez/fl;
  var rx=-fy,ry=fx,rz=0,rl=Math.sqrt(rx*rx+ry*ry)||1e-6;rx/=rl;ry/=rl;
  var ux=fy*rz-fz*ry,uy=fz*rx-fx*rz,uz=fx*ry-fy*rx;
  gl.uniform3f(b.uE,ex,ey,ez);gl.uniform3f(b.uF,fx,fy,fz);
  gl.uniform3f(b.uR,rx,ry,0);gl.uniform3f(b.uU,ux,uy,uz);
  gl.uniform1f(b.uT,Math.tan(fov/2));gl.uniform1f(b.uA,W/H);
  gl.uniform1f(b.uSX,2*sc/W);gl.uniform1f(b.uSY,2*sc/H);
  gl.uniform1f(b.uPS,9*dpr);gl.uniform2f(b.uPN,panX/sc,panY/sc);
  gl.bindBuffer(gl.ARRAY_BUFFER,b.pb);gl.enableVertexAttribArray(b.aP);gl.vertexAttribPointer(b.aP,3,gl.FLOAT,false,0,0);
  gl.bindBuffer(gl.ARRAY_BUFFER,b.cb);gl.enableVertexAttribArray(b.aC);gl.vertexAttribPointer(b.aC,3,gl.FLOAT,false,0,0);
  gl.drawArrays(gl.POINTS,0,N);
  g.save();g.globalCompositeOperation='source-over';g.drawImage(_glcv,0,0,W,H);g.restore();
  if(HV>=0&&(!VIS||VIS[HV])){
    var q=glSpot(HV);
    if(q){g.fillStyle=hc(HV,PAL[(uc?C[HV]:HV)%PAL.length]);g.beginPath();g.arc(q.sx,q.sy,q.r*hs(HV),0,TAU);g.fill();}
  }
}
function glSpot(i){
  var p=pj((X[i]-xmn)/xr-0.5,(Y[i]-ymn)/yr-0.5,(Z[i]-zmn)/zr-0.5);
  return p&&{sx:mx+p.x*sc,sy:my-p.y*sc,i:i,r:Math.max(1.5,Math.min(20,9*dpr/p.d))/dpr/2};
}
function glSpots(){
  for(var i=0;i<N;i++){
    if(VIS&&!VIS[i])continue;
    var q=glSpot(i);if(q)pp.push(q);
  }
}
function rB(mx,my,sc){
  var bars=[],hw=Math.max(0.012,Math.min(0.4,0.5/Math.sqrt(Math.max(1,N))*0.85));
  for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;
    var nx=(X[i]-xmn)/xr-0.5,ny=(Y[i]-ymn)/yr-0.5,nz=(Z[i]-zmn)/zr-0.5;
    var pt=pj(nx,ny,nz);if(!pt)continue;
    bars.push({nx:nx,ny:ny,z1:nz,d:pt.d,ci:uc?C[i]%PAL.length:i%PAL.length,i:i});
  }
  bars.sort(function(a,b){return b.d-a.d;});
  pp=[];var selB=null;
  for(var j=0;j<bars.length;j++){
    var b=bars[j];
    drawCuboidBar(b.nx,b.ny,-0.5,b.z1,hw*hs(b.i),hw*hs(b.i),hc(b.i,PAL[b.ci]));
    var pt2=pj(b.nx,b.ny,b.z1);
    if(pt2){pp.push({sx:mx+pt2.x*sc,sy:my-pt2.y*sc,i:b.i,r:6});if(b.i===piI)selB={sx:mx+pt2.x*sc,sy:my-pt2.y*sc};}
  }
  if(piI>=0&&selB)drawHalo(selB.sx,selB.sy,4,PAL[0]);
}
function rL(mx,my,sc){
  var pts=[];
  for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;
    var nx=(X[i]-xmn)/xr-0.5,ny=(Y[i]-ymn)/yr-0.5,nz=(Z[i]-zmn)/zr-0.5;
    var p=pj(nx,ny,nz);if(!p)continue;
    pts.push({sx:mx+p.x*sc,sy:my-p.y*sc,d:p.d,ci:uc?C[i]%PAL.length:0,i:i});
  }
  if(pts.length<2){
    if(pts.length===1)pp.push({sx:pts[0].sx,sy:pts[0].sy,i:pts[0].i,r:5});
    return;
  }
  for(var pass=0;pass<2;pass++){
    var lw2=pass===0?5:2,al=pass===0?0.18:1;
    g.save();g.globalAlpha=al;g.lineJoin='round';g.lineCap='round';g.lineWidth=lw2;
    for(var j=1;j<pts.length;j++){
      var p0=pts[j-1],p1=pts[j];
      var r0=hx2rgb(PAL[p0.ci]),r1=hx2rgb(PAL[p1.ci]);
      var bo=pass===1?45:0;
      var lg2=g.createLinearGradient(p0.sx,p0.sy,p1.sx,p1.sy);
      lg2.addColorStop(0,'rgba('+Math.min(255,r0[0]+bo)+','+Math.min(255,r0[1]+bo)+','+Math.min(255,r0[2]+bo)+',1)');
      lg2.addColorStop(1,'rgba('+Math.min(255,r1[0]+bo)+','+Math.min(255,r1[1]+bo)+','+Math.min(255,r1[2]+bo)+',1)');
      g.strokeStyle=lg2;g.beginPath();g.moveTo(p0.sx,p0.sy);g.lineTo(p1.sx,p1.sy);g.stroke();
    }
    g.restore();
  }
  var selP=null;
  for(var j=0;j<pts.length;j++){
    var p=pts[j],col=hc(p.i,PAL[p.ci]),rgb=hx2rgb(col),r=4.5*hs(p.i);
    var lr2=Math.min(255,rgb[0]+70),lg3=Math.min(255,rgb[1]+70),lb2=Math.min(255,rgb[2]+70);
    g.fillStyle='rgb('+lr2+','+lg3+','+lb2+')';g.beginPath();g.arc(p.sx,p.sy,r,0,TAU);g.fill();
    g.fillStyle='rgba(255,255,255,0.52)';g.beginPath();g.arc(p.sx-r*0.28,p.sy-r*0.28,r*0.28,0,TAU);g.fill();
    pp.push({sx:p.sx,sy:p.sy,i:p.i,r:r});
    if(p.i===piI){selP=p;}
  }
  if(piI>=0&&selP)drawHalo(selP.sx,selP.sy,4.5,PAL[selP.ci]);
}
function rRdr(mx,my,sc){
  var rvEarly=typeof RVAR==='undefined'?'basic':RVAR;
  var groups={};
  for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;var ci=uc?C[i]%PAL.length:0;if(!groups[ci])groups[ci]=[];groups[ci].push(i);}
  var gkeys=Object.keys(groups).sort(function(a,b){return parseInt(a)-parseInt(b);});
  for(var gi=0;gi<gkeys.length;gi++){
    var ci=parseInt(gkeys[gi]),idxs=groups[ci];
    if(rvEarly!=='band')idxs.sort(function(a,b){return Math.atan2(Z[a],X[a])-Math.atan2(Z[b],X[b]);});
    var col=hc(idxs.indexOf(HV)<0?-2:HV,PAL[ci%PAL.length]),rgb=hx2rgb(col);
    var pts2d=[],bpts=[];
    for(var k=0;k<idxs.length;k++){
      var ii=idxs[k];
      var rg=typeof RG==='undefined'?1:RG;
      var effY=Y[ii]*rg;
      var nx=(X[ii]-xmn)/xr-0.5,ny=(effY-ymn)/yr-0.5,nz=(Z[ii]-zmn)/zr-0.5;
      var p=pj(nx,ny,nz);if(p)pts2d.push({sx:mx+p.x*sc,sy:my-p.y*sc,d:p.d,ii:ii});
      var pb=pj(nx,-0.5,nz);if(pb)bpts.push({sx:mx+pb.x*sc,sy:my-pb.y*sc});
    }
    if(pts2d.length<3)continue;
    if(bpts.length===pts2d.length){
      g.globalAlpha=0.06;g.beginPath();g.moveTo(bpts[0].sx,bpts[0].sy);
      for(var k=1;k<bpts.length;k++)g.lineTo(bpts[k].sx,bpts[k].sy);
      g.closePath();g.fillStyle=col;g.fill();g.globalAlpha=1;
      for(var k=0;k<pts2d.length;k++){
        g.strokeStyle='rgba('+rgb[0]+','+rgb[1]+','+rgb[2]+',0.18)';g.lineWidth=1;
        g.beginPath();g.moveTo(bpts[k].sx,bpts[k].sy);g.lineTo(pts2d[k].sx,pts2d[k].sy);g.stroke();
      }
    }
    var lr2=Math.min(255,rgb[0]+40),lg2=Math.min(255,rgb[1]+40),lb2=Math.min(255,rgb[2]+40);
    var rv=rvEarly;
    var doFill=rv!=='lines'&&rv!=='dashed'&&rv!=='markers';
    var heavy=rv==='filled';
    var doStroke=rv!=='filled';
    var dashed=rv==='dashed';
    var faded=rv==='markers';
    var dotMode=rv==='filled'?0:(rv==='markers'?2:1);
    g.beginPath();g.moveTo(pts2d[0].sx,pts2d[0].sy);
    for(var k=1;k<pts2d.length;k++)g.lineTo(pts2d[k].sx,pts2d[k].sy);
    g.closePath();
    if(doFill){
      var minY2=1e9,maxY2=-1e9;for(var k=0;k<pts2d.length;k++){if(pts2d[k].sy<minY2)minY2=pts2d[k].sy;if(pts2d[k].sy>maxY2)maxY2=pts2d[k].sy;}
      var fg=g.createLinearGradient(0,minY2,0,maxY2);
      var fa0=heavy?0.55:0.38,fa1=heavy?0.3:0.12;
      fg.addColorStop(0,'rgba('+lr2+','+lg2+','+lb2+','+fa0+')');
      fg.addColorStop(1,'rgba('+rgb[0]+','+rgb[1]+','+rgb[2]+','+fa1+')');
      g.fillStyle=fg;g.fill();
    }
    if(doStroke){
      if(!faded){g.save();g.globalAlpha=0.15;g.strokeStyle=col;g.lineWidth=8;g.stroke();g.restore();}
      if(dashed)g.setLineDash([7,5]);
      g.save();
      if(faded)g.globalAlpha=0.7;
      g.strokeStyle=col;g.lineWidth=faded?1.6:2.5;g.stroke();
      g.restore();
      if(dashed)g.setLineDash([]);
      if(!faded){
        g.strokeStyle='rgba('+Math.min(255,rgb[0]+80)+','+Math.min(255,rgb[1]+80)+','+Math.min(255,rgb[2]+80)+',0.5)';
        g.lineWidth=1;g.stroke();
      }
    }
    if(dotMode>0){
      for(var k=0;k<pts2d.length;k++){
        var sr=dotMode===2?8:5;
        var cg=g.createRadialGradient(pts2d[k].sx-sr*0.25,pts2d[k].sy-sr*0.25,0,pts2d[k].sx,pts2d[k].sy,sr);
        cg.addColorStop(0,'rgb('+lr2+','+lg2+','+lb2+')');cg.addColorStop(0.7,col);
        cg.addColorStop(1,'rgba('+rgb[0]+','+rgb[1]+','+rgb[2]+',0.6)');
        g.fillStyle=cg;g.beginPath();g.arc(pts2d[k].sx,pts2d[k].sy,sr,0,TAU);g.fill();
        if(dotMode===2){g.strokeStyle='rgba(255,255,255,0.85)';g.lineWidth=2;g.stroke();}
        g.fillStyle='rgba(255,255,255,0.5)';g.beginPath();g.arc(pts2d[k].sx-sr*0.25,pts2d[k].sy-sr*0.25,sr*0.25,0,TAU);g.fill();
        pp.push({sx:pts2d[k].sx,sy:pts2d[k].sy,i:idxs[k],r:sr+2});
      }
    }else{
      for(var k=0;k<pts2d.length;k++)pp.push({sx:pts2d[k].sx,sy:pts2d[k].sy,i:idxs[k],r:5});
    }
  }
}
function rLol(mx,my,sc){
  var lols=[];
  for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;
    var nx=(X[i]-xmn)/xr-0.5,ny=(Y[i]-ymn)/yr-0.5,nz=(Z[i]-zmn)/zr-0.5;
    var pb=pj(nx,ny,-0.5),pt=pj(nx,ny,nz);
    if(!pb||!pt)continue;
    lols.push({bx:mx+pb.x*sc,by:my-pb.y*sc,tx:mx+pt.x*sc,ty:my-pt.y*sc,d:pt.d,ci:uc?C[i]%PAL.length:i%PAL.length,i:i});
  }
  lols.sort(function(a,b){return a.d-b.d;});
  var selL=null;
  for(var j=0;j<lols.length;j++){
    var l=lols[j],col=hc(l.i,PAL[l.ci]),rgb=hx2rgb(col);
    var lr2=Math.min(255,rgb[0]+60),lg2=Math.min(255,rgb[1]+60),lb2=Math.min(255,rgb[2]+60);
    g.strokeStyle='rgba('+rgb[0]+','+rgb[1]+','+rgb[2]+',0.2)';g.lineWidth=4;g.lineCap='round';
    g.beginPath();g.moveTo(l.bx,l.by);g.lineTo(l.tx,l.ty);g.stroke();
    g.strokeStyle=col;g.lineWidth=1.8;g.lineCap='round';
    g.beginPath();g.moveTo(l.bx,l.by);g.lineTo(l.tx,l.ty);g.stroke();
    var sr=10;
    var cg=g.createRadialGradient(l.tx-sr*0.3,l.ty-sr*0.3,0,l.tx,l.ty,sr);
    cg.addColorStop(0,'rgb('+lr2+','+lg2+','+lb2+')');cg.addColorStop(0.65,col);cg.addColorStop(1,'rgba('+rgb[0]+','+rgb[1]+','+rgb[2]+',0.5)');
    g.fillStyle=cg;g.beginPath();g.arc(l.tx,l.ty,sr,0,TAU);g.fill();
    g.fillStyle='rgba(255,255,255,0.55)';g.beginPath();g.arc(l.tx-sr*0.3,l.ty-sr*0.3,sr*0.3,0,TAU);g.fill();
    pp.push({sx:l.tx,sy:l.ty,i:l.i,r:sr+2});
    if(l.i===piI)selL=l;
  }
  if(piI>=0&&selL)drawHalo(selL.tx,selL.ty,8,PAL[selL.ci]);
}
function rKde(mx,my,sc){
  var ymap={};
  for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;var yk=Math.round(Y[i]*1000)/1000;if(!ymap[yk])ymap[yk]=[];ymap[yk].push(i);}
  var ykeys=Object.keys(ymap).sort(function(a,b){return parseFloat(a)-parseFloat(b);});
  var dThick=Math.min(0.28,0.75/Math.max(ykeys.length-1,1));
  var strips=[];
  for(var gi=0;gi<ykeys.length;gi++){
    var idxs=ymap[ykeys[gi]];idxs.sort(function(a,b){return X[a]-X[b];});
    var col=hc(gi,PAL[gi%PAL.length]),rgb=hx2rgb(col);
    var rawPts=[];
    for(var k=0;k<idxs.length;k++){
      var ii=idxs[k];
      var nx=(X[ii]-xmn)/xr-0.5,ny=(Y[ii]-ymn)/yr-0.5,nz=(Z[ii]-zmn)/zr-0.5;
      rawPts.push({nx:nx,ny:ny,nz:nz});
    }
    if(rawPts.length<2)continue;
    var mp=pj(rawPts[Math.floor(rawPts.length/2)].nx,rawPts[Math.floor(rawPts.length/2)].ny,0);
    strips.push({raw:rawPts,col:col,rgb:rgb,gi:gi,avgD:mp?mp.d:gi});
  }
  strips.sort(function(a,b){return a.avgD-b.avgD;});
  var nLay=20;
  for(var si=0;si<strips.length;si++){
    var s=strips[si],raw=s.raw,col=s.col,rgb=s.rgb;
    var dr2=Math.max(0,rgb[0]-75),dg2=Math.max(0,rgb[1]-75),db2=Math.max(0,rgb[2]-75);
    var lr2=Math.min(255,rgb[0]+90),lg2=Math.min(255,rgb[1]+90),lb2=Math.min(255,rgb[2]+90);
    for(var li=0;li<nLay;li++){
      var frac=li/(nLay-1);
      var nyOff=dThick*(frac-0.5);
      var pts=[],bpts=[];
      for(var k=0;k<raw.length;k++){
        var p=pj(raw[k].nx,raw[k].ny+nyOff,raw[k].nz);
        var pb=pj(raw[k].nx,raw[k].ny+nyOff,-0.5);
        if(p)pts.push({sx:mx+p.x*sc,sy:my-p.y*sc});
        if(pb)bpts.push({sx:mx+pb.x*sc,sy:my-pb.y*sc});
      }
      if(pts.length<2||bpts.length<2)continue;
      g.beginPath();g.moveTo(bpts[0].sx,bpts[0].sy);
      for(var k=1;k<bpts.length;k++)g.lineTo(bpts[k].sx,bpts[k].sy);
      for(var k=pts.length-1;k>=0;k--)g.lineTo(pts[k].sx,pts[k].sy);
      g.closePath();
      var sA=0.18+0.82*frac;
      var cr=Math.round(dr2+(rgb[0]-dr2)*sA),cg=Math.round(dg2+(rgb[1]-dg2)*sA),cb=Math.round(db2+(rgb[2]-db2)*sA);
      g.fillStyle='rgba('+cr+','+cg+','+cb+','+(0.48+0.45*frac)+')';g.fill();
    }
    var topFront=[],topBack=[];
    for(var k=0;k<raw.length;k++){
      var pF=pj(raw[k].nx,raw[k].ny+dThick*0.5,raw[k].nz);
      var pB=pj(raw[k].nx,raw[k].ny-dThick*0.5,raw[k].nz);
      if(pF)topFront.push({sx:mx+pF.x*sc,sy:my-pF.y*sc});
      if(pB)topBack.push({sx:mx+pB.x*sc,sy:my-pB.y*sc});
    }
    if(topFront.length>=2&&topBack.length>=2){
      g.beginPath();g.moveTo(topFront[0].sx,topFront[0].sy);
      for(var k=1;k<topFront.length;k++)g.lineTo(topFront[k].sx,topFront[k].sy);
      for(var k=topBack.length-1;k>=0;k--)g.lineTo(topBack[k].sx,topBack[k].sy);
      g.closePath();
      var sg=g.createLinearGradient(topFront[0].sx,topFront[0].sy,topBack[0].sx,topBack[0].sy);
      sg.addColorStop(0,'rgba('+lr2+','+lg2+','+lb2+',0.95)');
      sg.addColorStop(1,'rgba('+Math.round(rgb[0]*0.6)+','+Math.round(rgb[1]*0.6)+','+Math.round(rgb[2]*0.6)+',0.55)');
      g.fillStyle=sg;g.fill();
    }
    var frontPts=[];
    for(var k=0;k<raw.length;k++){
      var p=pj(raw[k].nx,raw[k].ny+dThick*0.5,raw[k].nz);
      if(p)frontPts.push({sx:mx+p.x*sc,sy:my-p.y*sc});
    }
    if(frontPts.length>=2){
      g.save();g.globalAlpha=0.12;g.strokeStyle=col;g.lineWidth=10;g.lineCap='round';g.lineJoin='round';
      g.beginPath();g.moveTo(frontPts[0].sx,frontPts[0].sy);
      for(var k=1;k<frontPts.length;k++)g.lineTo(frontPts[k].sx,frontPts[k].sy);g.stroke();g.restore();
      g.strokeStyle=col;g.lineWidth=2.5;g.lineCap='round';g.lineJoin='round';
      g.beginPath();g.moveTo(frontPts[0].sx,frontPts[0].sy);
      for(var k=1;k<frontPts.length;k++)g.lineTo(frontPts[k].sx,frontPts[k].sy);g.stroke();
      g.strokeStyle='rgba('+lr2+','+lg2+','+lb2+',0.68)';g.lineWidth=1;
      g.beginPath();g.moveTo(frontPts[0].sx,frontPts[0].sy);
      for(var k=1;k<frontPts.length;k++)g.lineTo(frontPts[k].sx,frontPts[k].sy);g.stroke();
      var mi=Math.floor(frontPts.length/2);
      pp.push({sx:frontPts[mi].sx,sy:frontPts[mi].sy,i:s.gi,r:12});
    }
  }
}
function rRdg(mx,my,sc){
  var ymap={};
  for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;var yk=Math.round(Y[i]*1000)/1000;if(!ymap[yk])ymap[yk]=[];ymap[yk].push(i);}
  var ykeys=Object.keys(ymap).sort(function(a,b){return parseFloat(a)-parseFloat(b);});
  var dThick=Math.min(0.32,0.88/Math.max(ykeys.length-1,1));
  var strips=[];
  for(var gi=0;gi<ykeys.length;gi++){
    var idxs=ymap[ykeys[gi]];idxs.sort(function(a,b){return X[a]-X[b];});
    var col=hc(gi,PAL[gi%PAL.length]),rgb=hx2rgb(col);
    var rawPts=[];
    for(var k=0;k<idxs.length;k++){
      var ii=idxs[k];
      var nx=(X[ii]-xmn)/xr-0.5,ny=(Y[ii]-ymn)/yr-0.5,nz=(Z[ii]-zmn)/zr-0.5;
      rawPts.push({nx:nx,ny:ny,nz:nz});
    }
    if(rawPts.length<2)continue;
    var mp=pj(rawPts[Math.floor(rawPts.length/2)].nx,rawPts[Math.floor(rawPts.length/2)].ny-dThick*0.4,0);
    strips.push({raw:rawPts,col:col,rgb:rgb,gi:gi,avgD:mp?mp.d:gi});
  }
  strips.sort(function(a,b){return a.avgD-b.avgD;});
  var nLay=22;
  for(var si=0;si<strips.length;si++){
    var s=strips[si],raw=s.raw,col=s.col,rgb=s.rgb;
    var dr2=Math.max(0,rgb[0]-80),dg2=Math.max(0,rgb[1]-80),db2=Math.max(0,rgb[2]-80);
    var lr2=Math.min(255,rgb[0]+90),lg2=Math.min(255,rgb[1]+90),lb2=Math.min(255,rgb[2]+90);
    for(var li=0;li<nLay;li++){
      var frac=li/(nLay-1);
      var nyOff=dThick*(frac-0.5);
      var pts=[],bpts=[];
      for(var k=0;k<raw.length;k++){
        var p=pj(raw[k].nx,raw[k].ny+nyOff,raw[k].nz);
        var pb=pj(raw[k].nx,raw[k].ny+nyOff,-0.5);
        if(p)pts.push({sx:mx+p.x*sc,sy:my-p.y*sc});
        if(pb)bpts.push({sx:mx+pb.x*sc,sy:my-pb.y*sc});
      }
      if(pts.length<2||bpts.length<2)continue;
      g.beginPath();g.moveTo(bpts[0].sx,bpts[0].sy);
      for(var k=1;k<bpts.length;k++)g.lineTo(bpts[k].sx,bpts[k].sy);
      for(var k=pts.length-1;k>=0;k--)g.lineTo(pts[k].sx,pts[k].sy);
      g.closePath();
      var sA=0.12+0.88*frac;
      var cr=Math.round(dr2+(rgb[0]-dr2)*sA),cg=Math.round(dg2+(rgb[1]-dg2)*sA),cb=Math.round(db2+(rgb[2]-db2)*sA);
      g.fillStyle='rgba('+cr+','+cg+','+cb+',0.93)';g.fill();
    }
    var topFront=[],topBack=[];
    for(var k=0;k<raw.length;k++){
      var pF=pj(raw[k].nx,raw[k].ny+dThick*0.5,raw[k].nz);
      var pB=pj(raw[k].nx,raw[k].ny-dThick*0.5,raw[k].nz);
      if(pF)topFront.push({sx:mx+pF.x*sc,sy:my-pF.y*sc});
      if(pB)topBack.push({sx:mx+pB.x*sc,sy:my-pB.y*sc});
    }
    if(topFront.length>=2&&topBack.length>=2){
      g.beginPath();g.moveTo(topFront[0].sx,topFront[0].sy);
      for(var k=1;k<topFront.length;k++)g.lineTo(topFront[k].sx,topFront[k].sy);
      for(var k=topBack.length-1;k>=0;k--)g.lineTo(topBack[k].sx,topBack[k].sy);
      g.closePath();
      var sg=g.createLinearGradient(topFront[0].sx,topFront[0].sy,topBack[0].sx,topBack[0].sy);
      sg.addColorStop(0,'rgba('+lr2+','+lg2+','+lb2+',0.97)');
      sg.addColorStop(0.55,'rgba('+rgb[0]+','+rgb[1]+','+rgb[2]+',0.82)');
      sg.addColorStop(1,'rgba('+Math.round(rgb[0]*0.5)+','+Math.round(rgb[1]*0.5)+','+Math.round(rgb[2]*0.5)+',0.5)');
      g.fillStyle=sg;g.fill();
    }
    var lA=pj(raw[0].nx,raw[0].ny+dThick*0.5,raw[0].nz),lB=pj(raw[0].nx,raw[0].ny-dThick*0.5,raw[0].nz);
    var lC=pj(raw[0].nx,raw[0].ny-dThick*0.5,-0.5),lD=pj(raw[0].nx,raw[0].ny+dThick*0.5,-0.5);
    if(lA&&lB&&lC&&lD){
      g.beginPath();g.moveTo(mx+lA.x*sc,my-lA.y*sc);g.lineTo(mx+lB.x*sc,my-lB.y*sc);g.lineTo(mx+lC.x*sc,my-lC.y*sc);g.lineTo(mx+lD.x*sc,my-lD.y*sc);g.closePath();
      g.fillStyle='rgba('+dr2+','+dg2+','+db2+',0.68)';g.fill();
    }
    var rA=pj(raw[raw.length-1].nx,raw[raw.length-1].ny+dThick*0.5,raw[raw.length-1].nz);
    var rB=pj(raw[raw.length-1].nx,raw[raw.length-1].ny-dThick*0.5,raw[raw.length-1].nz);
    var rC=pj(raw[raw.length-1].nx,raw[raw.length-1].ny-dThick*0.5,-0.5);
    var rD=pj(raw[raw.length-1].nx,raw[raw.length-1].ny+dThick*0.5,-0.5);
    if(rA&&rB&&rC&&rD){
      g.beginPath();g.moveTo(mx+rA.x*sc,my-rA.y*sc);g.lineTo(mx+rB.x*sc,my-rB.y*sc);g.lineTo(mx+rC.x*sc,my-rC.y*sc);g.lineTo(mx+rD.x*sc,my-rD.y*sc);g.closePath();
      g.fillStyle='rgba('+Math.round((dr2+rgb[0])/2)+','+Math.round((dg2+rgb[1])/2)+','+Math.round((db2+rgb[2])/2)+',0.55)';g.fill();
    }
    var frontPts=[];
    for(var k=0;k<raw.length;k++){
      var p=pj(raw[k].nx,raw[k].ny+dThick*0.5,raw[k].nz);
      if(p)frontPts.push({sx:mx+p.x*sc,sy:my-p.y*sc});
    }
    if(frontPts.length>=2){
      g.save();g.globalAlpha=0.14;g.strokeStyle=col;g.lineWidth=14;g.lineCap='round';g.lineJoin='round';
      g.beginPath();g.moveTo(frontPts[0].sx,frontPts[0].sy);
      for(var k=1;k<frontPts.length;k++)g.lineTo(frontPts[k].sx,frontPts[k].sy);g.stroke();g.restore();
      g.strokeStyle=col;g.lineWidth=3;g.lineCap='round';g.lineJoin='round';
      g.beginPath();g.moveTo(frontPts[0].sx,frontPts[0].sy);
      for(var k=1;k<frontPts.length;k++)g.lineTo(frontPts[k].sx,frontPts[k].sy);g.stroke();
      g.strokeStyle='rgba('+lr2+','+lg2+','+lb2+',0.72)';g.lineWidth=1.2;
      g.beginPath();g.moveTo(frontPts[0].sx,frontPts[0].sy);
      for(var k=1;k<frontPts.length;k++)g.lineTo(frontPts[k].sx,frontPts[k].sy);g.stroke();
      var mi=Math.floor(frontPts.length/2);
      pp.push({sx:frontPts[mi].sx,sy:frontPts[mi].sy,i:s.gi,r:12});
    }
  }
}
function wN(cx,cy,r,z,a){
  var wx=cx+Math.cos(a)*r,wy=cy+Math.sin(a)*r;
  return [(wx-BFIT.cx)/BFIT.sx,(wy-BFIT.cy)/BFIT.sy,(z-BFIT.ext[4])/BFIT.sz-BFIT.dz/2];
}
function wPt(cx,cy,r,z,a){
  var n=wN(cx,cy,r,z,a);
  return pj(n[0],n[1],n[2]);
}
function drawWedgeMesh3D(cx,cy,a0,a1,ir,or,zTop,fc){
  var zBot=0,steps=Math.max(2,Math.min(48,Math.ceil((a1-a0)*10))),hasHole=ir>1e-6,k,aa,ab;
  for(k=0;k<steps;k++){
    aa=a0+(a1-a0)*k/steps;ab=a0+(a1-a0)*(k+1)/steps;
    var p0=wPt(cx,cy,or,zBot,aa),p1=wPt(cx,cy,or,zBot,ab),p2=wPt(cx,cy,or,zTop,ab),p3=wPt(cx,cy,or,zTop,aa);
    if(p0&&p1&&p2&&p3)fillFace(p0,p1,p2,p3,fc.right,0);
  }
  if(hasHole){
    for(k=0;k<steps;k++){
      aa=a0+(a1-a0)*k/steps;ab=a0+(a1-a0)*(k+1)/steps;
      var q0=wPt(cx,cy,ir,zBot,ab),q1=wPt(cx,cy,ir,zBot,aa),q2=wPt(cx,cy,ir,zTop,aa),q3=wPt(cx,cy,ir,zTop,ab);
      if(q0&&q1&&q2&&q3)fillFace(q0,q1,q2,q3,fc.left,0);
    }
  }
  var c0=wPt(cx,cy,ir,zBot,a0),c1=wPt(cx,cy,or,zBot,a0),c2=wPt(cx,cy,or,zTop,a0),c3=wPt(cx,cy,ir,zTop,a0);
  if(c0&&c1&&c2&&c3)fillFace(c0,c1,c2,c3,fc.front,0);
  var d0=wPt(cx,cy,or,zBot,a1),d1=wPt(cx,cy,ir,zBot,a1),d2=wPt(cx,cy,ir,zTop,a1),d3=wPt(cx,cy,or,zTop,a1);
  if(d0&&d1&&d2&&d3)fillFace(d0,d1,d2,d3,fc.back,0);
  for(k=0;k<steps;k++){
    aa=a0+(a1-a0)*k/steps;ab=a0+(a1-a0)*(k+1)/steps;
    var t0=wPt(cx,cy,ir,zTop,aa),t1=wPt(cx,cy,or,zTop,aa),t2=wPt(cx,cy,or,zTop,ab),t3=wPt(cx,cy,ir,zTop,ab);
    if(t0&&t1&&t2&&t3)fillFace(t0,t1,t2,t3,fc.top,0);
  }
  if(typeof PAT!=='undefined'&&PAT){
    var hs=Math.max(3,Math.min(14,Math.round((a1-a0)*5)));
    g.save();g.strokeStyle='rgba(13,17,23,0.65)';g.lineWidth=2;g.lineCap='round';
    for(var hk=0;hk<=hs;hk++){
      var ha=a0+(a1-a0)*hk/hs;
      var h0=wPt(cx,cy,ir,zTop,ha),h1=wPt(cx,cy,or,zTop,ha);
      if(h0&&h1){g.beginPath();g.moveTo(mx+h0.x*sc,my-h0.y*sc);g.lineTo(mx+h1.x*sc,my-h1.y*sc);g.stroke();}
    }
    g.restore();
  }
}
function zRemap(i){
  if(!zvState)return{a0:A0[i],a1:A1[i],ir:IR[i],or:OR[i],vis:A1[i]>A0[i]};
  var span=zvState.a1-zvState.a0;
  if(span<=1e-9)return{vis:false};
  var t0=Math.max(0,Math.min(1,(A0[i]-zvState.a0)/span));
  var t1=Math.max(0,Math.min(1,(A1[i]-zvState.a0)/span));
  if(t1-t0<=1e-4)return{vis:false};
  var ny=Math.max(0,ND[i]-zvState.vd);
  var ir=ZHOLE+ny*ZRSPAN,or=ir+ZRSPAN*0.96;
  return{a0:t0*TAU,a1:t1*TAU,ir:ir,or:or,vis:true};
}
function rWedgeMesh(mx,my,sc){
  var n2=A0.length,items=[];
  for(var i=0;i<n2;i++){
    if(VIS&&!VIS[i])continue;
    var rw=zRemap(i);
    if(!rw.vis)continue;
    var mid=(rw.a0+rw.a1)/2,mr=(rw.ir+rw.or)/2;
    var mp=wPt(CX[i],CY[i],mr,RH[i]/2,mid);
    var depth=mp?mp.d:1e18;
    var msx=mp?mx+mp.x*sc:mx,msy=mp?my-mp.y*sc:my;
    var hitR=10;
    var ep=wPt(CX[i],CY[i],rw.or,RH[i]/2,rw.a1);
    if(mp&&ep){
      var esx=mx+ep.x*sc,esy=my-ep.y*sc;
      hitR=Math.max(10,Math.hypot(esx-msx,esy-msy));
    }
    items.push({i:i,d:depth,ci:uc?C[i]%PAL.length:i%PAL.length,msx:msx,msy:msy,rw:rw,hitR:hitR});
  }
  items.sort(function(a,b){return b.d-a.d;});
  for(var j=0;j<items.length;j++){
    var it=items[j],i=it.i,rw=it.rw;
    drawWedgeMesh3D(CX[i],CY[i],rw.a0,rw.a1,rw.ir,rw.or,RH[i],faceCols(hc(i,PAL[it.ci])));
    pp.push({sx:it.msx,sy:it.msy,i:i,r:it.hitR});
  }
}
function rVio(mx,my,sc){
  var ymap={};
  for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;var yk=Math.round(Y[i]*1000)/1000;if(!ymap[yk])ymap[yk]=[];ymap[yk].push(i);}
  var ykeys=Object.keys(ymap).sort(function(a,b){return parseFloat(a)-parseFloat(b);});
  var strips=[];
  for(var gi=0;gi<ykeys.length;gi++){
    var idxs=ymap[ykeys[gi]];idxs.sort(function(a,b){return X[a]-X[b];});
    var col=hc(gi,PAL[gi%PAL.length]),rgb=hx2rgb(col);
    var rawPts=[];
    for(var k=0;k<idxs.length;k++){
      var ii=idxs[k];
      var nx=(X[ii]-xmn)/xr-0.5,ny=(Y[ii]-ymn)/yr-0.5,nz=(Z[ii]-zmn)/(zr||1);
      rawPts.push({nx:nx,ny:ny,r:Math.max(0.006,nz*0.21)});
    }
    if(rawPts.length<2)continue;
    var mp=pj(rawPts[Math.floor(rawPts.length/2)].nx,rawPts[Math.floor(rawPts.length/2)].ny,0);
    strips.push({raw:rawPts,col:col,rgb:rgb,gi:gi,avgD:mp?mp.d:gi});
  }
  strips.sort(function(a,b){return a.avgD-b.avgD;});
  var nSeg=14;
  for(var si=0;si<strips.length;si++){
    var s=strips[si],raw=s.raw,col=s.col,rgb=s.rgb;
    var dr2=Math.max(0,rgb[0]-80),dg2=Math.max(0,rgb[1]-80),db2=Math.max(0,rgb[2]-80);
    var lr2=Math.min(255,rgb[0]+90),lg2=Math.min(255,rgb[1]+90),lb2=Math.min(255,rgb[2]+90);
    var rings=[];
    for(var k=0;k<raw.length;k++){
      var ring=[];
      for(var ai=0;ai<nSeg;ai++){
        var ang=TAU*ai/nSeg;
        var p=pj(raw[k].nx,raw[k].ny+raw[k].r*Math.sin(ang),raw[k].r*Math.cos(ang));
        ring.push(p?{sx:mx+p.x*sc,sy:my-p.y*sc}:null);
      }
      rings.push(ring);
    }
    var sliceOrd=[];
    for(var ai=0;ai<nSeg;ai++){
      var ang=TAU*(ai+0.5)/nSeg;
      sliceOrd.push({ai:ai,d:Math.cos(yaw-ang)});
    }
    sliceOrd.sort(function(a,b){return a.d-b.d;});
    for(var oi=0;oi<sliceOrd.length;oi++){
      var ai=sliceOrd[oi].ai,ai2=(ai+1)%nSeg;
      var ang=TAU*(ai+0.5)/nSeg;
      var nDotL=Math.max(0,(Math.cos(yaw-ang)*0.75+Math.sin(ang)*Math.sin(pitch)*0.25+1)*0.5);
      var sA=0.12+0.82*nDotL;
      var cr=Math.round(dr2+(rgb[0]-dr2)*sA),cg=Math.round(dg2+(rgb[1]-dg2)*sA),cb=Math.round(db2+(rgb[2]-db2)*sA);
      if(nDotL>0.82){var bl=Math.round((nDotL-0.82)/0.18*65);cr=Math.min(255,cr+bl);cg=Math.min(255,cg+bl);cb=Math.min(255,cb+bl);}
      g.fillStyle='rgba('+cr+','+cg+','+cb+',0.95)';
      for(var k=0;k<raw.length-1;k++){
        var p00=rings[k][ai],p01=rings[k][ai2],p10=rings[k+1][ai],p11=rings[k+1][ai2];
        if(!p00||!p01||!p10||!p11)continue;
        g.beginPath();g.moveTo(p00.sx,p00.sy);g.lineTo(p01.sx,p01.sy);g.lineTo(p11.sx,p11.sy);g.lineTo(p10.sx,p10.sy);g.closePath();g.fill();
      }
    }
    var kE=raw.length-1;
    for(var ai=0;ai<nSeg;ai++){
      var ai2=(ai+1)%nSeg;
      var c0=pj(raw[0].nx,raw[0].ny,0);
      if(c0&&rings[0][ai]&&rings[0][ai2]){
        g.fillStyle='rgba('+dr2+','+dg2+','+db2+',0.82)';
        g.beginPath();g.moveTo(mx+c0.x*sc,my-c0.y*sc);g.lineTo(rings[0][ai].sx,rings[0][ai].sy);g.lineTo(rings[0][ai2].sx,rings[0][ai2].sy);g.closePath();g.fill();
      }
      var c1=pj(raw[kE].nx,raw[kE].ny,0);
      if(c1&&rings[kE][ai]&&rings[kE][ai2]){
        g.fillStyle='rgba('+lr2+','+lg2+','+lb2+',0.72)';
        g.beginPath();g.moveTo(mx+c1.x*sc,my-c1.y*sc);g.lineTo(rings[kE][ai].sx,rings[kE][ai].sy);g.lineTo(rings[kE][ai2].sx,rings[kE][ai2].sy);g.closePath();g.fill();
      }
    }
    var mi=Math.floor(raw.length/2);
    var pm=pj(raw[mi].nx,raw[mi].ny,raw[mi].r);
    if(pm)pp.push({sx:mx+pm.x*sc,sy:my-pm.y*sc,i:s.gi,r:15});
  }
}
function rHm(mx,my,sc){
  var nr=Math.round(ymx-ymn+1)||1,nc=Math.round(xmx-xmn+1)||1;
  var cells=[];
  for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;
    var nx=(X[i]-xmn)/xr-0.5,ny=(Y[i]-ymn)/yr-0.5,nz=(Z[i]-zmn)/zr-0.5;
    var bw=0.85/nc,bh=0.85/nr;
    var c0=pj(nx-bw/2,ny-bh/2,-0.5),c1=pj(nx+bw/2,ny-bh/2,-0.5),c2=pj(nx+bw/2,ny+bh/2,-0.5),c3=pj(nx-bw/2,ny+bh/2,-0.5);
    var t0=pj(nx-bw/2,ny-bh/2,-0.5+Math.max(0.04,nz*0.8+0.04)),t1=pj(nx+bw/2,ny-bh/2,-0.5+Math.max(0.04,nz*0.8+0.04)),t2=pj(nx+bw/2,ny+bh/2,-0.5+Math.max(0.04,nz*0.8+0.04)),t3=pj(nx-bw/2,ny+bh/2,-0.5+Math.max(0.04,nz*0.8+0.04));
    if(!c0||!c1||!c2||!c3||!t0||!t1||!t2||!t3)continue;
    var nv=Math.max(0,Math.min(1,(Z[i]-zmn)/zr));
    var r2,g2,b2;
    if(nv<0.25){r2=Math.round(15+nv*4*70);g2=Math.round(20+nv*4*100);b2=Math.round(80+nv*4*140);}
    else if(nv<0.5){var t=(nv-0.25)*4;r2=Math.round(85+t*80);g2=Math.round(120+t*60);b2=Math.round(220-t*40);}
    else if(nv<0.75){var t=(nv-0.5)*4;r2=Math.round(165+t*70);g2=Math.round(180-t*50);b2=Math.round(180-t*100);}
    else{var t=(nv-0.75)*4;r2=Math.round(235+t*20);g2=Math.round(130-t*60);b2=Math.round(80-t*50);}
    var d2=(t0.d+t1.d+t2.d+t3.d)/4;
    cells.push({c:[c0,c1,c2,c3],t:[t0,t1,t2,t3],r:r2,g:g2,b:b2,d:d2,i:i,nz:nz});
  }
  cells.sort(function(a,b){return a.d-b.d;});
  for(var j=0;j<cells.length;j++){
    var c=cells[j],cc=hx2rgb(hc(c.i,rgbHex(c.r,c.g,c.b))),r2=cc[0],g2=cc[1],b2=cc[2];
    var lr=Math.min(255,r2+50),lg=Math.min(255,g2+50),lb=Math.min(255,b2+50);
    var dr=Math.max(0,r2-30),dg=Math.max(0,g2-30),db=Math.max(0,b2-30);
    g.beginPath();g.moveTo(mx+c.c[0].x*sc,my-c.c[0].y*sc);g.lineTo(mx+c.t[0].x*sc,my-c.t[0].y*sc);g.lineTo(mx+c.t[3].x*sc,my-c.t[3].y*sc);g.lineTo(mx+c.c[3].x*sc,my-c.c[3].y*sc);g.closePath();
    g.fillStyle='rgb('+dr+','+dg+','+db+')';g.fill();
    g.beginPath();g.moveTo(mx+c.c[1].x*sc,my-c.c[1].y*sc);g.lineTo(mx+c.t[1].x*sc,my-c.t[1].y*sc);g.lineTo(mx+c.t[2].x*sc,my-c.t[2].y*sc);g.lineTo(mx+c.c[2].x*sc,my-c.c[2].y*sc);g.closePath();
    g.fillStyle='rgb('+Math.round((r2+dr)/2)+','+Math.round((g2+dg)/2)+','+Math.round((b2+db)/2)+')';g.fill();
    g.beginPath();g.moveTo(mx+c.c[0].x*sc,my-c.c[0].y*sc);g.lineTo(mx+c.t[0].x*sc,my-c.t[0].y*sc);g.lineTo(mx+c.t[1].x*sc,my-c.t[1].y*sc);g.lineTo(mx+c.c[1].x*sc,my-c.c[1].y*sc);g.closePath();
    g.fillStyle='rgb('+Math.round((r2+lr)/2)+','+Math.round((g2+lg)/2)+','+Math.round((b2+lb)/2)+')';g.fill();
    g.beginPath();g.moveTo(mx+c.t[0].x*sc,my-c.t[0].y*sc);g.lineTo(mx+c.t[1].x*sc,my-c.t[1].y*sc);g.lineTo(mx+c.t[2].x*sc,my-c.t[2].y*sc);g.lineTo(mx+c.t[3].x*sc,my-c.t[3].y*sc);g.closePath();
    var tg=g.createLinearGradient(mx+c.t[0].x*sc,my-c.t[0].y*sc,mx+c.t[2].x*sc,my-c.t[2].y*sc);
    tg.addColorStop(0,'rgb('+lr+','+lg+','+lb+')');tg.addColorStop(1,'rgb('+r2+','+g2+','+b2+')');
    g.fillStyle=tg;g.fill();
    g.strokeStyle='rgba(255,255,255,0.08)';g.lineWidth=0.5;g.stroke();
    var cx2=(c.t[0].x+c.t[2].x)/2,cy2=(c.t[0].y+c.t[2].y)/2;
    pp.push({sx:mx+cx2*sc,sy:my-cy2*sc,i:c.i,r:8});
  }
}
function meshCmap(t){
  var stops=typeof MCS!=='undefined'?MCS:[[68,1,84],[59,82,139],[33,144,141],[93,201,99],[253,231,37]];
  var s=stops.length-1,p=Math.max(0,Math.min(1,t))*s,i0=Math.min(s-1,Math.floor(p)),f=p-i0;
  var a=stops[i0],b=stops[i0+1];
  return [a[0]+(b[0]-a[0])*f,a[1]+(b[1]-a[1])*f,a[2]+(b[2]-a[2])*f];
}
var _mp=null;
function meshPaint(){
  if(_mp)return _mp;
  var hv=typeof MV!=='undefined'&&MV.length>=N,ha=typeof MA!=='undefined'&&MA.length>=N,op=typeof MOP!=='undefined'?MOP:1,vmn=Infinity,vmx=-Infinity;
  if(hv)for(var q=0;q<N;q++){if(MV[q]<vmn)vmn=MV[q];if(MV[q]>vmx)vmx=MV[q];}
  if(hv&&vmx-vmn<1e-12)hv=false;
  _mp={hv:hv,ha:ha,op:op,vmn:vmn,vr:(vmx-vmn)||1};
  return _mp;
}
function meshTone(i0,i1,i2,nz){var m=meshPaint();return m.hv?((MV[i0]+MV[i1]+MV[i2])/3-m.vmn)/m.vr:nz+0.5;}
function meshAlpha(i0,i1,i2){var m=meshPaint();return m.ha?(MA[i0]+MA[i1]+MA[i2])/3:m.op;}
var MGLN=4000,_gmcv=null,_gm=null,_gmP=null,_gmB=null;
function _iGLM(){
  if(_gmcv)return _gm!=null;
  _gmcv=document.createElement('canvas');
  _gmcv.width=W*dpr;_gmcv.height=H*dpr;
  var gl=_gmcv.getContext('webgl',{alpha:true,antialias:true,premultipliedAlpha:false,depth:true});
  if(!gl)return false;
  var vs=gl.createShader(gl.VERTEX_SHADER);
  gl.shaderSource(vs,'attribute vec3 aP,aN;attribute vec4 aC;uniform vec3 uE,uF,uR,uU;uniform float uT,uA,uSX,uSY,uZ0,uZR;uniform vec2 uPN;varying vec4 vC;varying float vS;void main(){vec3 d=aP-uE;float dp=dot(d,uF);vC=aC;vS=0.4+0.6*max(0.,dot(normalize(aN),vec3(0.35,0.55,0.76)));if(dp<0.001){gl_Position=vec4(0,0,9,1);return;}float nx=(dot(d,uR)/(dp*uT*uA)+uPN.x)*uSX;float ny=(dot(d,uU)/(dp*uT)+uPN.y)*uSY;gl_Position=vec4(nx,ny,clamp((dp-uZ0)/uZR*2.-1.,-1.,1.),1.);}');
  gl.compileShader(vs);
  var fs=gl.createShader(gl.FRAGMENT_SHADER);
  gl.shaderSource(fs,'precision mediump float;varying vec4 vC;varying float vS;void main(){gl_FragColor=vec4(vC.rgb*vS,vC.a);}');
  gl.compileShader(fs);
  var prog=gl.createProgram();gl.attachShader(prog,vs);gl.attachShader(prog,fs);gl.linkProgram(prog);
  if(!gl.getProgramParameter(prog,gl.LINK_STATUS))return false;
  var nt=TI.length/3,pos=new Float32Array(nt*9),nor=new Float32Array(nt*9),col=new Float32Array(nt*12),tr=false;
  for(var t=0;t<nt;t++){
    var ix=[TI[t*3],TI[t*3+1],TI[t*3+2]],v=[];
    for(var k=0;k<3;k++){var i=ix[k];v.push([(X[i]-xmn)/xr-0.5,(Y[i]-ymn)/yr-0.5,(Z[i]-zmn)/zr-0.5]);}
    var ux=v[1][0]-v[0][0],uy=v[1][1]-v[0][1],uz=v[1][2]-v[0][2],wx=v[2][0]-v[0][0],wy=v[2][1]-v[0][1],wz=v[2][2]-v[0][2];
    var fn=[uy*wz-uz*wy,uz*wx-ux*wz,ux*wy-uy*wx];
    var c=meshCmap(meshTone(ix[0],ix[1],ix[2],(v[0][2]+v[1][2]+v[2][2])/3)),a=meshAlpha(ix[0],ix[1],ix[2]);
    if(a<1)tr=true;
    for(var k2=0;k2<3;k2++){
      var o3=t*9+k2*3,o4=t*12+k2*4;
      pos[o3]=v[k2][0];pos[o3+1]=v[k2][1];pos[o3+2]=v[k2][2];
      nor[o3]=fn[0];nor[o3+1]=fn[1];nor[o3+2]=fn[2];
      col[o4]=c[0]/255;col[o4+1]=c[1]/255;col[o4+2]=c[2]/255;col[o4+3]=a;
    }
  }
  function buf(d){var bb=gl.createBuffer();gl.bindBuffer(gl.ARRAY_BUFFER,bb);gl.bufferData(gl.ARRAY_BUFFER,d,gl.STATIC_DRAW);return bb;}
  _gm=gl;_gmP=prog;
  _gmB={n:nt*3,tr:tr,pb:buf(pos),nb:buf(nor),cb:buf(col),aP:gl.getAttribLocation(prog,'aP'),aN:gl.getAttribLocation(prog,'aN'),aC:gl.getAttribLocation(prog,'aC')};
  ['uE','uF','uR','uU','uT','uA','uSX','uSY','uZ0','uZR','uPN'].forEach(function(u){_gmB[u]=gl.getUniformLocation(prog,u);});
  return true;
}
function rMeshGL(mx,my,sc){
  if(!_iGLM())return false;
  var gl=_gm,b=_gmB;
  gl.viewport(0,0,W*dpr,H*dpr);gl.clearColor(0,0,0,0);gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
  gl.useProgram(_gmP);
  gl.enable(gl.BLEND);gl.blendFunc(gl.SRC_ALPHA,gl.ONE_MINUS_SRC_ALPHA);
  gl.enable(gl.DEPTH_TEST);gl.depthFunc(gl.LEQUAL);gl.depthMask(!b.tr);
  var ex=zoom*Math.cos(yaw)*Math.cos(pitch),ey=zoom*Math.sin(yaw)*Math.cos(pitch),ez=zoom*Math.sin(pitch);
  var fl=Math.sqrt(ex*ex+ey*ey+ez*ez)||1;
  var fx=-ex/fl,fy=-ey/fl,fz=-ez/fl;
  var rx=-fy,ry=fx,rl=Math.sqrt(rx*rx+ry*ry)||1e-6;rx/=rl;ry/=rl;
  var ux=-fz*ry,uy=fz*rx,uz=fx*ry-fy*rx;
  gl.uniform3f(b.uE,ex,ey,ez);gl.uniform3f(b.uF,fx,fy,fz);
  gl.uniform3f(b.uR,rx,ry,0);gl.uniform3f(b.uU,ux,uy,uz);
  gl.uniform1f(b.uT,Math.tan(fov/2));gl.uniform1f(b.uA,W/H);
  gl.uniform1f(b.uSX,2*sc/W);gl.uniform1f(b.uSY,2*sc/H);
  gl.uniform1f(b.uZ0,zoom-2);gl.uniform1f(b.uZR,4);gl.uniform2f(b.uPN,panX/sc,panY/sc);
  [[b.pb,b.aP,3],[b.nb,b.aN,3],[b.cb,b.aC,4]].forEach(function(q){gl.bindBuffer(gl.ARRAY_BUFFER,q[0]);gl.enableVertexAttribArray(q[1]);gl.vertexAttribPointer(q[1],q[2],gl.FLOAT,false,0,0);});
  gl.drawArrays(gl.TRIANGLES,0,b.n);
  g.save();g.globalCompositeOperation='source-over';g.drawImage(_gmcv,0,0,W,H);g.restore();
  return true;
}
function rMesh(mx,my,sc){
  var nt=TI.length/3,tris=[];
  if(nt>MGLN&&!WIRE&&rMeshGL(mx,my,sc))return;
  for(var t=0;t<nt;t++){
    var i0=TI[t*3],i1=TI[t*3+1],i2=TI[t*3+2];
    var nx0=(X[i0]-xmn)/xr-0.5,ny0=(Y[i0]-ymn)/yr-0.5,nz0=(Z[i0]-zmn)/zr-0.5;
    var nx1=(X[i1]-xmn)/xr-0.5,ny1=(Y[i1]-ymn)/yr-0.5,nz1=(Z[i1]-zmn)/zr-0.5;
    var nx2=(X[i2]-xmn)/xr-0.5,ny2=(Y[i2]-ymn)/yr-0.5,nz2=(Z[i2]-zmn)/zr-0.5;
    var p0=pj(nx0,ny0,nz0),p1=pj(nx1,ny1,nz1),p2=pj(nx2,ny2,nz2);
    if(!p0||!p1||!p2)continue;
    var ux=nx1-nx0,uy=ny1-ny0,uz=nz1-nz0,vx=nx2-nx0,vy=ny2-ny0,vz=nz2-nz0;
    var fnx=uy*vz-uz*vy,fny=uz*vx-ux*vz,fnz=ux*vy-uy*vx;
    var fl=Math.sqrt(fnx*fnx+fny*fny+fnz*fnz)||1e-9;
    fnx/=fl;fny/=fl;fnz/=fl;
    var Lx=0.35,Ly=0.55,Lz=0.76;
    var lambert=Math.max(0,fnx*Lx+fny*Ly+fnz*Lz);
    var shade=0.4+0.6*lambert;
    var nv=meshTone(i0,i1,i2,(nz0+nz1+nz2)/3);
    var col=meshCmap(nv);
    var d2=(p0.d+p1.d+p2.d)/3;
    tris.push({p:[p0,p1,p2],shade:shade,col:col,d:d2,i:i0,a:meshAlpha(i0,i1,i2)});
  }
  tris.sort(function(a,b){return a.d-b.d;});
  for(var k=0;k<tris.length;k++){
    var tr=tris[k],p=tr.p,col=tr.col;
    var r=Math.round(col[0]*tr.shade),gg=Math.round(col[1]*tr.shade),b=Math.round(col[2]*tr.shade);
    g.beginPath();g.moveTo(mx+p[0].x*sc,my-p[0].y*sc);g.lineTo(mx+p[1].x*sc,my-p[1].y*sc);g.lineTo(mx+p[2].x*sc,my-p[2].y*sc);g.closePath();
    if(WIRE){g.strokeStyle='rgb('+r+','+gg+','+b+')';g.lineWidth=1;g.stroke();}
    else if(tr.a<1){g.fillStyle='rgba('+r+','+gg+','+b+','+tr.a+')';g.fill();}
    else{g.fillStyle='rgb('+r+','+gg+','+b+')';g.fill();g.strokeStyle='rgba(255,255,255,0.07)';g.lineWidth=0.4;g.stroke();}
    pp.push({sx:mx+((p[0].x+p[1].x+p[2].x)/3)*sc,sy:my-((p[0].y+p[1].y+p[2].y)/3)*sc,i:tr.i,r:6});
  }
}
function rWc(mx,my,sc){
  var su=typeof S!=='undefined';
  var pts=[];
  for(var i=0;i<N;i++){
    if(VIS&&!VIS[i])continue;
    var nx=(X[i]-xmn)/xr-0.5,ny=(Y[i]-ymn)/yr-0.5,nz=(Z[i]-zmn)/zr-0.5;
    var p=pj(nx,ny,nz);if(!p)continue;
    var sz=su&&S[i]!==undefined?S[i]:0.5;
    pts.push({sx:mx+p.x*sc,sy:my-p.y*sc,d:p.d,ci:uc?C[i]%PAL.length:i%PAL.length,i:i,sz:sz});
  }
  pts.sort(function(a,b){return b.d-a.d;});
  for(var j=0;j<pts.length;j++){
    var p=pts[j];
    var fs=Math.max(10,Math.min(42,12+p.sz*30));
    var nm=(typeof NM!=='undefined'&&NM[p.i]!==undefined)?NM[p.i]:('#'+(p.i+1));
    g.font='700 '+fs.toFixed(1)+'px -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif';
    g.textAlign='center';g.textBaseline='middle';
    g.fillStyle='rgba(0,0,0,0.35)';g.fillText(nm,p.sx+1.5,p.sy+1.5);
    g.fillStyle=hc(p.i,PAL[p.ci]);g.fillText(nm,p.sx,p.sy);
    pp.push({sx:p.sx,sy:p.sy,i:p.i,r:fs*0.7});
  }
}
function rCd(mx,my,sc){
  var bars=[];
  var n2=Math.floor(N/4);
  for(var i=0;i<n2;i++){
    var o=X[i*4],h=X[i*4+1]||o,l=X[i*4+2]||o,cl=X[i*4+3]||o;
    var nx=(i/(n2-1||1))-0.5;
    var bull=cl>=o;
    var ci=bull?2:0;
    var bw2=0.3/(n2||1),bd=bw2*0.8;
    var oLo=Math.min(o,cl),oHi=Math.max(o,cl);
    var zLo=-0.5+(oLo-xmn)/xr*0.7,zHi=-0.5+(oHi-xmn)/xr*0.7;
    var zWk=-0.5+(l-xmn)/xr*0.7,zWkH=-0.5+(h-xmn)/xr*0.7;
    var c0=pj(nx-bw2,-bd,zLo),c1=pj(nx+bw2,-bd,zLo),c2=pj(nx+bw2,bd,zLo),c3=pj(nx-bw2,bd,zLo);
    var t0=pj(nx-bw2,-bd,zHi),t1=pj(nx+bw2,-bd,zHi),t2=pj(nx+bw2,bd,zHi),t3=pj(nx-bw2,bd,zHi);
    var wp=pj(nx,0,zWk),wph=pj(nx,0,zWkH);
    if(!c0||!c1||!c2||!c3||!t0||!t1||!t2||!t3)continue;
    bars.push({c:[c0,c1,c2,c3],t:[t0,t1,t2,t3],wp:wp,wph:wph,o:o,h:h,l:l,cl:cl,ci:ci,d:(c0.d+t2.d)/2,i:i,bull:bull,nx:nx,bw2:bw2});
  }
  bars.sort(function(a,b){return a.d-b.d;});
  for(var j=0;j<bars.length;j++){
    var b=bars[j],col=hc(b.i,b.bull?'#22c55e':'#ef4444'),rgb=hx2rgb(col);
    var lr2=Math.min(255,rgb[0]+55),lg2=Math.min(255,rgb[1]+55),lb2=Math.min(255,rgb[2]+55);
    var dr2=Math.max(0,rgb[0]-50),dg2=Math.max(0,rgb[1]-50),db2=Math.max(0,rgb[2]-50);
    if(b.wp&&b.wph){g.strokeStyle=col;g.lineWidth=2;g.beginPath();
      g.moveTo(mx+b.wp.x*sc,my-b.wp.y*sc);g.lineTo(mx+b.wph.x*sc,my-b.wph.y*sc);g.stroke();}
    g.beginPath();g.moveTo(mx+b.c[0].x*sc,my-b.c[0].y*sc);g.lineTo(mx+b.t[0].x*sc,my-b.t[0].y*sc);g.lineTo(mx+b.t[3].x*sc,my-b.t[3].y*sc);g.lineTo(mx+b.c[3].x*sc,my-b.c[3].y*sc);g.closePath();
    g.fillStyle='rgb('+dr2+','+dg2+','+db2+')';g.fill();
    g.beginPath();g.moveTo(mx+b.c[1].x*sc,my-b.c[1].y*sc);g.lineTo(mx+b.t[1].x*sc,my-b.t[1].y*sc);g.lineTo(mx+b.t[2].x*sc,my-b.t[2].y*sc);g.lineTo(mx+b.c[2].x*sc,my-b.c[2].y*sc);g.closePath();
    g.fillStyle='rgb('+Math.round((rgb[0]+dr2)/2)+','+Math.round((rgb[1]+dg2)/2)+','+Math.round((rgb[2]+db2)/2)+')';g.fill();
    g.beginPath();g.moveTo(mx+b.c[0].x*sc,my-b.c[0].y*sc);g.lineTo(mx+b.t[0].x*sc,my-b.t[0].y*sc);g.lineTo(mx+b.t[1].x*sc,my-b.t[1].y*sc);g.lineTo(mx+b.c[1].x*sc,my-b.c[1].y*sc);g.closePath();
    g.fillStyle='rgb('+Math.round((rgb[0]+lr2)/2)+','+Math.round((rgb[1]+lg2)/2)+','+Math.round((rgb[2]+lb2)/2)+')';g.fill();
    g.beginPath();g.moveTo(mx+b.c[2].x*sc,my-b.c[2].y*sc);g.lineTo(mx+b.t[2].x*sc,my-b.t[2].y*sc);g.lineTo(mx+b.t[3].x*sc,my-b.t[3].y*sc);g.lineTo(mx+b.c[3].x*sc,my-b.c[3].y*sc);g.closePath();
    g.fillStyle='rgb('+Math.round((rgb[0]+dr2*0.7)/1.7)+','+Math.round((rgb[1]+dg2*0.7)/1.7)+','+Math.round((rgb[2]+db2*0.7)/1.7)+')';g.fill();
    g.beginPath();g.moveTo(mx+b.t[0].x*sc,my-b.t[0].y*sc);g.lineTo(mx+b.t[1].x*sc,my-b.t[1].y*sc);g.lineTo(mx+b.t[2].x*sc,my-b.t[2].y*sc);g.lineTo(mx+b.t[3].x*sc,my-b.t[3].y*sc);g.closePath();
    var tg=g.createLinearGradient(mx+b.t[0].x*sc,my-b.t[0].y*sc,mx+b.t[2].x*sc,my-b.t[2].y*sc);
    tg.addColorStop(0,'rgb('+lr2+','+lg2+','+lb2+')');tg.addColorStop(1,'rgb('+rgb[0]+','+rgb[1]+','+rgb[2]+')');
    g.fillStyle=tg;g.fill();
    g.strokeStyle='rgba(255,255,255,0.1)';g.lineWidth=0.6;g.stroke();
    pp.push({sx:mx+(b.t[0].x+b.t[2].x)/2*sc,sy:my-(b.t[0].y+b.t[2].y)/2*sc,i:b.i,r:10});
  }
}
function rDu(mx,my,sc){
  var items=[];
  for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;
    var nx=(Y[i]-ymn)/yr-0.5;
    var zS=(X[i]-xmn)/xr-0.5,zE=(Z[i]-zmn)/zr-0.5;
    var ci=uc?C[i]%PAL.length:i%PAL.length;
    var pS=pj(zS,nx,nx*0.12),pE=pj(zE,nx,nx*0.12);
    if(!pS||!pE)continue;
    items.push({sx0:mx+pS.x*sc,sy0:my-pS.y*sc,sx1:mx+pE.x*sc,sy1:my-pE.y*sc,d:(pS.d+pE.d)/2,ci:ci,i:i});
  }
  items.sort(function(a,b){return a.d-b.d;});
  for(var j=0;j<items.length;j++){
    var it=items[j],col=hc(it.i,PAL[it.ci]),rgb=hx2rgb(col);
    var lr2=Math.min(255,rgb[0]+60),lg2=Math.min(255,rgb[1]+60),lb2=Math.min(255,rgb[2]+60);
    g.strokeStyle='rgba('+rgb[0]+','+rgb[1]+','+rgb[2]+',0.25)';g.lineWidth=5;g.lineCap='round';
    g.beginPath();g.moveTo(it.sx0,it.sy0);g.lineTo(it.sx1,it.sy1);g.stroke();
    g.strokeStyle=col;g.lineWidth=2.5;
    g.beginPath();g.moveTo(it.sx0,it.sy0);g.lineTo(it.sx1,it.sy1);g.stroke();
    var sr=9;
    var cg1=g.createRadialGradient(it.sx0-sr*0.3,it.sy0-sr*0.3,0,it.sx0,it.sy0,sr);
    cg1.addColorStop(0,'rgb('+lr2+','+lg2+','+lb2+')');cg1.addColorStop(0.65,'#60a5fa');cg1.addColorStop(1,'rgba(96,165,250,0.5)');
    g.fillStyle=cg1;g.beginPath();g.arc(it.sx0,it.sy0,sr,0,TAU);g.fill();
    g.fillStyle='rgba(255,255,255,0.5)';g.beginPath();g.arc(it.sx0-sr*0.25,it.sy0-sr*0.25,sr*0.25,0,TAU);g.fill();
    var cg2=g.createRadialGradient(it.sx1-sr*0.3,it.sy1-sr*0.3,0,it.sx1,it.sy1,sr);
    cg2.addColorStop(0,'rgb('+lr2+','+lg2+','+lb2+')');cg2.addColorStop(0.65,'#f472b6');cg2.addColorStop(1,'rgba(244,114,182,0.5)');
    g.fillStyle=cg2;g.beginPath();g.arc(it.sx1,it.sy1,sr,0,TAU);g.fill();
    g.fillStyle='rgba(255,255,255,0.5)';g.beginPath();g.arc(it.sx1-sr*0.25,it.sy1-sr*0.25,sr*0.25,0,TAU);g.fill();
    pp.push({sx:(it.sx0+it.sx1)/2,sy:(it.sy0+it.sy1)/2,i:it.i,r:12});
  }
}
function rFn(mx,my,sc){
  var total=Z[0]||1;for(var i=0;i<N;i++)if(Z[i]>total)total=Z[i];
  var items=[];
  for(var i=0;i<N;i++)items.push({v:Z[i],ci:uc?C[i]%PAL.length:i%PAL.length,i:i});
  var rd=Math.min(W,H)*0.26,tiltF=Math.cos(pitch)*0.85+0.15;
  var segH=0.85/N;
  items.sort(function(a,b){return b.v-a.v;});
  for(var i=0;i<items.length;i++){
    var it=items[i],fr=it.v/total,col=hc(it.i,PAL[it.ci]),rgb=hx2rgb(col);
    var lr2=Math.min(255,rgb[0]+60),lg2=Math.min(255,rgb[1]+60),lb2=Math.min(255,rgb[2]+60);
    var dr2=Math.max(0,rgb[0]-40),dg2=Math.max(0,rgb[1]-40),db2=Math.max(0,rgb[2]-40);
    var yTop=-0.4+i*segH,yBot=yTop+segH*0.9;
    var rTop=rd*fr,rBot=rd*(i+1<items.length?items[i+1].v/total:fr*0.4);
    var pTop=pj(0,yTop,0),pBot=pj(0,yBot,0);
    if(!pTop||!pBot)continue;
    var cyT=my-pTop.y*sc,cyB=my-pBot.y*sc;
    var layers=10;
    for(var li=0;li<layers;li++){
      var f2=li/layers,depth=(f2-0.5)*0.15*sc;
      var curRt=rTop+depth*0.1,curRb=rBot+depth*0.1;
      var offX=Math.cos(yaw)*depth*0.08;
      g.beginPath();g.ellipse(mx+offX,cyT-depth*0.3,curRt,curRt*tiltF*0.5,0,0,TAU);
      g.lineTo(mx+offX+curRb,cyB-depth*0.3);g.ellipse(mx+offX,cyB-depth*0.3,curRb,curRb*tiltF*0.5,0,0,Math.PI);
      g.closePath();
      var sA=0.6+0.3*(1-f2);
      g.fillStyle='rgba('+Math.round(rgb[0]*sA)+','+Math.round(rgb[1]*sA)+','+Math.round(rgb[2]*sA)+',0.5)';g.fill();
    }
    g.beginPath();g.ellipse(mx,cyT,rTop,rTop*tiltF*0.5,0,0,TAU);g.closePath();
    var tg=g.createRadialGradient(mx-rTop*0.2,cyT-rTop*0.15,0,mx,cyT,rTop);
    tg.addColorStop(0,'rgb('+lr2+','+lg2+','+lb2+')');tg.addColorStop(0.6,col);tg.addColorStop(1,'rgb('+dr2+','+dg2+','+db2+')');
    g.fillStyle=tg;g.fill();g.strokeStyle='rgba(255,255,255,0.12)';g.lineWidth=0.8;g.stroke();
    pp.push({sx:mx,sy:(cyT+cyB)/2,i:it.i,r:rTop*0.5});
  }
}
function rStk(mx,my,sc){
  var cats={};var catOrd=[];
  for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;
    var ck=Math.round(X[i]*1000)/1000;
    if(!cats[ck]){cats[ck]=[];catOrd.push(ck);}
    cats[ck].push(i);
  }
  catOrd.sort(function(a,b){return a-b;});
  var bars=[];
  for(var ci2=0;ci2<catOrd.length;ci2++){
    var ck=catOrd[ci2],idxs=cats[ck];
    var cum=0;
    var nx=(ci2/(catOrd.length-1||1))-0.5;
    for(var k=0;k<idxs.length;k++){
      var ii=idxs[k],v=Z[ii];
      var z0=cum/(zmx||1)-0.5,z1=(cum+v)/(zmx||1)-0.5;cum+=v;
      var ci=uc?C[ii]%PAL.length:k%PAL.length;
      var bw2=0.42/(catOrd.length||1);
      var c0=pj(nx-bw2,-bw2,z0),c1=pj(nx+bw2,-bw2,z0),c2=pj(nx+bw2,bw2,z0),c3=pj(nx-bw2,bw2,z0);
      var t0=pj(nx-bw2,-bw2,z1),t1=pj(nx+bw2,-bw2,z1),t2=pj(nx+bw2,bw2,z1),t3=pj(nx-bw2,bw2,z1);
      if(!c0||!c1||!c2||!c3||!t0||!t1||!t2||!t3)continue;
      bars.push({c:[c0,c1,c2,c3],t:[t0,t1,t2,t3],ci:ci,d:(t0.d+t2.d)/2,i:ii});
    }
  }
  bars.sort(function(a,b){return a.d-b.d;});
  for(var j=0;j<bars.length;j++){
    var b=bars[j],col=hc(b.i,PAL[b.ci]),rgb=hx2rgb(col);
    var lr2=Math.min(255,rgb[0]+50),lg2=Math.min(255,rgb[1]+50),lb2=Math.min(255,rgb[2]+50);
    var dr2=Math.max(0,rgb[0]-35),dg2=Math.max(0,rgb[1]-35),db2=Math.max(0,rgb[2]-35);
    g.beginPath();g.moveTo(mx+b.c[0].x*sc,my-b.c[0].y*sc);g.lineTo(mx+b.t[0].x*sc,my-b.t[0].y*sc);g.lineTo(mx+b.t[3].x*sc,my-b.t[3].y*sc);g.lineTo(mx+b.c[3].x*sc,my-b.c[3].y*sc);g.closePath();
    g.fillStyle='rgb('+dr2+','+dg2+','+db2+')';g.fill();
    g.beginPath();g.moveTo(mx+b.c[1].x*sc,my-b.c[1].y*sc);g.lineTo(mx+b.t[1].x*sc,my-b.t[1].y*sc);g.lineTo(mx+b.t[2].x*sc,my-b.t[2].y*sc);g.lineTo(mx+b.c[2].x*sc,my-b.c[2].y*sc);g.closePath();
    g.fillStyle='rgb('+Math.round((rgb[0]+dr2)/2)+','+Math.round((rgb[1]+dg2)/2)+','+Math.round((rgb[2]+db2)/2)+')';g.fill();
    g.beginPath();g.moveTo(mx+b.t[0].x*sc,my-b.t[0].y*sc);g.lineTo(mx+b.t[1].x*sc,my-b.t[1].y*sc);g.lineTo(mx+b.t[2].x*sc,my-b.t[2].y*sc);g.lineTo(mx+b.t[3].x*sc,my-b.t[3].y*sc);g.closePath();
    var tg=g.createLinearGradient(mx+b.t[0].x*sc,my-b.t[0].y*sc,mx+b.t[2].x*sc,my-b.t[2].y*sc);
    tg.addColorStop(0,'rgb('+lr2+','+lg2+','+lb2+')');tg.addColorStop(1,col);
    g.fillStyle=tg;g.fill();g.strokeStyle='rgba(255,255,255,0.08)';g.lineWidth=0.5;g.stroke();
    var cx2=(b.t[0].x+b.t[2].x)/2,cy2=(b.t[0].y+b.t[2].y)/2;
    pp.push({sx:mx+cx2*sc,sy:my-cy2*sc,i:b.i,r:8});
  }
}
function rGlb(mx,my,sc){
  var gr2=Math.min(W,H)*0.35;
  var D2R=Math.PI/180,sp=Math.sin(pitch);
  var atm=g.createRadialGradient(mx,my,gr2*0.92,mx,my,gr2*1.18);
  atm.addColorStop(0,'rgba(56,189,248,0.12)');atm.addColorStop(0.5,'rgba(99,102,241,0.06)');atm.addColorStop(1,'rgba(0,0,0,0)');
  g.fillStyle=atm;g.beginPath();g.arc(mx,my,gr2*1.18,0,TAU);g.fill();
  var ocean=g.createRadialGradient(mx-gr2*0.3,my-gr2*0.3,gr2*0.1,mx,my,gr2);
  ocean.addColorStop(0,isDark?'#1e3a5f':'#bfdbfe');ocean.addColorStop(0.5,isDark?'#0f2847':'#93c5fd');ocean.addColorStop(1,isDark?'#0a1628':'#60a5fa');
  g.fillStyle=ocean;g.beginPath();g.arc(mx,my,gr2,0,TAU);g.fill();
  g.save();g.beginPath();g.arc(mx,my,gr2,0,TAU);g.clip();
  if(typeof MAP!=='undefined'){
    for(var pi=0;pi<MAP.length;pi++){
      var poly=MAP[pi],pts2=[],ccx=0,ccy=0,cn=0;
      for(var k=0;k<poly.length;k+=2){
        var nx2=poly[k]*0.0001,ny2=poly[k+1]*0.0001;
        var lon2=(-169.11+nx2*359.6)*D2R,lat2=(83.6-ny2*142.11)*D2R;
        var cx2=Math.cos(lat2)*Math.cos(lon2+yaw),cy2=Math.cos(lat2)*Math.sin(lon2+yaw),cz2=Math.sin(lat2);
        ccx+=cx2;ccy+=cy2;cn++;
        pts2.push(mx+cx2*gr2,my-cz2*gr2*0.95-cy2*gr2*sp*0.3);
      }
      if(cn>0)ccy/=cn;
      if(ccy<-0.15||pts2.length<6)continue;
      g.beginPath();g.moveTo(pts2[0],pts2[1]);
      for(var k2=2;k2<pts2.length;k2+=2)g.lineTo(pts2[k2],pts2[k2+1]);
      g.closePath();
      var mc=(typeof MAPCOL!=='undefined')?MAPCOL[pi]:null;
      var sh=Math.max(0,Math.min(1,(ccy+0.15)/1.15));
      if(mc){g.fillStyle=mc;}
      else if(isDark){g.fillStyle='rgb('+Math.round(40+sh*30)+','+Math.round(68+sh*35)+','+Math.round(55+sh*25)+')';}
      else{g.fillStyle='rgb('+Math.round(100+sh*45)+','+Math.round(140+sh*45)+','+Math.round(108+sh*35)+')';}
      g.fill();
      g.strokeStyle=mc?'rgba(255,255,255,0.35)':(isDark?'rgba(100,200,150,0.18)':'rgba(0,80,40,0.12)');g.lineWidth=mc?0.6:0.4;g.stroke();
    }
  }
  g.restore();
  g.strokeStyle=isDark?'rgba(56,189,248,0.35)':'rgba(0,0,0,0.15)';g.lineWidth=1.5;g.beginPath();g.arc(mx,my,gr2,0,TAU);g.stroke();
  g.save();g.beginPath();g.arc(mx,my,gr2,0,TAU);g.clip();
  for(var lat3=-60;lat3<=60;lat3+=30){
    var r3=gr2*Math.cos(lat3*D2R),y3=my-gr2*Math.sin(lat3*D2R)*0.95;
    g.strokeStyle=isDark?'rgba(56,189,248,0.07)':'rgba(0,0,0,0.04)';g.lineWidth=0.4;
    g.beginPath();g.ellipse(mx,y3,r3,r3*0.15,0,0,TAU);g.stroke();
  }
  for(var ln=0;ln<360;ln+=30){
    var lnR=ln*D2R+yaw;g.strokeStyle=isDark?'rgba(56,189,248,0.05)':'rgba(0,0,0,0.03)';g.lineWidth=0.3;
    g.beginPath();var started=false;
    for(var lt=-90;lt<=90;lt+=5){
      var ltR=lt*D2R,cx3=Math.cos(ltR)*Math.cos(lnR),cy3=Math.cos(ltR)*Math.sin(lnR),cz3=Math.sin(ltR);
      if(cy3<-0.05){started=false;continue;}
      var sx3=mx+cx3*gr2,sy3=my-cz3*gr2*0.95-cy3*gr2*sp*0.3;
      if(!started){g.moveTo(sx3,sy3);started=true;}else g.lineTo(sx3,sy3);
    }
    g.stroke();
  }
  g.restore();
  var pts=[];
  for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;
    var lat4=Y[i]*D2R,lon4=X[i]*D2R;
    var cx4=Math.cos(lat4)*Math.cos(lon4+yaw),cy4=Math.cos(lat4)*Math.sin(lon4+yaw),cz4=Math.sin(lat4);
    if(cy4<-0.1)continue;
    var sx4=mx+cx4*gr2,sy4=my-cz4*gr2*0.95-cy4*gr2*sp*0.3;
    var nv=Math.max(0,Math.min(1,(Z[i]-zmn)/zr));
    var ci=uc?C[i]%PAL.length:i%PAL.length;
    pts.push({sx:sx4,sy:sy4,d:cy4,ci:ci,i:i,nv:nv});
  }
  pts.sort(function(a,b){return b.d-a.d;});
  for(var j=0;j<pts.length;j++){
    var p=pts[j],col=hc(p.i,PAL[p.ci]),rgb=hx2rgb(col);
    var lr2=Math.min(255,rgb[0]+60),lg2=Math.min(255,rgb[1]+60),lb2=Math.min(255,rgb[2]+60);
    var barH=Math.max(4,p.nv*gr2*0.35);
    g.strokeStyle='rgba('+rgb[0]+','+rgb[1]+','+rgb[2]+',0.3)';g.lineWidth=4;g.lineCap='round';
    g.beginPath();g.moveTo(p.sx,p.sy);g.lineTo(p.sx,p.sy-barH);g.stroke();
    g.strokeStyle=col;g.lineWidth=2;
    g.beginPath();g.moveTo(p.sx,p.sy);g.lineTo(p.sx,p.sy-barH);g.stroke();
    var sr=Math.max(4,3+p.nv*5)*hs(p.i);
    var cg=g.createRadialGradient(p.sx-sr*0.3,p.sy-barH-sr*0.3,0,p.sx,p.sy-barH,sr);
    cg.addColorStop(0,'rgb('+lr2+','+lg2+','+lb2+')');cg.addColorStop(0.6,col);cg.addColorStop(1,'rgba('+rgb[0]+','+rgb[1]+','+rgb[2]+',0.5)');
    g.fillStyle=cg;g.beginPath();g.arc(p.sx,p.sy-barH,sr,0,TAU);g.fill();
    g.fillStyle='rgba(255,255,255,0.5)';g.beginPath();g.arc(p.sx-sr*0.25,p.sy-barH-sr*0.25,sr*0.25,0,TAU);g.fill();
    pp.push({sx:p.sx,sy:p.sy-barH,i:p.i,r:sr+3});
  }
}
function rFlatMap(mx,my,sc){
  if(typeof MAP==='undefined')return;
  var D=[];
  for(var pi=0;pi<MAP.length;pi++){
    var poly=MAP[pi],pts=[],zsum=0,cn=0,ok=true;
    for(var k=0;k<poly.length;k+=2){
      var p=pj(poly[k]*0.0001,poly[k+1]*0.0001,0);
      if(!p){ok=false;break;}
      pts.push(mx+p.x*sc,my-p.y*sc);zsum+=p.d;cn++;
    }
    if(!ok||pts.length<6)continue;
    D.push({pts:pts,d:zsum/cn,pi:pi});
  }
  D.sort(function(a,b){return b.d-a.d;});
  for(var j=0;j<D.length;j++){
    var Rg=D[j],pts2=Rg.pts;
    g.beginPath();g.moveTo(pts2[0],pts2[1]);
    for(var k2=2;k2<pts2.length;k2+=2)g.lineTo(pts2[k2],pts2[k2+1]);
    g.closePath();
    var mc=(typeof MAPCOL!=='undefined')?MAPCOL[Rg.pi]:null;
    g.fillStyle=mc||(isDark?'#18202c':'#e2e8f0');
    g.fill();
    g.strokeStyle=mc?'rgba(255,255,255,0.4)':(isDark?'rgba(148,163,184,0.25)':'rgba(71,85,105,0.2)');
    g.lineWidth=mc?0.7:0.5;
    g.stroke();
  }
  if(typeof N!=='undefined'){
    var pts3=[];
    for(var i=0;i<N;i++){if(VIS&&!VIS[i])continue;
      var p2=pj(X[i],Y[i],0.001);
      if(!p2)continue;
      pts3.push({sx:mx+p2.x*sc,sy:my-p2.y*sc,d:p2.d,ci:uc?C[i]%PAL.length:i%PAL.length,i:i});
    }
    pts3.sort(function(a,b){return b.d-a.d;});
    for(var k3=0;k3<pts3.length;k3++){
      var q=pts3[k3],col=hc(q.i,PAL[q.ci]);
      g.beginPath();g.arc(q.sx,q.sy,Math.max(1.6,sc*0.012),0,TAU);
      g.fillStyle=col;g.globalAlpha=0.85;g.fill();g.globalAlpha=1;
      pp.push({sx:q.sx,sy:q.sy,i:q.i,r:5});
    }
  }
}
function ht(ex,ey){if(typeof BN!=='undefined'&&!isEnvScene())return hitBlock(ex,ey);if(M===0&&_gl&&!pp.length&&!isEnvScene())glSpots();var bi=-1,bd=900;for(var i=pp.length-1;i>=0;i--){var dx=pp[i].sx-ex,dy=pp[i].sy-ey,d2=dx*dx+dy*dy,hr=(pp[i].r+10)*(pp[i].r+10);if(d2<bd&&d2<hr){bd=d2;bi=pp[i].i;}}return bi;}
function _hsEsc3d(s){return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;');}
function _hsCard3d(d){
  var h='';
  if(d.title)h+='<b>'+_hsEsc3d(d.title)+'</b>';
  (d.kv||[]).forEach(function(p){h+='<span>'+_hsEsc3d(p[0])+':</span> <span class="tv">'+_hsEsc3d(p[1])+'</span><br>';});
  if(d.image)h+='<img src="'+_hsEsc3d(d.image)+'" alt="" style="max-width:100%;border-radius:6px;margin-top:4px">';
  if(d.video)h+='<video src="'+_hsEsc3d(d.video)+'" controls muted playsinline style="max-width:100%;border-radius:6px;margin-top:4px"></video>';
  if(d.html)h+='<div>'+d.html+'</div>';
  return h;
}
function sT(idx,ex,ey){
  hovered(idx);
  var slot=(window['_hs3d_'+cid]||{})[idx];
  var h;
  if(slot){
    h=_hsCard3d(slot);
  } else {
  var blk=typeof BN!=='undefined';
  var lbl=blk?(CL.length>0?CL[BCI[idx]%CL.length]:'Block '+(idx+1)):(typeof NM!=='undefined'&&NM[idx]!==undefined?NM[idx]:(CL.length>0&&uc?CL[C[idx]%CL.length]:'Point '+(idx+1)));
  h='<b>'+lbl+'</b>';
  if(typeof VAL!=='undefined'&&VAL[idx]!==undefined){
    h+='<span>Value:</span> <span class="tv">'+VAL[idx].toFixed(2)+'</span>';
  } else {
    var vx=blk?BX[idx]:X[idx],vy=blk?BY[idx]:Y[idx],vz=blk?BZ1[idx]:Z[idx];
    h+='<span>'+(xl||'X')+':</span> <span class="tv">'+vx.toFixed(3)+'</span><br>';
    h+='<span>'+(yl||'Y')+':</span> <span class="tv">'+vy.toFixed(3)+'</span><br>';
    h+='<span>'+(zl||'Z')+':</span> <span class="tv">'+vz.toFixed(3)+'</span>';
  }
  }
  tip.innerHTML=h;tip.className='c3t v'+(pin?' p':'');
  var bx=wrap.getBoundingClientRect();
  var tx=ex-bx.left+16,ty=ey-bx.top-14;
  if(tx+175>W)tx=ex-bx.left-182;if(ty<0)ty=ey-bx.top+22;
  tip.style.left=tx+'px';tip.style.top=ty+'px';
}
function hT(){if(!pin){tip.className='c3t';hovered(-1);}}
var shiftDrag=false;
var raf=0,need=false,vis=true;
function wake(){need=true;if(!raf&&vis)raf=requestAnimationFrame(tick);}
function paint(){
  var started=performance.now();
  R();
  sceneCost=performance.now()-started;
}
function tick(){
  raf=0;var dirty=need,keep=false;need=false;
  if(autoR&&!dg){yaw+=0.004;dirty=true;keep=true;}
  if(Math.abs(velY)>0.0003||Math.abs(velP)>0.0003){
    yaw+=velY;pitch=Math.max(-1.47,Math.min(1.47,pitch+velP));
    velY*=fric;velP*=fric;dirty=true;keep=true;
  }
  if(keys.ArrowLeft||keys.a||keys.A){yaw-=kSpd;dirty=true;keep=true;}
  if(keys.ArrowRight||keys.d||keys.D){yaw+=kSpd;dirty=true;keep=true;}
  if(keys.ArrowUp||keys.w||keys.W){pitch=Math.min(1.47,pitch+kSpd);dirty=true;keep=true;}
  if(keys.ArrowDown||keys.s||keys.S){pitch=Math.max(-1.47,pitch-kSpd);dirty=true;keep=true;}
  if(keys.q||keys.Q){zoom=Math.min(5,zoom*1.015);dirty=true;keep=true;}
  if(keys.e||keys.E){zoom=Math.max(0.3,zoom*0.985);dirty=true;keep=true;}
  if(zvAnim){
    var vnow=performance.now();
    if(zvAnim.t0===null)zvAnim.t0=vnow;
    var zvt=Math.min((vnow-zvAnim.t0)/680,1),zve=zvt<.5?2*zvt*zvt:(4-2*zvt)*zvt-1;
    var zf=zvAnim.from,zto=zvAnim.to;
    zvState={a0:zf.a0+(zto.a0-zf.a0)*zve,a1:zf.a1+(zto.a1-zf.a1)*zve,vd:zf.vd+(zto.vd-zf.vd)*zve};
    dirty=true;keep=true;
    if(zvt>=1){zvState=zto;zvAnim=null;}
  }
  if(dirty){paint();adapt(sceneCost);}
  if(keep)wake();
}
function doZoomIn(idx){
  if(typeof ZKIDS==='undefined'||!ZKIDS[idx]||ZKIDS[idx].length<2||isEnvScene())return;
  var cur=zvState||{a0:0,a1:TAU,vd:0};
  zvHist.push(cur);
  zBtn.classList.add('v');
  zvAnim={t0:null,from:cur,to:{a0:A0[idx],a1:A1[idx],vd:ND[idx]}};
  wake();
}
function doZoomUp(){
  if(!zvHist.length)return;
  var prev=zvHist.pop();
  if(!zvHist.length)zBtn.classList.remove('v');
  zvAnim={t0:null,from:zvState||{a0:0,a1:TAU,vd:0},to:prev};
  wake();
}
recomputeVis();
window['__sp3dCfg_'+cid]=function(opts){
  opts=opts||{};
  if(opts.exportBtn)xBtn.classList.add('v');
  if(opts.titleColor)TC=opts.titleColor;
  if(opts.frame!==undefined){
    BG=opts.frame||'transparent';
    isDark=darkBg(BG);
  }
  if(opts.legend){SHOWLEG=true;if(opts.legendPos)LPOS=opts.legendPos;}
  if(opts.noLegend)SHOWLEG=false;
  if(opts.noTitle)NOTITLE=true;
  if(opts.noAxes)NOAXES=true;
  if(opts.title!==undefined){ttl=opts.title;cv.setAttribute('aria-label',ttl);}
  if(opts.xLabel!==undefined)xl=opts.xLabel;
  if(opts.yLabel!==undefined)yl=opts.yLabel;
  if(opts.zLabel!==undefined)zl=opts.zLabel;
  if(opts.a11yLabel!==undefined)cv.setAttribute('aria-label',opts.a11yLabel);
  if(opts.a11yDesc!==undefined)cv.title=opts.a11yDesc;
  if(opts.hoverSlots!==undefined)window['_hs3d_'+cid]=opts.hoverSlots;
  if(opts.palette&&opts.palette.length){PAL=opts.palette.slice();BP=null;}
  if(opts.colorHex!==undefined)PAL=[opts.colorHex];
  if(opts.width||opts.height){
    if(opts.width)W=opts.width;
    if(opts.height)H=opts.height;
    wrap.style.width=W+'px';
    wrap.style.aspectRatio=W+'/'+H;
    cv.width=W*dpr;cv.height=H*dpr;
    g.scale(dpr,dpr);
    if(_glcv){_glcv.width=W*dpr;_glcv.height=H*dpr;}
  }
  wake();
};
paint();
var xBtn=document.getElementById(cid+'x');
xBtn.addEventListener('mousedown',function(e){e.stopPropagation();});
xBtn.addEventListener('click',function(e){
  e.stopPropagation();
  var a=document.createElement('a');
  a.download=(ttl||'sera-chart-3d')+'.png';
  a.href=cv.toDataURL('image/png');
  a.click();
});
var zBtn=document.getElementById(cid+'z');
zBtn.addEventListener('mousedown',function(e){e.stopPropagation();});
zBtn.addEventListener('click',function(e){e.stopPropagation();doZoomUp();});
wrap.addEventListener('mousedown',function(e){
  if(e.target===xBtn||e.target===zBtn)return;
  if(e.shiftKey||e.button===2||e.button===1){shiftDrag=true;dg=true;mv=false;lx=e.clientX;ly=e.clientY;e.preventDefault();return;}
  dg=true;mv=false;lx=e.clientX;ly=e.clientY;dwX=e.clientX;dwY=e.clientY;velY=0;velP=0;e.preventDefault();
});
window.addEventListener('mousemove',function(e){
  if(dg&&shiftDrag){
    panX+=(e.clientX-lx);panY+=(e.clientY-ly);lx=e.clientX;ly=e.clientY;wake();return;
  }
  if(dg){
    var dx=e.clientX-lx,dy=e.clientY-ly;
    if(Math.abs(e.clientX-dwX)>3||Math.abs(e.clientY-dwY)>3)mv=true;
    velY=dx*0.008;velP=dy*0.008;
    yaw+=velY;pitch=Math.max(-1.47,Math.min(1.47,pitch+velP));
    lx=e.clientX;ly=e.clientY;
    wake();return;
  }
  if(pin)return;
  var bx=wrap.getBoundingClientRect(),sf=W/bx.width,ex=(e.clientX-bx.left)*sf,ey=(e.clientY-bx.top)*sf;
  if(ex<0||ey<0||ex>W||ey>H){hT();return;}
  if(legHt(ex,ey)>=0){wrap.style.cursor='pointer';hT();return;}
  wrap.style.cursor=dg?'grabbing':'grab';
  var idx=ht(ex,ey);if(idx>=0)sT(idx,e.clientX,e.clientY);else hT();
});
function legHt(ex,ey){for(var i=0;i<legHit.length;i++){var lh2=legHit[i];if(ex>=lh2.x0&&ex<=lh2.x1&&ey>=lh2.y0&&ey<=lh2.y1)return lh2.ci;}return -1;}
window.addEventListener('mouseup',function(e){
  if(!dg)return;var wasSh=shiftDrag;dg=false;shiftDrag=false;wake();
  if(wasSh)return;
  if(!mv){var bx=wrap.getBoundingClientRect(),sf=W/bx.width,ex=(e.clientX-bx.left)*sf,ey=(e.clientY-bx.top)*sf;var lci=legHt(ex,ey);if(lci>=0){HIDDEN[lci]=!HIDDEN[lci];recomputeVis();wake();return;}var idx=ht(ex,ey);if(idx>=0){pin=true;piI=idx;sT(idx,e.clientX,e.clientY);doZoomIn(idx);wake();}else{pin=false;piI=-1;tip.className='c3t';wake();}}
});
wrap.addEventListener('wheel',function(e){zoom=Math.max(0.3,Math.min(5,zoom*(e.deltaY>0?1.08:0.93)));wake();e.preventDefault();},{passive:false});
wrap.addEventListener('dblclick',function(){yaw=yaw0;pitch=pitch0;zoom=zoom0;panX=0;panY=0;pin=false;piI=-1;tip.className='c3t';velY=0;velP=0;zvAnim=null;zvState=null;zvHist=[];zBtn.classList.remove('v');wake();});
wrap.addEventListener('mouseleave',function(){if(!pin)hT();});
wrap.addEventListener('contextmenu',function(e){e.preventDefault();});
document.addEventListener('keydown',function(e){
  keys[e.key]=true;wake();
  if(e.key==='Escape'){if(pin){pin=false;piI=-1;tip.className='c3t';wake();}}
  if(e.key===' '){autoR=!autoR;wake();e.preventDefault();}
  if(e.key==='='||e.key==='+'){zoom=Math.min(5,zoom*1.1);wake();}
  if(e.key==='-'){zoom=Math.max(0.3,zoom*0.9);wake();}
  if(e.key==='r'||e.key==='R'){yaw=yaw0;pitch=pitch0;zoom=zoom0;panX=0;panY=0;velY=0;velP=0;wake();}
});
document.addEventListener('keyup',function(e){keys[e.key]=false;});
var t0d=0;
wrap.addEventListener('touchstart',function(e){
  if(e.touches.length===2){t0d=Math.hypot(e.touches[1].clientX-e.touches[0].clientX,e.touches[1].clientY-e.touches[0].clientY);e.preventDefault();return;}
  if(e.touches.length===1){dg=true;mv=false;lx=e.touches[0].clientX;ly=e.touches[0].clientY;dwX=lx;dwY=ly;velY=0;velP=0;e.preventDefault();}
},{passive:false});
wrap.addEventListener('touchmove',function(e){
  if(e.touches.length===2){var nd=Math.hypot(e.touches[1].clientX-e.touches[0].clientX,e.touches[1].clientY-e.touches[0].clientY);if(t0d>0){zoom=Math.max(0.3,Math.min(5,zoom*(nd/t0d)));t0d=nd;wake();}e.preventDefault();return;}
  if(!dg||e.touches.length!==1)return;var dx=e.touches[0].clientX-lx,dy=e.touches[0].clientY-ly;if(Math.abs(e.touches[0].clientX-dwX)>3||Math.abs(e.touches[0].clientY-dwY)>3)mv=true;velY=dx*0.008;velP=dy*0.008;yaw+=velY;pitch=Math.max(-1.47,Math.min(1.47,pitch+velP));lx=e.touches[0].clientX;ly=e.touches[0].clientY;wake();e.preventDefault();
},{passive:false});
wrap.addEventListener('touchend',function(e){if(e.touches.length===0){dg=false;t0d=0;if(!mv){var bx=wrap.getBoundingClientRect(),sf=W/bx.width,ex=(dwX-bx.left)*sf,ey=(dwY-bx.top)*sf;var idx=ht(ex,ey);if(idx>=0){pin=true;piI=idx;sT(idx,dwX,dwY);doZoomIn(idx);wake();}else{pin=false;piI=-1;tip.className='c3t';}}}});
if(typeof IntersectionObserver!=='undefined'){new IntersectionObserver(function(en){vis=en[en.length-1].isIntersecting;if(vis&&need&&!raf)raf=requestAnimationFrame(tick);}).observe(wrap);}
document.addEventListener('visibilitychange',function(){vis=!document.hidden;if(vis&&need&&!raf)raf=requestAnimationFrame(tick);});
"##;

#[cfg(test)]
mod tests {
    use super::ENGINE_3D;

    #[test]
    fn a_heavy_scene_waits_for_the_pointer_before_it_is_drawn_again() {
        let script = std::str::from_utf8(ENGINE_3D).expect("text");
        let hovered = script
            .split_once("function hovered(i){")
            .and_then(|(_, rest)| rest.split_once("\n}"))
            .map(|(body, _)| body)
            .expect("hovered");

        assert!(hovered.contains("if(sceneCost<FAST_SCENE)wake();"));
        assert!(hovered.contains("clearTimeout(hoverTimer);"));
        assert_eq!(hovered.matches("wake()").count(), 1);
        assert_eq!(script.matches("sceneCost=performance.now()-started;").count(), 1);
    }
}
