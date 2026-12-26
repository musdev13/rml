//! The pixels of the player models of `rml gui`.
//!
//! A package of its own only because of `[profile.dev.package]`: these loops visit
//! every pixel of a picture, and are to be fast in a debug build of the program too.

/// A picture in RGBA.
#[derive(Clone, Copy)]
pub struct Texture<'a> {
    pub pixels: &'a [u8],
    pub width: usize,
}

/// A parallelogram on the canvas with a part of the texture on it.
pub struct Quad {
    /// Right, down, and toward who looks.
    pub origin: [f32; 3],
    pub across: [f32; 3],
    pub down: [f32; 3],
    /// Every colour is multiplied by it.
    pub light: f32,
    /// x, y, width and height in the texture.
    pub texture: [usize; 4],
    pub mirrored: bool,
    /// Pixels of the texture that are see-through are left out, not drawn as solid.
    pub see_through: bool,
}

pub struct Canvas {
    width: usize,
    height: usize,
    color: Vec<u8>,
    depth: Vec<f32>,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            color: vec![0; width * height * 4],
            depth: vec![f32::MIN; width * height],
        }
    }

    /// Draws `quad` where nothing nearer is. A part outside of the texture is not drawn.
    pub fn draw(&mut self, texture: Texture, quad: &Quad) {
        let Quad {
            origin,
            across,
            down,
            light,
            ..
        } = *quad;
        let [u, v, w, h] = quad.texture;
        let Texture {
            pixels,
            width: stride,
        } = texture;
        let area = across[0] * down[1] - across[1] * down[0];
        // Seen edge on
        if area.abs() < 1e-3 || w == 0 || h == 0 {
            return;
        }
        if u + w > stride || (v + h) * stride * 4 > pixels.len() {
            return;
        }
        let span = |i: usize, most: usize| {
            let (a, b) = (origin[i] + across[i], origin[i] + down[i]);
            let all = [origin[i], a, b, a + down[i]];
            let low = all.into_iter().fold(f32::MAX, f32::min);
            let high = all.into_iter().fold(f32::MIN, f32::max);
            (low.floor().max(0.0) as usize)..(high.ceil().max(0.0) as usize).min(most)
        };
        let (rows, columns) = (span(1, self.height), span(0, self.width));
        // Shades of each value, as every sample needs three of them
        let shades: [u8; 256] = std::array::from_fn(|c| (c as f32 * light) as u8);
        let step = [down[1] / area, -across[1] / area];
        for y in rows {
            let dy = y as f32 + 0.5 - origin[1];
            let start = [-dy * down[0] / area, dy * across[0] / area];
            // The samples of this row that are on the face, one more at each end
            let (mut from, mut to) = (columns.start as f32, columns.end as f32);
            for i in 0..2 {
                if step[i].abs() < 1e-9 {
                    continue;
                }
                let at = |edge: f32| origin[0] - 0.5 + (edge - start[i]) / step[i];
                let (a, b) = (at(0.0), at(1.0));
                (from, to) = (from.max(a.min(b) - 1.0), to.min(a.max(b) + 2.0));
            }
            let row = y * self.width;
            for x in from.max(0.0) as usize..to.max(0.0) as usize {
                let dx = x as f32 + 0.5 - origin[0];
                let (s, t) = (start[0] + dx * step[0], start[1] + dx * step[1]);
                if s < 0.0 || s >= 1.0 || t < 0.0 || t >= 1.0 {
                    continue;
                }
                let depth = origin[2] + s * across[2] + t * down[2];
                let index = row + x;
                if depth <= self.depth[index] {
                    continue;
                }
                let mut tx = ((s * w as f32) as usize).min(w - 1);
                if quad.mirrored {
                    tx = w - 1 - tx;
                }
                let ty = ((t * h as f32) as usize).min(h - 1);
                let texel = ((v + ty) * stride + u + tx) * 4;
                if quad.see_through && pixels[texel + 3] < 128 {
                    continue;
                }
                self.depth[index] = depth;
                let color = [
                    shades[pixels[texel] as usize],
                    shades[pixels[texel + 1] as usize],
                    shades[pixels[texel + 2] as usize],
                    255,
                ];
                self.color[index * 4..index * 4 + 4].copy_from_slice(&color);
            }
        }
    }

    /// The picture with `samples` by `samples` pixels averaged into one. The ground is
    /// see-through, so colours are weighed by it.
    pub fn finish(self, samples: usize) -> Vec<u8> {
        if samples <= 1 {
            return self.color;
        }
        let (across, down) = (self.width / samples, self.height / samples);
        let mut out = vec![0; across * down * 4];
        let (from, wide) = (&self.color, self.width);
        for (index, pixel) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (index % across * samples, index / across * samples);
            let (mut sum, mut there) = ([0u32; 3], 0);
            for row in y..y + samples {
                let start = (row * wide + x) * 4;
                for p in from[start..start + samples * 4].as_chunks::<4>().0 {
                    if p[3] > 0 {
                        there += 1;
                        sum[0] += u32::from(p[0]);
                        sum[1] += u32::from(p[1]);
                        sum[2] += u32::from(p[2]);
                    }
                }
            }
            if there > 0 {
                let alpha = there * 255 / (samples * samples) as u32;
                let [r, g, b] = sum;
                pixel[0] = (r / there) as u8;
                pixel[1] = (g / there) as u8;
                pixel[2] = (b / there) as u8;
                pixel[3] = alpha as u8;
            }
        }
        out
    }
}
