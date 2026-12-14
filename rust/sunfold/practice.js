const starts=['Circuit','Jumps','Slalom','Dunes','Rollers']
function driveStart(){
  return Math.max(0,starts.findIndex(label=>label.toLowerCase()===search.get('drive')))
}

function practiceControls(ship, recall){
  let start=driveStart()
  const key='sunfold.handling1'
  const picker=$('driveStart'), list=$('driveList'), panel=$('tuning')
  const settings=$('pause')
  $('crossing').classList.add('practice')
  $('runMenuTitle').textContent='Handling'
  settings.title='Settings (Esc)'
  settings.setAttribute('aria-label','Settings')
  settings.querySelector('svg').innerHTML='<path d="M4 6h8m4 0h4M4 12h3m4 0h9M4 18h10m4 0h2"/><circle cx="14" cy="6" r="2"/><circle cx="9" cy="12" r="2"/><circle cx="16" cy="18" r="2"/>'
  $('retry').title='Restart (R)'
  $('retry').setAttribute('aria-label','Restart')
  $('replay').hidden=true
  panel.hidden=$('driveStarts').hidden=$('defaults').hidden=false

  function toggle(open){
    list.hidden=!open
    picker.setAttribute('aria-expanded',String(open))
  }
  picker.onclick=()=>toggle(list.hidden)
  document.addEventListener('pointerdown',e=>{
    if(!list.hidden&&!$('driveStarts').contains(e.target))toggle(false)
  },true)
  function show(){
    picker.firstElementChild.textContent=starts[start]
    for(const [i,node] of [...list.children].entries())node.setAttribute('aria-pressed',String(i===start))
  }
  function choose(i){
    start=i
    toggle(false)
    show()
    const url=new URL(location.href)
    url.searchParams.set('drive',starts[i].toLowerCase())
    history.replaceState(null,'',url)
    recall(false)
  }
  starts.forEach((text,i)=>{
    const button=document.createElement('button')
    button.textContent=text
    button.onclick=()=>choose(i)
    list.append(button)
  })
  show()

  let saved
  try{saved=JSON.parse(localStorage.getItem(key))}catch{}
  const fields=[
    ['Speed',20,110,1,68,'m/s'],
    ['Friction',0,20,.5,4,'m/s²'],
    ['Acceleration',6,55,1,31,'m/s²'],
    ['Carving',.25,2,.05,1,'×'],
    ['Gravity',2,30,.5,10,'m/s²']
  ]
  function apply(save){
    const values=sliders.map(slider=>slider.valueAsNumber)
    ship.tune_drive(...values)
    for(const [i,input] of sliders.entries()){
      const unit=fields[i][5]
      input.previousElementSibling.textContent=input.value+(unit==='×'?'':' ')+unit
    }
    if(save)try{localStorage.setItem(key,JSON.stringify(values))}catch{}
  }
  const sliders=fields.map(([title,min,max,step,initial],i)=>{
    const label=document.createElement('label')
    const output=document.createElement('span')
    const input=document.createElement('input')
    input.type='range'
    input.setAttribute('aria-label',title)
    Object.assign(input,{min,max,step})
    input.value=Array.isArray(saved)&&Number.isFinite(saved[i])?saved[i]:initial
    input.oninput=()=>apply(true)
    label.append(title,output,input)
    panel.append(label)
    return input
  })
  $('defaults').onclick=()=>{
    sliders.forEach((input,i)=>input.value=fields[i][4])
    apply(true)
  }
  apply(false)
  return {choose,reset(){toggle(false);ship.use_drive(start)}}
}
