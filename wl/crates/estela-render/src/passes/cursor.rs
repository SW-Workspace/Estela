/// Cursor outline in its design units, with the tip at the origin.
const OUTLINE: [(f32, f32); 7] = [
    (0.0, 0.0),
    (20.0, 16.0),
    (12.0, 17.0),
    (17.0, 26.0),
    (12.0, 29.0),
    (7.0, 20.0),
    (1.0, 26.0),
];
const FILL: [(f32, f32); 7] = [
    (2.0, 4.0),
    (15.0, 14.8),
    (9.0, 15.7),
    (14.5, 25.3),
    (12.8, 26.3),
    (7.4, 16.8),
    (2.8, 21.8),
];
pub const DESIGN_WIDTH: f32 = 20.0;
pub const DESIGN_HEIGHT: f32 = 29.0;
const RESOLUTION: f32 = 4.0;
const SUPERSAMPLES: u32 = 4;
const BORDER: [u8; 3] = [20, 20, 24];
const FILL_COLOR: u8 = 255;

/// Rasterizes the cursor once at a high resolution for sharp scaling.
pub fn rasterize() -> (Vec<u8>, (u32, u32)) {
    let width = (DESIGN_WIDTH * RESOLUTION).ceil() as u32;
    let height = (DESIGN_HEIGHT * RESOLUTION).ceil() as u32;
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            rgba.extend_from_slice(&pixel(x, y));
        }
    }
    (rgba, (width, height))
}

fn pixel(x: u32, y: u32) -> [u8; 4] {
    let mut outline = 0;
    let mut fill = 0;
    let total = SUPERSAMPLES * SUPERSAMPLES;
    for sample in 0..total {
        let offset_x = (sample % SUPERSAMPLES) as f32 + 0.5;
        let offset_y = (sample / SUPERSAMPLES) as f32 + 0.5;
        let point = (
            (x as f32 + offset_x / SUPERSAMPLES as f32) / RESOLUTION,
            (y as f32 + offset_y / SUPERSAMPLES as f32) / RESOLUTION,
        );
        if inside(point, &OUTLINE) {
            outline += 1;
            fill += u32::from(inside(point, &FILL));
        }
    }
    if outline == 0 {
        return [0; 4];
    }
    let blend = |border: u8| {
        ((u32::from(border) * (outline - fill) + u32::from(FILL_COLOR) * fill) / outline) as u8
    };
    [
        blend(BORDER[0]),
        blend(BORDER[1]),
        blend(BORDER[2]),
        (outline * 255 / total) as u8,
    ]
}

fn inside((x, y): (f32, f32), vertices: &[(f32, f32); 7]) -> bool {
    let mut inside = false;
    let mut previous = vertices[vertices.len() - 1];
    for &current in vertices {
        if (current.1 > y) != (previous.1 > y)
            && x < current.0 + (previous.0 - current.0) * (y - current.1) / (previous.1 - current.1)
        {
            inside = !inside;
        }
        previous = current;
    }
    inside
}
