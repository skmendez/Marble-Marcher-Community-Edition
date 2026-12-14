// The course is measured in metres from the foot of the temple.
fn ink(d:f32,width:f32,pixel:f32)->f32{
    return 1.-smoothstep(width-pixel,width+pixel,abs(d));
}
fn crossing_stone(local:vec3f,n:vec3f,ambient:vec3f,beam:vec3f,spec:f32,pixel:f32)->vec3f {
    let p=local*100.;
    let aa=max(.018,pixel*110.);
    let x=abs(p.x);
    let well=vec2f(p.x,p.z-333.);
    let r=length(well);
    let grit=dust(p*.73)*.11+dust(p*.17)*.09;
    let limestone=vec3f(.91,.594,.326);
    let lapis=vec3f(.012,.115,.16);
    let bronze=vec3f(.78,.32,.048);
    let gold=vec3f(2.9,1.22,.19);
    let turquoise=vec3f(.075,1.56,1.67);
    var base=limestone;
    var glow=vec3f(0.);
    var metal=0.;
    let stoneLight=ambient+vec3f(.13,.101,.082)+beam;
    if p.z>238.9 && p.z<244.1 && p.y>59.05 && f.light.z<2.5 {
        let bit=select(1u,2u,p.x>0.);
        let colour=select(gold,turquoise,(u32(f.light.z)&bit)!=0u);
        let ring=length(vec2f(x-6.,p.y-62.5));
        base=lapis;
        metal=ink(ring-2.,.28,aa)+ink(p.y-65.,.26,aa);
        glow=colour*(ink(ring-1.6,.15,aa)+ink(ring,1.,aa)+.23*metal);
    }else if r<34. {
        let q=p-vec3f(0.,77.,333.);
        if length(q)<10. {return mix(gold*1.35,turquoise,f.light.z/3.)*(1.+.25*n.y);}
        let dial=fract(atan2(q.z+q.x,q.y)*12.732);
        metal=smoothstep(.04,.12,dial);
        base=lapis;
        glow=gold*.28;
    }else if n.y<.56 {
        let course=abs(fract(p.y*.28)-.5);
        let rib=abs(fract((x+p.z)*.118)-.5);
        base=mix(limestone*.63,lapis,smoothstep(.36,.43,rib));
        base*=.69+.31*smoothstep(.01,.08,course);
        metal=ink(course,.012,aa*.12);
    }else if p.z>493. || p.z<242. {
        let dune=p.z>493.;
        let dist=select(36.,53.,dune)-x;
        let edge=4.+1.1*sin(p.z*.069);
        let track=dist-edge;
        let joints=abs(fract(p.z*.21)-.5);
        let ripples=sin(p.z*2.9+p.x*.91+dust(.37*p)*1.3);
        let sand=vec3f(.83,.365,.122)*(1.+ripples*.081*(1.-smoothstep(.2,.8,aa)));
        let seams=ink(joints,.016,aa*.17)*.22;
        base=mix(lapis*(1.-seams),select(limestone*(1.-seams*.2),sand,dune),smoothstep(-aa,aa,track));
        metal=max(ink(track,.30,aa),ink(dist-1.,.22,aa));
        let marks=ink(abs(track+1.25)+joints*1.7-.85,.13,aa);
        metal=max(metal,marks*(1.-smoothstep(.18,.7,aa)));
        let z=select(133.,625.,dune);
        let lift=ink(p.z-z,1.,aa)+ink(abs(p.z-z)-3.4,.26,aa);
        metal=max(metal,lift);
        let chevron=abs(fract((p.z-x*.68)/22.+.5)-.5)*22.;
        let stripe=(1.-smoothstep(3.,4.,x))*ink(chevron,.5,aa);
        let guide=mix(turquoise,gold,1.-smoothstep(-4.,4.,p.z-z));
        glow+=guide*(.82*stripe+.34*ink(track,.16,aa));
        glow+=gold*.33*lift;
        if !dune {
            let channel=ink(x-7.,.16,aa)+ink(x-8.1,.11,aa);
            base=mix(base,lapis,.88*ink(x,7.,aa));
            metal=max(metal,channel);
        }
    }else{
        let angle=atan2(well.x,well.y);
        let arc=abs(fract(angle*12.732+.5)-.5);
        let tile=abs(fract(r/6.+.5)-.5);
        let joints=max(ink(tile,.008,aa/7.),ink(arc,.009,aa*12./r));
        base*=1.-.19*joints;
        let rim=ink(r-41.,4.,aa)+ink(x-93.,2.,aa);
        base=mix(base,lapis,clamp(rim,0.,1.));
        metal=max(ink(r-45.,.37,aa),ink(r-40.,.29,aa));
        let lane=ink(r-62.,1.45,aa);
        base=mix(base,lapis,.9*lane);
        metal=max(metal,ink(abs(r-62.)-1.42,.19,aa));
        let q=vec2f(x-62.,well.y);
        let d=length(q);
        let bit=select(1u,2u,p.x>0.);
        let lit=(u32(f.light.z)&bit)!=0u;
        let colour=select(gold,turquoise,lit);
        glow+=colour*lane*.32;
        if d<21. {
            let spokes=abs(fract(atan2(q.x,q.y)*5.093+.5)-.5);
            let shape=d+spokes*6.;
            let sun=ink(d,6.6,aa)+ink(shape-13.,1.,aa);
            base=mix(base,lapis,ink(d,18.,aa));
            metal=max(metal,max(ink(d-18.,.65,aa),ink(d-16.5,.19,aa)));
            glow+=colour*(sun*.88+metal*.45+.22*ink(d,16.,aa));
        }
        let exitMark=ink(x,4.,aa)*ink(abs(p.z-269.-x*.62)-4.,.78,aa);
        glow+=select(gold*.18,turquoise,f.light.z>2.5)*exitMark;
    }
    let ship=f.pearl.xyz-f.worlds[1].sphere.xyz-vec3f(0.,45.,0.);
    let offset=length(ship.xz-p.xz*.01);
    let pull=ink(offset-.043,.003,aa*.01);
    glow+=turquoise*pull*f.light.y*(1.-smoothstep(.04,.15,abs(ship.y-local.y)));
    let sheen=vec3f(1.6,1.02,.52)*spec*(.07+.8*metal);
    return mix(base,bronze,metal)*(1.+grit)*stoneLight+glow+sheen;
}
fn gate_light(planet:vec3f,d:vec3f,t:f32,incoming:vec3f)->vec3f {
    if abs(d.z)<.0001 || f.light.z<2.5 {return incoming;}
    let plane=planet.z/d.z;
    if plane<0. || plane>t {return incoming;}
    let q=d.xy*plane-planet.xy-vec2f(0.,45.595);
    let r=length(q);
    if r>.451 {return incoming;}
    let angle=atan2(q.x,q.y);
    let rings=sin(r*100.+sin(angle*8.)*.46-f.touch.w*2.);
    let light=vec3f(1.9,.97,.26)*(.18+.05*rings+pow(r/.45,6.));
    return incoming*.78+light;
}
