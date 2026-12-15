use estela_model::{Backdrop, CameraOverlay, Gradient, Point, Style};
use estela_motion::camera::Camera;
use estela_render::{CameraLayer, Image, Renderer, Scene};

fn pixel(rgba: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let offset = ((y * width + x) * 4) as usize;
    rgba[offset..offset + 4].try_into().unwrap()
}

fn close(left: [u8; 4], right: [u8; 4]) -> bool {
    left.iter().zip(right).all(|(a, b)| a.abs_diff(b) <= 3)
}

#[test]
#[ignore = "Requires a GPU or a software graphics adapter."]
fn composes_background_zoomed_screen_and_camera() {
    let mut renderer = Renderer::new().unwrap();
    let mut screen = [255, 0, 0, 255].repeat(32 * 18);
    // The right half is blue so zooming into it removes every red pixel.
    for row in screen.as_chunks_mut::<{ 32 * 4 }>().0 {
        for pixel in row[64..].as_chunks_mut::<4>().0 {
            *pixel = [0, 0, 255, 255];
        }
    }
    let camera = [0, 255, 0, 255].repeat(16 * 9);
    let original = Style {
        backdrop: Backdrop::Original,
        padding: 0.0,
    };
    let scene = Scene {
        canvas: (64, 36),
        screen: Image {
            rgba: &screen,
            size: (32, 18),
        },
        view: Camera {
            x: 16.0,
            y: 9.0,
            scale: 1.0,
        },
        cursor: None,
        style: original,
        camera: None,
    };
    let frame = renderer.render(&scene).unwrap();
    assert!(close(pixel(&frame, 64, 4, 18), [255, 0, 0, 255]));
    assert!(close(pixel(&frame, 64, 60, 18), [0, 0, 255, 255]));
    let zoomed = renderer
        .render(&Scene {
            view: Camera {
                x: 24.0,
                y: 9.0,
                scale: 2.0,
            },
            ..scene
        })
        .unwrap();
    assert!(close(pixel(&zoomed, 64, 4, 18), [0, 0, 255, 255]));
    let styled = renderer
        .render(&Scene {
            style: Style {
                backdrop: Backdrop::Gradient(Gradient::Lime),
                padding: 0.2,
            },
            camera: Some(CameraLayer {
                image: Image {
                    rgba: &camera,
                    size: (16, 9),
                },
                overlay: CameraOverlay {
                    center: Point { x: 0.5, y: 0.5 },
                    size: 0.5,
                    ..CameraOverlay::default()
                },
            }),
            ..scene
        })
        .unwrap();
    let corner = pixel(&styled, 64, 0, 35);
    assert!(corner[1] > corner[0] && corner[1] > corner[2]);
    assert!(close(pixel(&styled, 64, 32, 18), [0, 255, 0, 255]));
}
