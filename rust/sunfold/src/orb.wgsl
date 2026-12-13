// Orb B2. Analytic model in design metres, scaled uniformly to f.pearl.w.
// Local X is the axle, Z points up. Only the collar and slats spin.
const FACE=1.515;
const POD=2.035;
const BORE=1.358676; // sqrt(POD² - FACE²)
const STEEL=vec3f(.815,.898,1.);
fn localOrb(v:vec3f)->vec3f {
    let a=f.rotation.xyz;
    return (v+2.*cross(a,cross(a,v)+f.rotation.w*v)).xzy;
}
fn worldOrb(p:vec3f)->vec3f {
    let v=p.xzy;
    let a=-f.rotation.xyz;
    return v+2.*cross(a,cross(a,v)+f.rotation.w*v);
}
fn seatOffset()->vec3f {return vec3f(0.,0.,f.orb.y);}
fn throughOrb(rd:vec3f,interval:vec2f)->bool {
    let scale=3./f.pearl.w;
    let p=localOrb(rd*interval.x-f.pearl.xyz)*scale;
    let d=localOrb(rd);
    if abs(p.x)>=FACE || abs(p.x+d.x*((interval.y-interval.x)*scale))>=FACE {return false;}
    let v=p-seatOffset();
    let closest=v-d*dot(v,d);
    return dot(closest,closest)>POD*POD;
}

// Filter narrow seams by their projected width even at sparse sample rates.
fn cutLine(distance:f32,width:f32,pixel:f32)->f32 {
    return clamp((width+pixel-abs(distance))/(2.*pixel),0.,1.)*min(1.,width/pixel);
}
fn seam(c:vec3f,t:f32,pixel:f32)->vec3f {
    let dark=mix(c,vec3f(.006,.008,.014),cutLine(t,.017,pixel));
    return dark+STEEL*.94*cutLine(t-.025,.009,pixel);
}
fn collar(c:vec3f,p:vec3f,pixel:f32)->vec3f {
    let u=abs(p.x)-FACE;
    let join=u-.699;
    if join>pixel+.04 {return c;}
    let t=clamp(1.-u/.699,0.,1.);
    let theta=atan2(p.z,p.y)+f.orb.x-1.570796-.19+.29-.58*t;
    let sector=(fract(theta*.47746483+.5)-.5)*2.0943951;
    let curve=sin(3.141593*t);
    let edge=1.37*(abs(sector)-.035-.104*curve*curve);
    let satin=STEEL*.48*(.87+.34*p.z/3.);
    let link=mix(mix(c,satin,.17)*.58,mix(c,satin,.33),smoothstep(-pixel,pixel,edge));
    let panel=mix(seam(link,edge,pixel),c,smoothstep(-pixel,pixel,join));
    return seam(panel,join,pixel)*(.56+.44*smoothstep(.0,.022+pixel,u))
        +STEEL*.5*cutLine(u-.016,.008,pixel);
}

// Fixed-length slats disappear under the 90 mm ring and the guide lip.
// The pin and rail intersections are solved once on the CPU.
fn bearing(p:vec2f,d:vec3f,pixel:f32)->vec3f {
    let r=length(p);
    let rel=p-vec2f(0.,f.orb.y);
    let s=length(rel);
    let light=clamp(.5+.22*p.y-.09*p.x,0.,1.);
    if r>=2.253 || s<=BORE+.09 {
        let v=select(rel/s,p/r,r>=2.253);
        let a=dot(v,vec2f(-.65,.76));
        let b=dot(v,vec2f(-.66,1.))-.83;
        let edge=select(BORE+.09-s,r-2.253,r>=2.253);
        let lip=min(2.58936-r,s-BORE);
        return STEEL*((.08+.36*light)*(.72+.28*a*a)+.68*exp(-64.*b*b)
               +.73*cutLine(min(edge,lip)-.009,.008,pixel));
    }
    let at=p+d.yz*(.016/max(abs(d.x),.0001));
    let margin=min(2.253-r,s-BORE-.09);
    var result=STEEL*(.013+.033*light);
    for(var i=0u;i<3u;i++){
        let link=f.links[i];
        let off=at-link.xy;
        let k=dot(off,link.zw)/1.39738;
        if k<0. || k>1. {continue;}
        let a=4.*k*(1.-k);
        let neck=.074*(1.-smoothstep(0.,.46,k));
        let mid=a*(.17-.16*(k-.5)-neck);
        let w=mix(.03105,.069,smoothstep(0.,.28,k))+a*(.146+.16*(k-.5)+neck);
        let across=dot(off,vec2f(link.w,-link.z))-mid;
        let edge=w-abs(across);
        let b=across/w-.17+link.w*.61;
        let face=STEEL*(.095+.26*light+.77*exp(-6.5*b*b)+.68*cutLine(edge-.011,.008,pixel));
        result=mix(result,face,smoothstep(-pixel,pixel,edge));
    }
    return result*(.28+.72*smoothstep(0.,.045,margin));
}

