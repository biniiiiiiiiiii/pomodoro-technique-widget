import fs from 'node:fs'
const read=f=>fs.readFileSync(new URL(f,import.meta.url),'utf8')
let html=read('styles.html')
const css=`
#sky{grid-template-columns:1fr;min-height:486px;height:calc(100svh - 222px)}
article{padding:0}.unit.pet{scale:var(--zoom,2);width:132px;gap:9px}
.badge{width:132px;height:52px;border:2px solid #482c32;border-radius:17px;gap:13px;background:#fff9e9;box-shadow:inset 0 -3px #eddaba,0 2px #482c3230}
.badge:before{width:11px;height:11px;background:#fff9e9;border:solid #482c32;border-width:0 2px 2px 0;bottom:-7px}
.timebox{display:grid;justify-items:center;gap:1px}.clock{line-height:22px;letter-spacing:-1px;font-size:23px}
.status{font-size:11px;color:#8c392e;letter-spacing:1px}
.action{height:31px;width:31px;box-shadow:inset 0 -2px #41212c38;transition:transform 140ms cubic-bezier(.2,.8,.3,1)}
.action:active{transform:scale(.92)}
.face{width:112px;height:96px;filter:drop-shadow(0 2px #47293832)}
.pet .tools{font-size:12px}.pet .tools button{padding:6px 8px}
#states{gap:8px;justify-content:center}#states button{display:flex;flex-direction:column;align-items:center;padding:6px 13px 9px;gap:5px;border:1px solid transparent;font-size:13px}
#states button[aria-pressed=true]{background:#ffece1;border-color:#e99e7c;color:#75251e}
#states button:hover{background:#f4e9d9}
#states canvas{width:56px;height:48px;image-rendering:pixelated}
footer{min-height:144px;justify-content:space-between;gap:10px}
.hint{line-height:1.9}.hint strong{color:#292732;font-size:16px}
#size{min-width:84px}
@media(max-width:1060px){footer{justify-content:center}.hint{display:none}#sky{height:calc(100svh - 224px)}}
@media(max-width:790px){#sky{padding:0;height:54svh;min-height:360px}.unit.pet{scale:var(--zoom,1.5)}#states{gap:0}#states button{padding:5px 3px}#states canvas{width:46px;height:auto}footer{padding:12px 0}header small{display:none}nav button{padding:5px}nav{gap:1px}#size{min-width:auto}header{justify-content:center}}
@media(prefers-reduced-motion:reduce){.action:active{transform:none}.action{transition:none}}
`
html=html.replace('</style>',css+'</style>').replace('桌面样式预览','伙伴模式').replace('桌面样式预览','伙伴模式 · 132 × 157 px')
.replace(/<article>[\s\S]*?<div id="notice"/,`<article><div class="demo"><div class="unit pet"><div class="badge"><div class="timebox"><span class="status"></span><button class="clock"></button></div><button class="action"></button></div><canvas width="56" height="48" class="face" aria-label="番茄伙伴"></canvas></div></div></article><div id="notice"`)
.replace('三款同步计时　·　点击时间开始或暂停　·　拖动移位　·　右键更多','<strong>轻点时间，开始或暂停</strong><br>点番茄打招呼 · 拖动移位 · 右键更多').replace('恢复布局','回到中央')
.replace(/function draw\([\s\S]*?<\/script>/,read('sprite.js')+`
const motion=matchMedia('(prefers-reduced-motion:reduce)')
let seq,blink
function renderSprite(cv,m,f=0){cv.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(sprite(m,f)),56,48),0,0)}
function play(hello=false){
 clearTimeout(seq);clearTimeout(blink)
 const frames=motion.matches?[0]:hello?[2,3,5,5,0]:state===5?[2,3,4,4,3,0,2,0]:state===1?[2,3,0]:state>=3?[1,2,0]:[2,0]
 const step=()=>{renderSprite($('.face'),state,frames.shift());if(frames.length)seq=setTimeout(step,85);else if(!motion.matches&&state<3)blink=setTimeout(()=>{renderSprite($('.face'),state,1);seq=setTimeout(()=>{renderSprite($('.face'),state);blink=setTimeout(blinkAgain,6500)},120)},5200)}
 function blinkAgain(){if(motion.matches)return;renderSprite($('.face'),state,1);seq=setTimeout(()=>{renderSprite($('.face'),state);blink=setTimeout(blinkAgain,7400)},120)}
 step()
}
motion.onchange=()=>play()
<\/script>`)
.replace("all('.face').forEach(c=>draw(c,!!phase&&state!==5,state===1,state===2,state===5))","play()")
.replace('paint();setInterval(tick,250)',`all('#states button').forEach((btn,i)=>{const c=document.createElement('canvas');c.width=56;c.height=48;renderSprite(c,i);btn.prepend(c)})
$('.face').onclick=()=>play(true)
paint();setInterval(tick,250)`)
.replace('a.top-b.top>65','a.top-b.top>82').replace('b.bottom-a.bottom<65','b.bottom-a.bottom<82')
fs.writeFileSync(new URL('index.html',import.meta.url),html)


html=html.replace('</script></html>',read('dialog.js')+'</script></html>')
fs.writeFileSync(new URL('index.html',import.meta.url),html)
