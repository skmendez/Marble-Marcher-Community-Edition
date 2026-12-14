// The flight camera is the origin. Lengths are in the same units as the DE.
fn clip_body(ro:vec3f, rd:vec3f, centre:vec3f, radius:f32)->vec2f{
    let to=centre-ro;
    let along=dot(to,rd);
    let ortho=to-rd*along;
    let d=radius*radius-dot(ortho,ortho);
    if d<0. || along< -radius {return vec2f(1.,-1.);}
    let h=sqrt(max(d,0.));
    return vec2f(max(0.,along-h),along+h);
}

fn stars(q:vec2f,scale:f32)->vec3f{
    let id=floor(q*scale);
    let seed=hash(id);
    let xy=fract(q*scale)-(.15+.7*vec2f(hash(id+53.),hash(id-17.)));
    let hot=step(.94,seed)*pow(seed,65.);
    let r=max(.037,scale*f.forward.w*.86);
    let colour=mix(vec3f(.56,.74,1.),vec3f(1.,.84,.58),hash(id-1.));
    return colour*hot*exp(-dot(xy,xy)/(r*r))*min(1.,.0028/(r*r));
}
fn night(d:vec3f)->vec3f{
    let dir=d/max(abs(d.x),max(abs(d.y),abs(d.z)));
    var q=dir.xy;
    if abs(dir.x)>.99999 {q=dir.yz;}
    else if abs(dir.y)>.99999 {q=dir.xz;}
    let belt=dot(d,normalize(vec3f(-.37,.78,.62)));
    let milky=exp(-19.*belt*belt)*(.23+.77*dust(3.*d)+.29*dust(14.*d));
    return vec3f(.0009,.002,.005)+vec3f(.013,.018,.027)*max(milky,0.)
          +stars(q,26.)*.6+stars(q,69.)*.39;
}

fn irradiance(to:vec3f)->f32{
    return min(7.,select(1024.,260000.,SIROCCO)/max(1.,dot(to,to)));
}
// Only trace an eclipse ray for a rock between the sample and the star.
// A clear passage in the actual field can let the light through.
fn eclipse(p:vec3f,k:u32)->f32 {
    let light=f.star.xyz-p;
    let far=length(light);
    let rd=light/max(.0001,far);
    for(var i=0u;i<N;i++){
        if i==k || (SIROCCO && i!=1u) {continue;}
        let body=f.worlds[i].sphere;
        let range=clip_body(p,rd,body.xyz,body.w);
        if range.x>=min(range.y,far) {continue;}
        params=f.worlds[i].slots;
        let shadow=march_scene(p-body.xyz,rd,range.x,.00065,min(range.y,far),65);
        if shadow.hit {return .035;}
    }
    return 1.;
}
fn air_radius(i:u32)->f32 {
    if GALLERY {return 0.;}
    if i==1u{return 4.78;}
    if i==3u{return 4.60;}
    return 0.;
}
fn extinction(i:u32)->vec3f{
    return select(vec3f(.31,.18,.095),vec3f(.165,.39,.91),i==1u);
}
fn column(h:f32,mu:f32)->f32{
    let uv=(clamp(vec2f(.5+.5*mu,h),vec2f(0.),vec2f(1.))*vec2f(127.,63.)+.5)/vec2f(128.,64.);
    let value=textureSampleLevel(depthLut,linearFilter,uv,0.).x;
    return 2.*value*value;
}
fn sunlight(i:u32,local:vec3f,light:vec3f)->vec3f {
    let r=air_radius(i);
    if r==0. || length(local)>=r {return vec3f(1.);}
    let mu=dot(local,light)/max(.001,length(local));
    return exp(-r*extinction(i)*column(length(local)/r,mu));
}
// Single scattering. Integrate the camera segment in order and look up
// the remaining path from each sample to the light. The actual rock hit
// clips the interval, including on a path below the nominal surface.
fn air(i:u32,d:vec3f,interval:vec2f,background:vec3f)->vec3f{
    let r=air_radius(i);
    let beta=extinction(i);
    let centre=f.worlds[i].sphere.xyz;
    let ds=(interval.y-interval.x)/10.;
    var transmission=vec3f(1.);
    var scatter=vec3f(0.);
    for(var j=0;j<10;j++){
        let p=d*(interval.x+(f32(j)+.5)*ds);
        let q=p-centre;
        let h=length(q)/r;
        let density=max(0.,exp(-13.*max(h-.68,0.))-.0156);
        let path=f.star.xyz-p;
        let light=path/max(.001,length(path));
        let mu=dot(q,light)/max(length(q),.001);
        let sunDepth=r*column(h,mu);
        let elevation=mu+sqrt(max(0.,1.-.44/max(.01,h*h)));
        let sun=exp(-beta*sunDepth)*smoothstep(-.2,.19,elevation);
        let cosTheta=dot(light,d);
        let phase=.26*(1.+cosTheta*cosTheta)+.55*pow(max(0.,cosTheta),12.);
        let weight=exp(-beta*ds*density);
        scatter+=transmission*(1.-weight)*sun*vec3f(1.05,.935,.85)*irradiance(path)*phase;
        transmission*=weight;
    }
    return background*transmission+scatter;
}
fn atmosphere(d:vec3f,t:f32,incoming:vec3f)->vec3f{
    if TEST_AIR {return incoming;}
    if SAND {return sand_air(d,t,incoming);}
    let first=select(1u,3u,length(f.worlds[1].sphere.xyz)<length(f.worlds[3].sphere.xyz));
    var c=incoming;
    for(var j=0u;j<2u;j++){
        let i=select(first,4u-first,j==1u);
        var range=clip_body(vec3f(0.),d,f.worlds[i].sphere.xyz,air_radius(i));
        range.y=min(range.y,t);
        if range.x<range.y {c=air(i,d,range,c);}
    }
    return c;
}

