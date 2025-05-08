// Final code: proper queuing logic with pixel-safe distance in line
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::time::{Duration, Instant};
use rand::Rng;

const SAFE_GAP: i32 = 10;
const CAR_WIDTH: u32 = 30;
const CAR_HEIGHT: u32 = 30;

#[derive(Clone, Copy)]
enum LightState {
    Red,
    Green,
}

#[derive(Clone, Copy, PartialEq)]
enum Direction {
    South,
    North,
    East,
    West,
}

#[derive(Clone, Copy, PartialEq)]
enum Route {
    Straight,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq)]
enum LightCycle {
    North,
    East,
    South,
    West,
}

struct TrafficLight {
    state: LightState,
}

impl TrafficLight {
    fn new() -> Self {
        Self { state: LightState::Red }
    }

    fn is_green(&self) -> bool {
        matches!(self.state, LightState::Green)
    }

    fn color(&self) -> Color {
        match self.state {
            LightState::Red => Color::RED,
            LightState::Green => Color::GREEN,
        }
    }
}

struct Vehicle {
    x: i32,
    y: i32,
    speed: i32,
    direction: Direction,
    route: Route,
    color: Color,
    has_turned: bool,
}

impl Vehicle {
    fn new(direction: Direction) -> Self {
        let (route, color) = match rand::thread_rng().gen_range(0..3) {
            0 => (Route::Straight, Color::BLUE),
            1 => (Route::Left, Color::RGB(255, 105, 180)),
            _ => (Route::Right, Color::YELLOW),
        };

        let (x, y) = match (direction, route) {
            (Direction::South, Route::Straight) => (645, 1200),
            (Direction::North, Route::Straight) => (525, -30),
            (Direction::East, Route::Straight)  => (1200, 525),
            (Direction::West, Route::Straight)  => (-30, 645),

            (Direction::South, Route::Left) => (605, 1200),
            (Direction::North, Route::Left) => (565, -30),
            (Direction::East, Route::Left)  => (1200, 565),
            (Direction::West, Route::Left)  => (-30, 605),

            (Direction::South, Route::Right) => (685, 1200),
            (Direction::North, Route::Right) => (485, -30),
            (Direction::East, Route::Right)  => (1200, 485),
            (Direction::West, Route::Right)  => (-30, 605),
        };

        Self {
            x,
            y,
            speed: 2,
            direction,
            route,
            color,
            has_turned: false,
        }
    }

    fn update(&mut self, light: &TrafficLight, front: Option<&Vehicle>) {
        let required_gap = (CAR_HEIGHT.max(CAR_WIDTH)) as i32 + SAFE_GAP;
        let front_gap_ok = front.map_or(true, |f| {
            match self.direction {
                Direction::South => f.y - self.y >= required_gap,
                Direction::North => self.y - f.y >= required_gap,
                Direction::West  => self.x - f.x >= required_gap,
                Direction::East  => f.x - self.x >= required_gap,
            }
        });

        match self.direction {
            Direction::North => {
                if !self.has_turned {
                    if self.y == 520 && self.route == Route::Right {
                        { self.direction = Direction::East; self.y = 520; self.has_turned = true; }
                    }else if self.y == 620 && self.route == Route::Left {
                        { self.direction = Direction::West; self.y = 620; self.has_turned = true; }
                    }
                    // match self.route {
                    //     Route::Left => { self.direction = Direction::West; self.y = 310; self.has_turned = true; },
                    //     Route::Right => { self.direction = Direction::East; self.y = 260; self.has_turned = true; },
                    //     _ => {}
                    // }
                }
            }
            Direction::South => {
                if !self.has_turned {
                    if self.y == 520 && self.route == Route::Left {
                        { self.direction = Direction::East; self.y = 520; self.has_turned = true; }
                    }else if self.y == 620 && self.route == Route::Right {
                        { self.direction = Direction::West; self.y = 620; self.has_turned = true; }
                    }
                    // match self.route {
                    //     Route::Left => { self.direction = Direction::East; self.y = 260; self.has_turned = true; },
                    //     Route::Right => { self.direction = Direction::West; self.y = 310; self.has_turned = true; },
                    //     _ => {}
                    // }
                }
            }
            Direction::West => {
                if !self.has_turned {
                    if self.x == 520 && self.route == Route::Right {
                        { self.direction = Direction::North; self.x = 520; self.has_turned = true; }
                    }else if self.x == 620 && self.route == Route::Left {
                        { self.direction = Direction::South; self.x = 620; self.has_turned = true; }
                    }
                    // match self.route {
                    //     Route::Left => { self.direction = Direction::South; self.x = 310; self.has_turned = true; },
                    //     Route::Right => { self.direction = Direction::North; self.x = 260; self.has_turned = true; },
                    //     _ => {}
                    // }
                }
            }
            Direction::East => {
                if !self.has_turned {
                    if self.x == 520 && self.route == Route::Left {
                        { self.direction = Direction::North; self.x = 520; self.has_turned = true; }
                    }else if self.x == 620 && self.route == Route::Right {
                        { self.direction = Direction::South; self.x = 620; self.has_turned = true; }
                    }
                    // match self.route {
                    //     Route::Left => { self.direction = Direction::North; self.x = 260; self.has_turned = true; },
                    //     Route::Right => { self.direction = Direction::South; self.x = 310; self.has_turned = true; },
                    //     _ => {}
                    // }
                }
            }
        }

        match self.direction {
            Direction::South => {
                let stop_y = 760;
                if self.y + (CAR_HEIGHT as i32) < stop_y || self.y + CAR_HEIGHT as i32 > stop_y || light.is_green() {
                    if front_gap_ok { self.y -= self.speed; }
                } else if self.y + CAR_HEIGHT as i32 == stop_y && light.is_green() {
                    self.y -= self.speed;
                }
            }
            Direction::North => {
                let stop_y = 440;
                if self.y > stop_y || self.y < stop_y || light.is_green() {
                    if front_gap_ok { self.y += self.speed; }
                } else if self.y == stop_y && light.is_green() {
                    self.y += self.speed;
                }
            }
            Direction::West => {
                let stop_x = 440;
                if self.x > stop_x || self.x < stop_x || light.is_green() {
                    if front_gap_ok { self.x += self.speed; }
                } else if self.x == stop_x && light.is_green() {
                    self.x += self.speed;
                }
            }
            Direction::East => {
                let stop_x = 760;
                if self.x + (CAR_WIDTH as i32) < stop_x || self.x + CAR_WIDTH as i32 > stop_x || light.is_green() {
                    if front_gap_ok { self.x -= self.speed; }
                } else if self.x + CAR_WIDTH as i32 == stop_x && light.is_green() {
                    self.x -= self.speed;
                }
            }
        }
    }

