//! The player of a skin in three dimensions, drawn by the program itself.
//!
//! Boxes with parts of the texture on their faces, seen without perspective, so every
//! face is a parallelogram on the screen. The result is an ordinary picture, which every
//! renderer of the window can show.

use image::RgbaImage;
use rml_raster::{Canvas, Quad, Texture};

use crate::shared::images::{blank, texels};

/// How far up and down the player can be tilted, in radians.
pub const MAX_PITCH: f32 = 0.6;
pub const MIN_ZOOM: f32 = 0.6;
pub const MAX_ZOOM: f32 = 2.5;

/// How much work a picture is worth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    /// One sample for a pixel: while the player is turned.
    Quick,
    /// Four, for smooth edges.
    Smooth,
}

impl Quality {
    /// Samples per pixel of the result, in each direction.
    fn samples(self) -> u32 {
        match self {
            Self::Quick => 1,
            Self::Smooth => 2,
        }
    }
}

/// Where the player is looked at from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Turn of the player in radians; a positive one shows their left side.
    pub yaw: f32,
    /// Positive: seen from above.
    pub pitch: f32,
    pub zoom: f32,
}

impl View {
    #[cfg(test)]
    pub const FRONT: Self = Self {
        yaw: 0.0,
        pitch: 0.0,
        zoom: 1.0,
    };
    /// The fixed view of the cards, and the first of the large model.
    pub const THREE_QUARTER: Self = Self {
        yaw: 0.5,
        pitch: 0.15,
        zoom: 1.0,
    };

    /// Turned by a drag of this many pixels.
    pub fn dragged(self, dx: f32, dy: f32) -> Self {
        Self {
            yaw: (self.yaw + dx * 0.012).rem_euclid(std::f32::consts::TAU),
            pitch: (self.pitch + dy * 0.008).clamp(-MAX_PITCH, MAX_PITCH),
            ..self
        }
    }

    /// Zoomed by this many steps of the wheel.
    pub fn zoomed(self, steps: f32) -> Self {
        Self {
            zoom: (self.zoom * 1.1f32.powf(steps)).clamp(MIN_ZOOM, MAX_ZOOM),
            ..self
        }
    }

    fn turn(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        let (sin, cos) = self.yaw.sin_cos();
        let (x, z) = (x * cos + z * sin, z * cos - x * sin);
        let (sin, cos) = self.pitch.sin_cos();
        [x, y * cos - z * sin, y * sin + z * cos]
    }
}

/// A box of the player. Sizes are in texels, the feet stand at y 0, the face looks to +z.
struct Part {
    at: [f32; 3],
    size: [u32; 3],
    /// Where its faces are in the texture.
    uv: (u32, u32),
    /// The texture of the other side of the body, seen in a mirror.
    mirrored: bool,
    /// Of the outer layer: a little larger, and it may be see-through.
    grow: Option<f32>,
}

fn parts(slim: bool, old: bool, outer: bool, hat: bool) -> Vec<Part> {
    let arm = if slim { 3 } else { 4 };
    let left_arm = -4.0 - arm as f32;
    let part = |at, size, uv| Part {
        at,
        size,
        uv,
        mirrored: false,
        grow: None,
    };
    let limb = |at, size, uv, mirrored| Part {
        mirrored,
        ..part(at, size, uv)
    };
    let (left_uv, left_leg) = if old {
        ((40, 16), (0, 16))
    } else {
        ((32, 48), (16, 48))
    };
    // The right side of the player is at the left of who looks at them
    let mut all = vec![
        part([-4.0, 24.0, -4.0], [8, 8, 8], (0, 0)),
        part([-4.0, 12.0, -2.0], [8, 12, 4], (16, 16)),
        part([left_arm, 12.0, -2.0], [arm, 12, 4], (40, 16)),
        limb([4.0, 12.0, -2.0], [arm, 12, 4], left_uv, old),
        part([-4.0, 0.0, -2.0], [4, 12, 4], (0, 16)),
        limb([0.0, 0.0, -2.0], [4, 12, 4], left_leg, old),
    ];
    if !outer {
        return all;
    }
    let over = |at, size, uv, grow| Part {
        grow: Some(grow),
        ..part(at, size, uv)
    };
    if hat {
        all.push(over([-4.0, 24.0, -4.0], [8, 8, 8], (32, 0), 0.5));
    }
    if !old {
        all.extend([
            over([-4.0, 12.0, -2.0], [8, 12, 4], (16, 32), 0.25),
            over([left_arm, 12.0, -2.0], [arm, 12, 4], (40, 32), 0.25),
            over([4.0, 12.0, -2.0], [arm, 12, 4], (48, 48), 0.25),
            over([-4.0, 0.0, -2.0], [4, 12, 4], (0, 32), 0.25),
            over([0.0, 0.0, -2.0], [4, 12, 4], (0, 48), 0.25),
        ]);
    }
    all
}