// Move filaments through a stationary, solid landscape. The visible
// spectrum changes with heat, while even the coldest rock emits light.
fn convection(q:vec3f, pixel:f32)->f32{
    let phase=f.touch.w*.18;
    let curl=vec3f(dust(q*1.7),dust(q.yzx*1.9+7.),dust(q.zxy*1.6-8.));
    let p=q*5.+curl*2.7+.45*sin(phase+q.zxy*2.)
        +.18*cos(q.yzx*4.-phase*2.3);
    let bend=dot(sin(p),cos(p.yzx));
    var heat=.5+.24*bend+.36*dust(p*1.6);
    let wave=p*2.5+bend*1.3;
    heat+=.3*exp(-abs(dot(sin(wave),cos(wave.zxy)))*5.);
    if pixel<.05 {
        heat+=.32*dust(wave*1.7)*(1.-smoothstep(.012,.05,pixel));
    }
    if pixel<.012 {
        let fine=wave*7.+curl*11.;
        let cracks=abs(dot(sin(fine),cos(fine.yzx)));
        heat+=(.28*dust(fine)+.35*exp(-cracks*6.)-.07)*(1.-smoothstep(.002,.012,pixel));
    }
    if pixel<.002 {heat+=.16*dust(q*830.)*(1.-smoothstep(.0006,.002,pixel));}
    return clamp(heat,0.,1.);
}

fn photosphere(q:vec3f, d:vec3f, pixel:f32,range:f32)->vec3f{
    if SIROCCO {
        let view=clamp(-dot(d,normalize(q)),0.,1.);
        return vec3f(5.8,3.8,1.62)*(.35+.65*sqrt(view));
    }
    let cell=convection(q,pixel);
    let hot=cell*cell;
    let rim=pow(1.-clamp(-dot(d,normalize(q)),0.,1.),3.);
    let gas=vec3f(2.7,.52,.06)+vec3f(4.5,2.4,.51)*hot
        +vec3f(2.2,2.,1.4)*(hot*hot+rim*.85);
    // Keep the warning visible on approach as the distant gas layer
    // hands off to the real crust. Avoid tracing the distant interior.
    if range>13.5 && range<32. {
        let amount=smoothstep(13.5,16.,range)*(1.-smoothstep(24.,32.,range));
        return mix(gas,flare(normalize(q)*5.93,cell,5.93,gas),amount);
    }
    return gas;
}

