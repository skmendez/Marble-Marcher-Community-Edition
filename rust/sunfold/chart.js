function distanceText(units){
  return units>=10?(units/10).toFixed(2)+' km':Math.round(units*100)+' m'
}

// An orthographic chart centred on the sun or the closest body. The
// solver supplies the moving reference position for every future point.
function flightChart(ship,dismiss,follow,logbook) {
  const view=$('orrery'), g=view.getContext('2d')
  const colour=['#7bd5cd','#6bb8dd','#adcbff','#e5a56d','#ffcd77']
  const names=colour.map((_,i)=>ship.name(i))
  const sliders=['pro','radial','normal'].map($)
  const dv=()=>sliders.map(sl=>Number(sl.value)/100)
  const sub=(a,b)=>a.map((x,j)=>x-b[j])
  const mul=(a,t)=>a.map(x=>x*t)
  const dot=(a,b)=>a.reduce((s,x,j)=>s+x*b[j],0)
  const unit=a=>mul(a,1/Math.max(.000001,Math.hypot(...a)))
  const xyz=(v,i)=>Array.from(v.slice(3*i,3*i+3))
  let local=true,planning=false,near,points=[],start,orbits
  for(const i of [4,0,1,2,3])$('body').add(new Option(names[i],i))
  function open(){
    near=ship.nearest()
    local=!ship.parked()&&ship.distance(near)<11
    planning=false
    start=ship.positions(0)
    // Periods are derived from the same Kepler elements as the simulation.
    orbits=colour.slice(0,4).map((_,i)=>Array.from({length:161},(_,j)=>
      xyz(ship.positions(ship.period(i)*j/160),i)))
    $('body').value=ship.target()
    for(const input of [...sliders,$('delay')])input.value=0
    logbook()
    draw()
  }
  function draw(){
    const w=view.clientWidth,h=view.clientHeight
    if(!w||!h)return
    const ratio=Math.min(2,devicePixelRatio)
    view.width=w*ratio;view.height=h*ratio
    g.scale(ratio,ratio)
    const target=ship.target(),ref=local?near:4
    const centre=xyz(start,ref)
    const span=local?80:150
    const delay=planning?Number($('delay').value):0
    const path=ship.project(ref,...(planning?dv():[0,0,0]),span,delay)
    const base=planning?ship.project(ref,0,0,0,span,0):null
    const body=xyz(start,5)
    const radius=ref===4?6:4.5
    const r=sub(body,centre)
    const along=unit(r)
    const vel=Array.from(ship.velocity(ref))
    let tangential=sub(vel,mul(along,dot(vel,along)))
    if(Math.hypot(...tangential)<.001){
      const axis=Math.abs(along[1])<.9?[0,1,0]:[1,0,0]
      tangential=sub(axis,mul(along,dot(axis,along)))
    }
    const u=local?along:[1,0,0],v=local?unit(tangential):[0,0,1]
    let extent=local?Math.max(radius*1.65,Math.hypot(...r)*1.25):81
    // Fit an escape or encounter as well as a closed path, leaving the
    // origin fixed while a slider changes the shape of the orbit.
    for(let j=0;j<path.length;j+=19){
      const sample=path.subarray(j+1,j+19)
      const p=sub(xyz(sample,5),xyz(sample,ref))
      extent=Math.max(extent,Math.abs(dot(p,u)),Math.abs(dot(p,v)))
    }
    const scale=Math.min(w,h)*.41/extent
    const project=p=>[w/2+dot(p,u)*scale,h*.48-dot(p,v)*scale]
    const point=p=>project(sub(p,centre))
    function circle(x,y,r,fill,line){
      g.beginPath();g.arc(x,y,r,0,2*Math.PI)
      if(fill){g.fillStyle=fill;g.fill()}
      if(line){g.strokeStyle=line;g.stroke()}
    }
    const labels=[]
    function label(name,x,y,c){
      g.fillStyle=c;g.font='12px system-ui';g.textAlign='center'
      const half=g.measureText(name).width*.5+4
      x=clamp(x,half,w-half)
      for(const offset of [0,32,-17,49,-34,66,-51]){
        const row=clamp(y+offset,14,h-26)
        if(labels.some(([a,b,r])=>Math.abs(a-x)<r+half&&Math.abs(b-row)<16))continue
        labels.push([x,row,half])
        g.fillText(name,x,row)
        break
      }
    }
    function stroke(list,c,pattern=[],line=1){
      g.lineWidth=line;g.strokeStyle=c;g.setLineDash(pattern);g.beginPath()
      for(const [x,y] of list)g.lineTo(x,y)
      g.stroke();g.setLineDash([]);g.lineWidth=1
    }
    for(let i=0;i<130;i++)circle((i*318.417)%w,(i*751.681)%h,i%5?.44:.75,'#e1f3ff70')
    const cx=w/2,cy=h*.48
    for(let i=1;i<=5;i++)circle(cx,cy,i*Math.min(w,h)*.115,null,'#accbe512')
    stroke([[0,cy],[w,cy]],'#accbe512')
    stroke([[cx,0],[cx,h]],'#accbe512')
    points=[]
    if(!local)orbits.forEach((orbit,i)=>stroke(orbit.map(point),target===i?colour[i]+'b0':'#b2c7d840'))
    const bodies=local?[ref]:[4,0,1,2,3]
    if(!local)for(const i of bodies){
      const [x,y]=point(xyz(start,i))
      labels.push([x,y+4,10])
    }
    for(const i of bodies){
      const [x,y]=point(xyz(start,i))
      const size=local?Math.max(3,radius*scale):Math.max(i===4?7:4,scale*(i===4?6:3))
      points.push([i,x,y])
      const halo=g.createRadialGradient(x,y,0,x,y,size*(local?1.32:3.6))
      halo.addColorStop(0,colour[i]+(local?'28':'95'))
      halo.addColorStop(1,colour[i]+'00')
      circle(x,y,size*(local?1.32:3.6),halo)
      circle(x,y,size,local?colour[i]+'13':colour[i],colour[i]+'99')
      if(target===i&&!local)circle(x,y,size+5,null,'#ffdea6')
      label(names[i],x,local&&size>45?y+4:y-size-10,colour[i])
    }
    function trajectory(samples,c,dash,wide){
      const list=[]
      for(let j=0;j<samples.length;j+=19){
        const frame=samples.subarray(j+1,j+19)
        list.push(project(sub(xyz(frame,5),xyz(frame,ref))))
      }
      stroke(list,c,dash,wide)
      const [x,y]=list[list.length-1]
      circle(x,y,3,'#0e1821',c)
      for(let j=25;j<list.length;j+=25)circle(...list[j],1.7,c)
      return samples[samples.length-19]
    }
    if(base)trajectory(base,'#a5bacd8a',[4,4],1)
    const end=trajectory(path,'#89e9df',[],1.6)
    if(planning&&delay>0&&delay<=end){
      const k=Math.round(delay*300/span)*19
      const sample=path.subarray(k+1,k+19)
      const [x,y]=project(sub(xyz(sample,5),xyz(sample,ref)))
      circle(x,y,4,'#ffcb71','#fff')
    }
    if(!local&&end>1&&target!==near){
      let closest=Infinity,pair,time
      for(let j=0;j<path.length;j+=19){
        const sample=path.subarray(j+1,j+19)
        const a=xyz(sample,5),b=xyz(sample,target)
        const dist=Math.hypot(...sub(a,b))
        if(dist<closest){closest=dist;pair=[point(a),point(b)];time=path[j]}
      }
      if(time>1) {
        stroke(pair,colour[target]+'7a',[2,4])
        circle(...pair[1],5,null,colour[target])
        label(distanceText(closest)+' · +'+Math.round(time)+' s',pair[1][0],pair[1][1]+20,colour[target])
      }
    }
    const [sx,sy]=point(body)
    circle(sx,sy,7,'#10232d','#fff8')
    circle(sx,sy,3.8,'#fff')
    $('frameLabel').textContent=local?names[ref]+' · orbital plane':'Solar plane'
    $('spanLabel').textContent=end<.5?'':(planning?'Plan':'Coast')+'  +'+Math.round(end)+' s'
    $('range').textContent=distanceText(ship.distance(target))
    pressed('local',local);pressed('global',!local)
    $('go').textContent=ship.can_descend()?(target===4?'Enter sun':'Land'):
      target!==near?'Transfer':ship.distance(near)<radius?'Launch':'Approach'
    $('insert').title='Enter orbit around '+names[near]
    for(const s of sliders)s.nextElementSibling.textContent=(s.value>0?'+':'')+s.value+' m/s'
    $('delay').nextElementSibling.textContent='+'+delay+' s'
    const thrust=sliders.some(s=>Number(s.value))
    $('execute').disabled=thrust&&delay>0&&delay>end+.15
    $('execute').textContent=$('execute').disabled?'Impact first':thrust?(delay?'Schedule':'Burn'):'Coast'
  }
  function toggle(value){
    $('burn').hidden=!(planning=value)
    $('routes').hidden=value
    if(value&&ship.distance(near)<11)local=true
    draw()
  }
  function run(action,look){
    follow(look)
    action()
    dismiss()
  }
  $('body').onchange=()=>{
    ship.select(Number($('body').value))
    local=ship.target()===near&&ship.distance(near)<11
    draw()
  }
  view.onclick=e=>{
    const rect=view.getBoundingClientRect()
    for(const [i,x,y] of points)if(Math.hypot(e.clientX-rect.left-x,e.clientY-rect.top-y)<22){
      $('body').value=i;ship.select(i);draw();break
    }
  }
  $('local').onclick=()=>{local=true;draw()}
  $('global').onclick=()=>{local=false;draw()}
  $('aim').onclick=()=>run(()=>ship.aim(),true)
  $('go').onclick=()=>run(()=>ship.can_descend()?ship.descend():ship.transfer(),true)
  $('insert').onclick=()=>run(()=>ship.orbit(),true)
  $('plan').onclick=()=>toggle(true)
  $('cancel').onclick=()=>toggle(false)
  for(const input of [...sliders,$('delay')])input.oninput=draw
  $('execute').onclick=()=>run(()=>ship.execute(local?near:4,...dv(),Number($('delay').value)),false)
  return {open:()=>{open();toggle(false)},draw}
}