/// One side of a box: the corner of its texture and the edges from there.
struct Face {
    corner: [f32; 3],
    across: [f32; 3],
    down: [f32; 3],
    normal: [f32; 3],
    /// x, y, width and height in the texture of 64 wide.
    texture: [u32; 4],
}

fn faces(part: &Part) -> [Face; 6] {
    let [w, h, d] = part.size;
    let (u, v) = part.uv;
    let grow = part.grow.unwrap_or(0.0);
    let [x0, y0, z0] = part.at.map(|c| c - grow);
    let [wide, high, deep] = [w, h, d].map(|s| s as f32 + 2.0 * grow);
    let (x1, y1, z1) = (x0 + wide, y0 + high, z0 + deep);
    let face = |corner, across, down, normal, texture| Face {
        corner,
        across,
        down,
        normal,
        texture,
    };
    // The sides change places in a mirror
    let (mut right, mut left) = ([u, v + d, d, h], [u + d + w, v + d, d, h]);
    if part.mirrored {
        std::mem::swap(&mut right, &mut left);
    }
    [
        face(
            [x0, y1, z1],
            [wide, 0.0, 0.0],
            [0.0, -high, 0.0],
            [0.0, 0.0, 1.0],
            [u + d, v + d, w, h],
        ),
        face(
            [x1, y1, z0],
            [-wide, 0.0, 0.0],
            [0.0, -high, 0.0],
            [0.0, 0.0, -1.0],
            [u + 2 * d + w, v + d, w, h],
        ),
        face(
            [x0, y1, z0],
            [0.0, 0.0, deep],
            [0.0, -high, 0.0],
            [-1.0, 0.0, 0.0],
            right,
        ),
        face(
            [x1, y1, z1],
            [0.0, 0.0, -deep],
            [0.0, -high, 0.0],
            [1.0, 0.0, 0.0],
            left,
        ),
        face(
            [x0, y1, z0],
            [wide, 0.0, 0.0],
            [0.0, 0.0, deep],
            [0.0, 1.0, 0.0],
            [u + d, v, w, d],
        ),
        face(
            [x0, y0, z1],
            [wide, 0.0, 0.0],
            [0.0, 0.0, -deep],
            [0.0, -1.0, 0.0],
            [u + d + w, v, w, d],
        ),
    ]
}

/// Draws one face; `scale` is how many pixels of the texture a texel has.
fn draw(canvas: &mut Canvas, skin: &RgbaImage, scale: u32, face: &Face, at: &Placed, part: &Part) {
    let origin = at.point(face.corner);
    let step = |edge: [f32; 3]| {
        let end = std::array::from_fn(|i| face.corner[i] + edge[i]);
        let end = at.point(end);
        std::array::from_fn::<f32, 3, _>(|i| end[i] - origin[i])
    };
    let (across, down) = (step(face.across), step(face.down));
    let normal = at.view.turn(face.normal);
    // The far sides of the body are behind its near ones
    if normal[2] < 0.0 && part.grow.is_none() {
        return;
    }
    // The inside of a box is seen through the outer layer
    let toward = if normal[2] < 0.0 { -1.0 } else { 1.0 };
    let light = [-0.35, 0.55, 0.76];
    let lit: f32 = (0..3).map(|i| toward * normal[i] * light[i]).sum();
    let light = (0.62 + 0.45 * lit.max(0.0)).min(1.0);

    let texture = Texture {
        pixels: skin,
        width: skin.width() as usize,
    };
    let quad = Quad {
        origin,
        across,
        down,
        light,
        texture: face.texture.map(|t| (t * scale) as usize),
        mirrored: part.mirrored,
        // The game ignores see-through pixels of the body itself
        see_through: part.grow.is_some(),
    };
    canvas.draw(texture, &quad);
}

/// From the player to the canvas.
struct Placed {
    view: View,
    scale: f32,
    middle: [f32; 2],
}

impl Placed {
    /// Right, down, and toward who looks.
    fn point(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        // Turned about the middle of the player
        let [x, y, z] = self.view.turn([x, y - 16.0, z]);
        [
            self.middle[0] + x * self.scale,
            self.middle[1] - y * self.scale,
            z,
        ]
    }
}

