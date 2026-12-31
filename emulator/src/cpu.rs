pub struct Cpu {
  pub ram: [u16; 65536],
  pub data_locs: [u16; 16], // all registers + operand
}

impl Cpu {
  pub fn new() -> Self {
    let mut data_locs = [0x0000; 16];
    data_locs[13] = 0xFE00; // stack pointer
    data_locs[14] = 0x0010; // program counter

    Self {
      ram: [0x0000; 65536],
      data_locs,
    }
  }

  pub fn load_program(&mut self, program: &[u16]) {
    for (writer, i) in (0..).zip(program.iter()) {
      self.ram[writer] = *i;
    }
  }

  fn parse(inst: u32) -> (usize, usize, usize, usize, u16) {
    let opcode = ((inst >> 28) & 0xF) as usize;
    let rd = ((inst >> 24) & 0xF) as usize;
    let rs1 = ((inst >> 20) & 0xF) as usize;
    let rs2 = ((inst >> 16) & 0xF) as usize;
    let operand = (inst & 0xFFFF) as u16;

    (opcode, rd, rs1, rs2, operand)
  }

  /// Executes one instruction. Returns `false` when the halt opcode (0xF) runs.
  pub fn step(&mut self) -> bool {
    let pc = usize::from(self.data_locs[14]);
    let instr = (u32::from(self.ram[pc]) << 16) | u32::from(self.ram[pc + 1]);

    let (opcode, rd, rs1, rs2, oprnd) = Self::parse(instr);
    self.data_locs[14] += 2;
    self.data_locs[15] = oprnd; // updates operand value

    match (opcode, rd, rs1, rs2, oprnd) {
      (0x0, _, _, _, _) => println!(),

      (0x1, rd, rs1, rs2, _) => {
        self.data_locs[rd] = self.data_locs[rs1].wrapping_add(self.data_locs[rs2]);
      }

      (0x2, rd, rs1, rs2, _) => {
        self.data_locs[rd] = self.data_locs[rs1].wrapping_sub(self.data_locs[rs2]);
      }

      (0x3, rd, _, rs2, _) => {
        self.data_locs[rd] = !self.data_locs[rs2];
      }

      (0x4, rd, rs1, rs2, _) => {
        if rs2 == 0 {
          self.data_locs[rd] = self.data_locs[rs1] << 1;
        } else {
          self.data_locs[rd] = self.data_locs[rs1] >> 1;
        }
      }

      (0x5, rd, rs1, rs2, _) => {
        self.data_locs[rd] = self.data_locs[rs1] ^ self.data_locs[rs2];
      }

      (0x6, rd, rs1, rs2, _) => {
        self.data_locs[rd] = self.data_locs[rs1] & self.data_locs[rs2];
      }

      (0x7, rd, rs1, rs2, _) => {
        self.data_locs[rd] = self.data_locs[rs1] | self.data_locs[rs2];
      }

      (0x8, rd, _, rs2, _) => {
        self.data_locs[rd] = self.ram[self.data_locs[rs2] as usize];
      }

      (0x9, rd, _, rs2, _) => {
        self.ram[self.data_locs[rd] as usize] = self.data_locs[rs2];
      }

      (0xA, rd, rs1, rs2, _) => {
        if self.data_locs[rs1] == self.data_locs[rs2] {
          self.data_locs[14] = self.data_locs[rd];
        }
      }

      (0xB, rd, rs1, rs2, _) => {
        if self.data_locs[rs1] < self.data_locs[rs2] {
          self.data_locs[14] = self.data_locs[rd];
        }
      }

      (0xC, rd, _, rs2, _) => {
        self.data_locs[rd] = self.data_locs[rs2];
      }

      (0xD, _, _, rs2, _) => {
        self.ram[self.data_locs[13] as usize] = self.data_locs[rs2];
        self.data_locs[13] += 1;
      }

      (0xE, rd, _, _, _) => {
        self.data_locs[13] -= 1;
        self.data_locs[rd] = self.ram[self.data_locs[13] as usize];
      }

      (0xF, _, _, _, _) => return false,

      _ => {
        println!("goofy ahh");
      }
    }

    true
  }
}
