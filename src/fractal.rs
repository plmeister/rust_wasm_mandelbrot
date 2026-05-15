pub struct RenderConfig {
    pub width: usize,
    pub height: usize,
    pub max_iter: u32,
    pub palette: Palette,
    pub quality: RenderQuality,
}

#[derive(Clone)]
pub enum RenderQuality {
    Preview,
    Full,
}

#[derive(Clone, Copy)]
pub struct Camera {
    pub center_x: f64,
    pub center_y: f64,
    pub scale: f64,
}

impl Camera {
    pub fn screen_to_world(&self, width: usize, height: usize, x: i32, y: i32) -> [f64; 2] {
        let aspect = width as f64 / height as f64;
        [
            (x as f64 / width as f64 - 0.5) / self.scale * aspect + self.center_x,
            (y as f64 / height as f64 - 0.5) / self.scale + self.center_y,
        ]
    }
    pub fn screen_delta_to_world(&self, width: usize, height: usize, dx: i32, dy: i32) -> [f64; 2] {
        let aspect = width as f64 / height as f64;

        [
            (dx as f64 / width as f64) / self.scale * aspect,
            (dy as f64 / height as f64) / self.scale,
        ]
    }
}

pub fn render(camera: &Camera, config: &RenderConfig) -> Vec<u8> {
    let mut pixels = vec![0; config.width * config.height * 4];

    let max_iter = match config.quality {
        RenderQuality::Preview => config.max_iter,
        RenderQuality::Full => config.max_iter,
    };

    for y in 0..config.height {
        for x in 0..config.width {
            let [cx, cy] = camera.screen_to_world(config.width, config.height, x as i32, y as i32);

            let mut zx = 0.0;
            let mut zy = 0.0;

            let mut iter = 0;

            while zx * zx + zy * zy <= 4.0 && iter < max_iter {
                let xtemp = zx * zx - zy * zy + cx;

                zy = 2.0 * zx * zy + cy;
                zx = xtemp;

                iter += 1;
            }

            let idx = (y * config.width + x) * 4;

            let shade = if iter == config.max_iter {
                0
            } else {
                ((iter as f32 / config.max_iter as f32) * 255.0) as u8
            };

            let color = config.palette.sample(iter as f32 / max_iter as f32);
            pixels[idx] = color[0];
            pixels[idx + 1] = color[1];
            pixels[idx + 2] = color[2];
            pixels[idx + 3] = 255;
        }
    }

    pixels
}

pub struct Palette {
    pub colors: Vec<[u8; 3]>,
}

impl Palette {
    fn sample(&self, t: f32) -> [u8; 3] {
        let scaled = t * (self.colors.len() - 1) as f32;
        let i = scaled.floor() as usize;
        let f = scaled - i as f32;

        let a = self.colors[i];
        let b = self.colors[(i + 1).min(self.colors.len() - 1)];

        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * f) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * f) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * f) as u8,
        ]
    }
}