/// The player wearing `skin`, on a see-through ground. `None` if it is no skin.
pub fn render(
    skin: &RgbaImage,
    slim: bool,
    outer: bool,
    view: View,
    width: u32,
    height: u32,
    quality: Quality,
) -> Option<RgbaImage> {
    let samples = quality.samples();
    let skin = image::DynamicImage::ImageRgba8(skin.clone());
    let scale = texels(&skin)?;
    let old = skin.height() < skin.width();
    let hat = !blank(&skin, scale, [40, 8, 8, 8]);
    let skin = skin.into_rgba8();
    let (w, h) = (width * samples, height * samples);
    let mut canvas = Canvas::new(w as usize, h as usize);
    // Room for the player at any turn
    let fit = (w as f32 / 20.0).min(h as f32 / 36.0);
    let placed = Placed {
        view,
        scale: fit * view.zoom,
        middle: [w as f32 / 2.0, h as f32 / 2.0],
    };
    for part in parts(slim, old, outer, hat) {
        for face in faces(&part) {
            draw(&mut canvas, &skin, scale, &face, &placed, &part);
        }
    }
    RgbaImage::from_raw(width, height, canvas.finish(samples as usize))
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use super::*;

    const RED: Rgba<u8> = Rgba([200, 0, 0, 255]);
    const GREEN: Rgba<u8> = Rgba([0, 200, 0, 255]);
    const BLUE: Rgba<u8> = Rgba([0, 0, 200, 255]);
    const GREY: Rgba<u8> = Rgba([90, 90, 90, 255]);

    fn fill(skin: &mut RgbaImage, [x, y, w, h]: [u32; 4], color: Rgba<u8>) {
        for px in x..x + w {
            for py in y..y + h {
                skin.put_pixel(px, py, color);
            }
        }
    }

    /// Grey, with a red face and a green back of the head.
    fn skin(height: u32) -> RgbaImage {
        let mut skin = RgbaImage::new(64, height);
        fill(&mut skin, [0, 0, 32, 32.min(height)], GREY);
        fill(&mut skin, [40, 16, 24, 16], GREY);
        if height == 64 {
            fill(&mut skin, [16, 48, 32, 16], GREY);
        }
        fill(&mut skin, [8, 8, 8, 8], RED);
        fill(&mut skin, [24, 8, 8, 8], GREEN);
        skin
    }

    fn draw(skin: &RgbaImage, slim: bool, outer: bool, view: View) -> RgbaImage {
        render(skin, slim, outer, view, 200, 360, Quality::Smooth).unwrap()
    }

    /// The middle of the head: 12 texels above the middle of the player, 10 pixels each.
    fn head(picture: &RgbaImage) -> Rgba<u8> {
        *picture.get_pixel(100, 180 - 120)
    }

    fn mostly(Rgba([r, g, b, a]): Rgba<u8>, channel: usize) -> bool {
        let all = [r, g, b];
        a == 255 && (0..3).all(|i| i == channel || all[channel] > all[i].saturating_add(60))
    }

    fn widest(picture: &RgbaImage, y: u32) -> usize {
        (0..picture.width())
            .filter(|x| picture.get_pixel(*x, y)[3] > 0)
            .count()
    }

    #[test]
    fn front_shows_the_face_and_back_the_back_of_the_head() {
        let skin = skin(64);
        assert!(mostly(head(&draw(&skin, false, true, View::FRONT)), 0));
        let back = View {
            yaw: std::f32::consts::PI,
            ..View::FRONT
        };
        assert!(mostly(head(&draw(&skin, false, true, back)), 1));
    }

    #[test]
    fn slim_arms_are_narrower() {
        let skin = skin(64);
        let arms = |slim| widest(&draw(&skin, slim, true, View::FRONT), 180);
        assert_eq!((arms(false), arms(true)), (160, 140));
    }

    #[test]
    fn old_skins_have_both_sides() {
        let old = skin(32);
        let picture = draw(&old, false, true, View::FRONT);
        assert!(mostly(head(&picture), 0));
        assert_eq!(widest(&picture, 180), 160);
        // Both legs
        assert_eq!(widest(&picture, 180 + 100), 80);
    }

    #[test]
    fn the_outer_layer_can_be_hidden() {
        let mut skin = skin(64);
        // One pixel less, or the hat of one colour counts as none
        fill(&mut skin, [40, 8, 8, 8], BLUE);
        skin.put_pixel(40, 8, Rgba([0, 0, 0, 0]));
        assert!(mostly(head(&draw(&skin, false, true, View::FRONT)), 2));
        assert!(mostly(head(&draw(&skin, false, false, View::FRONT)), 0));
    }

    #[test]
    fn other_pictures_are_no_skins() {
        let picture = RgbaImage::new(10, 10);
        assert!(render(&picture, false, true, View::FRONT, 10, 10, Quality::Smooth).is_none());
    }
}
