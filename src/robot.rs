use crate::display::Display;

use ev3dev_lang_rust::motors::{LargeMotor, MediumMotor, MotorPort};
use ev3dev_lang_rust::sensors::UltrasonicSensor;
use ev3dev_lang_rust::{Button, Ev3Result};

const SPEED: i32 = 400;             // speed of robot/wheels in degrees/s
const STOP_DIST_CM: f32 = 20.0;     // distance at which the robot will decide to stop forward movement
const BACK_DG: i32 = 360;           // how much backwards the wheels turn
const TURN_DG: i32 = 250;           // what degrees to turn the steering wheels

pub struct Robot {
    left: LargeMotor,
    right: LargeMotor,
    turning_motor: MediumMotor,
    us: UltrasonicSensor,
    pub buttons: Button,
}

impl Robot {
    pub fn new() -> Ev3Result<Self> {
        let us =  UltrasonicSensor::find()?;
        us.set_mode_us_dist_cm()?;
        Ok(Self { 
            left: LargeMotor::get(MotorPort::OutA)?, 
            right: LargeMotor::get(MotorPort::OutB)?, 
            turning_motor: MediumMotor::get(MotorPort::OutC)?, 
            us, 
            buttons: Button::new()? 
        })
    }

    pub fn program_stop() -> Ev3Result<()> {}
    pub fn program_bounce() -> Ev3Result<()> {}

    fn drive(&self, speed: i32) -> Ev3Result<()> {}
    fn stop(&self) -> Ev3Result<()> {};
    fn move_rel(&self, left: i32, right: i32) -> Ev3Result<()> {}
    fn abort_pressed(&self) -> bool {}
    fn drive_until_obstacle(&self, display: &mut Display) -> Ev3Result<(bool)> {}

}