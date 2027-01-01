const openSettings=settings
let closing=null
settings=function(){
 if(closing){closing.cancel();closing=null}
 openSettings()
 dlg.animate([{opacity:0},{opacity:1}],{duration:165,easing:'ease-out'})
}
$('#settings').onclick=settings
all('.opts').forEach(b=>b.onclick=settings)
function dismiss(){
 if(closing||!dlg.open)return
 closing=dlg.animate([{opacity:1},{opacity:0}],{duration:140,easing:'ease-in'})
 closing.onfinish=()=>{dlg.close();closing=null}
}
dlg.oncancel=e=>{e.preventDefault();dismiss()}
$('#cancel').onclick=dismiss
$('form').onsubmit=e=>{e.preventDefault();mins=all('input').map(x=>+x.value);round%=mins[3];if(!state)start(0,false);dismiss();note('已应用到本次预览')}
