// One invocation owns one pixel. All offsets are word offsets into the
// validated upload in pack.rs, never external scene data.
@group(0) @binding(0) var<storage, read> data: array<u32>;
@group(0) @binding(1) var<storage, read_write> image: array<u32>;

fn point(i: u32) -> vec2i {
    return bitcast<vec2i>(vec2u(data[i], data[i+1u]));
}

fn color(bits: u32) -> vec4u {
    return (vec4u(bits) >> vec4u(0,8,16,24)) & vec4u(255);
}

// Coordinates are bounded to +/- 4096 pixels in Q16.16. Products and
// two-term dot products fit i64, but squared cross products need 128 bits.
fn product(a:vec2i,b:vec2i) -> i64 {
    return i64(a.x)*i64(b.x)+i64(a.y)*i64(b.y);
}

fn wide(a:u64,b:u64) -> vec2<u64> {
    let mask = u64(0xffffffffu);
    let lo = (a & mask)*(b & mask);
    let mid = (a >> 32u)*(b & mask)+(a & mask)*(b >> 32u)+(lo >> 32u);
    let hi = (a >> 32u)*(b >> 32u)+(mid >> 32u);
    return vec2<u64>(hi,(mid << 32u)|(lo & mask));
}

fn le(a:vec2<u64>, b:vec2<u64>) -> bool {
    return a.x < b.x || (a.x == b.x && a.y <= b.y);
}

// Compute rounded delta * numerator / denominator without overflowing for
// long diagonal gradients. Each remainder is less than the denominator.
fn interpolate(delta:u32, num:u64, den:u64) -> u32 {
    if delta == 0u {return 0u;}
    if den < (u64(1)<<56u) {
        return u32((u64(delta)*num+(den>>1u))/den);
    }
    var q=0u;
    var rem=u64(0);
    for (var k=8u; k>0u; k--) {
        rem = (rem<<1u)+select(u64(0),num,(delta & (1u<<(k-1u)))!=0u);
        q <<= 1u;
        if rem>=den { rem-=den; q++; }
        if rem>=den { rem-=den; q++; }
    }
    return q+u32(rem+(den>>1u)>=den);
}

fn sample_paint(base: u32, p: vec2i) -> vec4u {
    let a = color(data[base+1u]);
    if data[base] == 1u { return a; }
    let b = color(data[base+2u]);
    let start = point(base+3u);
    let v = point(base+5u)-start;
    let den = product(v,v);
    let n = u64(clamp(product(p-start,v),i64(0),den));
    let delta = max(a,b)-min(a,b);
    let m = u64(den);
    let d = vec4u(interpolate(delta.x,n,m),interpolate(delta.y,n,m),
                  interpolate(delta.z,n,m),interpolate(delta.w,n,m));
    return select(a+d,a-d,b<a);
}

fn over(dst: vec4u, src: vec4u, opacity: u32) -> vec4u {
    let alpha = (src.a * opacity + 127u) / 255u;
    if alpha == 255u { return src; }
    if alpha == 0u { return select(dst, vec4u(0), dst.a == 0u); }
    let inv = 255u-alpha;
    let out_a = alpha+(dst.a*inv+127u)/255u;
    let rgb = src.rgb*alpha + (dst.rgb*dst.a*inv+vec3u(127))/255u;
    return vec4u(min((rgb+vec3u(out_a/2u))/out_a,vec3u(255)),out_a);
}

fn rect(i: u32,p: vec2i) -> bool {
    return all(p >= point(i+1u)) && all(p < point(i+3u));
}

fn ellipse(i: u32,p: vec2i) -> bool {
    let d = abs(p-point(i+1u));
    let r = point(i+3u);
    if any(d>r) {return false;}
    let x = u64(d.x)*u64(d.x);
    let y = u64(d.y)*u64(d.y);
    let rx = u64(r.x)*u64(r.x);
    let ry = u64(r.y)*u64(r.y);
    return le(wide(x,ry), wide(rx,ry-y));
}

fn edge(a:vec2i,b:vec2i,p:vec2i) -> i64 {
    let v = b-a;
    let w = p-a;
    return i64(v.x)*i64(w.y)-i64(v.y)*i64(w.x);
}

