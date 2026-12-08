extern crate ev3dev_lang_rust;
use ev3dev_lang_rust::Ev3Result;

mod display;
mod robot;

use display::Display;
//use robot::Robot;

fn main() -> Ev3Result<()> {
    //let robot = robot::new()?;
    let mut display = Display::new()?;
    let items = ["1: Jed a zastav", "2: Jed, couvni, otoc"];
    let mut sel = 0usize;
    let mut redraw = true;

    loop {
        if redraw {
            display.menu(&items, sel);
            redraw = false;
        }


    }

/*
    // Get large motor on port outA and outB.
    let large_motor_left = LargeMotor::get(MotorPort::OutA)?;
    let large_motor_right = LargeMotor::get(MotorPort::OutB)?;

    let medium_motor = MediumMotor::get(MotorPort::OutC)?; 

    // Set command "run-direct".
    large_motor_left.run_direct()?;
    large_motor_right.run_direct()?;


    // Run motor.
    large_motor_left.set_duty_cycle_sp(50)?;
    large_motor_right.set_duty_cycle_sp(50)?;
*/

    Ok(())
}
