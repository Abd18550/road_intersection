// Final code with temporal reservation system added
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
use rand::Rng;
use std::sync::atomic::{AtomicI32, Ordering};
static NEXT_ID: AtomicI32 = AtomicI32::new(0);

const SAFE_GAP: i32 = 4;
const CAR_WIDTH: u32 = 30;
const CAR_HEIGHT: u32 = 30;
const SLOT_DURATION: i32 = 50;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Direction {
    South,
    North,
    East,
    West,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Route {
    Straight,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct SlotKey(Direction, Route);

#[derive(Clone)]
struct Vehicle {
    id: i32,
    x: i32,
    y: i32,
    speed: i32,
    direction: Direction,
    route: Route,
    color: Color,
    has_turned: bool,
    entry_time: Option<i32>,
    distance_to_cross: i32,
}

impl Vehicle {
    fn new(direction: Direction, reservations: &mut HashMap<SlotKey, Vec<i32>>, current_time: i32) -> Self {
        let new_id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let (route, color) = match rand::thread_rng().gen_range(0..3) {
            0 => (Route::Straight, Color::BLUE),
            1 => (Route::Left, Color::RGB(255, 105, 180)),
            _ => (Route::Right, Color::YELLOW),
        };

        let (x, y, dist) = match (direction, route) {
            (Direction::South, Route::Straight) => (645, 1200, 480),
            (Direction::North, Route::Straight) => (525, 0, 450),
            (Direction::East, Route::Straight)  => (1200, 525, 480),
            (Direction::West, Route::Straight)  => (0, 645, 450),
            (Direction::South, Route::Left) => (605, 1200, 480),
            (Direction::North, Route::Left) => (565, 0, 450),
            (Direction::East, Route::Left)  => (1200, 565, 480),
            (Direction::West, Route::Left)  => (0, 605, 450),
            (Direction::South, Route::Right) => (685, 1200, 480),
            (Direction::North, Route::Right) => (485, 0, 450),
            (Direction::East, Route::Right)  => (1200, 485, 480),
            (Direction::West, Route::Right)  => (0, 685, 450),
        };

        // Temporal reservation logic
        let key = SlotKey(direction, route);
        let times = reservations.entry(key).or_default();
        let mut assigned_time = current_time;
        while times.iter().any(|&t| (t - assigned_time).abs() < SLOT_DURATION) {
            assigned_time += SLOT_DURATION;
        }
        times.push(assigned_time);

        Self {
            id: new_id,
            x,
            y,
            speed: 5,
            direction,
            route,
            color,
            has_turned: false,
            entry_time: Some(assigned_time),
            distance_to_cross: dist,
        }
    }

    fn draw(&self, canvas: &mut sdl2::render::Canvas<sdl2::video::Window>) {
        canvas.set_draw_color(self.color);
        let _ = canvas.fill_rect(Rect::new(self.x, self.y, CAR_WIDTH, CAR_HEIGHT));
    }
}

fn main() -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;
    let window = video_subsystem
        .window("Temporal Traffic Simulation", 1200 , 1200)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    let mut event_pump = sdl_context.event_pump()?;

    let mut vehicles: Vec<Vehicle> = Vec::new();
    let mut reservations: HashMap<SlotKey, Vec<i32>> = HashMap::new();
    let mut pressed_keys = HashSet::new();
    let mut frame_count: i32 = 0;

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } | Event::KeyDown { keycode: Some(Keycode::Escape), .. } => break 'running,
                Event::KeyDown { keycode: Some(k), repeat: false, .. } => {
                    if pressed_keys.insert(k) {
                        let mut spawn_vehicle = |dir: Direction| {
                            let mut car = Vehicle::new(dir, &mut reservations, frame_count);
                            match dir {
                                Direction::South => car.y += (CAR_HEIGHT + SAFE_GAP as u32) as i32,
                                Direction::North => car.y -= (CAR_HEIGHT + SAFE_GAP as u32) as i32,
                                Direction::East => car.x += (CAR_WIDTH + SAFE_GAP as u32) as i32,
                                Direction::West => car.x -= (CAR_WIDTH + SAFE_GAP as u32) as i32,
                            }
                            vehicles.push(car);
                        };
                        match k {
                            Keycode::Up => spawn_vehicle(Direction::South),
                            Keycode::Down => spawn_vehicle(Direction::North),
                            Keycode::Left => spawn_vehicle(Direction::East),
                            Keycode::Right => spawn_vehicle(Direction::West),
                            Keycode::R => {
                                let dir = match rand::thread_rng().gen_range(0..4) {
                                    0 => Direction::South,
                                    1 => Direction::North,
                                    2 => Direction::East,
                                    _ => Direction::West,
                                };
                                spawn_vehicle(dir);
                            }
                            _ => {}
                        }
                    }
                },
                Event::KeyUp { keycode: Some(k), .. } => {
                    pressed_keys.remove(&k);
                }
                _ => {}
            }
        }

        canvas.set_draw_color(Color::RGB(120, 120, 120));
        canvas.clear();
        canvas.set_draw_color(Color::RGB(60, 60, 60));
        canvas.fill_rect(Rect::new(480, 0, 240, 1200)).ok();
        canvas.fill_rect(Rect::new(0, 480, 1200, 240)).ok();

        for v in &vehicles {
            if let Some(entry_time) = v.entry_time {
                if frame_count >= entry_time {
                    v.draw(&mut canvas);
                }
            }
        }

        canvas.present();
        std::thread::sleep(Duration::from_millis(16));
        frame_count += 1;

        vehicles.retain(|v| v.y > -100 && v.y < 1300 && v.x > -100 && v.x < 1300);
    }

    Ok(())
}