    fn is_off_screen(&self) -> bool {
        let h = CAR_HEIGHT as i32;
        let w = CAR_WIDTH as i32;
        match self.direction {
            Direction::South => self.y < -h,
            Direction::North => self.y > 1200,
            Direction::East  => self.x < -w,
            Direction::West  => self.x > 1200,
        }
    }

    fn draw(&self, canvas: &mut sdl2::render::Canvas<sdl2::video::Window>) {
        canvas.set_draw_color(self.color);
        let _ = canvas.fill_rect(Rect::new(self.x, self.y, CAR_WIDTH, CAR_HEIGHT));
    }
}

// main() remains unchanged
// [already updated in previous step with multiple spawns and traffic light cycling]

fn main() -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;
    let window = video_subsystem
        .window("Traffic Simulation", 1200 , 1200)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    let mut event_pump = sdl_context.event_pump()?;

    let mut light_north = TrafficLight::new();
    let mut light_east = TrafficLight::new();
    let mut light_south = TrafficLight::new();
    let mut light_west = TrafficLight::new();
    let mut current_cycle = LightCycle::North;
    let mut last_switch = Instant::now();

    let mut vehicles: Vec<Vehicle> = Vec::new();

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } | Event::KeyDown { keycode: Some(Keycode::Escape), .. } => break 'running,

                Event::KeyDown { keycode: Some(Keycode::Up), .. } => {
                        let mut car = Vehicle::new(Direction::South);
                        car.y += (CAR_HEIGHT + SAFE_GAP as u32) as i32;
                        vehicles.push(car);
                }
                Event::KeyDown { keycode: Some(Keycode::Down), .. } => {
                
                        let mut car = Vehicle::new(Direction::North);
                        car.y -= (CAR_HEIGHT + SAFE_GAP as u32) as i32;
                        vehicles.push(car);
                    
                }
                Event::KeyDown { keycode: Some(Keycode::Left), .. } => {
                    
                        let mut car = Vehicle::new(Direction::East);
                        car.x += (CAR_WIDTH + SAFE_GAP as u32) as i32;
                        vehicles.push(car);
                    
                }
                Event::KeyDown { keycode: Some(Keycode::Right), .. } => {
              
                        let mut car = Vehicle::new(Direction::West);
                        car.x -= (CAR_WIDTH + SAFE_GAP as u32) as i32;
                        vehicles.push(car);
                    
                }
                Event::KeyDown { keycode: Some(Keycode::R), .. } => {
                    let dir = match rand::thread_rng().gen_range(0..4) {
                        0 => Direction::South,
                        1 => Direction::North,
                        2 => Direction::East,
                        _ => Direction::West,
                    };
            
                        let mut car = Vehicle::new(dir);
                        match dir {
                            Direction::South => car.y += (CAR_HEIGHT + SAFE_GAP as u32) as i32,
                            Direction::North => car.y -= (CAR_HEIGHT + SAFE_GAP as u32) as i32,
                            Direction::East  => car.x += (CAR_WIDTH + SAFE_GAP as u32) as i32,
                            Direction::West  => car.x -= (CAR_WIDTH + SAFE_GAP as u32) as i32,
                        }
                        vehicles.push(car);
                    
                }
                _ => {}
            }
        }

        if last_switch.elapsed() >= Duration::new(5, 0) {
            current_cycle = match current_cycle {
                LightCycle::North => LightCycle::East,
                LightCycle::East => LightCycle::South,
                LightCycle::South => LightCycle::West,
                LightCycle::West => LightCycle::North,
            };
            last_switch = Instant::now();
        }

        light_north.state = if current_cycle == LightCycle::North { LightState::Green } else { LightState::Red };
        light_east.state  = if current_cycle == LightCycle::East  { LightState::Green } else { LightState::Red };
        light_south.state = if current_cycle == LightCycle::South { LightState::Green } else { LightState::Red };
        light_west.state  = if current_cycle == LightCycle::West  { LightState::Green } else { LightState::Red };

        for i in 0..vehicles.len() {
            let (before, after) = vehicles.split_at_mut(i);
            let current = &mut after[0];
            let front = before.iter().rev().find(|v| v.direction == current.direction);
            let light = match current.direction {
                Direction::South => &light_south,
                Direction::North => &light_north,
                Direction::East  => &light_east,
                Direction::West  => &light_west,
            };
            current.update(light, front);
        }

        vehicles.retain(|v| !v.is_off_screen());

        canvas.set_draw_color(Color::RGB(120, 120, 120));
        canvas.clear();
        canvas.set_draw_color(Color::RGB(60, 60, 60));
        canvas.fill_rect(Rect::new(480, 0, 240, 1200)).ok();
        canvas.fill_rect(Rect::new(0, 480, 1200, 240)).ok();

        canvas.set_draw_color(Color::WHITE);
        canvas.fill_rect(Rect::new(600, 720, 120, 2)).ok(); // south stopping line
        canvas.fill_rect(Rect::new(480, 478, 120, 2)).ok(); // north stopping line
        canvas.fill_rect(Rect::new(478, 600, 2, 120)).ok(); // east stopping line
        canvas.fill_rect(Rect::new(720, 480, 2, 120)).ok(); // west stopping line
        canvas.fill_rect(Rect::new(599, 0, 2, 480)).ok(); // motawasel Y
        canvas.fill_rect(Rect::new(599, 720, 2, 480)).ok(); // motawasel Y
        canvas.fill_rect(Rect::new(0, 599, 480, 2)).ok(); // motawasel X
        canvas.fill_rect(Rect::new(720, 599, 480, 2)).ok(); // motawasel X

        canvas.set_draw_color(Color::YELLOW);
        let mut space_btw_lines = 0;
        while space_btw_lines <= 1200 {
            if space_btw_lines <= 480 || space_btw_lines >= 720 {

                canvas.fill_rect(Rect::new(559, space_btw_lines, 2, 30)).ok(); // motawasel Y left side 
                canvas.fill_rect(Rect::new(519, space_btw_lines, 2, 30)).ok(); // motawasel Y left side 
                canvas.fill_rect(Rect::new(space_btw_lines, 559, 30, 2)).ok(); // motawasel X up side
                canvas.fill_rect(Rect::new(space_btw_lines, 519, 30, 2)).ok(); // motawasel X up side
                canvas.fill_rect(Rect::new(679, space_btw_lines, 2, 30)).ok(); // motawasel Y left side 
                canvas.fill_rect(Rect::new(639, space_btw_lines, 2, 30)).ok(); // motawasel Y left side 
                canvas.fill_rect(Rect::new(space_btw_lines, 679, 30, 2)).ok(); // motawasel X up side
                canvas.fill_rect(Rect::new(space_btw_lines, 639, 30, 2)).ok(); // motawasel X up side
            } 
            space_btw_lines += 45;

        }

        canvas.set_draw_color(light_south.color());
        canvas.fill_rect(Rect::new(350, 350, 20, 20)).ok();
        canvas.set_draw_color(light_north.color());
        canvas.fill_rect(Rect::new(230, 230, 20, 20)).ok();
        canvas.set_draw_color(light_east.color());
        canvas.fill_rect(Rect::new(350, 230, 20, 20)).ok();
        canvas.set_draw_color(light_west.color());
        canvas.fill_rect(Rect::new(230, 350, 20, 20)).ok();

        for v in &vehicles {
            v.draw(&mut canvas);
        }

        canvas.present();
        std::thread::sleep(Duration::from_millis(16));
        println!("{}",vehicles.len());
    }

    Ok(())
}
