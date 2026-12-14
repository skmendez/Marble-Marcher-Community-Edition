// The Crossing owns a single small checkpoint. Flight pins and chart state
// remain in the sandbox. The low two bits are the seals in the court.
const crossingKey='sunfold.crossing1'
function savedCrossing(){
  try{
    const n=Number(localStorage.getItem(crossingKey))
    if([4,5,6,7,11].includes(n))return n
  }catch{}
  return 0
}

function rollingControls(ship, clearInput, listen, setPaused){
  const root=$('crossing'),menu=$('runMenu'),hint=$('runHint')
  const name=$('runName')
  const touch=matchMedia('(pointer:coarse)').matches
  $('readout').hidden=true
  $('runTools').append($('listen'),$('fullscreen'))
  root.hidden=false
  const drive=practice?practiceControls(ship, recall):null
  let stage=-1, returns=ship.returns(), changed=0
  function panel(open){
    if(stage===12)return
    menu.hidden=!open
    setPaused(open)
    if(open)$('resume').focus({preventScroll:true})
  }
  function recall(restart){
    if(drive)drive.reset()
    else if(restart)ship.use_crossing(0)
    else ship.return_to_stone()
    menu.hidden=true
    setPaused(false)
    gpu.forget_view()
    update()
  }
  $('retry').onclick=()=>recall(false)
  $('pause').onclick=()=>panel(true)
  $('resume').onclick=()=>panel(false)
  $('replay').onclick=()=>recall(true)

  function key(e){
    if(e.code==='Escape'){
      if(!e.repeat)panel(menu.hidden)
      return
    }
    if(!menu.hidden)return
    if(drive&&/^Digit[1-5]$/.test(e.code)&&!e.repeat)return drive.choose(Number(e.code.slice(-1))-1)
    if(e.code==='KeyR'&&!e.repeat)return recall(false)
    if(e.code==='KeyF'&&!e.repeat)return listen()
    if(!/^(Arrow(Left|Right|Up|Down)|Key[WASD])$/.test(e.code))return
    e.preventDefault()
    if(!e.repeat)down.add(e.code)
  }

  function progress(next){
    const previous=stage
    stage=next
    root.dataset.stage=String(stage)
    if(previous!==-1){
      if(stage!==0)choir.chime(stage===12?4:stage===7?3:stage===4?0:stage===11?1:2)
      try{
        if(stage===12||stage===0)localStorage.removeItem(crossingKey)
        else localStorage.setItem(crossingKey,String(stage))
      }catch{warn('Checkpoint saved for this session only')}
    }
    const done=stage===12
    $('runMenuTitle').textContent=done?'Sun Gate':'The Crossing'
    $('replay').textContent=done?'Roll again':'Start over'
    if(done){
      clearInput()
      menu.hidden=false
    }
    changed=ship.clock()
  }

  function cue(x,z,speed){
    if(stage===0){
      if(ship.parked())return touch?'Drag forward to roll':'W or ↑ to roll'
      if(z<488&&Math.abs(x)<40&&speed>24)return touch?'Pull back to brake':'S or ↓ to brake'
      return ''
    }
    if(stage===4&&z>380&&Math.abs(x)<40&&speed>16)return touch?'Pull back to brake':'S or ↓ to brake'
    if(stage>=4&&stage<=6){
      const pad=ship.on_seal()
      if(pad&&!(pad&stage)&&speed>=10)return touch?'Pull back to brake':'S or ↓ to brake'
      if(stage===4&&ship.clock()-changed<5)return 'Slow down on both seals'
    }
    if(stage===7&&ship.clock()-changed<3)return 'Sun Gate open'
    return ''
  }

  function update(){
    if(drive){
      const label=Math.round(ship.speed(1)*100)+' m/s'
      if(name.textContent!==label)name.textContent=label
      return
    }
    if(returns!==ship.returns()){
      returns=ship.returns()
      clearInput()
      gpu.forget_view()
      changed=ship.clock()
    }
    const next=ship.crossing_progress()
    if(next!==stage)progress(next)
    const [x,z]=ship.crossing_pose()
    const speed=ship.speed(1)*100
    const title=stage===0?'The Crossing':stage===11?'Sun Gate':'Sun Court'
    const label=ship.parked()?title:Math.round(speed)+' m/s'
    if(name.textContent!==label)name.textContent=label
    const text=cue(x,z,speed)
    if(hint.textContent!==text)hint.textContent=text
  }
  return {key,update,finished:()=>stage===12}
}
