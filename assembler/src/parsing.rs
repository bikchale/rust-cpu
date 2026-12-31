use std::collections::HashMap;
use std::fs;

#[derive(Debug, Clone)]
pub enum Data_loc {
  Z,
  A,
  B,
  C,
  D,
  E,
  F,
  G,
  H,
  I,
  J,
  K,
  L,
  SP,
  PC,
  OP(u16),
  Label(String),
}

impl Data_loc {
  pub fn get_opcode(&self) -> Option<u16> {
    match self {
      Data_loc::OP(n) => Some(*n),
      _ => None,
    }
  }
}

#[derive(Debug, Clone)]
pub enum Instr {
  // arguments: (rd, rs1, rs2)
  NOP,
  SUM(Data_loc, Data_loc, Data_loc),
  DIF(Data_loc, Data_loc, Data_loc),
  NOT(Data_loc, Data_loc),
  SFT(Data_loc, Data_loc, Data_loc),
  XOR(Data_loc, Data_loc, Data_loc),
  AND(Data_loc, Data_loc, Data_loc),
  OOR(Data_loc, Data_loc, Data_loc),
  LDR(Data_loc, Data_loc),
  STR(Data_loc, Data_loc),
  JIQ(Data_loc, Data_loc, Data_loc),
  JLT(Data_loc, Data_loc, Data_loc),
  SET(Data_loc, Data_loc),

  PSH(Data_loc),
  POP(Data_loc),
  HLT,

  // assembler instructions & labels
  //Vars,
  Org(u16),
  //End,
  Label(String),
}

fn parse_u16(s: &str) -> Data_loc {
  match s {
    "@Z" => Data_loc::Z,
    "@A" => Data_loc::A,
    "@B" => Data_loc::B,
    "@C" => Data_loc::C,
    "@D" => Data_loc::D,
    "@E" => Data_loc::E,
    "@F" => Data_loc::F,
    "@G" => Data_loc::G,
    "@H" => Data_loc::H,
    "@I" => Data_loc::I,
    "@J" => Data_loc::J,
    "@K" => Data_loc::K,
    "@L" => Data_loc::L,
    "@SP" => Data_loc::SP,
    "@PC" => Data_loc::PC,
    _ => {
      if let Ok(num) = s.parse::<u16>() {
        Data_loc::OP(num)
      } else {
        Data_loc::Label(s.to_string())
      }
    }
  }
}

pub fn tokenize(filepath: &str) -> Vec<Instr> {
  let code_str = fs::read_to_string(filepath).expect("Failure reading file");
  let mut instrs_vec: Vec<Instr> = Vec::new();

  for line in code_str.lines() {
    // Strip comments and trim surrounding whitespace
    let mut clean_line = match line.find(';') {
      Some(index) => line[..index].trim(),
      None => line.trim(),
    };

    if clean_line.is_empty() {
      continue;
    }

    // Check for label definition (standalone `loop:` or inline `loop: NOP`)
    if let Some(colon_idx) = clean_line.find(':') {
      let label_name = clean_line[..colon_idx].trim();
      assert!(!label_name.is_empty(), "Empty label name");
      instrs_vec.push(Instr::Label(label_name.to_string()));

      clean_line = clean_line[colon_idx + 1..].trim();
      if clean_line.is_empty() {
        continue;
      }
    }

    // Check if assembler instruction
    if clean_line.starts_with('.') {
      if let Some(inst) = clean_line.strip_prefix(".org ") {
        instrs_vec.push(Instr::Org(inst.trim().parse().expect("fail")));
      }
    } else {
      let tokens: Vec<&str> = clean_line.split_whitespace().collect();
      match tokens.as_slice() {
        ["NOP", ..] => instrs_vec.push(Instr::NOP),
        ["HLT", ..] => instrs_vec.push(Instr::HLT),
        ["SUM", rd, rs1, rs2] => {
          instrs_vec.push(Instr::SUM(parse_u16(rd), parse_u16(rs1), parse_u16(rs2)))
        }
        ["DIF", rd, rs1, rs2] => {
          instrs_vec.push(Instr::DIF(parse_u16(rd), parse_u16(rs1), parse_u16(rs2)))
        }
        ["NOT", rd, rs2] => instrs_vec.push(Instr::NOT(parse_u16(rd), parse_u16(rs2))),
        ["SFT", rd, rs1, rs2] => {
          instrs_vec.push(Instr::SFT(parse_u16(rd), parse_u16(rs1), parse_u16(rs2)))
        }
        ["XOR", rd, rs1, rs2] => {
          instrs_vec.push(Instr::XOR(parse_u16(rd), parse_u16(rs1), parse_u16(rs2)))
        }
        ["AND", rd, rs1, rs2] => {
          instrs_vec.push(Instr::AND(parse_u16(rd), parse_u16(rs1), parse_u16(rs2)))
        }
        ["OOR", rd, rs1, rs2] => {
          instrs_vec.push(Instr::OOR(parse_u16(rd), parse_u16(rs1), parse_u16(rs2)))
        }
        ["LDR", rd, rs2] => instrs_vec.push(Instr::LDR(parse_u16(rd), parse_u16(rs2))),
        ["STR", rd, rs2] => instrs_vec.push(Instr::STR(parse_u16(rd), parse_u16(rs2))),
        ["JIQ", rd, rs1, rs2] => {
          instrs_vec.push(Instr::JIQ(parse_u16(rd), parse_u16(rs1), parse_u16(rs2)))
        }
        ["JLT", rd, rs1, rs2] => {
          instrs_vec.push(Instr::JLT(parse_u16(rd), parse_u16(rs1), parse_u16(rs2)))
        }
        ["SET", rd, rs2] => instrs_vec.push(Instr::SET(parse_u16(rd), parse_u16(rs2))),
        ["PSH", rs2] => instrs_vec.push(Instr::PSH(parse_u16(rs2))),
        ["POP", rd] => instrs_vec.push(Instr::POP(parse_u16(rd))),
        _ => panic!("Invalid or unsupported instruction: {}", clean_line),
      }
    }
  }

  resolve_labels(instrs_vec)
}