fn glazing(c:vec3f,d:vec3f,n:vec3f,env:vec3f)->vec3f {
    let fres=.038+.85*pow(1.-clamp(-dot(n,d),0.,1.),4.);
    let edge=FACE-abs(localOrb(n).x*3.);
    return (mix(c*vec3f(.90,.93,.98),env,fres)+vec3f(.2,.34,.43)*(.32*fres))
          *(.58+.42*smoothstep(0.,.019,edge));
}

// Broad horizon reflection plus one terrain ray per visible metal hit.
// The clear coat uses the horizon alone, avoiding a second trip into the folds.
fn horizon(r:vec3f,up:vec3f)->vec3f {
    let h=dot(r,up);
    let skyMetal=mix(vec3f(.85,.96,1.1),vec3f(.064,.094,.16),smoothstep(.0,.88,h));
    let ground=mix(vec3f(.25,.22,.21),vec3f(.012,.017,.025),smoothstep(-.92,-.13,h));
    return mix(ground,skyMetal,smoothstep(-.054,.054,h));
}
fn hull(d:vec3f,n:vec3f,sun:vec3f,hullLight:f32)->vec3f {
    let p=localOrb(n)*3.;
    let ray=localOrb(d);
    let clear=abs(p.x)<FACE;
    let pixel=clamp(3.*f.forward.w*length(f.pearl.xyz)/f.pearl.w,.004,.16);
    let up=f.horizonUp.xyz;
    let coat=horizon(reflect(d,n),up);
    var q=p;
    var norm=n;
    var visor=0.;
    if clear {
        let v=p-seatOffset();
        let b=dot(v,ray);
        let det=b*b-dot(v,v)+POD*POD;
        let side=select(-1.,1.,ray.x>0.);
        let face=(FACE-side*p.x)/max(.000001,abs(ray.x));
        let t=-b-sqrt(max(0.,det));
        if det<0. || t>face {
            let at=p+ray*face;
            let mount=bearing(at.yz,ray,pixel);
            let incidence=max(0.,dot(worldOrb(vec3f(-side,0.,0.)),sun));
            return glazing(mount*(.53+.66*incidence*hullLight),d,n,coat);
        }
        q=p+ray*t;
        let normal=(q-seatOffset())/POD;
        norm=worldOrb(normal);
        let tilt=f.orb.z;
        let hem=abs(dot(normal,vec3f(tilt,0.,sqrt(1.-tilt*tilt))))*POD;
        visor=hem-.725;
    }
    let r=reflect(d,norm);
    let pos=f.pearl.xyz+worldOrb(q)*(f.pearl.w/3.);
    let terrain=reflection(pos,r,sun);
    let direct=irradiance(f.star.xyz-pos)*hullLight;
    let incidence=max(0.,dot(norm,sun));
    let glint=max(0.,dot(r,sun));
    let nearStar=1.-smoothstep(6.,14.,length(f.star.xyz-pos));
    let solar=mix(vec3f(1.,.91,.77),vec3f(1.,.39,.105),nearStar)*direct;
    let spec=solar*(pow(glint,25.)*.34+pow(glint,168.)*3.1);
    let streak=pow(max(0.,dot(r,normalize(up+sun*.66))),18.);
    let fres=pow(1.-clamp(-dot(norm,d),0.,1.),4.);
    let env=horizon(r,up)*(.74+.22*incidence)+terrain*.68+STEEL*.74*streak;
    var c=env+vec3f(.019,.024,.03)+solar*.12*incidence+spec
          +mix(STEEL,vec3f(1.9,.68,.09),nearStar)*fres*.48;
    if clear {
        let pane=vec3f(.005,.009,.019)+env*(.064+.65*fres)+spec*.13;
        c=mix(pane,c*.90,smoothstep(-pixel,pixel,visor-.024));
        c=mix(c,STEEL*.5+env*.15,cutLine(visor-.024,.027,pixel));
        c+=STEEL*.88*cutLine(visor-.007,.005,pixel);
        c*=1.-.86*cutLine(visor-.049,.006,pixel);
        c*=.31+.69*(1.-smoothstep(1.32,FACE,abs(q.x)));
        c=glazing(c,d,n,coat);
    }else{
        c=collar(c,p,pixel);
    }
    let contact=pow(max(0.,-dot(n,f.touch.xyz)),3.)*exp(-1.75*f.engine.w);
    return c*(1.-.94*contact);
}

