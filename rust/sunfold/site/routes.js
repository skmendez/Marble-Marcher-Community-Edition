// Fixed epochs and controls. The flight solver advances at 120 Hz in all
// cases. Every pass starts from a fresh home pose, independent of user saves.
function coast(ship,seconds) {
  while(seconds>0){
    const step=Math.min(seconds,1)
    ship.advance(step,0,0,0,false)
    seconds-=step
  }
}

function approach(destination,seconds,land=false) {
  return ship=>{
    ship.select(destination)
    ship.transfer()
    coast(ship,seconds)
    if(land)ship.descend()
    ship.aim()
    return ()=>ship.aim()
  }
}

export const routes=[
  {name:'Bloom Sea',shot:'ridge',description:'Surface pan',prepare(ship){
    // Use the difference between two absolute angles, independent of FPS.
    const yaw=t=>.65*Math.sin(t*1.04-.7)
    ship.look(yaw(0),0,0)
    return (t,last)=>ship.look(yaw(t)-yaw(last),0,0)
  }},
  {name:'Low orbit',shot:'orbit',description:'Atmospheric rim',prepare(ship){
    ship.orbit()
    coast(ship,7.4)
    ship.aim()
    return ()=>ship.aim()
  }},
  {name:'Open space',shot:'cruise',description:'Cruise to Blue Lace',prepare:approach(2,18)},
  {name:'The Choir',shot:'choir',description:'Ring approach',prepare:approach(0,9.2)},
  {name:'Amber Vault',shot:'amber',description:'Guided descent',prepare:approach(3,32,true)},
  {name:'Solar core',shot:'sun',description:'Stellar passage',prepare(ship){
    ship.visit_sun(7)
    // Start just above the landing bowl. The replay traverses the offset
    // door and follows the ship through the rose windows.
    coast(ship,5)
    return ()=>{}
  }}
]

export function replay(ship,route){
  ship.home()
  ship.restore_voices(0)
  const look=route.prepare(ship)
  // Integrate camera and banking at the solver's rate too. Slower devices
  // can skip an image while passing through exactly the same poses.
  let tick=0
  return t=>{
    const end=Math.floor(t*120)
    while(tick<end){
      ship.advance(1/120,0,0,0,false)
      look((tick+1)/120,tick/120)
      tick++
    }
  }
}

// Both 1080p runs consume exactly the same controls on the 120 Hz
// simulation clock. Slow displays see fewer samples of the same flight.
export const passes1080=[
  {scene:0,name:'Ridge run'},
  {scene:1,name:'Orbital bank'},
  {scene:4,name:'Amber descent'}
]
export function movingFlight(ship,scene){
  ship.home()
  ship.restore_voices(0)
  if(scene!==0)routes[scene].prepare(ship)
  let tick=0
  return seconds=>{
    while(tick<Math.floor(seconds*120)){
      const t=++tick/120
      if(scene===0){
        // Lift off, arc across the reef, skim the next ridge.
        ship.advance(1/120,.6*Math.cos(1.48*t),t<.75?.92:.14*Math.sin(2*t),.55,false)
        ship.look(.83*Math.cos(1.44*t)/120,.24*Math.cos(2.1*t)/120,.17*Math.sin(2.4*t)/120)
      }else{
        ship.advance(1/120,0,0,0,false)
        // Keep the autopilot trajectory while tracking across the limb.
        const s=scene===1?.83:.48
        ship.look(s*Math.cos(t*1.63)/120,.32*Math.cos(t*1.18)/120,.44*Math.sin(t*1.55)/120)
      }
    }
  }
}
