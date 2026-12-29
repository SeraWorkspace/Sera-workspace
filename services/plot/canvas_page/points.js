function draw(){
ctx.setTransform(1,0,0,1,0,0);
ctx.fillStyle='#ffffff';
ctx.fillRect(0,0,W,H);
ctx.lineWidth=1;
ctx.textAlign='center';
ctx.fillStyle='#1a202c';
ctx.font='700 15px -apple-system,Arial,sans-serif';
if(TITLE)ctx.fillText(TITLE,W/2,22);
frame();
names();
ctx.save();
ctx.beginPath();
ctx.rect(pL,pT,pW,pH);
ctx.clip();
ctx.translate(pL,pT);
if(MODE===1)line();
else dots();
ctx.restore();
}

function frame(){
ctx.strokeStyle='#e2e8f0';
ctx.fillStyle='#6b7280';
ctx.font='9px Arial,sans-serif';
ctx.textAlign='center';
view.ticks(0).forEach(function(tick){
var x=pL+tick.at*pW;
if(GL)view.rule(ctx,[x,pT],[x,pT+pH]);
ctx.fillText(label(tick),x,pT+pH+14);
});
ctx.textAlign='right';
view.ticks(1).forEach(function(tick){
var y=pT+pH-tick.at*pH;
if(GL)view.rule(ctx,[pL,y],[pL+pW,y]);
ctx.fillText(label(tick),pL-6,y+3);
});
ctx.strokeStyle='#64748b';
ctx.beginPath();
ctx.moveTo(pL,pT);
ctx.lineTo(pL,pT+pH);
ctx.lineTo(pL+pW,pT+pH);
ctx.stroke();
}

function names(){
ctx.textAlign='center';
ctx.fillStyle='#374151';
if(XL)ctx.fillText(XL,pL+pW/2,H-6);
if(!YL)return;
ctx.save();
ctx.translate(14,pT+pH/2);
ctx.rotate(-Math.PI/2);
ctx.fillText(YL,0,0);
ctx.restore();
}

function line(){
THIN=THIN||thin(PTS,N,{
left:0,top:0,across:1,down:1,width:Number.MAX_VALUE,whole:true});
var spots=thin(THIN,THIN.length/2,sight());
ctx.strokeStyle=COLOR;
ctx.lineWidth=1.6;
ctx.beginPath();
for(var i=0;
i<spots.length;
i+=2)ctx.lineTo(spots[i],spots[i+1]);
ctx.stroke();
}

function dots(){
var from=sight();
ctx.fillStyle=COLOR;
for(var i=0;
i<N;
i++){
var x=(PTS[i*2]-from.left)*from.across;
var y=(PTS[i*2+1]-from.top)*from.down;
if(x<-3||x>pW+3||y<-3||y>pH+3)continue;
ctx.beginPath();
ctx.arc(x,y,2.2,0,6.2832);
ctx.fill();
}}

function label(tick){
return view.rest()?fmt(tick.value):tick.text;
}

function fmt(value){
return Math.abs(value)>=1000?Math.round(value).toLocaleString():(Math.round(value*100)/100).toString();
}

function sight(){
var range=view.view();
var left=range[0][0];
var top=range[1][0];
return{
left:left,top:top,across:pW/(range[0][1]-left),down:pH/(range[1][1]-top),width:pW,whole:view.rest()};
}

function thin(points,count,sight){
var FAR=Number.MAX_VALUE;
var kept=[];
var round=sight.whole?Math.floor:Number;
var least=sight.left-1/sight.across;
var most=sight.left+(sight.width+1)/sight.across;
var i=0;
function level(at){
return round((points[2*at+1]-sight.top)*sight.down);
}function keep(at){
kept.push(round((points[2*at]-sight.left)*sight.across),level(at));
}function ends(x){
if(x<least)return[-FAR,least];
if(x>=most)return[most,FAR];
var column=Math.floor((x-sight.left)*sight.across);
return[column,column+1].map(function(at){
return sight.left+at/sight.across;
});
}while(i<count){
var from=i;
var x=points[2*i];
var side=ends(x);
var start=Math.min(x,side[0]);
var stop=Math.max(x+1e-9,side[1]);
var away=x<least||x>=most;
var low=i;
var high=i;
var bottom=points[2*i+1];
var top=bottom;
for(i++;
i<count;
i++){
x=points[2*i];
if(x<start||x>=stop)break;
var y=points[2*i+1];
if(y<bottom){
bottom=y;
low=i;
}else if(y>top){
top=y;
high=i;
}}var last=i-1;
keep(from);
if(!away&&level(low)!==level(from))keep(low);
if(!away&&level(high)!==level(low))keep(high);
if(last!==from&&(away||level(last)!==level(high)))keep(last);
}return kept;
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
