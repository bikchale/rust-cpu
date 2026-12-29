use crate::lexer::TokenKind;
use crate::parser::{Expr, Function, Stmt, Type};
use std::collections::HashMap;

const REGS: [&str; 11] = [
  "@A", "@B", "@C", "@D", "@E", "@F", "@G", "@H", "@I", "@J", "@K",
];

#[derive(Clone)]
struct LocalVar {
  offset: i16,
  is_array: bool,
}

pub struct Codegen {
  out: String,
  data_section: String,
  label_id: usize,
  locals: HashMap<String, LocalVar>,
  next_local_offset: u16,
  current_fn_epilogue: String,
  reg_depth: usize,
  next_static_addr: u16,
}

impl Codegen {
  pub fn new() -> Self {
    Self {
      out: String::new(),
      data_section: String::new(),
      label_id: 0,
      locals: HashMap::new(),
      next_local_offset: 0,
      current_fn_epilogue: String::new(),
      reg_depth: 0,
      next_static_addr: 0xF000,
    }
  }

  fn new_label(&mut self, name: &str) -> String {
    let lbl = format!("{}_{}", name, self.label_id);
    self.label_id += 1;
    lbl
  }

  fn line(&mut self, s: &str) {
    self.out.push_str("  ");
    self.out.push_str(s);
    self.out.push('\n');
  }

  fn label(&mut self, s: &str) {
    self.out.push_str(s);
    self.out.push_str(":\n");
  }

  fn push(&mut self, reg: &str) {
    self.line(&format!("STR @SP {}", reg));
    self.line("SUM @SP @SP 1");
  }

  fn pop(&mut self, reg: &str) {
    self.line("DIF @SP @SP 1");
    self.line(&format!("LDR {} @SP", reg));
  }

  /// Allocates a temporary register, spilling to the stack only if @A..@K are all busy.
  fn with_temp<F: FnOnce(&mut Self, &str)>(&mut self, f: F) {
    if self.reg_depth < REGS.len() {
      let reg = REGS[self.reg_depth];
      self.reg_depth += 1;
      f(self, reg);
      self.reg_depth -= 1;
    } else {
      self.push("@K");
      f(self, "@K");
      self.pop("@K");
    }
  }

  pub fn generate(mut self, funcs: &[Function]) -> String {
    self.out.push_str(".org 16\n");
    self.line("SET @SP 65024"); // 0xFE00
    self.line("SET @L 65024");

    // Call main() and halt on return
    self.line("SET @A _program_end");
    self.push("@A");
    self.line("SET @PC main");
    self.label("_program_end");
    self.line("HLT");
    self.out.push('\n');

    for func in funcs {
      self.gen_function(func);
    }

    if !self.data_section.is_empty() {
      self.out.push_str("; --- String & Static Data ---\n");
      self.out.push_str(&self.data_section);
    }
    self.out
  }

  fn gen_function(&mut self, func: &Function) {
    self.locals.clear();
    self.next_local_offset = 0;
    self.reg_depth = 0;
    self.current_fn_epilogue = format!("_epilogue_{}", func.name);

    self.label(&func.name);
    self.push("@L");
    self.line("SET @L @SP");

    let n_params = func.params.len() as i16;
    for (i, param) in func.params.iter().enumerate() {
      let offset = -(n_params - i as i16 + 2);
      self.locals.insert(
        param.name.clone(),
        LocalVar {
          offset,
          is_array: false, // Array parameters decay to pointers in C
        },
      );
    }

    for stmt in &func.body {
      self.gen_stmt(stmt);
    }

    self.label(&self.current_fn_epilogue.clone());
    self.line("SET @SP @L");
    self.pop("@L");
    self.pop("@B");
    self.line("SET @PC @B");
    self.out.push('\n');
  }

