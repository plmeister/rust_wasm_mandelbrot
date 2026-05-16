use crate::fractal::Camera;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct PointerState {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug)]
pub enum InputEvent {
    PointerDown { id: i32, x: f64, y: f64 },
    PointerMove { id: i32, x: f64, y: f64 },
    PointerUp { id: i32 },
    Wheel { delta: f64, x: f64, y: f64 },
}

#[derive(Clone, Debug)]
pub struct Interaction {
    pub pointers: HashMap<i32, PointerState>,
    pub pinch_start_dist: Option<f64>,
    pub pinch_start_scale: f64,
    pub pinch_center: (f64, f64),
}

impl Default for Interaction {
    fn default() -> Self {
        Self {
            pointers: HashMap::new(),
            pinch_start_dist: None,
            pinch_start_scale: 1.0,
            pinch_center: (0.0, 0.0),
        }
    }
}
impl Interaction {
    fn zoom_at(cam: &mut Camera, x: f64, y: f64, zoom: f64, width: usize, height: usize) {
        let [before_x, before_y] = cam.screen_to_world(width, height, x as i32, y as i32);
        let mut temp = *cam;
        temp.scale = cam.scale * zoom;

        let [after_x, after_y] = temp.screen_to_world(width, height, x as i32, y as i32);
        cam.center_x += before_x - after_x;
        cam.center_y += before_y - after_y;
    }

    pub fn handle(
        &mut self,
        ev: InputEvent,
        cam: &mut Camera,
        screen_w: f64,
        screen_h: f64,
        schedule_render: &dyn Fn(),
    ) {
        match ev {
            InputEvent::PointerDown { id, x, y } => {
                self.pointers.insert(id, PointerState { x, y });
            }

            InputEvent::PointerMove { id, x, y } => {
                if let Some(p) = self.pointers.get_mut(&id) {
                    let dx = x - p.x;
                    let dy = y - p.y;

                    p.x = x;
                    p.y = y;

                    let [dxw, dyw] = cam.screen_delta_to_world(
                        screen_w as usize,
                        screen_h as usize,
                        dx as i32,
                        dy as i32,
                    );

                    cam.center_x -= dxw;
                    cam.center_y -= dyw;

                    if self.pointers.len() == 2 {
                        let mut iter = self.pointers.values();
                        let p1 = iter.next().unwrap();
                        let p2 = iter.next().unwrap();

                        let dx = p1.x - p2.x;
                        let dy = p1.y - p2.y;
                        let dist = (dx * dx + dy * dy).sqrt();
                        let cx = (p1.x + p2.x) * 0.5;
                        let cy = (p1.y + p2.y) * 0.5;
                        self.pinch_center = (cx, cy);
                        if self.pinch_start_dist.is_none() {
                            self.pinch_start_dist = Some(dist);
                            self.pinch_start_scale = cam.scale;
                        }
                        let start = self.pinch_start_dist.unwrap();
                        let scale_factor = dist / start;
                        cam.scale = self.pinch_start_scale * scale_factor;
                        let [before_x, before_y] = cam.screen_to_world(
                            screen_w as usize,
                            screen_h as usize,
                            cx as i32,
                            cy as i32,
                        );
                        let mut temp = *cam;
                        temp.scale = cam.scale;

                        let [after_x, after_y] = temp.screen_to_world(
                            screen_w as usize,
                            screen_h as usize,
                            cx as i32,
                            cy as i32,
                        );
                        cam.center_x += before_x - after_x;
                        cam.center_y += before_y - after_y;
                    }

                    schedule_render();
                }
            }

            InputEvent::PointerUp { id, .. } => {
                self.pointers.remove(&id);
                if self.pointers.len() < 2 {
                    self.pinch_start_dist = None;
                }
            }

            InputEvent::Wheel { delta, .. } => {
                let zoom = if delta > 0.0 { 1.1 } else { 0.9 };
                cam.scale *= zoom;

                schedule_render();
            }

            _ => {}
        }
    }
}
