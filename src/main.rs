extern crate ev3dev_lang_rust;

use ev3dev_lang_rust::Ev3Result;
use ev3dev_lang_rust::motors::{LargeMotor, MotorPort};

fn main() -> Ev3Result<()> {

    // Get large motor on port outA and outB.
    let large_motor_left = LargeMotor::get(MotorPort::OutA)?;
    let large_motor_right = LargeMotor::get(MotorPort::OutB)?;

    // Set command "run-direct".
    large_motor_left.run_direct()?;
    large_motor_right.run_direct()?;


    // Run motor.
    large_motor_left.set_duty_cycle_sp(50)?;
    large_motor_right.set_duty_cycle_sp(50)?;


    Ok(())
}