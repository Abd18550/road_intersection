// Final code: proper queuing logic with pixel-safe distance in line
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::time::{Duration, Instant};
use rand::Rng;
use std::sync::atomic::{AtomicI32, Ordering};
static NEXT_ID: AtomicI32 = AtomicI32::new(0);

const SAFE_GAP: i32 = 4;
const CAR_WIDTH: u32 = 30;
const CAR_HEIGHT: u32 = 30;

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
    distance_toCross: i32,
}

struct Corner(i32, i32);


impl Vehicle {
    fn new(direction: Direction) -> Self {
        let new_id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let (route, color) = match rand::thread_rng().gen_range(0..3) {
            0 => (Route::Straight, Color::BLUE),
            1 => (Route::Left, Color::RGB(255, 105, 180)),
            _ => (Route::Right, Color::YELLOW),
        };

        let (x, y, z) = match (direction, route) {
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
        
        Self {
            id: new_id,
            x,
            y,
            speed: 5,
            direction,
            route,
            color,
            has_turned: false,
            distance_toCross: z,
        }
    }

    fn update(&mut self, front: Option<&Vehicle>, all_vehicles: &Vec<Vehicle>) {


        match self.direction {
            Direction::North => {
                if !self.has_turned {
                    if self.y + 15 >= 485 && self.route == Route::Right {
                        { self.direction = Direction::East; self.y = 485; self.has_turned = true; }
                    }else if self.y + 15 >= 605 && self.route == Route::Left {
                        { self.direction = Direction::West; self.y = 605; self.has_turned = true; }
                    }
                   
                }
            }
            Direction::South => {
                if !self.has_turned {
                    if self.y - 15 <= 565 && self.route == Route::Left {
                        { self.direction = Direction::East; self.y = 565; self.has_turned = true; }
                    }else if self.y - 15 <= 685 && self.route == Route::Right {
                        { self.direction = Direction::West; self.y = 685; self.has_turned = true; }
                    }
                    
                }
            }
            Direction::West => {
               // println!("{}", self.x);
                if !self.has_turned {
                    if self.x + 15 >= 485 && self.route == Route::Right {
                        { self.direction = Direction::North; self.x = 485; self.has_turned = true; }
                    }else if self.x + 15 >= 605 && self.route == Route::Left {
                        { self.direction = Direction::South; self.x = 605; self.has_turned = true; }
                    }
                    
                }
            }
            Direction::East => {
                if !self.has_turned {
                    if self.x  - 15 <= 565 && self.route == Route::Left {
                        { self.direction = Direction::North; self.x = 565; self.has_turned = true; }
                    }else if self.x - 15 <= 685 && self.route == Route::Right {
                        { self.direction = Direction::South; self.x = 685; self.has_turned = true; }
                    }
                   
                }
            }
        }

        match self.direction {
            Direction::South => {
                if self.route == Route::Right {
                    self.y -= self.speed;
                    if self.distance_toCross > 0 {
                        self.distance_toCross -= self.speed;
                    }
                }
                if let Some(index) = all_vehicles.iter().position(|v| v.id == self.id) {
                    let mut is_blocked = false;
            
                    for i in (0..index).rev() {
                        if let Some(other) = all_vehicles.get(i) {
                            if self.x == other.x || self.nearly(Some(other)) {
                                let actual_gap = self.y - (other.y + CAR_HEIGHT as i32);
                                if actual_gap < SAFE_GAP {
                                    is_blocked = true;
                                    break;
                                }
                            }
                        }
                    }
            
                    if !is_blocked {
                            let mut has_collision = false;
                            for i in (0..index).rev() {
                                if let Some(other) = all_vehicles.get(i) {
                                    if self.collision(Some(other)) && !self.has_turned {
                                        self.speed = 1;
                                        has_collision = true;
                                        break;
                                    }
                                }
                            }
                            if !has_collision {
                                self.speed = 5;
                            }
                            self.y -= self.speed;
                            if self.distance_toCross > 0 {
                                self.distance_toCross -= self.speed;
                            }
                        
                    }
                }
            }
            
            Direction::North => {
                if self.route == Route::Right {
                    self.y += self.speed;
                    if self.distance_toCross > 0 {
                        self.distance_toCross -= self.speed;
                    }
                }
                if let Some(index) = all_vehicles.iter().position(|v| v.id == self.id) {
                    let mut is_blocked = false;
            
                    for i in (0..index).rev() {
                        if let Some(other) = all_vehicles.get(i) {
                            if self.x == other.x || self.nearly(Some(other)) {
                                let actual_gap = (other.y - (self.y + CAR_HEIGHT as i32));
                                if actual_gap < SAFE_GAP {
                                    is_blocked = true;
                                    break;
                                }
                            }
                        }
                    }
            
                    if !is_blocked {
                            self.y += self.speed;
                            let mut has_collision = false;
                            for i in (0..index).rev() {
                                if let Some(other) = all_vehicles.get(i) {
                                    if self.collision(Some(other)) && !self.has_turned {
                                        self.speed = 1;
                                        has_collision = true;
                                        break;
                                    }
                                }
                            }
                            if !has_collision {
                                self.speed = 5;
                            }
                            self.y += self.speed;
                            if self.distance_toCross > 0 {
                                self.distance_toCross -= self.speed;
                            }
                        
                    }
                }
            }
            
            Direction::West => {
                if self.route == Route::Right {
                    self.x += self.speed;
                    if self.distance_toCross > 0 {
                        self.distance_toCross -= self.speed;
                    }
                }
                if let Some(index) = all_vehicles.iter().position(|v| v.id == self.id) {
                    let mut is_blocked = false;
            
                    for i in (0..index).rev() {
                        if let Some(other) = all_vehicles.get(i) {
                            if self.y == other.y || self.nearly(Some(other)) {
                                let actual_gap = (other.x - (self.x + CAR_WIDTH as i32));
                                if actual_gap < SAFE_GAP {
                                    is_blocked = true;
                                    break;
                                }
                            }
                        }
                    }
            
                    if !is_blocked {
                            let mut has_collision = false;
                            for i in (0..index).rev() {
                                if let Some(other) = all_vehicles.get(i) {
                                    if self.collision(Some(other)) && !self.has_turned {
                                        self.speed = 1;
                                        has_collision = true;
                                        break;
                                    }
                                }
                            }
                            if !has_collision {
                                self.speed = 5;
                            }
                            self.x += self.speed;
                            if self.distance_toCross > 0 {
                                self.distance_toCross -= self.speed;
                            }
                    }
                }
            }
            
            Direction::East => {
                if self.route == Route::Right {
                    self.x -= self.speed;
                    if self.distance_toCross > 0 {
                        self.distance_toCross -= self.speed;
                    }
                }
                if let Some(index) = all_vehicles.iter().position(|v| v.id == self.id) {
                    let mut is_blocked = false;
            
                    for i in (0..index).rev() {
                        if let Some(other) = all_vehicles.get(i) {
                            if self.y == other.y || self.nearly(Some(other)) {
                                let actual_gap = (self.x - (other.x + CAR_WIDTH as i32));
                                if actual_gap < SAFE_GAP {
                                    is_blocked = true;
                                    break;
                                }
                            }
                        }
                    }
            
                    if !is_blocked {
                            let mut has_collision = false;
                            for i in (0..index).rev() {
                                if let Some(other) = all_vehicles.get(i) {
                                    if self.collision(Some(other)) && !self.has_turned {
                                        self.speed = 1;
                                        has_collision = true;
                                        break;
                                    }
                                }
                            }
                            if !has_collision {
                                self.speed = 5;
                            }
                            self.x -= self.speed;
                            if self.distance_toCross > 0 {
                                self.distance_toCross -= self.speed;
                            }
                    }
                }
            }
            
        }

    }

    fn compass_setting(dir: Direction) -> (Direction, Direction, Direction) {
        match dir {
            Direction::South => (Direction::East, Direction::North, Direction::West),
            Direction::East => (Direction::North, Direction::West, Direction::South),
            Direction::North => (Direction::West, Direction::South, Direction::East),
            Direction::West => (Direction::South, Direction::East, Direction::North),
        }
    }

    fn collision(&self, other: Option<&Vehicle>) -> bool {
        let (right, opposite, left) = Self::compass_setting(self.direction);
        if let Some(other) = other {
            if self.direction == other.direction {
                return false;
            }
            if self.route == Route::Straight {
                match (other.direction, other.route) {
                    (d, Route::Left) if d == right || d == opposite => true,
                    (d, Route::Straight) if d == right || d == left => true,
                    _ => false,
                }
            } else if self.route == Route::Left {
                match (other.direction, other.route) {
                    (d, Route::Left) if d == right || d == opposite || d == left => true,
                    (d, Route::Straight) if d == opposite || d == left => true,
                    _ => false,
                }
            } else {
                false
            }
        }else{
            false
        }
    }

    fn nearly(&self, other: Option<&Vehicle>) -> bool {
        if let Some(other) = other {
            let self_left = self.x - SAFE_GAP;
            let self_right = self.x + SAFE_GAP + CAR_WIDTH as i32;
            let self_top = self.y - SAFE_GAP;
            let self_bottom = self.y + SAFE_GAP + CAR_HEIGHT as i32;
    
            let other_left = other.x - SAFE_GAP;
            let other_right = other.x + SAFE_GAP + CAR_WIDTH as i32;
            let other_top = other.y - SAFE_GAP;
            let other_bottom = other.y + SAFE_GAP + CAR_HEIGHT as i32;
    
            // Check AABB collision
            return self_left < other_right
                && self_right > other_left
                && self_top < other_bottom
                && self_bottom > other_top;
        }
        false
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

    let mut vehicles: Vec<Vehicle> = Vec::new();
    //let mut all_vehicles: Vec<Vehicle> = Vec::new();
    use std::collections::HashSet;
    let mut pressed_keys = HashSet::new();

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
        
                Event::KeyDown { keycode: Some(k), repeat: false, .. } => {
                    if pressed_keys.insert(k) {
                        match k {
                            Keycode::Up => {
                                let mut car = Vehicle::new(Direction::South);
                                car.y += (CAR_HEIGHT + SAFE_GAP as u32) as i32;
                                vehicles.push(car);
                            }
                            Keycode::Down => {
                                let mut car = Vehicle::new(Direction::North);
                                car.y -= (CAR_HEIGHT + SAFE_GAP as u32) as i32;
                                vehicles.push(car);
                            }
                            Keycode::Left => {
                                let mut car = Vehicle::new(Direction::East);
                                car.x += (CAR_WIDTH + SAFE_GAP as u32) as i32;
                                vehicles.push(car);
                            }
                            Keycode::Right => {
                                let mut car = Vehicle::new(Direction::West);
                                car.x -= (CAR_WIDTH + SAFE_GAP as u32) as i32;
                                vehicles.push(car);
                            }
                            Keycode::R => {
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
                                    Direction::East => car.x += (CAR_WIDTH + SAFE_GAP as u32) as i32,
                                    Direction::West => car.x -= (CAR_WIDTH + SAFE_GAP as u32) as i32,
                                }
                                vehicles.push(car);
                            }
                            _ => {}
                        }
                    }
                }
        
                Event::KeyUp { keycode: Some(k), .. } => {
                    pressed_keys.remove(&k);
                }
        
                _ => {}
            }
        }
        
        let vehicles_snapshot = vehicles.clone();

        for i in 0..vehicles.len() {
            let (before, after) = vehicles.split_at_mut(i);
            let current = &mut after[0];
            let front = before.iter().rev().find(|v| v.direction == current.direction);
            
            current.update(front, &vehicles_snapshot);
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

    

        for v in &vehicles {
            v.draw(&mut canvas);
        }

        canvas.present();
        std::thread::sleep(Duration::from_millis(16));
       // println!("{}",vehicles.len());
    }

    Ok(())
}
