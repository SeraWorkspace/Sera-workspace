function draw(){
ctx.fillStyle='#fff';
ctx.fillRect(0,0,W,H);
if(GL){
ctx.strokeStyle='#e2e8f0';
ctx.lineWidth=0.5;
for(var i=1;
i<=5;
i++){
var gy=pT+Math.round((1-i/5)*pH);
ctx.beginPath();
ctx.moveTo(pL,gy);
ctx.lineTo(pL+pW,gy);
ctx.stroke();
}}ctx.strokeStyle='#cbd5e1';
ctx.lineWidth=1;
ctx.beginPath();
ctx.moveTo(pL,pT);
ctx.lineTo(pL,pT+pH);
ctx.stroke();
ctx.beginPath();
ctx.moveTo(pL,pT+pH);
ctx.lineTo(pL+pW,pT+pH);
ctx.stroke();
ctx.fillStyle='#6b7280';
ctx.font='9px Arial';
ctx.textAlign='end';
for(var i=0;
i<=5;
i++){
var f=i/5,yp=pT+Math.round((1-f)*pH),yv=minY+view.up(f)*rY;
ctx.fillText(yv>=1000?Math.round(yv)+'':yv.toFixed(2),pL-4,yp+3);
}ctx.textAlign='center';
for(var i=0;
i<=5;
i++){
var f=i/5,xp=pL+Math.round(f*pW),xv=minX+view.across(f)*rX;
ctx.fillText(xv>=1000?Math.round(xv)+'':xv.toFixed(2),xp,pT+pH+14);
}ctx.save();
ctx.translate(14,pT+pH/2);
ctx.rotate(-Math.PI/2);
ctx.font='11px Arial';
ctx.fillStyle='#374151';
ctx.textAlign='center';
ctx.fillText('price',0,0);
ctx.restore();
ctx.font='11px Arial';
ctx.fillStyle='#374151';
ctx.textAlign='center';
ctx.fillText('time',pL+pW/2,H-4);
ctx.font='700 14px -apple-system,Arial,sans-serif';
ctx.fillStyle='#1a202c';
ctx.textAlign='center';
ctx.fillText('L\'été <b> & 東京',W/2,22);
for(var gi=0;
gi<GD.length;
gi++){
if(hidden[gi])continue;
var a=GDD[gi];
ctx.fillStyle=GC[gi]||GC[0];
for(var i=0;
i<a.length;
i+=2)ctx.fillRect(view.x(a[i]),view.y(a[i+1]),2,2);
}ctx.save();
view.clip(ctx);
ctx.strokeStyle='#ef4444';
ctx.lineWidth=2;
ctx.setLineDash([8,4]);
ctx.beginPath();
ctx.stroke();
ctx.setLineDash([]);
ctx.restore();
ctx.fillStyle='#6b7280';
ctx.font='10px Arial';
ctx.textAlign='left';
ctx.fillText('n=10000',pL+4,pT+pH-8);
ctx.textAlign='left';
ctx.font='11px Arial';
if(!hidden[0]){
ctx.globalAlpha=1;
}else{
ctx.globalAlpha=0.28;
}ctx.fillStyle='#6366f1';
ctx.beginPath();
ctx.arc(728,50,6,0,2*Math.PI);
ctx.fill();
ctx.globalAlpha=1;
ctx.fillStyle='#374151';
ctx.fillText(GN[0]||'',739,55);
if(!hidden[1]){
ctx.globalAlpha=1;
}else{
ctx.globalAlpha=0.28;
}ctx.fillStyle='#f43f5e';
ctx.beginPath();
ctx.arc(728,72,6,0,2*Math.PI);
ctx.fill();
ctx.globalAlpha=1;
ctx.fillStyle='#374151';
ctx.fillText(GN[1]||'',739,77);
ctx.globalAlpha=1;
}
