// The same wind profile and folded gates used for collision in sirocco.rs.
// Keep the two parent coordinates before the smooth union. The marcher
// needs only the distance, while the material also needs the ridge phases.
struct Dune {
    distance:f32,
    cycles:vec2f,
    heights:vec2f,
}
fn sample_dune(p:vec3f)->Dune {
    let r=length(p);
    let q=p*(45./max(44.,r));
    DUNE_PROFILE
    let swell=.20*sin(q.z*.51+q.x*.22)+.12*sin(q.x*.64-q.y*.28);
    let d=(r-45.-(.83*(height-.17)+swell))*.63;
    return Dune(d,x.xy,ridges.xy);
}
fn precinct(local:vec3f)->f32 {
    let b=abs(local)-vec3f(2.3,1.56,2.1);
    let bound=max(b.x,max(b.y,b.z));
    var distance=bound;
    if bound<.20 {
        let x=abs(local.x);
        // Empty gaps separate the three scales. Only one gate can touch a
        // given X slice. Stop a long step before any neighbouring slab.
        var q=vec3f(x,local.y-.595,local.z);
        var scale=1.;
        var next=.842-x;
        if x>.798 {
            q=(q-vec3f(1.235,-.305,.18))*1.92;
            scale=1.92;
            next=min(x-.754,1.673-x);
            if x>1.65 {
                q=(q-vec3f(1.235,-.305,.18))*1.92;
                scale*=1.92;
                next=x-1.628;
            }
        }
        let limit=max(next,abs(local.z)-.38);
        // Bounding boxes skip the rosette on the long walk up the aisle.
        let box=abs(q)-vec3f(.754,1.121,.153);
        var door=max(box.x,max(box.y,box.z));
        if door<.15 {door=de_gate(vec4f(q,1.));}
        distance=min(de_posts(vec4f(local,1.)),min(limit,door/scale));
    }
    return distance;
}
fn de_stone(v:vec4f)->f32 {
    let p=v.xyz;
    let r=length(p);
    // Outside the relief layer, march straight to its enclosing sphere.
    let local=p-vec3f(0.,45.,0.);
    var gate=0.;
    if PRACTICE {
        let b=abs(local-vec3f(0.,.59,0.))-vec3f(2.8,.5,6.);
        gate=max(b.x,max(b.y,b.z));
        if gate<.15 {gate=de_course(vec4f(local,1.));}
    }else{gate=precinct(local);}
    if CROSSING {gate=min(gate,de_course(vec4f(local,1.)));}
    if r>46.5 {return min(gate,r-45.56);}
    return min(sample_dune(p).distance,gate);
}
fn col_stone(v:vec4f)->vec4f {return v;}
