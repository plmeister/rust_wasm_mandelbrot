mod fractal;

use fractal::Palette;
use fractal::render;

use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::Clamped;
use wasm_bindgen::JsCast;
use web_sys::console;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

use crate::fractal::Camera;
use crate::fractal::RenderConfig;
use crate::fractal::RenderQuality;

use wasm_bindgen_futures::spawn_local;

fn main() {
    console_error_panic_hook::set_once();

    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let canvas_ref = NodeRef::<html::Canvas>::new();

    let offscreen = web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .create_element("canvas")
        .unwrap()
        .dyn_into::<HtmlCanvasElement>()
        .unwrap();

    let (camera, set_camera) = signal(Camera {
        center_x: -0.55f64,
        center_y: 0.5f64,
        scale: 10.0,
    });
    let (render_req, set_render_req) = signal(0u32);
    let (dragging, set_dragging) = signal(false);
    let (last_pos, set_last_pos) = signal((0, 0));

    let (render_quality, set_render_quality) = signal(RenderQuality::Full);
    let (debounce_token, set_debounce_token) = signal(0u32);

    let schedule_render = move || {
        // 1. immediate preview render

        set_render_quality.set(RenderQuality::Preview);
        set_render_req.update(|v| *v += 1);

        // 2. debounced full quality render
        set_debounce_token.update(|v| *v += 1);
        let token = debounce_token.get_untracked();

        spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(200).await;

            if token == debounce_token.get_untracked() {
                set_render_quality.set(RenderQuality::Full);
                set_render_req.update(|v| *v += 1);
            }
        });
    };

    let onwheel = move |ev: web_sys::WheelEvent| {
        ev.prevent_default();

        let Some(canvas) = canvas_ref.get() else {
            return;
        };

        let canvas: HtmlCanvasElement = canvas.unchecked_into();

        let mouse_x = ev.client_x();
        let mouse_y = ev.client_y();
        let width = canvas.width() as usize;
        let height = canvas.height() as usize;

        let cam = camera.get_untracked();
        let [before_x, before_y] = cam.screen_to_world(width, height, mouse_x, mouse_y);

        let delta = -ev.delta_y();

        let zoom_factor = if delta > 0.0 { 1.1 } else { 0.9 };
        let mut zoomed_cam = cam;
        zoomed_cam.scale *= zoom_factor;
        let [after_x, after_y] = zoomed_cam.screen_to_world(width, height, mouse_x, mouse_y);

        set_camera.update(|cam| {
            cam.scale *= zoom_factor;
            cam.center_x += before_x - after_x;
            cam.center_y += before_y - after_y;
        });

        schedule_render();
    };
    let onmousedown = move |ev: web_sys::MouseEvent| {
        set_dragging.set(true);
        set_last_pos.set((ev.client_x(), ev.client_y()));
    };
    let onmousemove = move |ev: web_sys::MouseEvent| {
        if !dragging.get() {
            return;
        }

        let (lx, ly) = last_pos.get();
        let x = ev.client_x();
        let y = ev.client_y();

        let dx = x - lx;
        let dy = y - ly;

        set_last_pos.set((x, y));

        let cam = camera.get_untracked();

        let [dx_world, dy_world] = cam.screen_delta_to_world(800, 600, dx, dy);

        console::log_1(&format!("dx={dx},dy={dy}, dxw={dx_world},dyw={dy_world}").into());

        set_camera.update(|c| {
            c.center_x -= dx_world;
            c.center_y -= dy_world;
        });

        schedule_render();
    };
    let onmouseup = move |_| {
        set_dragging.set(false);
    };

    Effect::new(move |_| {
        render_req.get(); // dependency
        let Some(canvas) = canvas_ref.get() else {
            return;
        };

        let canvas: HtmlCanvasElement = canvas.unchecked_into();

        let context = canvas
            .get_context("2d")
            .unwrap()
            .unwrap()
            .dyn_into::<CanvasRenderingContext2d>()
            .unwrap();

        let quality = render_quality.get_untracked();
        let (width, height, max_iter) = match quality {
            RenderQuality::Preview => (
                canvas.width() as usize / 4,
                canvas.height() as usize / 4,
                80,
            ),
            RenderQuality::Full => (canvas.width() as usize, canvas.height() as usize, 500),
        };

        let config = RenderConfig {
            width,
            height,
            max_iter: 300,
            quality,
            palette: Palette {
                colors: vec![
                    [0, 7, 100],
                    [32, 107, 203],
                    [237, 255, 255],
                    [255, 170, 0],
                    [0, 2, 0],
                ],
            },
        };

        let cam = camera.get_untracked();
        let pixels = render(&cam, &config);

        let cx = cam.center_x;
        let cy = cam.center_y;

        let image_data = ImageData::new_with_u8_clamped_array_and_sh(
            Clamped(&pixels),
            width as u32,
            height as u32,
        )
        .unwrap();

        match config.quality {
            RenderQuality::Preview => {
                offscreen.set_width(width as u32);
                offscreen.set_height(height as u32);

                let off_ctx = offscreen
                    .get_context("2d")
                    .unwrap()
                    .unwrap()
                    .dyn_into::<CanvasRenderingContext2d>()
                    .unwrap();

                off_ctx.put_image_data(&image_data, 0.0, 0.0).unwrap();

                context.clear_rect(0.0, 0.0, canvas.width() as f64, canvas.height() as f64);
                context.set_image_smoothing_enabled(true);
                context
                    .draw_image_with_html_canvas_element_and_dw_and_dh(
                        &offscreen,
                        0.0,
                        0.0,
                        canvas.width() as f64,
                        canvas.height() as f64,
                    )
                    .unwrap();
            }
            RenderQuality::Full => {
                context.put_image_data(&image_data, 0.0, 0.0).unwrap();
            }
        };
    });

    view! {
        <main style="padding: 1rem;">
            <h1>"Mandelbrot"</h1>

            <canvas
                node_ref=canvas_ref
                width="800"
                height="600"
                on:wheel=onwheel
                on:mousedown=onmousedown
                on:mousemove=onmousemove
                on:mouseup=onmouseup
            />
        </main>
    }
}
