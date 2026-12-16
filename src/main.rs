extern crate ev3dev_lang_rust;
use std::{thread::sleep, time::Duration};

use ev3dev_lang_rust::Ev3Result;

mod display;
mod robot;

use display::Display;
use robot::Robot;

fn main() -> Ev3Result<()> {
    let robot = Robot::new()?;
    let mut display = Display::new()?;
    let items = ["1: Jed a zastav", "2: Jed, couvni, otoc", "3: PARTYY!","4: Test turning", "5: KONEC PROGRAMU"];
    let mut sel = 0usize;
    let mut redraw = true;

    robot.calibrate_steering()?;

    loop {
        if redraw {
            display.menu(&items, sel);
            redraw = false;
        }

        robot.buttons.process();

        if robot.buttons.is_up() && sel > 0 {
            sel -= 1;
            redraw = true;
        }

        if robot.buttons.is_down() && sel + 1 < items.len() {
            sel += 1;
            redraw = true;
        }

        if robot.buttons.is_enter() {
            match sel {
                0 => robot.program_stop(&mut display)?,
                1 => robot.program_bounce(&mut display)?,
                2 => robot.program_party(&mut display)?,
                3 => robot.test_turn_wheels(&mut display)?,
                _ => break,
            }
            sleep(Duration::from_millis(1200));
            redraw = true;
        }
        sleep(Duration::from_millis(120));
    }

    //STOPPING SEQUENCE
    robot.stop()?;
    display.clear();
    Ok(())
}
