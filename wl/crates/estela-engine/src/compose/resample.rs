const CHANNELS: usize = 4;

pub(super) fn crop_and_resize(
    source: &[u8],
    source_size: (u32, u32),
    output_size: (u32, u32),
    center_fraction: (f64, f64),
    zoom: f64,
) -> Vec<u8> {
    let source_stride = source_size.0 as usize * CHANNELS;
    let output_stride = output_size.0 as usize * CHANNELS;
    let columns = samples(source_size.0, output_size.0, center_fraction.0, zoom);
    let rows = samples(source_size.1, output_size.1, center_fraction.1, zoom);
    let mut output = vec![0; output_stride * output_size.1 as usize];

    for (row, output_row) in rows.into_iter().zip(output.chunks_exact_mut(output_stride)) {
        let top = &source[row.first * source_stride..][..source_stride];
        let bottom = &source[row.second * source_stride..][..source_stride];
        let (pixels, _) = output_row.as_chunks_mut::<CHANNELS>();
        for (column, pixel) in columns.iter().zip(pixels) {
            let left = column.first * CHANNELS;
            let right = column.second * CHANNELS;
            for (channel, value) in pixel.iter_mut().enumerate() {
                let upper = blend(top[left + channel], top[right + channel], column.weight);
                let lower = blend(
                    bottom[left + channel],
                    bottom[right + channel],
                    column.weight,
                );
                *value = (upper + (lower - upper) * row.weight).round() as u8;
            }
        }
    }
    output
}

struct Sample {
    first: usize,
    second: usize,
    weight: f32,
}

fn samples(source: u32, output: u32, center: f64, zoom: f64) -> Vec<Sample> {
    let step = f64::from(source) / f64::from(output) / zoom;
    let edge = f64::from(source) * center - f64::from(output) * step / 2.0;
    let last = (source - 1) as usize;
    (0..output)
        .map(|index| {
            let position = (edge + (f64::from(index) + 0.5) * step - 0.5).clamp(0.0, last as f64);
            let first = position as usize;
            Sample {
                first,
                second: (first + 1).min(last),
                weight: (position - first as f64) as f32,
            }
        })
        .collect()
}

fn blend(first: u8, second: u8, weight: f32) -> f32 {
    let first = f32::from(first);
    first + (f32::from(second) - first) * weight
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_preserves_detail_that_a_full_frame_resize_discards() {
        let source = [
            0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255,
        ];
        let output = crop_and_resize(&source, (4, 1), (2, 1), (0.5, 0.5), 2.0);
        assert_eq!(output, [0, 0, 0, 255, 255, 255, 255, 255]);
    }

    #[test]
    fn enlargement_interpolates_between_source_pixels() {
        let source = [0, 0, 0, 255, 200, 200, 200, 255];
        let output = crop_and_resize(&source, (2, 1), (3, 1), (0.5, 0.5), 1.0);
        assert_eq!(
            output,
            [0, 0, 0, 255, 100, 100, 100, 255, 200, 200, 200, 255]
        );
    }
}