// Orthographic projection into each local tangent plane. Each tapered
// segment minimizes distance minus radius over its entire spine.
// Blend heat continuously where two branches meet.
fn branch(q:vec2f,seg:Branch)->f32{
    let a=seg.start;
    let b=seg.line;
    let v=q-a.xy;
    let side=abs(dot(v,vec2f(-b.y,b.x)));
    let t=clamp(dot(v,b.xy)+side*a.w,0.,b.z);
    return length(v-b.xy*t)-a.z-b.w*t;
}
fn spine_distance(p:vec3f,i:u32)->f32{
    let x=f.vents[i].right.xyz;
    let q=vec2f(dot(p,x),dot(p,cross(f.vents[i].axis.xyz,x)));
    var spine=100.;
    for(var j=0u;j<SEGMENTS;j++){
        spine=min(spine,branch(q,f.vents[i].cuts[j]));
    }
    return spine;
}
fn floor_guard(p:vec3f)->f32{
    let v=abs(p);
    let along=(.77*max(v.x,max(v.y,v.z))+.23*(v.x+v.y+v.z))*inverseSqrt(1.1058);
    return 1.15-sqrt(max(0.,dot(p,p)-along*along));
}
// Only evaluate the forecast on a shading hit, never along the march.
// At full width the cut is max(bound,spine,roof) + shell rounding.
fn fissures(p:vec3f,limit:f32,paint:bool)->vec4f{
    var edge=limit;
    var heat=0.;
    var warning=vec2f(0.);
    let roof=floor_guard(p);
    for(var i=0u;i<VENTS;i++){
        let n=f.vents[i].axis;
        let bound=length(p-5.7*n.xyz)-2.35;
        if bound>=limit || -n.w>=limit {continue;}
        let spine=spine_distance(p,i);
        let d=max(bound,spine+(.39-n.w));
        edge=min(edge,d);
        if paint {
            heat=max(heat,smoothstep(.0,.25,n.w)*(1.-smoothstep(.24,.62,d)));
            let future=max(roof,max(bound,spine))+.045;
            let lead=f.vents[i].right.w;
            let blush=1.-smoothstep(.02,.23,future);
            let line=1.-smoothstep(0.,.068,abs(future));
            warning=max(warning,lead*vec2f(blush,line));
        }
    }
    return vec4f(max(edge,roof),heat,warning);
}
fn de_star(v:vec4f)->f32{
    var deck=de_deck(v);
    if deck<.39 {deck=max(deck,-fissures(v.xyz,-deck,false).x);}
    return min(deck-.045,de_inside(v));
}
fn flare(q:vec3f,cell:f32,r:f32,c:vec3f)->vec3f{
    let vent=fissures(q,.64,true);
    let edge=vent.x+.045;
    let activity=vent.y;
    let heat=cell-.5;
    let wave=edge+.124*heat;
    let tongue=1.-smoothstep(.0,.086,abs(wave-.108));
    let bank=(1.-smoothstep(.06,.46,wave))*smoothstep(5.36,5.9,r);
    let fire=c*vec3f(.83,.095,.24)+vec3f(.68,.039,.018);
    let braid=pow(.5+.5*cos(wave*46.+heat*9.),4.);
    let spark=vec3f(2.9,1.4,.51)*(tongue+.17*braid);
    // A red convective seam with a white-hot outline traces the branches
    // while the roof is still solid. The moving lip takes over as it parts.
    let pulse=.5+.5*cos(f.touch.w*4.2+heat*3.);
    let coal=vec3f(.78,.009,.038)+vec3f(3.2,.23,.09)*cell*cell;
    let filaments=pow(vent.w,3.)*(.04+cell*cell*1.6)*(.35+1.4*pulse);
    let warning=mix(c,coal,vent.z*(.91+.09*pulse))
        +vec3f(5.,2.6,.93)*(filaments+.045*vent.w);
    let crust=mix(c,warning,smoothstep(5.69,5.9,r));
    return mix(crust,fire+spark,bank*activity);
}