fn triangle(i:u32,p:vec2i) -> bool {
    let a = point(i+1u);
    let b = point(i+3u);
    let c = point(i+5u);
    let edges = vec3<i64>(edge(a,b,p),edge(b,c,p),edge(c,a,p));
    return all(edges >= vec3<i64>(0)) || all(edges <= vec3<i64>(0));
}

fn line(a:vec2i,b:vec2i,p:vec2i,r:i64) -> bool {
    let v = b-a;
    let w = p-a;
    let proj = product(v,w);
    let len = product(v,v);
    if proj <= i64(0) { return product(w,w) <= r*r; }
    if proj >= len { return product(p-b,p-b) <= r*r; }
    let cross_value = u64(abs(edge(a,b,p)));
    return le(wide(cross_value,cross_value),wide(u64(r*r),u64(len)));
}

fn inside_path(i:u32,p:vec2i) -> bool {
    let start = data[i+1u];
    let end = start+2u*data[i+2u];
    var a = point(end-2u);
    var winding = 0i;
    for (var j = start; j < end; j += 2u) {
        let b = point(j);
        if a.y <= p.y && b.y > p.y && edge(a,b,p)>i64(0) { winding++; }
        if a.y > p.y && b.y <= p.y && edge(a,b,p)<i64(0) { winding--; }
        a = b;
    }
    return select(winding!=0, (winding & 1i)!=0, data[i+3u]!=0u);
}

// Stroke segments separately, including repeated alpha coverage at joins.
fn stroke_path(i:u32,p:vec2i,r:i64,opacity:u32,initial:vec4u) -> vec4u {
    let start = data[i+1u];
    let end = start+2u*data[i+2u];
    let paint = sample_paint(i+16u,p);
    var a = point(start);
    var result = initial;
    for (var j = start+2u; j < end; j += 2u) {
        let b = point(j);
        if line(a,b,p,r) { result = over(result,paint,opacity); }
        a = b;
    }
    if data[i+4u]!=0u && line(a,point(start),p,r) {
        result = over(result,paint,opacity);
    }
    return result;
}

@compute @workgroup_size(8,8,1)
fn render(@builtin(global_invocation_id) id: vec3u) {
    if id.x >= data[0] || id.y >= data[1] { return; }
    let p = vec2i(id.xy)*65536+vec2i(32768);
    var dst = sample_paint(16u+8u,p);
    var outside = 0u;
    var opacity = 255u;
    var depth = 0u;
    var stack: array<u32,8>;
    let end = 16u+32u*data[2];
    for (var i = 48u; i < end; i += 32u) {
        let tag = data[i];
        if tag >= 7u {
            switch tag {
                case 7u: { outside = (outside<<1u) | u32(!rect(i,p)); }
                case 8u: { outside = (outside<<1u) | u32(!ellipse(i,p)); }
                case 9u: { outside = (outside<<1u) | u32(!inside_path(i,p)); }
                case 10u: { outside >>= 1u; }
                case 11u: {
                    stack[depth] = opacity;
                    depth++;
                    opacity = (opacity*data[i+1u]+127u)/255u;
                }
                default: {
                    depth--;
                    opacity = stack[depth];
                }
            }
            continue;
        }
        if outside!=0u { continue; }
        let radius = i64((data[i+7u]+1u)/2u);
        var hit = false;
        switch tag {
            case 2u: { hit = rect(i,p); }
            case 3u: { hit = ellipse(i,p); }
            case 4u: { hit = triangle(i,p); }
            case 5u: {
                if line(point(i+1u),point(i+3u),p,radius) {
                    dst = over(dst,sample_paint(i+16u,p),opacity);
                }
            }
            case 6u: {
                if data[i+8u]!=0u && inside_path(i,p) {
                    dst = over(dst,sample_paint(i+8u,p),opacity);
                }
                if data[i+16u]!=0u { dst = stroke_path(i,p,radius,opacity,dst); }
            }
            default: {}
        }
        if hit { dst = over(dst,sample_paint(i+8u,p),opacity); }
    }
    image[id.y*data[3]+id.x] = dst.r | (dst.g<<8u) | (dst.b<<16u) | (dst.a<<24u);
}
