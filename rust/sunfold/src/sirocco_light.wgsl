// At this scale aerial perspective is as important as the silhouette.
// Keep the highest contrast on the closest slips and on the rim of the gate.
fn sand_surface(p:vec3f,n:vec3f,rd:vec3f,pixel:f32,sun:vec3f,h:f32)->vec3f {
    let up=normalize(p);
    let q=up*45.;
    let local=p-vec3f(0.,45.,0.);

    let horizon=dot(up,sun);
    let day=smoothstep(-.09,.22,horizon);
    let facing=max(0.,dot(n,sun));
    var shadow=0.;
    let eps=max(h,.00012);
    if horizon>-.05 && facing>0. {
        shadow=visibility(p,n,sun,eps);
        let lamp=f.pearl.xyz-f.worlds[1].sphere.xyz-p;
        let along=dot(lamp,sun);
        if along>0. && f.pearl.w>0. {
            let width=along*.034+eps;
            let cover=1.-smoothstep(f.pearl.w-width,f.pearl.w+width,length(lamp-along*sun));
            shadow*=1.-cover*min(1.,f.pearl.w*f.pearl.w/(width*width));
        }
    }
    let reach=max(.015,pixel*2.);
    let occlusion=clamp(.65*map(p+n*reach)/reach+.35*map(p+n*reach*6.)/(6.*reach),0.,1.);
    let dusk=clamp(.65+.35*dot(n,normalize(vec3f(.73,.02,.69))),0.,1.);
    let ambient=mix(vec3f(.038,.062,.131)*dusk,vec3f(.17,.21,.33),day)*(.19+.81*occlusion);
    let beam=vec3f(2.40,1.84,1.17)*shadow*facing*day;
    let spec=pow(max(0.,dot(n,normalize(sun-rd))),48.)*shadow*day;
    if PRACTICE {
        // Flat test colours. A broad edge band makes the bank and the
        // inside line legible at speed without any surface textures.
        let ship=f.pearl.xyz-f.worlds[1].sphere.xyz;
        let shade=.27+.73*smoothstep(.017,.048,distance(ship,p));
        let m=local*100.;
        let r=length(vec2f(m.x,max(abs(m.z)-315.,0.)));
        var albedo=vec3f(.86,.384,.172);
        if abs(m.x)<280. && abs(m.z)<600. && de_course(vec4f(local,1.))<dune_field(p) {
            albedo=vec3f(.47,.59,.63);
            if r>190. {albedo=vec3f(.08,.34,.43);}
            if abs(r-190.)<1.6 || abs(r-101.)<2. || r>267. { albedo=vec3f(.94,.83,.62); }
            if abs(m.x)<65. && r<129. {albedo=vec3f(.84,.72,.52);}
            if abs(m.x-136.)<14. && abs(m.z)<250. && m.y>48.05 {
                albedo=vec3f(.15,.43,.48);
            }
            // Spaced distance marks keep speed visible along the banks.
            let around=select(abs(m.z),315.+178.*atan2(abs(m.z)-315.,abs(m.x)),abs(m.z)>315.);
            let mark=abs(fract(around/26.+.5)-.5);
            if mark<.063 && (abs(r-186.)<3. || abs(r-153.)<3.) {albedo=vec3f(.97,.90,.72);}
            let posts=abs(m.z)<280. && abs(abs(abs(m.x)-163.)-51.)<1.8 && abs(fract(m.z/65.+.5)-.5)<.027;
            let pylons=min(length(m.xz+vec2f(181.,0.)),length(vec2f(m.x+162.,abs(m.z)-210.)))<4.8;
            let hoop=abs(m.x)<35. && abs(m.z-43.)<2.;
            if posts || pylons || hoop {
                albedo=vec3f(1.08,.14,.046);
                if m.y>62. || hoop {albedo=vec3f(1.,.49,.08);}
            }
        }
        let fill=vec3f(.19,.20,.25)*(.6+.4*n.y);
        return (albedo*(fill+ambient+beam)+.06*spec)*shade;
    }
    let architecture=precinct(local)<dune_field(p);
    if CROSSING && de_course(vec4f(local,1.))<min(precinct(local),dune_field(p)) {
        return crossing_stone(local,n,ambient,beam,spec,pixel);
    }
    if architecture {
        let fleck=dust(local*34.);
        var tile=local-vec3f(0.,.595,0.);
        let post=abs(local.z)>.38;
        for(var i=0;i<2;i++){
            if abs(tile.x)>.8 {
                tile=vec3f(abs(tile.x)-1.235,tile.y+.305,tile.z-.18)*1.92;
            }
        }
        let radius=length(tile.xy);
        let edge=abs(radius-.486);
        let inlay=smoothstep(.092,.098,abs(tile.z))*(1.-smoothstep(.485,.490,radius));
        let brass=vec3f(.68,.30,.043);
        let limestone=vec3f(.81,.573,.326)*(.95+.14*fleck);
        let glaze=vec3f(.015,.133,.188)*(.92+.26*fleck);
        var base=limestone;
        var metal=0.;
        let u=abs(tile.x);
        if post {
            let collar=abs(local.y-.405);
            let rib=abs(abs(local.x)-.42);
            let seam=abs(fract(local.y*23.+.5)-.5);
            base=mix(limestone,glaze,smoothstep(.27,.29,local.y));
            base*=.74+.26*smoothstep(.0,.08,seam);
            metal=max(1.-smoothstep(.005,.007,collar),smoothstep(.468,.474,local.y));
            metal=max(metal,(1.-smoothstep(.002,.004,rib))*smoothstep(.185,.3,local.y));
        }else{
            let inset=1.-smoothstep(.038,.038+pixel,abs(radius-.551));
            let flute=1.-smoothstep(.023,.026,abs(u-.686));
            base=mix(base,glaze,max(inset,flute));
            metal=max(inlay,1.-smoothstep(.009,.009+pixel,abs(radius-.606)));
            metal=max(metal,step(.75,tile.y));
            let markers=abs(fract(atan2(tile.x,tile.y)*10.1859+.5)-.5);
            metal=max(metal,(1.-smoothstep(.06,.11,markers))*(1.-smoothstep(.008,.010,edge)));
            let grout=abs(fract(tile.y*7.+.5)-.5);
            base*=1.-.33*(1.-smoothstep(.008,.015+pixel*3.,grout))*(1.-smoothstep(.003,.019,pixel));
        }
        let bounce=smoothstep(-.9,.85,dot(n,normalize(vec3f(.7,.47,.4))));
        base=mix(base,brass,metal);
        let relief=clamp(.64+dot(n,normalize(vec3f(-.68,.7,.21)))*.74,.1,1.4);
        let fill=vec3f(.085,.124,.197)+vec3f(.48,.33,.23)*bounce*relief+vec3f(.26,.14,.08)*metal;
        var colour=base*(fill*(.14+.86*occlusion)+beam)+vec3f(1.4,.95,.4)*spec*(.08+.91*metal);
        if CROSSING && abs(local.x)<.65 && !post && f.light.z>2.5 {
            colour+=vec3f(2.1,1.1,.35)*(metal*.8+exp(-abs(radius-.455)*33.));
        }
        return colour;
    }
    let wind=vec3f(.8,0.,.6);
    let lee=dot(n-up,wind);
    let drift=q.x*.8+q.z*.6;
    let phase=params[4].x*6.2831853;
    let band=.5+.5*sin(q.z*.93+q.x*.75+.62*sin(q.y*1.6)+.4*sin(q.x*3.1));
    let high=smoothstep(-.23,.3,length(p)-45.);
    let warm=mix(vec3f(.59,.104,.028),vec3f(1.0,.48,.152),clamp(.12+.42*high+.34*band-.54*lee,0.,1.));
    var detail=1.;
    if pixel<.023 {
        let ripple=drift+.034*sin(8.*q.y+4.*q.z-phase)+.033*dust(q*4.)+.008*sin(19.*q.x-14.*q.z);
        let x=ripple*194.+.45*sin(25.*q.y)-phase*49.;
        detail+=(.17*sin(x)+.046*sin(2.*x))*(1.-smoothstep(.004,.023,pixel))*(1.-smoothstep(.06,.48,lee));
    }
    if pixel<.005 {
        detail+=.43*dust((q-vec3f(0.,45.,0.))*712.)*(1.-smoothstep(.001,.005,pixel));
    }
    let rim=pow(1.-clamp(-dot(rd,n),0.,1.),4.);
    let cold=vec3f(.023,.043,.097)*clamp(.52+1.6*lee,0.,1.);
    return (warm*(ambient+beam)+cold*(1.-day))*detail+vec3f(1.,.72,.44)*(.065*spec+.12*rim*day);
}
fn sand_air(d:vec3f,t:f32,incoming:vec3f)->vec3f {
    let centre=f.worlds[1].sphere.xyz;
    let span=clip_body(vec3f(0.),d,centre,48.4);
    let ds=(min(span.y,t)-span.x)/10.;
    if ds<=0. {return incoming;}
    let sun=normalize(f.star.xyz-centre);
    let cosine=max(0.,dot(d,sun));
    let forward=pow(cosine,14.)+pow(cosine,120.)*1.4;
    var total=vec3f(0.);
    var trans=1.;
    for(var i=0;i<10;i++){
        let q=d*(span.x+(f32(i)+.5)*ds)-centre;
        let h=length(q);
        let alt=max(0.,h-45.);
        let density=exp(-alt*1.06)*smoothstep(0.,1.35,48.4-h);
        let haze=exp(-alt*3.6);
        let a=exp(-ds*(.115*density+.055*haze));
        let mu=dot(q/h,sun);
        let day=smoothstep(-.17,.23,mu);
        let blue=mix(vec3f(.052,.230,.49),vec3f(.26,.65,.92),density);
        let dustLight=vec3f(1.65,.85,.39)+vec3f(.89,.38,.099)*forward;
        let sky=mix(vec3f(.014,.019,.058),mix(blue,dustLight,clamp(.66*haze+.23*forward,0.,1.)),day);
        total+=trans*(1.-a)*sky;
        trans*=a;
    }
    var light=incoming;
    if CROSSING {light=gate_light(centre,d,t,light);}
    return total+trans*light;
}