// The bowl points to four diagonal exits. The same rose light outlines
// the gates in the floor below. These markings live in world space.
fn waymarks(q:vec3f,r:f32,c:vec3f)->vec3f{
    if r>4.44 || r<3.12 {return c;}
    let v=abs(q);
    let pole=max(v.x,max(v.y,v.z));
    if r>4.18 {
        let rho2=max(0.,dot(q,q)-pole*pole);
        let rho=sqrt(rho2);
        // In the small polar cap this is sin(2*azimuth)^2 without
        // choosing a meridian. The centre fades before the singularity.
        let ray=2.*v.x*v.y*v.z/max(.001,pole*rho2);
        let spoke=pow(min(1.,ray),24.)*smoothstep(.04,.18,rho);
        let point=1.-smoothstep(.009,.027,abs((1.-ray)*.9+rho-.55));
        let band=1.-smoothstep(.008,.025,abs(rho-.48));
        let mask=(1.-smoothstep(.59,.68,rho))*smoothstep(4.3,4.38,r)*(1.-smoothstep(4.40,4.44,r));
        let enamel=c*vec3f(.9,.24,.64)+vec3f(.33,.018,.036);
        return mix(c,enamel+vec3f(3.6,1.58,.81)*(spoke+.4*band+.65*point*smoothstep(.15,.37,rho)),mask);
    }
    if r<3.7 {
        let across=(v.x+v.y+v.z-pole)*.70710678;
        let y=abs(across-.325269*pole)*.950955;
        let along2=max(0.,dot(q,q)-pole*pole-across*across);
        let edge=sqrt((y+.43)*(y+.43)+along2)-.43-f.openings.w+.055;
        let pulse=smoothstep(-.09,.24,f.openings.w);
        let mask=(1.-smoothstep(.04,.18,edge))*smoothstep(3.12,3.15,r)*(1.-smoothstep(3.64,3.7,r));
        let halo=1.-smoothstep(.005,.042,abs(edge-.046));
        let rose=c*vec3f(1.,.22,.84)+vec3f(.66,.03,.095)+vec3f(2.6,.9,.74)*halo;
        // The entire lens remains legible between openings.
        let full=edge+f.openings.w-.39;
        let stain=(1.-smoothstep(.0,.13,full))*smoothstep(3.12,3.15,r)*(1.-smoothstep(3.64,3.7,r));
        let seam=1.-smoothstep(.0,.045,abs(full));
        let bud=c*vec3f(.8,.19,.5)+vec3f(3.6,.78,.62)*seam;
        return mix(mix(c,bud,stain*(1.-pulse)*.78),rose,mask*(.15+.85*pulse));
    }
    return c;
}

