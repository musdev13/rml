//! The effects of the terminal interface behind the window. Every particle is a
//! function of the time and its number: nothing is kept, and only quads are drawn.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{Tree, Widget};
use iced::mouse::Cursor;
use iced::{Color, Length, Rectangle, Size};

use super::Element;
use crate::gui::prefs::Backdrop;

struct Particles {
    effect: Backdrop,
    time: f32,
    color: Color,
}

/// `effect` as it looks `time` seconds after it began.
pub fn particles<'a, M: 'a>(effect: Backdrop, time: f32, color: Color) -> Element<'a, M> {
    Element::new(Particles {
        effect,
        time,
        color,
    })
}

/// A number from 0 to 1 that is always the same for `n`.
fn random(n: usize) -> f32 {
    let x = (n as f64 * 127.1 + 311.7).sin() * 43758.5453;
    (x - x.floor()) as f32
}

/// The squares of an effect in an area: place, size and how solid.
fn squares(effect: Backdrop, size: Size, t: f32, mut put: impl FnMut(f32, f32, f32, f32, f32)) {
    let (w, h) = (size.width.max(1.0), size.height.max(1.0));
    match effect {
        Backdrop::Off => {}
        Backdrop::Stars => {
            for i in 0..(w * h / 9000.0) as usize + 14 {
                let x = (random(i) * w + t * (2 + i % 5) as f32) % w;
                let y = random(i + 500) * h;
                let wave = 0.5 + 0.5 * (t * (0.4 + random(i + 9)) + i as f32).sin();
                let alpha = 0.25 + 0.6 * wave * wave;
                if i % 9 == 0 {
                    put(x - 4.0, y, 10.0, 2.0, alpha);
                    put(x, y - 4.0, 2.0, 10.0, alpha);
                } else {
                    put(x, y, 2.0, 2.0, alpha);
                }
            }
        }
        Backdrop::EnderRain => {
            for i in 0..(w / 26.0) as usize + 6 {
                let length = 5 + i % 4;
                let speed = 60.0 + 90.0 * random(i);
                let y = (random(i + 70) * h + t * speed) % (h + 90.0);
                let x = random(i + 31) * (w + h * 0.3) - h * 0.3;
                for j in 0..length {
                    let y = y - j as f32 * 7.0;
                    let alpha = 0.75 * (1.0 - j as f32 / length as f32);
                    put(x + y * 0.3, y, 2.0, 6.0, alpha);
                }
            }
        }
        Backdrop::Fireflies => {
            for i in 0..(w * h / 26000.0) as usize + 8 {
                let glow = (t * (0.5 + random(i) * 0.8) + i as f32 * 1.7).sin() + 0.3;
                if glow <= 0.0 {
                    continue;
                }
                let x = random(i + 3) * w + (t * 0.25 + i as f32 * 2.4).sin() * 40.0;
                let y = random(i + 90) * h + (t * 0.3 + i as f32).cos() * 26.0;
                put(x - 4.0, y - 4.0, 12.0, 12.0, 0.13 * glow);
                put(x, y, 4.0, 4.0, 0.7 * glow);
            }
        }
        Backdrop::Snow => {
            for i in 0..(w * h / 11000.0) as usize + 14 {
                let side = if i % 5 == 0 {
                    5.0
                } else if i % 2 == 1 {
                    3.0
                } else {
                    2.0
                };
                let y = (random(i + 11) * h + t * (12.0 + side * 7.0)) % (h + 10.0);
                let x = (random(i) * w + (t * 0.6 + i as f32).sin() * 18.0 + w) % w;
                put(x, y, side, side, if side > 3.0 { 0.75 } else { 0.45 });
            }
        }
    }
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Particles {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        _: &mut Tree,
        _: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn draw(
        &self,
        _: &Tree,
        renderer: &mut iced::Renderer,
        _: &iced::Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: Cursor,
        _: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        let area = layout.bounds();
        squares(self.effect, area.size(), self.time, |x, y, w, h, alpha| {
            let square = Rectangle {
                x: area.x + x.round(),
                y: area.y + y.round(),
                width: w,
                height: h,
            };
            if let Some(bounds) = square.intersection(&area) {
                let quad = Quad {
                    bounds,
                    ..Quad::default()
                };
                renderer.fill_quad(quad, self.color.scale_alpha(alpha.min(1.0)));
            }
        });
    }
}