  fn gen_stmt(&mut self, stmt: &Stmt) {
    match stmt {
      Stmt::VarDecl { ty, name, init } => {
        let offset = self.next_local_offset as i16;
        let (size, is_array) = match ty {
          Type::Array(_, len) => (*len as u16, true),
          _ => (1, false),
        };

        self.next_local_offset += size;
        self
          .locals
          .insert(name.clone(), LocalVar { offset, is_array });

        if is_array {
          self.line(&format!("SUM @SP @SP {}", size));
        } else if let Some(expr) = init {
          self.gen_expr(expr, "@A");
          self.push("@A");
        } else {
          self.push("@Z");
        }
      }

      Stmt::Expr(expr) => {
        self.gen_expr(expr, "@A");
      }

      Stmt::If {
        cond,
        then_branch,
        else_branch,
      } => {
        let else_lbl = self.new_label("else");
        let end_lbl = self.new_label("endif");

        self.gen_expr(cond, "@A");
        self.line(&format!("JIQ {} @A @Z", else_lbl));

        self.gen_stmt(then_branch);
        self.line(&format!("SET @PC {}", end_lbl));

        self.label(&else_lbl);
        if let Some(eb) = else_branch {
          self.gen_stmt(eb);
        }
        self.label(&end_lbl);
      }

      Stmt::While { cond, body } => {
        let start_lbl = self.new_label("while");
        let end_lbl = self.new_label("endwhile");

        self.label(&start_lbl);
        self.gen_expr(cond, "@A");
        self.line(&format!("JIQ {} @A @Z", end_lbl));

        self.gen_stmt(body);
        self.line(&format!("SET @PC {}", start_lbl));
        self.label(&end_lbl);
      }

      Stmt::For {
        init,
        cond,
        step,
        body,
      } => {
        let start_lbl = self.new_label("for");
        let end_lbl = self.new_label("endfor");

        if let Some(init_stmt) = init {
          self.gen_stmt(init_stmt);
        }

        self.label(&start_lbl);
        if let Some(cond_expr) = cond {
          self.gen_expr(cond_expr, "@A");
          self.line(&format!("JIQ {} @A @Z", end_lbl));
        }

        self.gen_stmt(body);

        if let Some(step_expr) = step {
          self.gen_expr(step_expr, "@A");
        }

        self.line(&format!("SET @PC {}", start_lbl));
        self.label(&end_lbl);
      }

      Stmt::Block(stmts) => {
        for s in stmts {
          self.gen_stmt(s);
        }
      }

      Stmt::Return(expr) => {
        if let Some(e) = expr {
          self.gen_expr(e, "@A"); // Return value always lives in @A
        }
        let epilogue = self.current_fn_epilogue.clone();
        self.line(&format!("SET @PC {}", epilogue));
      }

      _ => {}
    }
  }

  /// Computes the memory address of an lvalue (variable, *ptr, or base[idx]) directly into `dst`.
  fn gen_addr(&mut self, expr: &Expr, dst: &str) {
    match expr {
      Expr::Ident(name) => {
        let var = self
          .locals
          .get(name)
          .unwrap_or_else(|| panic!("Undefined variable: {}", name));
        if var.offset >= 0 {
          self.line(&format!("SUM {} @L {}", dst, var.offset));
        } else {
          self.line(&format!("DIF {} @L {}", dst, -var.offset));
        }
      }

      Expr::Unary {
        op: TokenKind::Star,
        expr: inner,
      } => {
        // Address of `*ptr` is the value of `ptr`
        self.gen_expr(inner, dst);
      }

      Expr::Index { target, index } => {
        // `target` evaluates to base address (whether `target` is a pointer or decayed array)
        self.gen_expr(target, dst);
        self.with_temp(|this, idx_reg| {
          this.gen_expr(index, idx_reg);
          this.line(&format!("SUM {} {} {}", dst, dst, idx_reg));
        });
      }

      _ => panic!("Cannot take address of expression: {:?}", expr),
    }
  }

