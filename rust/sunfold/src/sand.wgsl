// Pigment follows altitude and slope. The slip face stays dark and smooth,
// while short, curved ripples and individual grains catch the light on top.
fn sand_surface(p:vec3f,n:vec3f,rd:vec3f,pixel:f32,direct:vec3f,ao:f32)->vec3f {
    let up=normalize(p);
    let q=up*4.;
    let wind=vec3f(.8,0.,.6);
    let u=dot(q,wind);
    let v=q.y;
    let w=dot(q,vec3f(.6,0.,-.8));
    let lee=dot(n-up,wind);
    let high=smoothstep(3.83,4.105,length(p)+.032*sin(4.*w-v));
    let phase=f.touch.w*(6.2831853/320.);
    let time=phase*4.;
    let band=.5+.5*sin(u*3.1+v*1.5+sin(w*4.-v)+.8*cos(6.*v)-time);
    let red=mix(vec3f(.39,.012,.009),vec3f(.96,.051,.009),band);
    let ochre=mix(vec3f(1.12,.154,.014),vec3f(1.34,.37,.056),high);
    var pigment=mix(red,ochre,clamp(.10+.69*high-1.10*lee,0.,1.));
    var detail=1.;
    if pixel<.022 {
        let grain=dust(3.6*q);
        let x=u+.051*sin(8.*v+3.*w-time)+.016*sin(14.*w-12.*v+time)+.047*grain;
        let ripples=sin(x*157.-time*49.+.64*sin(22.*v+14.*u));
        let mask=(1.-smoothstep(.004,.022,pixel))*(1.-smoothstep(.06,.46,lee));
        detail+=mask*(.154*ripples+.032*sin(x*314.-time*98.)+.14*grain);
    }
    if pixel<.004 {
        let grit=dust(q*231.);
        detail+=.36*grit*(1.-smoothstep(.001,.004,pixel));
    }
    if pixel<.0014 {
        let flecks=dust(q*792.);
        let glint=smoothstep(.31,.47,flecks);
        detail+=(.42*flecks+glint*1.3)*(1.-smoothstep(.00045,.0014,pixel));
    }
    let daylight=smoothstep(-.23,.38,dot(up,normalize(f.star.xyz-f.worlds[1].sphere.xyz)));
    let sky=mix(vec3f(.035,.05,.115),vec3f(.25,.18,.245),daylight);
    let fill=sky*ao+vec3f(.075,.011,.006)*daylight;
    let rim=pow(1.-clamp(-dot(rd,n),0.,1.),4.);
    return pigment*detail*(fill+direct*vec3f(1.1,.94,.78))+
        rim*(.04+direct*.12)*vec3f(1.,.61,.33);
}

// A thin suspended dust layer. Integrate only up to the nearest visible
// surface so distant dunes fade into copper haze without veiling the hull.
fn sand_air(d:vec3f,t:f32,incoming:vec3f)->vec3f {
    let centre=f.worlds[1].sphere.xyz;
    let span=clip_body(vec3f(0.),d,centre,4.69);
    let ds=(min(span.y,t)-span.x)/8.;
    if ds<=0. {return incoming;}
    let sun=normalize(f.star.xyz-centre);
    let forward=pow(max(0.,dot(d,sun)),10.);
    var total=vec3f(0.);
    var trans=1.;
    for(var i=0;i<8;i++){
        let q=d*(span.x+(f32(i)+.5)*ds)-centre;
        let h=length(q);
        let rho=exp(-6.8*max(0.,h-3.98))*smoothstep(0.,.26,4.69-h);
        let a=exp(-rho*ds*.36);
        let mu=dot(q,sun)/h;
        let amber=vec3f(1.03,.28,.117)+forward*vec3f(1.7,.92,.35);
        let sky=mix(vec3f(.038,.033,.081),amber,smoothstep(-.32,.42,mu));
        total+=trans*(1.-a)*sky;
        trans*=a;
    }
    return total+trans*incoming;
}