// The film's powered skin and axial wake share one pole. Work in design
// metres so the contraction, brightness falloff and skin depth track Orb B2.
fn drive(rd:vec3f,limit:f32,background:vec3f)->vec3f {
    let age=f.horizonUp.w;
    if age<=0. {return background;}
    let power=length(f.engine.xyz);
    let axis=-f.engine.xyz/power;
    let scale=3./f.pearl.w;
    let centre=f.pearl.xyz*scale;
    let depth=dot(centre,rd);
    let mid=rd*depth-centre;
    let end=limit*scale-depth;
    let h=dot(mid,axis);
    let slope=dot(rd,axis);
    let side=mid-axis*h;
    let across=rd-axis*slope;

    // Clip the ray to a short cylinder and the first visible surface.
    // Measured from the closest point on the ray to avoid axial cancellation.
    let a=max(dot(across,across),1e-7);
    let b=dot(side,across);
    let det=b*b-a*(dot(side,side)-9.);
    if det<=0. {return background;}
    let roots=(vec2f(-1.,1.)*sqrt(det)-b)/a;
    let inv=select(-1.,1.,slope>=0.)/max(abs(slope),1e-6);
    let cap=(vec2f(1.55,14.)-h)*inv;
    let lo=max(max(roots.x,min(cap.x,cap.y)),-depth);
    let hi=min(min(roots.y,max(cap.x,cap.y)),end);
    if hi<=lo {return background;}

    let time=f.orb.w;
    let blue=vec3f(.10,.50,1.);
    let pale=vec3f(.36,.79,1.);
    var light=vec3f(0.);
    // The thin layer follows the sphere. Integrate it separately so it
    // stays attached even when a ray looks straight down the entire wake.
    let miss=dot(mid,mid);
    let span=sqrt(max(0.,3.55*3.55-miss));
    let start=max(lo,-span);
    let stop=min(hi,span);
    if stop>start {
        let ds=(stop-start)/8.;
        var glow=vec2f(0.);
        for(var i=0;i<8;i++){
            let s=start+ds*(f32(i)+.5);
            let rad=sqrt(miss+s*s);
            let gap=max(0.,rad-3.);
            let co=(h+s*slope)/rad;
            let r=side+across*s;
            let az=r*inverseSqrt(dot(r,r)+.04);
            let z=(co-.765)*4.65;
            let drift=z*1.5+gap-time*.96;
            let ripple=dust(az*4.1+vec3f(.43*time+z,drift,0.));
            let fine=dust(az*9.3+vec3f(drift,4.*gap-.83*time,ripple*1.6));
            let offset=(.203*ripple+.089*fine)*(1.-smoothstep(.90,1.,co));
            let t=z-offset;
            let base=smoothstep(-.21,.40,t);
            let fold=smoothstep(-.18,.2,t)*(1.-smoothstep(.18,.94,t));
            let strength=clamp(.5+.83*ripple+.58*fine,0.,1.);
            let layers=(gap-vec2f(.075,.135)-offset*vec2f(.55,.66))*vec2f(5.9,8.7);
            let fog=exp(-layers*layers);
            let seam=(t+.31*gap)*7.3;
            let ignition=smoothstep(0.,.10,age-.07*(1.-smoothstep(.72,1.,co)));
            glow+=ignition*vec2f(fog.x*(1.04*base+fold*(1.2+2.*strength)),
                fog.y*(.75*base+4.8*fold*strength*strength)
                +fog.x*exp(-seam*seam)*(.83+1.9*strength));
        }
        light=(blue*.72*glow.x+pale*.84*glow.y)*ds/(1.+.64*ds*glow.x);
    }

    // One column narrows into a waist. Advect an uneven sheath around
    // the same axis as the continuous core, with no discrete emitters.
    let step=(hi-lo)/10.;
    var wake=vec2f(0.);
    for(var i=0;i<10;i++){
        let s=lo+step*(f32(i)+.5);
        let u=h+s*slope;
        let z=max(0.,u-2.7);
        let r=side+across*s;
        let angle=1.27*z-5.2*time;
        let curl=r*cos(angle)+cross(axis,r)*sin(angle);
        let grain=dust(curl*1.65+axis*(z*.75-time*3.));
        let width=1.94/(1.+.34*z)+.06*z;
        // A broad travelling fold wraps around the column. Its amplitude
        // vanishes on the axis so the centre of thrust never wanders.
        let fold=dot(curl,vec3f(.76,.52,.39))*inverseSqrt(dot(r,r)+.06);
        let w=length(r)/(width*(1.+.11*fold)+.22*grain);
        let transit=(sqrt(25.+54.*z)-5.)/27.;
        let front=smoothstep(.04,.18,age-.54*transit-.04*min(2.,w*w));
        let env=front*smoothstep(1.55,2.74,u)*exp(-.345*z)*(1.-smoothstep(10.,14.,u));
        let rim=(w-.83+.22*grain)*4.6;
        let sheath=exp(-rim*rim);
        let core=exp(-1.48*w*w);
        let ribbon=sheath*clamp(.65+.55*fold+1.25*grain,.08,1.7);
        wake+=env*vec2f(core+.69*ribbon,
                         1.78*exp(-5.06*w*w-.36*z)+.18*ribbon);
    }
    light+=step*.76*(blue*wake.x+vec3f(.72,.93,1.)*wake.y);
    let strength=power*mix(.61,1.,smoothstep(4.,8.,f.engine.w));
    let flux=light*strength;
    let tint=mix(vec3f(.31,.59,.88),vec3f(1.),exp(-.84*flux.z));
    return background*tint+flux*vec3f(.86,1.02,1.09);
}