  /// Evaluates `expr` and places its value directly into `dst`.
  fn gen_expr(&mut self, expr: &Expr, dst: &str) {
    // Reserve `dst` so nested sub-expressions won't clobber it
    let bumped = if self.reg_depth < REGS.len() && REGS[self.reg_depth] == dst {
      self.reg_depth += 1;
      true
    } else {
      false
    };

    match expr {
      Expr::Int(n) => {
        self.line(&format!("SET {} {}", dst, *n as u16));
      }

      Expr::Char(c) => {
        self.line(&format!("SET {} {}", dst, *c as u16));
      }

      Expr::String(s) => {
        // Place string data in static RAM starting at 0xF000 (61440), well below stack (0xFE00)
        let base_addr = self.next_static_addr;
        self.with_temp(|this, ptr_reg| {
          this.with_temp(|this, ch_reg| {
            this.line(&format!("SET {} {}", ptr_reg, base_addr));
            for ch in s.chars() {
              this.line(&format!("SET {} {}", ch_reg, ch as u16));
              this.line(&format!("STR {} {}", ptr_reg, ch_reg));
              this.line(&format!("SUM {} {} 1", ptr_reg, ptr_reg));
            }
            this.line(&format!("STR {} @Z", ptr_reg)); // Null terminator '\0'
          });
        });
        self.next_static_addr += (s.chars().count() as u16) + 1;
        self.line(&format!("SET {} {}", dst, base_addr));
      }

      Expr::Ident(name) => {
        let is_array = self
          .locals
          .get(name)
          .unwrap_or_else(|| panic!("Undefined variable: {}", name))
          .is_array;

        self.gen_addr(expr, dst);
        if !is_array {
          // Scalars & pointers load their value; arrays decay to their base address
          self.line(&format!("LDR {} {}", dst, dst));
        }
      }

      Expr::Unary {
        op: TokenKind::Amp,
        expr,
      } => {
        self.gen_addr(expr, dst);
      }

      Expr::Unary {
        op: TokenKind::Star,
        expr,
      } => {
        self.gen_expr(expr, dst);
        self.line(&format!("LDR {} {}", dst, dst));
      }

      Expr::Index { .. } => {
        self.gen_addr(expr, dst);
        self.line(&format!("LDR {} {}", dst, dst));
      }

      Expr::Unary {
        op: TokenKind::Minus,
        expr,
      } => {
        self.gen_expr(expr, dst);
        self.line(&format!("DIF {} @Z {}", dst, dst));
      }
      Expr::Unary {
        op: TokenKind::Tilde,
        expr,
      } => {
        self.gen_expr(expr, dst);
        self.line(&format!("NOT {} {}", dst, dst));
      }
      Expr::Unary {
        op: TokenKind::Bang,
        expr,
      } => {
        let t = self.new_label("not_true");
        let done = self.new_label("not_done");
        self.gen_expr(expr, dst);
        self.line(&format!("JIQ {} {} @Z", t, dst));
        self.line(&format!("SET {} @Z", dst));
        self.line(&format!("SET @PC {}", done));
        self.label(&t);
        self.line(&format!("SET {} 1", dst));
        self.label(&done);
      }
      Expr::Binary {
        op: TokenKind::Assign,
        left,
        right,
      } => {
        self.gen_addr(left, dst);
        self.with_temp(|this, val_reg| {
          this.gen_expr(right, val_reg);
          this.line(&format!("STR {} {}", dst, val_reg));
          this.line(&format!("SET {} {}", dst, val_reg));
        });
      }
      Expr::Binary { op, left, right } => {
        self.gen_expr(left, dst);
        self.with_temp(|this, rhs| {
          this.gen_expr(right, rhs);
          match op {
            TokenKind::Shl => {
              if let Expr::Int(n) = right.as_ref() {
                // Fast path: constant shift (e.g. `x << 3` -> 3 single-bit shifts)
                for _ in 0..(*n).min(16) {
                  this.line(&format!("SFT {} {} @Z", dst, dst));
                }
              } else {
                // Dynamic shift: `x << n`
                let loop_lbl = this.new_label("shl_loop");
                let done_lbl = this.new_label("shl_done");
                this.with_temp(|this, cnt| {
                  this.gen_expr(right, cnt);
                  this.with_temp(|this, one| {
                    this.line(&format!("SET {} 1", one));
                    this.label(&loop_lbl);
                    this.line(&format!("JIQ {} {} @Z", done_lbl, cnt));
                    this.line(&format!("SFT {} {} @Z", dst, dst));
                    this.line(&format!("DIF {} {} {}", cnt, cnt, one));
                    this.line(&format!("SET @PC {}", loop_lbl));
                    this.label(&done_lbl);
                  });
                });
              }
            }

            TokenKind::Shr => {
              if let Expr::Int(n) = right.as_ref() {
                // Fast path: constant shift (e.g. `x >> 4` -> 4 single-bit shifts)
                if *n > 0 {
                  this.with_temp(|this, one| {
                    this.line(&format!("SET {} 1", one));
                    for _ in 0..(*n).min(16) {
                      this.line(&format!("SFT {} {} {}", dst, dst, one));
                    }
                  });
                }
              } else {
                // Dynamic shift: `x >> n`
                let loop_lbl = this.new_label("shr_loop");
                let done_lbl = this.new_label("shr_done");
                this.with_temp(|this, cnt| {
                  this.gen_expr(right, cnt);
                  this.with_temp(|this, one| {
                    this.line(&format!("SET {} 1", one));
                    this.label(&loop_lbl);
                    this.line(&format!("JIQ {} {} @Z", done_lbl, cnt));
                    this.line(&format!("SFT {} {} {}", dst, dst, one));
                    this.line(&format!("DIF {} {} {}", cnt, cnt, one));
                    this.line(&format!("SET @PC {}", loop_lbl));
                    this.label(&done_lbl);
                  });
                });
              }
            }

            TokenKind::Plus => this.line(&format!("SUM {} {} {}", dst, dst, rhs)),
            TokenKind::Minus => this.line(&format!("DIF {} {} {}", dst, dst, rhs)),
            TokenKind::AndAnd | TokenKind::Amp => {
              this.line(&format!("AND {} {} {}", dst, dst, rhs))
            }
            TokenKind::OrOr | TokenKind::Pipe => this.line(&format!("OOR {} {} {}", dst, dst, rhs)),
            TokenKind::Caret => this.line(&format!("XOR {} {} {}", dst, dst, rhs)),
            TokenKind::Star => {
              let loop_lbl = this.new_label("mul_loop");
              let skip_lbl = this.new_label("mul_skip");
              let done_lbl = this.new_label("mul_done");
              this.with_temp(|this, acc| {
                this.with_temp(|this, mask| {
                  this.line(&format!("SET {} @Z", acc));
                  this.line(&format!("SET {} 1", mask));
                  this.label(&loop_lbl);
                  this.line(&format!("JIQ {} {} @Z", done_lbl, rhs));
                  this.with_temp(|this, tmp| {
                    this.line(&format!("AND {} {} {}", tmp, rhs, mask));
                    this.line(&format!("JIQ {} {} @Z", skip_lbl, tmp));
                  });
                  this.line(&format!("SUM {} {} {}", acc, acc, dst));
                  this.label(&skip_lbl);
                  this.line(&format!("SFT {} {} @Z", dst, dst));
                  this.line(&format!("SFT {} {} {}", rhs, rhs, mask));
                  this.line(&format!("SET @PC {}", loop_lbl));
                  this.label(&done_lbl);
                  this.line(&format!("SET {} {}", dst, acc));
                });
              });
            }
            TokenKind::Lt => this.gen_cmp(dst, rhs, "JLT", dst, rhs, true),
            TokenKind::Gt => this.gen_cmp(dst, rhs, "JLT", rhs, dst, true),
            TokenKind::Eq => this.gen_cmp(dst, rhs, "JIQ", dst, rhs, true),
            TokenKind::Ne => this.gen_cmp(dst, rhs, "JIQ", dst, rhs, false),
            _ => panic!("Operator not implemented yet: {:?}", op),
          }
        });
      }
      Expr::Call { callee, args } => {
        let Expr::Ident(fn_name) = callee.as_ref() else {
          panic!("Only direct function calls supported");
        };
        // Save any live registers currently in use by outer expressions
        let saved_count = self.reg_depth;
        for i in 0..saved_count {
          self.push(REGS[i]);
        }
        for arg in args {
          self.gen_expr(arg, "@A");
          self.push("@A");
        }
        let ret_lbl = self.new_label("call_ret");
        self.line(&format!("SET @A {}", ret_lbl));
        self.push("@A");
        self.line(&format!("SET @PC {}", fn_name));
        self.label(&ret_lbl);
        if !args.is_empty() {
          self.line(&format!("DIF @SP @SP {}", args.len()));
        }
        // Restore live registers in reverse order
        for i in (0..saved_count).rev() {
          self.pop(REGS[i]);
        }
        if dst != "@A" {
          self.line(&format!("SET {} @A", dst));
        }
      }
      _ => panic!("Expression not implemented yet: {:?}", expr),
    }
    if bumped {
      self.reg_depth -= 1;
    }
  }
  fn gen_cmp(&mut self, dst: &str, _rhs: &str, op: &str, a: &str, b: &str, true_on_jump: bool) {
    let t = self.new_label("cmp_t");
    let done = self.new_label("cmp_done");
    self.line(&format!("{} {} {} {}", op, t, a, b));
    self.line(&format!(
      "SET {} {}",
      dst,
      if true_on_jump { "@Z" } else { "1" }
    ));
    self.line(&format!("SET @PC {}", done));
    self.label(&t);
    self.line(&format!(
      "SET {} {}",
      dst,
      if true_on_jump { "1" } else { "@Z" }
    ));
    self.label(&done);
  }
}
