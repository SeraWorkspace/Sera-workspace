function draw(){
ctx.fillStyle='#fff';
ctx.fillRect(0,0,W,H);
view.axes(ctx,GL);
ctx.save();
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
view.points(ctx,GC);
ctx.save();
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

axes:function(ctx,grid){
var left=box[0];
var right=box[0]+box[2];
var top=box[1];
var bottom=box[1]+box[3];
var rows=ticks(1);
function level(tick){
return top+Math.round((1-tick.at)*box[3]);
}if(grid){
ctx.strokeStyle='#e2e8f0';
ctx.lineWidth=0.5;
rows.filter(function(tick){
return tick.at>0;
}).forEach(function(tick){
rule(ctx,[left,level(tick)],[right,level(tick)]);
});
}ctx.strokeStyle='#cbd5e1';
ctx.lineWidth=1;
rule(ctx,[left,top],[left,bottom]);
rule(ctx,[left,bottom],[right,bottom]);
ctx.fillStyle='#6b7280';
ctx.font='9px Arial';
ctx.textAlign='end';
rows.forEach(function(tick){
ctx.fillText(tick.text,left-4,level(tick)+3);
});
ctx.textAlign='center';
ticks(0).forEach(function(tick){
ctx.fillText(tick.text,left+Math.round(tick.at*box[2]),bottom+14);
});
}

points:function(ctx,colours){
if(view!==base){
self.stamp(ctx,colours);
return;
}groups.forEach(function(points,group){
if(hidden[group])return;
ctx.fillStyle=colours[group]||colours[0];
for(var i=0;
i<points.length;
i+=2){
ctx.fillRect(place(points[i],0),place(points[i+1],1),2,2);
}});
}

function even(axis){
var part=axis?up:across;
return Array.apply(null,{
length:ROWS+1}).map(function(_,i){
var value=scale[axis*2]+part(i/ROWS)*scale[axis*2+1];
return{
at:i/ROWS,value:value,text:value>=1000?Math.round(value)+'':value.toFixed(2)};
});
}

function rule(ctx,from,to){
ctx.beginPath();
ctx.moveTo(from[0],from[1]);
ctx.lineTo(to[0],to[1]);
ctx.stroke();
}

function place(value,axis){
var from=view[axis][0];
var span=view[axis][1]-from;
return box[axis]+Math.floor((value-from)*box[axis+2]/span);
}
