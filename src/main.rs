mod fractal;
mod interaction;

use fractal::Palette;
use fractal::render;

use leptos::ev::resize;
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::Clamped;
use wasm_bindgen::JsCast;
use web_sys::console;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

use crate::fractal::Camera;
use crate::fractal::RenderConfig;
use crate::fractal::RenderQuality;
use crate::interaction::Interaction;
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

    let (interaction, set_interaction) = signal(Interaction::default());
    let (render_req, set_render_req) = signal(0u32);
    let (dragging, set_dragging) = signal(false);
    let (last_pos, set_last_pos) = signal((0, 0));

    let (render_quality, set_render_quality) = signal(RenderQuality::Full);
    let (debounce_token, set_debounce_token) = signal(0u32);
    let (canvas_size, set_canvas_size) = signal((800usize, 600usize));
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
    let update_size = move || {
        let window = web_sys::window().unwrap();

        let width = window.inner_width().unwrap().as_f64().unwrap() as usize;
        let height = window.inner_height().unwrap().as_f64().unwrap() as usize;

        set_canvas_size.set((width, height));

        set_render_req.update(|v| *v += 1);
    };
    update_size();
    window_event_listener(resize, move |_| {
        update_size();
    });
    let handle_input = move |ev: interaction::InputEvent| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };

        let canvas: HtmlCanvasElement = canvas.unchecked_into();

        set_interaction.update(|interaction| {
            set_camera.update(|cam| {
                interaction.handle(
                    ev,
                    cam,
                    canvas.width() as f64,
                    canvas.height() as f64,
                    &schedule_render,
                );
            });
        });
    };

    let onwheel = move |ev: web_sys::WheelEvent| {
        ev.prevent_default();
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let rect = canvas.get_bounding_client_rect();
        let dpr = web_sys::window().unwrap().device_pixel_ratio();

        let x = (ev.client_x() as f64 - rect.left()) * dpr;
        let y = (ev.client_y() as f64 - rect.top()) * dpr;

        let delta = -ev.delta_y();

        //console::log_1(&format!("wheel delta={}", delta).into());
        handle_input(interaction::InputEvent::Wheel {
            delta,
            x: x as f64,
            y: y as f64,
        });

        // let [before_x, before_y] = cam.screen_to_world(width, height, mouse_x, mouse_y);

        // let zoom_factor = if delta > 0.0 { 1.1 } else { 0.9 };
        // let mut zoomed_cam = cam;
        // zoomed_cam.scale *= zoom_factor;
        // let [after_x, after_y] = zoomed_cam.screen_to_world(width, height, mouse_x, mouse_y);

        // set_camera.update(|cam| {
        //     cam.scale *= zoom_factor;
        //     cam.center_x += before_x - after_x;
        //     cam.center_y += before_y - after_y;
        // });

        // schedule_render();
    };
    let onpointerdown = move |ev: web_sys::PointerEvent| {
        let mouse_x = ev.client_x();
        let mouse_y = ev.client_y();

        //console::log_1(&format!("down x={},y={}", mouse_x, mouse_y).into());
        handle_input(interaction::InputEvent::PointerDown {
            id: ev.pointer_id(),
            x: mouse_x as f64,
            y: mouse_y as f64,
        });

        // set_dragging.set(true);
        // set_last_pos.set((ev.client_x(), ev.client_y()));
    };

    let onpointermove = move |ev: web_sys::PointerEvent| {
        let x = ev.client_x();
        let y = ev.client_y();

        //console::log_1(&format!("move x={},y={}", x, y).into());

        handle_input(interaction::InputEvent::PointerMove {
            id: ev.pointer_id(),
            x: x as f64,
            y: y as f64,
        });
        //let [dx_world, dy_world] = cam.screen_delta_to_world(800, 600, dx, dy);

        //set_camera.update(|c| {
        //    c.center_x -= dx_world;
        //    c.center_y -= dy_world;
        //});

        //schedule_render();
    };
    let onpointerup = move |ev: web_sys::PointerEvent| {
        //console::log_1(&format!("up x={},y={}", mouse_x, mouse_y).into());
        handle_input(interaction::InputEvent::PointerUp {
            id: ev.pointer_id(),
        });
    };
    let onpointercancel = move |ev: web_sys::PointerEvent| {
        ev.prevent_default();

        handle_input(interaction::InputEvent::PointerUp {
            id: ev.pointer_id(),
        });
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
        let (width, height) = match quality {
            RenderQuality::Preview => (canvas.width() as usize / 4, canvas.height() as usize / 4),
            RenderQuality::Full => (canvas.width() as usize, canvas.height() as usize),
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
            <canvas
                node_ref=canvas_ref
                width=move || canvas_size.get().0.to_string()
                height=move || canvas_size.get().1.to_string()
                on:wheel=onwheel
                on:pointerdown=onpointerdown
                on:pointermove=onpointermove
                on:pointerup=onpointerup
                on:pointercancel=onpointercancel
            />
        </main>
    }
}