fn resolve_labels(instrs: Vec<Instr>) -> Vec<Instr> {
  let mut symbols: HashMap<String, u16> = HashMap::new();
  let mut current_addr: u16 = 0;

  // pass 1: track label addresses
  for instr in &instrs {
    match instr {
      Instr::Org(addr) => {
        current_addr = *addr;
      }
      Instr::Label(name) => {
        if symbols.insert(name.clone(), current_addr).is_some() {
          panic!("Duplicate label defined: {}", name);
        }
      }
      _ => {
        current_addr += 2;
      }
    }
  }

  // pass 2: actually resolve labels
  let resolve_loc = |loc: Data_loc| -> Data_loc {
    match loc {
      Data_loc::Label(name) => {
        let addr = symbols
          .get(&name)
          .unwrap_or_else(|| panic!("Undefined label: {}", name));
        Data_loc::OP(*addr)
      }
      other => other,
    }
  };

  instrs
    .into_iter()
    .filter_map(|instr| match instr {
      Instr::Label(_) => None,
      Instr::SUM(a, b, c) => Some(Instr::SUM(resolve_loc(a), resolve_loc(b), resolve_loc(c))),
      Instr::DIF(a, b, c) => Some(Instr::DIF(resolve_loc(a), resolve_loc(b), resolve_loc(c))),
      Instr::NOT(a, b) => Some(Instr::NOT(resolve_loc(a), resolve_loc(b))),
      Instr::SFT(a, b, c) => Some(Instr::SFT(resolve_loc(a), resolve_loc(b), resolve_loc(c))),
      Instr::XOR(a, b, c) => Some(Instr::XOR(resolve_loc(a), resolve_loc(b), resolve_loc(c))),
      Instr::AND(a, b, c) => Some(Instr::AND(resolve_loc(a), resolve_loc(b), resolve_loc(c))),
      Instr::OOR(a, b, c) => Some(Instr::OOR(resolve_loc(a), resolve_loc(b), resolve_loc(c))),
      Instr::LDR(a, b) => Some(Instr::LDR(resolve_loc(a), resolve_loc(b))),
      Instr::STR(a, b) => Some(Instr::STR(resolve_loc(a), resolve_loc(b))),
      Instr::JIQ(a, b, c) => Some(Instr::JIQ(resolve_loc(a), resolve_loc(b), resolve_loc(c))),
      Instr::JLT(a, b, c) => Some(Instr::JLT(resolve_loc(a), resolve_loc(b), resolve_loc(c))),
      Instr::SET(a, b) => Some(Instr::SET(resolve_loc(a), resolve_loc(b))),
      Instr::PSH(a) => Some(Instr::PSH(resolve_loc(a))),
      Instr::POP(a) => Some(Instr::POP(resolve_loc(a))),
      other => Some(other),
    })
    .collect()
}
