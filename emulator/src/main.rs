mod cpu;

use cpu::Cpu;
use raylib::prelude::*;
use std::fs;
use std::io::{self, Write};

fn get_colour(id: u16) -> Color {
  match id {
    0x0 => Color {
      r: 0x00,
      g: 0x00,
      b: 0x00,
      a: 0xFF,
    },
    0x1 => Color {
      r: 0x1D,
      g: 0x2B,
      b: 0x53,
      a: 0xFF,
    },
    0x2 => Color {
      r: 0x7E,
      g: 0x25,
      b: 0x53,
      a: 0xFF,
    },
    0x3 => Color {
      r: 0x00,
      g: 0x87,
      b: 0x51,
      a: 0xFF,
    },
    0x4 => Color {
      r: 0xAB,
      g: 0x52,
      b: 0x36,
      a: 0xFF,
    },
    0x5 => Color {
      r: 0x5F,
      g: 0x57,
      b: 0x4F,
      a: 0xFF,
    },
    0x6 => Color {
      r: 0xC2,
      g: 0xC3,
      b: 0xC7,
      a: 0xFF,
    },
    0x7 => Color {
      r: 0xFF,
      g: 0xF1,
      b: 0xE8,
      a: 0xFF,
    },
    0x8 => Color {
      r: 0xFF,
      g: 0x00,
      b: 0x4D,
      a: 0xFF,
    },
    0x9 => Color {
      r: 0xFF,
      g: 0xA3,
      b: 0x00,
      a: 0xFF,
    },
    0xA => Color {
      r: 0xFF,
      g: 0xEC,
      b: 0x27,
      a: 0xFF,
    },
    0xB => Color {
      r: 0x00,
      g: 0xE4,
      b: 0x36,
      a: 0xFF,
    },
    0xC => Color {
      r: 0x29,
      g: 0xAD,
      b: 0xFF,
      a: 0xFF,
    },
    0xD => Color {
      r: 0x83,
      g: 0x76,
      b: 0x9C,
      a: 0xFF,
    },
    0xE => Color {
      r: 0xFF,
      g: 0x77,
      b: 0xA8,
      a: 0xFF,
    },
    0xF => Color {
      r: 0xFF,
      g: 0xCC,
      b: 0xAA,
      a: 0xFF,
    },
    _ => Color {
      r: 0x00,
      g: 0x00,
      b: 0x00,
      a: 0xFF,
    },
  }
}

fn main() -> std::io::Result<()> {
  // clock speed in hertz
  const CLOCK_SPEED: u64 = 10000;
  const KEYS: [KeyboardKey; 10] = [
    KeyboardKey::KEY_W,
    KeyboardKey::KEY_A,
    KeyboardKey::KEY_S,
    KeyboardKey::KEY_D,
    KeyboardKey::KEY_UP,
    KeyboardKey::KEY_DOWN,
    KeyboardKey::KEY_LEFT,
    KeyboardKey::KEY_RIGHT,
    KeyboardKey::KEY_Z,
    KeyboardKey::KEY_X,
  ];
  let program_file: String;

  // start command line
  loop {
    let mut cmd = String::new();
    print!("cmd> ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut cmd).expect("fda");

    // check for command
    if cmd.contains("run") {
      program_file = cmd.strip_prefix("run ").unwrap_or(&cmd).trim().to_string();
      break;
    }
  }

  let mut cpu = Cpu::new();

  // load program to RAM
  let code_string = fs::read_to_string(program_file).expect("Failure");
  let program: Vec<u16> = code_string
    .lines()
    .flat_map(|line| {
      let (left, right) = line.split_at(line.len() / 2);
      [
        u16::from_str_radix(left, 16).unwrap(),
        u16::from_str_radix(right, 16).unwrap(),
      ]
    })
    .collect();

  cpu.load_program(&program);
  let (mut rl, thread) = raylib::init()
    .size(256, 256)
    .title("Emulated Display")
    .build();

  // execute instructions
  while cpu.step() && !rl.window_should_close() {
    // draw window
    let mut display = rl.begin_drawing(&thread);
    display.clear_background(raylib::prelude::Color::BLACK);
    // draw screen
    for i in 0..256 {
      let pix_a = get_colour((cpu.ram[0xFF00 + i] >> 12) & 0xF);
      let pix_b = get_colour((cpu.ram[0xFF00 + i] >> 8) & 0xF);
      let pix_c = get_colour((cpu.ram[0xFF00 + i] >> 4) & 0xF);
      let pix_d = get_colour(cpu.ram[0xFF00 + i] & 0xF);

      // draw the four pixels to screen
      let x = i32::try_from(4 * (i % 8)).expect("fail");
      let y = i32::try_from(i / 8).expect("fail");

      display.draw_rectangle(8 * x, y * 8, 8, 8, pix_a);
      display.draw_rectangle(8 * x + 8, y * 8, 8, 8, pix_b);
      display.draw_rectangle(8 * x + 16, y * 8, 8, 8, pix_c);
      display.draw_rectangle(8 * x + 24, y * 8, 8, 8, pix_d);
    }

    // read inputs
    for i in 0..KEYS.len() {
      if display.is_key_down(KEYS[i]) {
        if cpu.ram[0] == 0 {
          cpu.ram[0] = u16::try_from(i).expect("not valid u16") + 1;
        } else {
          cpu.ram[1] = u16::try_from(i).expect("not valid u16") + 1;
        }
      }
    }

    print!("\x1B[2J\x1B[1;1H"); // clears screen
    println!(
      "0x0008: {}\r\n0x0009: {}\r\n0x000A: {}\r\n0x000B: {}\r\n0x000C: {}\r\n0x000D: {}\r\n0x000E: {}\r\n0x000F: {}\r",
      cpu.ram[0x8],
      cpu.ram[0x9],
      cpu.ram[0xA],
      cpu.ram[0xB],
      cpu.ram[0xC],
      cpu.ram[0xD],
      cpu.ram[0xE],
      cpu.ram[0xF]
    ); // prints outputs

    std::thread::sleep(std::time::Duration::from_millis(1000 / CLOCK_SPEED));
  }

  Ok(())
}
