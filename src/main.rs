extern crate ev3dev_lang_rust;

use ev3dev_lang_rust::Ev3Result;
use ev3dev_lang_rust::motors::{LargeMotor, MotorPort, MediumMotor};

fn main() -> Ev3Result<()> {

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


    Ok(())
}

// takes -90 and 90, then computes how much to turn from the current state
fn turn(m_motor: MediumMotor, degrees: u32) {

}