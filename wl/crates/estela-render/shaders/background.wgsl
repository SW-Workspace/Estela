// Diagonal gradient from the bottom-left corner to the top-right corner.
struct Background {
    start: vec4<f32>,
    middle: vec4<f32>,
    end: vec4<f32>,
    canvas: vec4<f32>,
};

@group(0) @binding(0) var<uniform> background: Background;

@vertex
fn vertex_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let x = f32((index << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(index & 2u) * 2.0 - 1.0;
    return vec4<f32>(x, y, 0.0, 1.0);
}

fn hash(point: vec2<f32>) -> f32 {
    return fract(sin(dot(point, vec2<f32>(12.9898, 78.233))) * 43758.5453);
}

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = position.xy / background.canvas.xy;
    let t = clamp((uv.x + (1.0 - uv.y)) * 0.5, 0.0, 1.0);
    var color = mix(background.start.rgb, background.middle.rgb, smoothstep(0.0, 0.5, t));
    color = mix(color, background.end.rgb, smoothstep(0.5, 1.0, t));
    // Dithering hides banding in slow gradients after 8-bit encoding.
    let noise = (hash(position.xy) - 0.5) / 255.0;
    return vec4<f32>(color + vec3<f32>(noise), 1.0);
}
