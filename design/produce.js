// Shared 56 × 48 grid. Every shape is drawn before the common face and props.
const produce = [
 ['番茄','卷翘的绿蒂','#fbe2d8'],
 ['胡萝卜','三束冲天叶','#ffe8c6',0xff8630,0xffbf57,0xc44723,10],
 ['西兰花','蓬松的卷发','#dbefd8',0x9dd35b,0xd6f694,0x48995c,13],
 ['南瓜','弯梗和瓜瓣','#ffedc1',0xff962e,0xffcc48,0xcb521b,16],
 ['茄子','歪歪的紫帽','#eae1fa',0x9662cc,0xc99aff,0x5a398a,13],
 ['玉米','两片绿外套','#eff0cb',0xffcb38,0xffec78,0xec8834,14],
 ['草莓','爱心形果尖','#ffdee2',0xfb4860,0xff8590,0xca2850,11],
 ['橙子','一片斜叶','#ffe6cc',0xff951d,0xffc43c,0xe45e18,14],
 ['蓝莓','星形小皇冠','#dfe9ff',0x657edc,0x92bfff,0x4448a1,14],
 ['西瓜','弯弯的瓜皮','#fce0d5',0xff6068,0xff9386,0xe33653,15],
 ['梨','小雀斑和细梗','#edf2cf',0xc6d946,0xf2f670,0x88ae35,14],
 ['菠萝','尖叶和菱格纹','#ffefc4',0xffb72e,0xffdf54,0xcf711f,12]
].map(([name,detail,tint,base,shine,shade,reach],id)=>({
 name,detail,tint,base,shine,reach,
 draw({r,oval,ink,cream,sway}){
  const green=0x398455,lime=0x94cb46,deep=0x235b49
  // Silhouette keyframes describe half-width and optional horizontal offset by row.
  function body(rows,paint){
   const end=rows.at(-1)[0]
   for(let y=rows[0][0];y<=end;y++){
    const i=rows.findIndex(a=>a[0]>=y),a=rows[Math.max(0,i-1)],b=rows[i]
    const lerp=j=>Math.round((a[j]||0)+((b[j]||0)-(a[j]||0))*(y-a[0])/(b[0]-a[0]||1))
    const w=lerp(1),x=28+lerp(2)
    r(x-w,y,w*2+1,1)
    if(y<rows[0][0]+2||y>end-2)continue
    for(let dx=2-w;dx<=w-2;dx++){
     const v=dx/w
     const c=y>end-5||v>.73?shade:y<rows[0][0]+6||v<-.66?shine:base
     r(x+dx,y,1,1,paint?.(dx,y,v,c)??c)
    }
   }
  }
  function leaf(x,y,d=1){
   for(let i=0;i<10;i++){
    const h=Math.min(3,i+1,10-i),xx=x+d*i,yy=y-Math.floor(i*.55)
    r(xx,yy-h,1,2*h+1)
    if(i&&i<9){r(xx,yy-h+1,1,2*h-1,green);r(xx,yy-h+1,1,h,lime)}
   }
  }
  function stem(x,y,d){
   for(let i=0;i<8;i++){
    const xx=x+d*Math.floor(i/2)
    r(xx-2,y-i,5,2);if(i<7)r(xx-1,y-i+1,3,1,0x9a5e3e)
   }
  }
  function crown(){
   for(let d of [-1,1,0]){
    const h=d?10:13
    for(let i=0;i<h;i++){
     const x=28+d*(3+i)+Math.round(sway*i/h),w=i>h-3?1:3
     r(x-w,14-i,2*w+1,2)
     if(i<h-1){r(x-w+1,15-i,2*w-1,1,green);r(x-w+1,15-i,w,1,lime)}
    }
   }
  }
  function glint(x,y){r(x,y,3,2,cream);r(x-2,y+2,2,3,cream)}
  const round=[[9,5],[11,11],[15,16],[21,19],[29,19],[35,16],[39,11],[41,5]]
  switch(id){
   case 1:
    for(let i of [-1,0,1]){
     const x=28+i*8+sway,y=i?7:5
     oval(x,y,4,4,ink);oval(x,y,3,3,green);r(x-2,y-2,3,2,lime)
     for(let j=0;j<8;j++){const a=x-i*Math.floor(j*.7);r(a-2,y+2+j,5,1);r(a-1,y+2+j,3,1,lime)}
    }
    body([[12,9],[14,14],[18,17],[24,17],[30,15],[36,10],[41,5],[43,2]])
    for(const [x,y,w] of [[13,20,6],[36,17,5],[39,26,4],[21,35,6],[29,38,5]])r(x,y,w,1,shade)
    glint(18,15);break
   case 2:
    body([[12,18],[21,17],[29,16],[38,15],[41,10]],(x,y,v,c)=>y>33&&x%6===0?0x83bb4e:c)
    for(const [x,y,w,h] of [[13,16,9,7],[42,15,9,7],[19,11,9,7],[38,12,10,8],[28+sway,9,9,8]]){
     oval(x,y,w,h,ink);oval(x,y,w-2,h-2,green);oval(x-1,y-1,w-3,h-3,0x60b746)
     r(x-4,y-3,4,2,lime);r(x-1,y-5,3,2,lime)
    }
    for(const [x,y] of [[12,13],[20,9],[27,7],[35,10],[42,14]]){
     oval(x,y,4,3,0x60b746);r(x-2,y-2,3,2,lime);r(x+2,y,2,2,green)
    }
    break
   case 3:
    stem(28,13,1);leaf(26,10,-1)
    for(const x of [15,41,21,35,28]){
     const h=x===28?16:x===21||x===35?15:13
     oval(x,26,10,h,ink);oval(x,26,8,h-2,shade);oval(x-1,25,7,h-3,base);oval(x-2,21,5,h-8,shine)
    }
    glint(15,17);break
   case 4:
    body([[8,4,5],[12,10,5],[17,14,3],[24,17,1],[30,19,-1],[36,17,-2],[40,12,-2],[42,5,-3]])
    stem(33,11,1)
    for(const [x,y] of [[25,13],[39,13],[32,14]]){oval(x,y,6,4,ink);oval(x,y-1,5,3,green)}
    r(28,10,8,5,green);r(28,11,5,2,lime);glint(20,18);break
   case 5:
    for(const x of [24,28,32]){r(x,3+Math.abs(x-28)/2,3,7);r(x+1,5+Math.abs(x-28)/2,1,5,base)}
    body([[6,5],[9,11],[14,15],[20,17],[35,17],[41,11]],(x,y,v,c)=>{
     if(y>19&&y<32&&Math.abs(x)<13)return c
     return y%5===0||Math.abs(x+3)%6===0?shade:y%5===1?shine:c
    })
    for(let d of [-1,1])for(let i=0;i<18;i++){
     const x=28+d*(19-Math.floor(i*.58)),w=Math.min(9,1+Math.floor(i*.65),19-i)
     r(x-w,24+i,w*2+1,1);if(i>1&&i<17){r(x-w+1,24+i,2*w-1,1,green);r(x-w+2,24+i,w,1,lime)}
    }
    break
   case 6:
    body([[10,10],[12,15],[16,19],[23,19],[30,16],[36,11],[41,5],[43,2]])
    leaf(27,13,-1);leaf(29,13,1);r(26+sway,5,5,10);r(27+sway,6,3,8,lime);leaf(26,12,-1);leaf(30,12,1);oval(28,13,4,3,ink);oval(28,12,3,3,green)
    for(const [x,y] of [[14,17],[20,16],[27,18],[35,16],[41,18],[12,24],[43,24],[21,33],[27,35],[34,33],[28,39]]){
     r(x,y,2,3,shade);r(x,y,2,2,0xffef93)
    }
    break
   case 7:
    body(round);stem(28,12,-1);leaf(29+sway,10,1);glint(17,15)
    for(const [x,y] of [[37,34],[34,36],[40,32],[15,26],[12,23],[39,17]])r(x,y,2,1,shade)
    break
   case 8:
    body([[10,7],[13,14],[18,18],[23,20],[30,20],[36,16],[40,10],[41,6]])
    for(let [w,k] of [[0,ink],[2,shade]]){
      r(18+w,8+w,21-2*w,7-w,k);r(25+w,4+w,7-2*w,14-w,k);r(21+w,11,15-2*w,6-w,k)
    }
    r(22,10,13,2,0x8995ff);r(26,12,5,3,ink);glint(16,16);break
   case 9:
    body([[4,2],[8,6],[17,13],[24,19],[30,24],[34,23],[39,16],[42,8]],(x,y,v,c)=>{
     const d=y+x*x/50
     return d>=39?green:d>=37?lime:d>=35?cream:c
    })
    for(const [x,y] of [[27,11],[22,17],[32,16],[15,24],[40,23],[22,31],[33,31]])r(x,y,2,3,ink)
    break
   case 10:
    body([[9,5,-2],[13,9,-2],[19,12,-1],[24,17],[30,20],[35,19],[40,13],[42,6]])
    stem(26,11,1);leaf(24+sway,10,-1);glint(20,14)
    for(const [x,y] of [[19,33],[24,34],[22,36],[34,33],[38,34],[35,36]])r(x,y,1,1,0x987036)
    break
   case 11:
    crown();leaf(27,13,-1);leaf(29,13,1)
    body([[11,7],[15,14],[20,17],[35,17],[39,14],[42,8]],(x,y,v,c)=>{
     if(y>=20&&y<=31&&Math.abs(x)<11)return c
     return (x+y)%8===0||(x-y)%8===0?shade:c
    })
    for(const x of [18,26,34])r(x,16,3,2,cream)
  }
 }
}))
function produceFrame(id,mode=0,frame=0){return sprite(mode,frame,id?produce[id]:null)}
