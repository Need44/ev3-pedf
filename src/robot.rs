use std::thread::sleep;
use std::time::{Duration, Instant};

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

    // functions representing the programs of the display interface
    pub fn program_stop(&self, display: &mut Display) -> Ev3Result<()> {
        let is_obstacle_ahead = self.drive_until_obstacle(display)?;
        self.stop()?;

        let title = if is_obstacle_ahead { "STOP - PREKAZKA" } else { "PRERUSENO" };
        display.status(title, Some(self.us.get_distance_centimeters()?));
        Ok(())
    }

    pub fn program_bounce(&self, display: &mut Display) -> Ev3Result<()> {
        let is_obstacle_ahead = self.drive_until_obstacle(display)?;
        self.stop()?;

        if !is_obstacle_ahead {
            display.status("PRERUSENO", None);
            return Ok(());
        }

        display.status("COUVAM...", Some(self.us.get_distance_centimeters()?));
        self.move_rel(-BACK_DG,-BACK_DG)?;

        // WIP Placeholder for testing - Needs rework with medium motor and steering
        display.status("OTACIM SE...", Some(self.us.get_distance_centimeters()?));
        self.move_rel(TURN_DG, -TURN_DG)?;

        display.status("HOTOVO", Some(self.us.get_distance_centimeters()?));
        Ok(())
    }
    
    // Helpers
    fn drive(&self, speed: i32) -> Ev3Result<()> {
        self.left.set_speed_sp(speed)?;
        self.right.set_speed_sp(speed)?;

        self.left.run_forever()?;
        self.right.run_forever()
    }

    pub fn stop(&self) -> Ev3Result<()> {
        self.left.set_stop_action("brake")?;
        self.right.set_stop_action("brake")?;
        
        self.left.stop()?;
        self.right.stop()
    }

    fn move_rel(&self, left: i32, right: i32) -> Ev3Result<()> {
        self.left.set_speed_sp(SPEED)?;
        self.right.set_speed_sp(SPEED)?;

        self.left.set_position_sp(left)?;
        self.right.set_position_sp(right)?;

        self.left.run_to_rel_pos(None)?;
        self.right.run_to_rel_pos(None)?;

        self.left.wait_until_not_moving(None);
        self.right.wait_until_not_moving(None);
        Ok(())
    }

    fn abort_pressed(&self) -> bool {
        self.buttons.process();
        self.buttons.is_backspace()
    }

    /// Runs in loop and if one of the conds is satisfied it return a bool and ends
    /// Returns false if return btn is pressed
    /// If it detects obstacle it returns true
    fn drive_until_obstacle(&self, display: &mut Display) -> Ev3Result<bool> {
        self.drive(SPEED)?;
        let mut last_draw: Option<Instant> = None;

        loop {
            let distance = self.us.get_distance_centimeters()?;

            if last_draw.map_or(true, |t| t.elapsed() >= Duration::from_millis(250)) {
                display.status("Jedu...", Some(distance));
                last_draw = Some(Instant::now());
            }

            if distance <= STOP_DIST_CM {
                return Ok(true);
            }

            if self.abort_pressed() {
                return Ok(false);
            }

            sleep(Duration::from_millis(30));
        }
    }

}