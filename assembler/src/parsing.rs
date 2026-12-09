use std::fs;

#[derive(Debug)]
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
  OP(u16)
}

impl Data_loc {
    pub fn get_opcode(&self) -> Option<u16> {
        match self {
            Data_loc::OP(n) => Some(*n),
            _ => None
        }
    }
}

#[derive(Debug)]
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
    HLT,

    // assembler instructions
    //Vars,
    Org(u16),
    //End,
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
      "@SP"=> Data_loc::SP,
      "@PC"=> Data_loc::PC,
      _    => Data_loc::OP(s.parse::<u16>().expect(&format!("Invalid u16: {s}")))

    }
}

pub fn tokenize(filepath: &str) -> Vec<Instr> {
    let code_str = fs::read_to_string(filepath).expect("Failure reading file");
    let mut instrs_vec: Vec<Instr> = Vec::new();

    for line in code_str.lines() {
        // Strip comments and trim surrounding whitespace
        let clean_line = match line.find(';') {
            Some(index) => line[..index].trim(),
            None => line.trim(),
        };

        if clean_line.is_empty() {
            continue;
        }

        // Check if assembler instruction
        if clean_line.starts_with('.') {
            if let Some(inst) = clean_line.strip_prefix(".org ") {
                instrs_vec.push(Instr::Org(inst.parse().expect("fail")));
            }/* else if asm_instr == ".vars" {
                instrs_vec.push(Instr::Vars);
            } else if asm_instr == ".end" {
                instrs_vec.push(Instr::End);
            }*/
        } else {
            let tokens: Vec<&str> = clean_line.split_whitespace().collect();
            match tokens.as_slice() {
                ["NOP", ..] => instrs_vec.push(Instr::NOP),
                ["HLT", ..] => instrs_vec.push(Instr::HLT),
                ["SUM", rd, rs1, rs2] => instrs_vec.push(Instr::SUM(parse_u16(rd), parse_u16(rs1), parse_u16(rs2))),
                ["DIF", rd, rs1, rs2] => instrs_vec.push(Instr::DIF(parse_u16(rd), parse_u16(rs1), parse_u16(rs2))),
                ["NOT", rd, rs2]      => instrs_vec.push(Instr::NOT(parse_u16(rd), parse_u16(rs2))),
                ["SFT", rd, rs1, rs2] => instrs_vec.push(Instr::SFT(parse_u16(rd), parse_u16(rs1), parse_u16(rs2))),
                ["XOR", rd, rs1, rs2] => instrs_vec.push(Instr::XOR(parse_u16(rd), parse_u16(rs1), parse_u16(rs2))),
                ["AND", rd, rs1, rs2] => instrs_vec.push(Instr::AND(parse_u16(rd), parse_u16(rs1), parse_u16(rs2))),
                ["OOR", rd, rs1, rs2] => instrs_vec.push(Instr::OOR(parse_u16(rd), parse_u16(rs1), parse_u16(rs2))),
                ["LDR", rd, rs2]      => instrs_vec.push(Instr::LDR(parse_u16(rd), parse_u16(rs2))),
                ["STR", rd, rs2]      => instrs_vec.push(Instr::STR(parse_u16(rd), parse_u16(rs2))),
                ["JIQ", rd, rs1, rs2] => instrs_vec.push(Instr::JIQ(parse_u16(rd), parse_u16(rs1), parse_u16(rs2))),
                ["JLT", rd, rs1, rs2] => instrs_vec.push(Instr::JLT(parse_u16(rd), parse_u16(rs1), parse_u16(rs2))),
                ["SET", rd, rs2]      => instrs_vec.push(Instr::SET(parse_u16(rd), parse_u16(rs2))),
                _ => panic!("Invalid or unsupported instruction: {}", clean_line),
            }
        }
    }

    instrs_vec
}

