use ab_glyph::{FontRef, PxScale};
use ev3dev_lang_rust::{Screen, Ev3Result};
use image::Rgb;
use imageproc::drawing::{draw_filled_rect_mut, draw_text_mut};
use imageproc::rect::Rect;

const BLACK: Rgb<u8> = Rgb([0, 0, 0]);
const WHITE: Rgb<u8> = Rgb([255, 255, 255]);

pub struct Display {
    screen: Screen,
    font: FontRef<'static>,
}

impl Display {
    pub fn new() -> Ev3Result<Self> {
        let font = FontRef::try_from_slice(include_bytes!("../LoveDays.ttf"))
        .expect("Font se nepodarilo nacist :(");
    Ok(Self { screen: Screen::new()?, font })
    }

    pub fn clear(&mut self) {
        self.screen.clear();
        self.screen.update();
    }

    pub fn menu (&mut self, items: &[&str], sel: usize) {
        self.screen.clear();
        let scale = PxScale::from(16.0);
        let row_h = 22;
        let width = self.screen.xres();

        for (i, text) in items.iter().enumerate() {
            let y = 8 + i as i32 * row_h;
            if i == sel {

                draw_filled_rect_mut(
                &mut self.screen.image,
                Rect::at(0, y - 2).of_size(width, row_h as u32),
                BLACK
                );

                draw_text_mut(
                    &mut self.screen.image, 
                    WHITE, 
                    4, 
                    y, 
                    scale, 
                    &self.font, 
                    text);

            } else {
                
                draw_text_mut(
                &mut self.screen.image, 
                BLACK, 
                4, 
                y, 
                scale, 
                &self.font, 
                text);
            }
        }
        self.screen.update();
    }

    pub fn status(&mut self, title: &str, dist: Option<f32>) {
        self.screen.clear();
        draw_text_mut(
            &mut self.screen.image,
            BLACK,
            4,
            6,
            PxScale::from(18.0), 
            &self.font,
            title
            );

        if let Some(d) = dist {
            let text = format!("{:.0} cm", d);
            draw_text_mut(
            &mut self.screen.image,
            BLACK,
            4,
            38,
            PxScale::from(40.0), 
            &self.font,
            &text
            );
        }

        draw_text_mut(
            &mut self.screen.image,
            BLACK,
            4,
            104,
            PxScale::from(14.0), 
            &self.font,
            "Back = konec"
        );

        self.screen.update();

    }
}
