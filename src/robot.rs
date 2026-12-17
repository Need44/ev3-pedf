use std::thread::sleep;
use std::time::{Duration, Instant};
use std::path::{Path, PathBuf};
use std::process::Child;

use crate::display::Display;

use ev3dev_lang_rust::motors::{LargeMotor, MediumMotor, MotorPort};
use ev3dev_lang_rust::sensors::UltrasonicSensor;
use ev3dev_lang_rust::{Button, Ev3Result, Led, sound};

const SPEED: i32 = -400;             // speed of robot/wheels in degrees/s
const STOP_DIST_CM: f32 = 20.0;     // distance at which the robot will decide to stop forward movement
const BACK_DG: i32 = 720;           // how much backwards the wheels turn
const TURN_DG: i32 = 500;           // what degrees to turn the steering wheels
const STEER_MAX: i32 = 18;
const STEER_SPEED: i32 = 200;
const SPIN_SPEED: i32 = 300;
const LED_COLORS: [(u8, u8); 5] = [
                                    Led::COLOR_RED,
                                    Led::COLOR_GREEN,
                                    Led::COLOR_AMBER,
                                    Led::COLOR_ORANGE,
                                    Led::COLOR_YELLOW,
                                    ];
const REVERSE_EVERY: Duration = Duration::from_secs(4);

/// Finds the files in the same folder as launchable file
pub fn asset(name: &str) -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(name)))
        .unwrap_or_else(|| PathBuf::from(name))
}

/// Start .wav or if not found play small sound sequence
fn start_music() -> Ev3Result<Child> {
    sound::set_volume(80)?;
    let wav = asset("party.wav");
    if let (true, Some(p)) = (wav.exists(), wav.to_str()) {
        return sound::play(p);
    }
    sound::tone_sequence(&[
        (523.0, 150, 30), (659.0, 150, 30), (784.0, 150, 30), (1047.0, 300, 60),
        (784.0, 150, 30), (659.0, 150, 30), (523.0, 300, 100),
    ])
}

pub struct Robot {
    left: LargeMotor,
    right: LargeMotor,
    turning_motor: MediumMotor,
    us: UltrasonicSensor,
    pub buttons: Button,
    leds: Led,
}

impl Robot {

    /*
    -----------------PUBLIC FUNCTIONS------------------------------------------
     */
    pub fn new() -> Ev3Result<Self> {
        let us =  UltrasonicSensor::find()?;
        us.set_mode_us_dist_cm()?;
        Ok(Self { 
            left: LargeMotor::get(MotorPort::OutA)?, 
            right: LargeMotor::get(MotorPort::OutD)?, 
            turning_motor: MediumMotor::get(MotorPort::OutC)?, 
            us, 
            buttons: Button::new()?,
            leds: Led::new()?,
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

    pub fn test_turn_wheels(&self, display: &mut Display) -> Ev3Result<()> {
        self.turn_wheels(18)?;
        self.turn_wheels(-18)?;
        self.turn_wheels(0)?;
        Ok(())
    }

    pub fn program_bounce(&self, display: &mut Display) -> Ev3Result<()> {
        loop {
            let distance = self.us.get_distance_centimeters()?;
            if self.abort_pressed() || (distance <= 5.0) {
                break;
            }

            let is_obstacle_ahead = self.drive_until_obstacle(display)?;
            self.stop()?;

            if !is_obstacle_ahead {
                display.status("PRERUSENO", None);
                return Ok(());
            }

            display.status("COUVAM...", Some(self.us.get_distance_centimeters()?));
            self.move_rel(BACK_DG,BACK_DG)?;

            // WIP Placeholder for testing - Needs rework with medium motor and steering
            display.status("OTACIM SE...", Some(self.us.get_distance_centimeters()?));
            self.turn_wheels(18)?;
            self.move_rel(TURN_DG, -TURN_DG)?;

            display.status("HOTOVO", Some(self.us.get_distance_centimeters()?));
            self.turn_wheels(0)?;
        }
        Ok(())
    }

    pub fn program_party(&self, display: &mut Display) -> Ev3Result<()> {
        display.status("NACITAM...", None);
        display.status("PARTYY!", None);

        let mut music  = start_music()?;
        let mut dir = 1;
        self.spin_start(dir)?;

        let now = Instant::now();

        let (mut next_led, mut next_reverse) = (now, now);
        let mut led_i = 0usize;

        loop {
            if self.abort_pressed() {
                break;
            }
        let now = Instant::now();

            if now >= next_led {
                let a = LED_COLORS[led_i % LED_COLORS.len()];
                let b = LED_COLORS[(led_i + 2) % LED_COLORS.len()];

                self.leds.set_left_color(a)?;
                self.leds.set_right_color(b)?;
                led_i += 1;

                next_led = now + Duration::from_millis(200);
            }

            if now >= next_reverse {
                dir = -dir;
                self.stop()?;
                sleep(Duration::from_millis(150));
                self.spin_start(dir)?;
                next_reverse = Instant::now() + REVERSE_EVERY;
            }

            if let Ok(Some(_)) = music.try_wait() {
                music = start_music()?;
            }

            sleep(Duration::from_millis(20));
        }

        self.stop()?;

        let _ = music.kill();
        let _ = music.wait();

        self.leds.set_color(Led::COLOR_OFF)?;
        Ok(())
    }
    
    pub fn calibrate_steering(&self) -> Ev3Result<()> {
        let a = self.find_turn_limit(25)?;
        let b = self.find_turn_limit(-25)?;
        
        let center = (a + b) / 2;

        self.turning_motor.set_speed_sp(STEER_SPEED)?;
        self.turning_motor.set_stop_action("hold")?;
        self.turning_motor.run_to_abs_pos(Some(center))?;
        self.turning_motor.wait_until_not_moving(Some(Duration::from_secs(2)));
        self.turning_motor.stop()?;
        self.turning_motor.set_position(0)?;

        Ok(())
    }

    /*
    -----------------PRIVATE FUNCTIONS------------------------------------------
     */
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

    fn turn_wheels(&self, degrees: i32) -> Ev3Result<()>{
        let target = degrees.clamp(-STEER_MAX, STEER_MAX);

        self.turning_motor.set_speed_sp(STEER_SPEED)?;
        self.turning_motor.set_stop_action("hold")?;

        self.turning_motor.run_to_abs_pos(Some(target))?;
        self.turning_motor.wait_until_not_moving(Some(Duration::from_secs(2)));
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

    fn find_turn_limit(&self, duty_cycle: i32) -> Ev3Result<i32> {
        let m = &self.turning_motor;

        m.set_duty_cycle_sp(duty_cycle)?;
        m.run_direct()?;

        sleep(Duration::from_millis(250));

        let mut last = m.get_position()?;

        loop {
            sleep(Duration::from_millis(150));
            let pos = m.get_position()?;
            if (pos - last).abs() < 2 {     // Check if not moving (2 is deviation)
                break;
            }

            last = pos;
        }

        m.stop()?;
        return m.get_position();
    }

    fn spin_start(&self, dir: i32) -> Ev3Result<()> {
        self.left.set_speed_sp(SPIN_SPEED * dir)?;
        self.right.set_speed_sp(-SPIN_SPEED * dir)?;

        self.turn_wheels(STEER_MAX * dir)?;

        self.left.run_forever()?;
        self.right.run_forever()
    }
}