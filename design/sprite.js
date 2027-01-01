/* A 56 × 48 pixel grid. Identical frames are used by the preview and the Win32 sprite sheet. */
function sprite(mode,frame=0,skin=null){
 const buf=new Uint8Array(56*48*4),ink=0x402633,burg=0x902e3e,red=0xfa5039,
 coral=0xff7048,light=0xffa06d,cream=0xfff2d5,white=0xfffcef,leaf=0x408249,mint=0x87be43,
 petrol=0x285263,teal=0x568697,gold=0xffc449
 let y0=0
 function r(x,y,w,h,c=ink){
  for(let j=y+y0;j<y+y0+h;j++)for(let i=x;i<x+w;i++){
    if(i<0||j<0||i>=56||j>=48)continue
    const p=(j*56+i)*4;buf[p]=c>>16;buf[p+1]=c>>8;buf[p+2]=c;buf[p+3]=255
  }
 }
 function oval(x,y,w,h,c){
  for(let i=-h;i<=h;i++){let m=Math.round(w*Math.sqrt(1-(i/(h+.24))**2));r(x-m,y+i,m*2+1,1,c)}
 }
 function star(x,y){r(x-1,y-3,3,7,burg);r(x-3,y-1,7,3,burg);r(x,y-2,1,5,gold);r(x-2,y,5,1,gold);r(x,y,1,1,white)}
 const active=mode===1,paused=mode===2,rest=mode===3||mode===4,done=mode===5,
 blink=frame===1, lift=frame===2?2:frame===3?-1:frame===4?-2:0
 y0=lift+(rest?2:0)
 for(let x of [15,31]){
  oval(x+4,41,6,3,ink);r(x,40,9,3,0x803947);r(x+1,40,7,1,0xc54d45)
 }
 if(active){
  for(let [d,col]of [[0,ink],[2,teal]]){
   r(18,4+d,20,6-d,col);r(13,6+d,6,6-d,col);r(37,6+d,6,6-d,col)
   r(9+d,10,6-d,6,col);r(41,10,6-d,6,col);r(6+d,15,6-d,12,col);r(44,15,6-d,12,col)
  }
 }
 const sway=frame===2?1:frame===3?-1:0
 if(skin){skin.draw({r,oval,ink,cream,sway})}else{
 oval(27,26,20,15,ink);oval(29,26,19,15,ink)
 oval(28,26,18,13,burg);oval(28,25,18,12,0xd63738)
 oval(27,24,17,11,red);oval(26,21,14,8,coral);oval(27,25,14,7,red)
 r(13,18,2,4,light);r(15,16,4,3,light);r(15,17,2,2,cream);r(12,22,2,2,light)
 r(39,32,2,2,0xff7455);r(36,34,3,1,0xff7455)
 // Crown with a curved stem and two offset leaves.
 for(let [d,k] of [[0,ink],[1,leaf]]){
  for(let [x,y,w,h] of [[25,6,6,10],[28+sway,3,6,6],[31+sway,2,5,5],[16,7,7,6],[20,9,9,6],[30,8,10,6],[37,7,5,5],[16,13,10,4],[22,12,6,5],[26,13,6,7],[31,12,7,5],[36,14,5,4]])
   r(x+d,y+d,w-d*2,h-d*2,k)
 }
 r(32+sway,3,3,2,mint);r(29+sway,5,4,2,mint);r(17,8,5,2,mint);r(21,10,6,2,mint)
 r(19,13,6,2,mint);r(26,11,6,3,mint);r(28,14,2,3,mint);r(33,10,6,2,mint);r(38,8,3,2,0xb7da54)
 }
 if(mode===4){r(17,6,24,9);r(21,3,16,4);r(13,5,11,5);r(19,7,20,6,0x6677be);r(22,5,14,5,0x899bec);r(15,6,7,3,0x899bec);r(16,12,26,5);r(17,13,24,3,cream);oval(13,10,4,4,ink);oval(13,10,2,2,white)}
 for(let x of [20,36]){
   if(done||frame===5){r(x-3,25,2,2);r(x-1,23,3,2);r(x+2,25,2,2)}
   else if(rest||blink){r(x-2,26,5,2);r(x-3,25,1,2);r(x+3,25,1,2)}
   else{r(x-2,22,5,6);r(x-1,21,3,8);r(x-1,22,2,2,white);r(x,26,1,1,0x9b6462)}
   r(x+(x===20?-6:1),29,6,2,0xff967b);r(x+(x===20?-5:2),29,1,1,cream)
 }
 if(rest){r(26,29,4,2);r(27,28,2,4)}
 else if(done){r(25,28,7,4);r(26,32,5,1);r(27,30,3,2,0xffad97)}
 else{r(25,27,2,2);r(30,27,2,2);r(27,29,3,1)}
 if(active){
  for(let x of [3,42]){
   r(x,22,11,10);r(x+2,19,7,15);r(x+1,20,9,13)
   r(x+2,22,7,10,petrol);r(x+3,21,5,10,teal)
   r(x+3,22,4,2,0xafdcd6);r(x+4,25,3,4,gold);r(x+3,26,5,2,gold)
  }
 }
 if(rest){
  r(9,32,39,9);r(12,39,33,5);r(11,33,35,6,0x509488);r(14,38,29,5,0x509488)
  for(let x=15;x<43;x+=8)r(x,35,3,8,0x73bb99)
  r(12,35,33,2,0x90d3ae);r(14,40,29,1,0x90d3ae)
  r(10,31,37,5);r(12,32,33,3,cream);r(12,34,33,1,0xe4c899)
 }
 if(paused){r(23,32,16,6);r(22,31,13,10);r(24,33,9,6,cream);r(25,33,7,2,0x955334);r(35,34,2,2,white);r(27,36,3,2,red)}
 for(let i of [0,1]){
   const x=rest?(i?40:16):paused?(i?36:20):done?(i?48:8):(i?28+(skin?.reach??14):28-(skin?.reach??14))
   const y=rest?33:paused?36:done?29:35
   oval(x,y,4,3,ink);oval(x,y-1,3,2,skin?.shine??light);r(x-2,y-2,4,2,skin?.base??coral)
 }
 if(done){star(6,14);star(48,10);star(39,4)}

 return buf
}
