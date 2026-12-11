use minifb::{Key::H, *};

const WIDTH: usize = 1200;
const HEIGHT: usize = 800;

fn rgb(r: u8, g: u8, b:u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

fn rand(state: &mut i32) -> i32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;

    *state
}

fn main() {
    let mut state = 67676767;
    let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];
    let mut window = Window::new("test", WIDTH, HEIGHT, WindowOptions::default()).unwrap();
    window.set_target_fps(60);

    while window.is_open() {
        for i in 0..buffer.len() {
            let x: u8 = (rand(&mut state) as u8 % 2) * 255;
            buffer[i] = rgb(x, x, x);
        }


        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }
}