// A thin bow shock at the leading surface. The two shell intersections
// also bound a short wake, independent of whether the pilot is thrusting.
fn entry(rd:vec3f,limit:f32)->vec3f {
    let wind=f.airflow.xyz;
    let heat=f.airflow.w;
    let radius=f.pearl.w;
    let t=dot(f.pearl.xyz,rd);
    let mid=(rd*t-f.pearl.xyz)/radius;
    let b2=dot(mid,mid);
    if b2>5. || limit<t-2.25*radius {return vec3f(0.);}
    let end=min(2.25,(limit-t)/radius);
    let step=(end+2.25)/10.;
    var glow=0.;
    for(var i=0;i<10;i++){
        let p=mid+rd*((f32(i)+.5)*step-2.25);
        let u=dot(p,wind);
        let aft=max(0.,-u);
        let dist=length(p+wind*aft)-1.10-.13*aft;
        let grain=noise(vec2f(p.x-p.y,p.y+p.z)*6.+vec2f(2.*u+f.orb.w*8.,0.));
        let offset=(dist+.13*(grain-.5))/(.12+.05*aft);
        glow+=exp(-offset*offset-aft*1.35)*(.55+grain);
    }
    return mix(vec3f(1.,.085,.015),vec3f(1.,.57,.18),heat*heat)*glow*heat*step*3.;
}
