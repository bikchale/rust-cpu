mod cpu;
mod inputs;

use cpu::Cpu;
use crossterm::style::Color;
use std::fs;
use std::io::{self, Write};
use raylib::prelude::*;

fn main() -> std::io::Result<()> {
  // clock speed in hertz
  const CLOCK_SPEED: u64 = 100;
  let program_file: String;
  let (mut rl, thread) = raylib::init()
    .size(640, 480)
    .title("Hello, World")
    .build();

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
  let _raw_mode = inputs::RawMode::new().expect("Failed to enable raw mode");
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

  // execute instructions
  while cpu.step() && !rl.window_should_close() {
    // draw window
    let mut display = rl.begin_drawing(&thread);
    display.clear_background(raylib::prelude::Color::WHITE);
    display.draw_text("Hello, World", 12, 12, 20, raylib::prelude::Color::BLACK);

    // read inputs
    match inputs::read_key()? {
      Some(value) => cpu.ram[0] = value,
      None => print!("\r"),
    }

    print!("\x1B[2J\x1B[1;1H"); // clears screen
    println!(
      "0x0008: {}\r\n0x0009: {}\r\n0x000A: {}\r\n0x000B: {}\r\n0x000C: {}\r\n0x000D: {}\r\n0x000E: {}\r\n0x000F: {}\r",
      cpu.ram[0x8], cpu.ram[0x9], cpu.ram[0xA], cpu.ram[0xB],
      cpu.ram[0xC], cpu.ram[0xD], cpu.ram[0xE], cpu.ram[0xF]
    ); // prints outputs

    std::thread::sleep(std::time::Duration::from_millis(1000 / CLOCK_SPEED));
  }

  Ok(())
}

