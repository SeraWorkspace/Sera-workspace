function draw(){
offX=held(offX,pW);
offY=held(offY,pH);
ctx.setTransform(1,0,0,1,0,0);
ctx.clearRect(0,0,W,H);
ctx.fillStyle='#ffffff';
ctx.fillRect(0,0,W,H);
ctx.font='11px Arial,sans-serif';
ctx.fillStyle='#1a202c';
ctx.textAlign='center';
ctx.font='700 15px -apple-system,Arial,sans-serif';
ctx.fillText('L\'été <b> & 東京',W/2,22);
var r=visRange();
ctx.strokeStyle='#e2e8f0';
ctx.fillStyle='#6b7280';
ctx.font='9px Arial,sans-serif';
for(var i=0;
i<=5;
i++){
var f=i/5,dx=r[0]+f*(r[1]-r[0]),sx=pL+(dx-minX)/rX*pW*scale+offX;
if(sx<pL-1||sx>pL+pW+1)continue;
if(GL){
ctx.beginPath();
ctx.moveTo(sx,pT);
ctx.lineTo(sx,pT+pH);
ctx.stroke();
}ctx.textAlign='center';
ctx.fillText(fmt(dx),sx,pT+pH+14);
}ctx.textAlign='right';
for(var i=0;
i<=5;
i++){
var f=i/5,dy=r[2]+f*(r[3]-r[2]),sy=pT+pH-(dy-minY)/rY*pH*scale-offY;
if(sy<pT-1||sy>pT+pH+1)continue;
if(GL){
ctx.beginPath();
ctx.moveTo(pL,sy);
ctx.lineTo(pL+pW,sy);
ctx.stroke();
}ctx.fillText(fmt(dy),pL-6,sy+3);
}ctx.strokeStyle='#64748b';
ctx.beginPath();
ctx.moveTo(pL,pT);
ctx.lineTo(pL,pT+pH);
ctx.lineTo(pL+pW,pT+pH);
ctx.stroke();
ctx.textAlign='center';
ctx.fillStyle='#374151';
ctx.fillText(XL,pL+pW/2,H-6);
ctx.save();
ctx.translate(14,pT+pH/2);
ctx.rotate(-Math.PI/2);
ctx.textAlign='center';
ctx.fillStyle='#374151';
ctx.fillText(YL,0,0);
ctx.restore();
ctx.save();
ctx.beginPath();
ctx.rect(pL,pT,pW,pH);
ctx.clip();
ctx.translate(pL+offX,pT+offY);
ctx.scale(scale,scale);
if(MODE===1){
ctx.strokeStyle=COLOR;
ctx.lineWidth=Math.max(0.6,1.6/scale);
ctx.beginPath();
for(var i=0;
i<N;
i++){
var x=PTS[i*2],y=PTS[i*2+1];
if(i===0)ctx.moveTo(x,y);
else ctx.lineTo(x,y);
}ctx.stroke();
}else{
ctx.fillStyle=COLOR;
var r2=Math.max(0.8,2.2/scale);
for(var i=0;
i<N;
i++){
var x=PTS[i*2],y=PTS[i*2+1];
ctx.beginPath();
ctx.arc(x,y,r2,0,6.2832);
ctx.fill();
}}ctx.restore();
}
