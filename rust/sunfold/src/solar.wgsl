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
    return min(7.,1024./max(1.,dot(to,to)));
}
// Only trace an eclipse ray for a rock between the sample and the star.
// A clear passage in the actual field can let the light through.
fn eclipse(p:vec3f,k:u32)->f32 {
    let light=f.star.xyz-p;
    let far=length(light);
    let rd=light/max(.0001,far);
    for(var i=0u;i<N;i++){
        if i==k {continue;}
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

fn plasma(q:vec3f)->f32{
    let drift=dust(q*2.7)+.42*dust(q*8.);
    let p=q*14.+drift*2.;
    return .55*drift+.4*dust(p)+.22*dust(p*2.7)+.085*dust(p*7.1);
}
// Outside the photosphere, the distant emitting layer hides unresolved
// openings. The passage walls below it are the same CSG used by the ship.
fn stellar_ray(d:vec3f,limit:f32)->vec4f{
    let o=-f.star.xyz;
    let range=clip_body(vec3f(0.),d,f.star.xyz,f.star.w+.002);
    let stop=min(limit,range.y);
    if range.x>=stop {return vec4f(0.,0.,0.,limit);}
    let distance=length(o);
    let opacity=smoothstep(6.6,17.,distance);
    var t=range.x;
    var hit=false;
    if opacity<1. {
        for(var j=0;j<110;j++){
            let s=de_star(vec4f(o+d*t,1.));
            if s<max(.000018,t*f.up.w*.6){hit=true;break;}
            t+=s;
            if t>=stop {break;}
        }
    }
    if !hit && opacity<=0. {return vec4f(0.,0.,0.,limit);}
    var c=vec3f(0.);
    if hit{
        let q=o+d*t;
        let e=max(.0004,t*f.up.w*2.);
        let x=vec4f(e,0.,0.,0.);
        let at=vec4f(q,1.);
        let n=normalize(vec3f(de_star(at+x)-de_star(at-x),
            de_star(at+x.yxzw)-de_star(at-x.yxzw),
            de_star(at+x.yzxw)-de_star(at-x.yzxw))+1e-8);
        let scale=length(q);
        let flow=plasma(q);
        let cell=.5+.5*cos(24.*scale+flow*6.);
        let filament=pow(cell,12.);
        let rim=pow(1.-clamp(-dot(n,d),0.,1.),2.);
        let dark=vec3f(.042,.003,.001);
        let bright=vec3f(1.5,.27,.043);
        c=mix(dark,bright,smoothstep(-.19,.37,flow+.17*n.y));
        c+=vec3f(2.4,1.06,.27)*(.39*filament+.74*rim+.02);
        let clearance=de_star(vec4f(q+n*.2,1.))/.2;
        c*=(.15+.85*clamp(clearance,0.,1.))*(.45+.84*smoothstep(-.72,.8,dot(n,normalize(q+1e-6))));
        c+=vec3f(.29,.034,.006)*(1.-exp(-.28*t));
    }
    if opacity>0. {
        let q=o+d*range.x;
        let centre=max(0.,-dot(d,normalize(q)));
        let grain=plasma(q);
        let disc=vec3f(6.8,3.8,1.74)*(.48+.65*centre+grain*.47);
        c=mix(c,disc,opacity);
    }
    return vec4f(c,select(range.x,t,hit));
}
fn corona(d:vec3f,limit:f32)->vec3f{
    let a=dot(d,f.star.xyz);
    if a<0. || a-f.star.w>limit {return vec3f(0.);}
    let impact=length(f.star.xyz-a*d);
    let r=max(impact/f.star.w-1.,0.);
    let glow=exp(-r*14.)*.63+exp(-r*3.1)*.19+exp(-r*1.65)*.054;
    let stream=dust(5.*normalize(a*d-f.star.xyz+1e-6));
    return vec3f(1.,.54,.18)*glow*(1.+.33*stream)*smoothstep(6.,13.,length(f.star.xyz));
}

// Enamel, a rotating seam with small portholes, a brushed metal collar
// and a ring of manoeuvring jets. Roll comes from surface travel.
fn hull(d:vec3f,n:vec3f,sun:vec3f)->vec3f{
    let v=f.rotation.xyz;
    let q=n+2.*cross(v,cross(v,n)+f.rotation.w*n);
    let edge=pow(1.-clamp(-dot(n,d),0.,1.),3.);
    let lat=abs(q.y);
    let belt=1.-smoothstep(.20,.225,lat);
    let collar=1.-smoothstep(.016,.039,abs(lat-.255));
    let polar=smoothstep(.86,.88,lat);
    let seam=1.-smoothstep(.003,.019,abs(q.x));
    let porcelain=mix(vec3f(.69,.62,.48),vec3f(.82,.83,.76),q.y*.5+.5);
    let glass=vec3f(.007,.038,.057);
    let panel=mix(porcelain*.94,glass,max(belt,polar));
    let paint=mix(panel*(1.-.68*seam),vec3f(.87,.285,.054),collar);
    let r=reflect(d,n);
    let env=reflection(f.pearl.xyz+n*f.pearl.w,r,sun);
    let incidence=max(0.,dot(n,sun));
    let pos=f.pearl.xyz;
    let direct=irradiance(f.star.xyz-pos)*eclipse(pos,N);
    let spec=pow(max(0.,dot(r,sun)),45.);
    let lights=pow(max(0.,cos(atan2(q.z,q.x)*16.)),14.)*(1.-smoothstep(.023,.055,lat));
    let jet=pow(max(0.,-dot(n,f.engine.xyz)),5.);
    return paint*(vec3f(.135,.18,.23)+vec3f(1.26,1.12,.91)*direct*incidence)
          +env*(.19+.45*belt+.44*edge)+vec3f(.19,.27,.39)*edge
          +vec3f(1.,.86,.64)*direct*spec*(.5+belt)
          +vec3f(.21,.89,1.)*(lights*1.25+jet*2.);
}
