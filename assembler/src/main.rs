use std::env;
mod parsing;
use parsing::Data_loc;

fn bdl(loc: &Data_loc) -> &'static str {
  match loc {
    Data_loc::Z => "0",
    Data_loc::A => "1",
    Data_loc::B => "2",
    Data_loc::C => "3",
    Data_loc::D => "4",
    Data_loc::E => "5",
    Data_loc::F => "6",
    Data_loc::G => "7",
    Data_loc::H => "8",
    Data_loc::I => "9",
    Data_loc::J => "A",
    Data_loc::K => "B",
    Data_loc::L => "C",
    Data_loc::SP => "D",
    Data_loc::PC => "E",
    Data_loc::OP(_) => "F",
    Data_loc::Label(_) => unreachable!("Labels should already be resolved"),
  }
}

fn main() {
  let args: Vec<String> = env::args().collect();
  let path = &args[1];
  let tokens: Vec<parsing::Instr> = parsing::tokenize(path);

  // init code vector
  let mut compiled: String = "".to_string();

  // check whether assembler instructions
  for instr in tokens.iter() {
    match instr {
      parsing::Instr::Label(_) => unreachable!("Labels should already be resolved"),
      parsing::Instr::Org(addr) => {
        let current_byte_addr = u16::try_from((compiled.len() / 9) * 2).expect("fail");
        let ws_len = (*addr - current_byte_addr) / 2;
        for _ in 0..ws_len {
          compiled.push_str("00000000\n");
        }
      }

      parsing::Instr::NOP => compiled.push_str("00000000\n"),
      parsing::Instr::HLT => compiled.push_str("F0000000\n"),

      parsing::Instr::SUM(rd, rs1, rs2) => {
        if let Some(op) = Data_loc::get_opcode(rs1)
          .or(Data_loc::get_opcode(rs2))
          .or(Data_loc::get_opcode(rd))
        {
          compiled.push_str(&format!("1{}{}{}{:04X}\n", bdl(rd), bdl(rs1), bdl(rs2), op));
        } else {
          compiled.push_str(&format!("1{}{}{}0000\n", bdl(rd), bdl(rs1), bdl(rs2)));
        }
      }
      parsing::Instr::DIF(rd, rs1, rs2) => {
        if let Some(op) = Data_loc::get_opcode(rs1)
          .or(Data_loc::get_opcode(rs2))
          .or(Data_loc::get_opcode(rd))
        {
          compiled.push_str(&format!("2{}{}{}{:04X}\n", bdl(rd), bdl(rs1), bdl(rs2), op));
        } else {
          compiled.push_str(&format!("2{}{}{}0000\n", bdl(rd), bdl(rs1), bdl(rs2)));
        }
      }
      parsing::Instr::NOT(rd, rs2) => {
        if let Some(op) = Data_loc::get_opcode(rs2).or(Data_loc::get_opcode(rd)) {
          compiled.push_str(&format!("3{}0{}{:04X}\n", bdl(rd), bdl(rs2), op));
        } else {
          compiled.push_str(&format!("3{}0{}0000\n", bdl(rd), bdl(rs2)));
        }
      }
      parsing::Instr::SFT(rd, rs1, rs2) => {
        if let Some(op) = Data_loc::get_opcode(rs1)
          .or(Data_loc::get_opcode(rs2))
          .or(Data_loc::get_opcode(rd))
        {
          compiled.push_str(&format!("4{}{}{}{:04X}\n", bdl(rd), bdl(rs1), bdl(rs2), op));
        } else {
          compiled.push_str(&format!("4{}{}{}0000\n", bdl(rd), bdl(rs1), bdl(rs2)));
        }
      }
      parsing::Instr::XOR(rd, rs1, rs2) => {
        if let Some(op) = Data_loc::get_opcode(rs1)
          .or(Data_loc::get_opcode(rs2))
          .or(Data_loc::get_opcode(rd))
        {
          compiled.push_str(&format!("5{}{}{}{:04X}\n", bdl(rd), bdl(rs1), bdl(rs2), op));
        } else {
          compiled.push_str(&format!("5{}{}{}0000\n", bdl(rd), bdl(rs1), bdl(rs2)));
        }
      }
      parsing::Instr::AND(rd, rs1, rs2) => {
        if let Some(op) = Data_loc::get_opcode(rs1)
          .or(Data_loc::get_opcode(rs2))
          .or(Data_loc::get_opcode(rd))
        {
          compiled.push_str(&format!("6{}{}{}{:04X}\n", bdl(rd), bdl(rs1), bdl(rs2), op));
        } else {
          compiled.push_str(&format!("6{}{}{}0000\n", bdl(rd), bdl(rs1), bdl(rs2)));
        }
      }
      parsing::Instr::OOR(rd, rs1, rs2) => {
        if let Some(op) = Data_loc::get_opcode(rs1)
          .or(Data_loc::get_opcode(rs2))
          .or(Data_loc::get_opcode(rd))
        {
          compiled.push_str(&format!("7{}{}{}{:04X}\n", bdl(rd), bdl(rs1), bdl(rs2), op));
        } else {
          compiled.push_str(&format!("7{}{}{}0000\n", bdl(rd), bdl(rs1), bdl(rs2)));
        }
      }
      parsing::Instr::LDR(rd, rs2) => {
        if let Some(op) = Data_loc::get_opcode(rs2).or(Data_loc::get_opcode(rd)) {
          compiled.push_str(&format!("8{}0{}{:04X}\n", bdl(rd), bdl(rs2), op));
        } else {
          compiled.push_str(&format!("8{}0{}0000\n", bdl(rd), bdl(rs2)));
        }
      }
      parsing::Instr::STR(rd, rs2) => {
        if let Some(op) = Data_loc::get_opcode(rs2).or(Data_loc::get_opcode(rd)) {
          compiled.push_str(&format!("9{}0{}{:04X}\n", bdl(rd), bdl(rs2), op));
        } else {
          compiled.push_str(&format!("9{}0{}0000\n", bdl(rd), bdl(rs2)));
        }
      }
      parsing::Instr::JIQ(rd, rs1, rs2) => {
        if let Some(op) = Data_loc::get_opcode(rs1)
          .or(Data_loc::get_opcode(rs2))
          .or(Data_loc::get_opcode(rd))
        {
          compiled.push_str(&format!("A{}{}{}{:04X}\n", bdl(rd), bdl(rs1), bdl(rs2), op));
        } else {
          compiled.push_str(&format!("A{}{}{}0000\n", bdl(rd), bdl(rs1), bdl(rs2)));
        }
      }
      parsing::Instr::JLT(rd, rs1, rs2) => {
        if let Some(op) = Data_loc::get_opcode(rs1)
          .or(Data_loc::get_opcode(rs2))
          .or(Data_loc::get_opcode(rd))
        {
          compiled.push_str(&format!("B{}{}{}{:04X}\n", bdl(rd), bdl(rs1), bdl(rs2), op));
        } else {
          compiled.push_str(&format!("B{}{}{}0000\n", bdl(rd), bdl(rs1), bdl(rs2)));
        }
      }
      parsing::Instr::SET(rd, rs2) => {
        if let Some(op) = Data_loc::get_opcode(rs2).or(Data_loc::get_opcode(rd)) {
          compiled.push_str(&format!("C{}0{}{:04X}\n", bdl(rd), bdl(rs2), op));
        } else {
          compiled.push_str(&format!("C{}0{}0000\n", bdl(rd), bdl(rs2)));
        }
      }
      parsing::Instr::PSH(rs2) => {
        if let Some(op) = Data_loc::get_opcode(rs2) {
          compiled.push_str(&format!("D00F{:04X}\n", op));
        } else {
          compiled.push_str(&format!("D00{}0000\n", bdl(rs2)));
        }
      }
      parsing::Instr::POP(rd) => {
        compiled.push_str(&format!("E{}000000\n", bdl(rd)));
      }
    };
  }

  compiled.pop();
  println!("{}", compiled);
}
