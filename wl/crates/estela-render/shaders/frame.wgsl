// Draws textured, solid or blurred rounded rectangles in canvas pixels.
struct Quad {
    rect: vec4<f32>,
    uv: vec4<f32>,
    color: vec4<f32>,
    params: vec4<f32>,
    canvas: vec4<f32>,
};

struct Varyings {
    @builtin(position) position: vec4<f32>,
    @location(0) pixel: vec2<f32>,
    @location(1) uv: vec2<f32>,
};

const MODE_TEXTURE: f32 = 0.0;

@group(0) @binding(0) var<uniform> quad: Quad;
@group(1) @binding(0) var source: texture_2d<f32>;
@group(1) @binding(1) var source_sampler: sampler;

@vertex
fn vertex_main(@builtin(vertex_index) index: u32) -> Varyings {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
    );
    let corner = corners[index];
    let margin = quad.params.y * 2.0;
    let origin = quad.rect.xy - vec2<f32>(margin);
    let size = quad.rect.zw + vec2<f32>(margin * 2.0);
    let pixel = origin + corner * size;
    let local = (pixel - quad.rect.xy) / quad.rect.zw;
    var out: Varyings;
    let clip = pixel / quad.canvas.xy * 2.0 - vec2<f32>(1.0);
    out.position = vec4<f32>(clip.x, -clip.y, 0.0, 1.0);
    out.pixel = pixel;
    out.uv = mix(quad.uv.xy, quad.uv.zw, local);
    return out;
}

fn rounded_distance(pixel: vec2<f32>, rect: vec4<f32>, radius: f32) -> f32 {
    let half_size = rect.zw * 0.5;
    let center = rect.xy + half_size;
    let corner = abs(pixel - center) - half_size + vec2<f32>(radius);
    return length(max(corner, vec2<f32>(0.0))) + min(max(corner.x, corner.y), 0.0) - radius;
}

@fragment
fn fragment_main(input: Varyings) -> @location(0) vec4<f32> {
    let radius = min(quad.params.x, min(quad.rect.z, quad.rect.w) * 0.5);
    let softness = quad.params.y;
    let distance = rounded_distance(input.pixel, quad.rect, radius);
    let opacity = quad.params.w;
    if quad.params.z == MODE_TEXTURE {
        let coverage = clamp(0.5 - distance, 0.0, 1.0);
        let texel = textureSample(source, source_sampler, input.uv);
        return vec4<f32>(texel.rgb, texel.a * coverage * opacity);
    }
    let coverage = 1.0 - smoothstep(-softness, softness, distance);
    return vec4<f32>(quad.color.rgb, quad.color.a * coverage * opacity);
}