fn solar_wall(q:vec3f,d:vec3f,t:f32)->vec3f{
    let e=max(.00012,t*f.up.w*.85);
    let k=vec2f(1.,-1.);
    let n=normalize(k.xyy*de_star(vec4f(q+k.xyy*e,1.))
                   +k.yyx*de_star(vec4f(q+k.yyx*e,1.))
                   +k.yxy*de_star(vec4f(q+k.yxy*e,1.))
                   +k.xxx*de_star(vec4f(q+k.xxx*e,1.))+1e-8);
    let r=length(q);
    let pixel=t*f.forward.w;
    if SIROCCO {
        let view=clamp(-dot(d,normalize(q)),0.,1.);
        return vec3f(5.8,3.8,1.62)*(.35+.65*sqrt(view));
    }
    let cell=convection(q,pixel);
    let hot=cell*cell;
    let rim=1.-clamp(-dot(n,d),0.,1.);
    let outer=smoothstep(.15,.95,dot(n,q/r));
    let deep=1.-smoothstep(2.6,4.,r);
    let open=clamp(de_star(vec4f(q+.22*n,1.))/.22,0.,1.);
    let facing=.5+.5*dot(n,normalize(vec3f(.38,.72,.56)));
    let light=(.14+.86*open)*(.18+.64*facing+.94*outer);
    // Fine seams run around the throats and arches at constant radius.
    let bands=.5+.5*cos(r*42.+2.*cell);
    let vein=pow(bands,18.)*(1.-smoothstep(.006,.045,pixel))*(1.-outer);
    let ember=mix(vec3f(.73,.043,.005),vec3f(.64,.013,.046),deep);
    let gold=mix(vec3f(2.7,.93,.125),vec3f(3.2,1.04,.55),deep);
    let skin=smoothstep(5.68,5.91,r)*outer;
    let rail=1.-smoothstep(.0,.09,abs(r-4.85));
    var c=light*(ember+gold*hot)*mix(vec3f(.87,.64,.65),vec3f(1.8,1.85,1.94),skin);
    c+=vec3f(.17,.015,.006)+rail*vec3f(.22,.045,.02);
    c+=gold*(.45*vein+rim*rim*1.1+hot*hot*.27);
    c+=vec3f(.22,.034,.007)*(1.-exp(-.38*t));
    if r>5.36 {c=flare(q,cell,r,c);}
    else {c=waymarks(q,r,c);}
    // Emission is independent of the ship's position above the surface.
    return c;
}

// A transparent layer of incandescent gas fills distant apertures.
// Its opacity goes to zero before entry. Only the CSG can stop a ship.
struct SolarRay { light:vec3f, depth:f32, transmission:f32 }
fn stellar_ray(d:vec3f,limit:f32)->SolarRay{
    let o=-f.star.xyz;
    let range=clip_body(vec3f(0.),d,f.star.xyz,f.star.w+.002);
    let stop=min(limit,range.y);
    if range.x>=stop {return SolarRay(vec3f(0.),limit,1.);}
    let distance=length(o);
    let opacity=.068*smoothstep(6.15,12.,distance)+.932*smoothstep(13.5,20.,distance);
    var t=range.x;
    var hit=false;
    if distance<20. {
        params[0].x=f.openings.w;
        // A ray can skim a rail, then still need to reach a distant floor.
        for(var j=0;j<224;j++){
            let s=de_star(vec4f(o+d*t,1.));
            if s<max(.000018,t*f.up.w*.44){hit=true;break;}
            t+=s;
            if t>=stop {break;}
        }
    }
    var c=vec3f(0.);
    if hit {c=solar_wall(o+d*t,d,t);}
    if opacity>0. {
        let disc=photosphere(o+d*range.x,d,range.x*f.forward.w,distance);
        // Misses retain the stars or planets visible through a well.
        if !hit && distance<20. {return SolarRay(disc*opacity,limit,1.-opacity);}
        c=mix(c,disc,opacity);
    }else if !hit {return SolarRay(vec3f(0.),limit,1.);}
    return SolarRay(c,select(range.x,t,hit),0.);
}
fn corona(d:vec3f,limit:f32)->vec3f{
    let a=dot(d,f.star.xyz);
    if a<0. || a-f.star.w>limit {return vec3f(0.);}
    let v=a*d-f.star.xyz;
    let height=length(v)/f.star.w-1.;
    let r=max(height,0.);
    var glow=exp(-r*4.2)*.18+exp(-r*1.7)*.043;
    if height>-.14 && r<1. {
        let radial=normalize(v+1e-7);
        let plume=dust(radial*8.+r*.8);
        let sparks=dust(radial*67.+plume*5.+sin(f.touch.w*.18)*.15);
        let fall=exp(-r*(19.+13.*plume+10.*sparks));
        glow+=(.82+plume+.56*sparks)*fall+1.1*exp(-r*85.);
    }
    glow*=smoothstep(-.14,.0,height)*smoothstep(6.,12.,length(f.star.xyz));
    if GALLERY {glow*=smoothstep(0.,f.star.w,a);}
    return vec3f(1.,.44,.095)*glow;
}
