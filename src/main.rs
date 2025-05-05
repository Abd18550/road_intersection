use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::time::{Duration, Instant};
use rand::Rng;

// Traffic light states
#[derive(Clone, Copy)]
enum LightState {
    Red,
    Green,
}

// Traffic light system controlling color changes
struct TrafficLight {
    state: LightState,
    last_switch: Instant,
    interval: Duration,
}

impl TrafficLight {
    // Create a new traffic light starting with green
    fn new() -> Self {
        Self {
            state: LightState::Green,
            last_switch: Instant::now(),
            interval: Duration::new(5, 0), // 5 seconds
        }
    }

    // Switch between red and green every interval
    fn update(&mut self) {
        if self.last_switch.elapsed() >= self.interval {
            self.state = match self.state {
                LightState::Green => LightState::Red,
                LightState::Red => LightState::Green,
            };
            self.last_switch = Instant::now();
        }
    }

    // Return SDL color for rendering
    fn color(&self) -> Color {
        match self.state {
            LightState::Red => Color::RED,
            LightState::Green => Color::GREEN,
        }
    }

    // Is the light green?
    fn is_green(&self) -> bool {
        matches!(self.state, LightState::Green)
    }
}

// Directions a vehicle can come from
#[derive(Clone, Copy)]
enum Direction {
    North,
    South,
    East,
    West,
}

// Vehicle with position, speed, and direction
struct Vehicle {
    x: i32,
    y: i32,
    speed: i32,
    direction: Direction,
}

impl Vehicle {
    // Spawn vehicle from specific direction
    fn new_from_direction(dir: Direction) -> Self {
        match dir {
            Direction::South => Self { x: 285, y: 600, speed: 2, direction: dir },
            Direction::North => Self { x: 285, y: -60, speed: 2, direction: dir },
            Direction::West  => Self { x: -60, y: 285, speed: 2, direction: dir },
            Direction::East  => Self { x: 600, y: 285, speed: 2, direction: dir },
        }
    }

    // Spawn vehicle from random direction
    fn new_random() -> Self {
        let mut rng = rand::thread_rng();
        let dir = match rng.gen_range(0..4) {
            0 => Direction::South,
            1 => Direction::North,
            2 => Direction::West,
            _ => Direction::East,
        };
        Self::new_from_direction(dir)
    }

    // Move vehicle based on direction and traffic light status
    fn update(&mut self, traffic_light: &TrafficLight) {
        match self.direction {
            Direction::South => {
                let stop_line = 350;

                // Move until reaching stop line
                if self.y > stop_line {
                    self.y -= self.speed;
                }
                // If at stop line and light is green, continue
                else if traffic_light.is_green() {
                    self.y -= self.speed;
                }
            }
            _ => {
                // TODO: implement logic for other directions
            }
        }
    }

    // Draw vehicle rectangle on screen
    fn draw(&self, canvas: &mut sdl2::render::Canvas<sdl2::video::Window>) {
        let car_rect = Rect::new(self.x, self.y, 30, 50);
        canvas.set_draw_color(Color::BLUE);
        let _ = canvas.fill_rect(car_rect);
    }

    // Check if vehicle is off-screen (for cleanup)
    fn is_off_screen(&self) -> bool {
        match self.direction {
            Direction::South => self.y + 50 < 0,
            Direction::North => self.y > 600,
            Direction::West  => self.x > 600,
            Direction::East  => self.x + 30 < 0,
        }
    }
}

fn main() -> Result<(), String> {
    // SDL setup
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;
    let window = video_subsystem
        .window("Traffic Simulation", 600, 600)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    let mut event_pump = sdl_context.event_pump()?;

    // Simulation state
    let mut traffic_light = TrafficLight::new();
    let mut vehicles: Vec<Vehicle> = Vec::new();

    // Game loop
    'running: loop {
        // Handle input events
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } |
                Event::KeyDown { keycode: Some(Keycode::Escape), .. } => break 'running,

                // Arrow up creates car from South (↓ → ↑ ← directions in future)
                Event::KeyDown { keycode: Some(Keycode::Up), .. } => {
                    vehicles.push(Vehicle::new_from_direction(Direction::South));
                }

                // R spawns vehicle from random direction
                Event::KeyDown { keycode: Some(Keycode::R), .. } => {
                    vehicles.push(Vehicle::new_random());
                }

                _ => {}
            }
        }

        // Update traffic light
        traffic_light.update();

        // Update all vehicles
        for v in vehicles.iter_mut() {
            v.update(&traffic_light);
        }

        // Remove vehicles that are off-screen
        vehicles.retain(|v| !v.is_off_screen());

        // Clear screen
        canvas.set_draw_color(Color::RGB(100, 100, 100));
        canvas.clear();

        // Draw roads (vertical and horizontal)
        canvas.set_draw_color(Color::RGB(50, 50, 50));
        let _ = canvas.fill_rect(Rect::new(250, 0, 100, 600)); // vertical
        let _ = canvas.fill_rect(Rect::new(0, 250, 600, 100)); // horizontal

        // Draw traffic light
        canvas.set_draw_color(traffic_light.color());
        let _ = canvas.fill_rect(Rect::new(360, 300, 20, 20));

        // Draw all vehicles
        for v in vehicles.iter() {
            v.draw(&mut canvas);
        }

        // Present frame and delay
        canvas.present();
        std::thread::sleep(Duration::from_millis(16)); // ~60 FPS
    }

    Ok(())
}
