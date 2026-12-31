use crate::lexer::TokenKind::{self, Ident};
use crate::parser::{Expr, Function, Stmt, Type};
use std::collections::HashMap;
use std::fmt::format;

const REGS: [&str; 11] = [
  "@A", "@B", "@C", "@D", "@E", "@F", "@G", "@H", "@I", "@J", "@K",
];

pub struct Codegen {
  // output assembly
  out: String,
  // to make unique labels
  label_id: usize,
  // scopes variables
  scopes: Vec<HashMap<String, usize>>,
  // tracks next free slot above @L
  next_offset: usize,
  // tracks active loop labels
  break_labels: Vec<String>,
  continue_labels: Vec<String>,
}

impl Codegen {
  pub fn new() -> Codegen {
    Self {
      out: String::new(),
      label_id: 0,
      scopes: Vec::new(),
      next_offset: 0,
      break_labels: Vec::new(),
      continue_labels: Vec::new(),
    }
  }

  fn line(&mut self, s: &str) {
    self.out.push_str("  ");
    self.out.push_str(s);
    self.out.push('\n');
  }
  fn label(&mut self, name: &str) {
    self.out.push_str(name);
    self.out.push_str(":\n");
  }
  fn new_label(&mut self, prefix: &str) -> String {
    let lbl = format!("{}_{}", prefix, self.label_id);
    self.label_id += 1;
    lbl
  }

  /// pushes value of specified register onto the stack
  fn push(&mut self, reg: &str) {
    self.line(&format!("PSH {}", reg));
    //self.line("SUM @SP @SP 1");
  }

  /// pops & puts value into specified register
  fn pop(&mut self, reg: &str) {
    self.line(&format!("POP {}", reg));
    //self.line(&format!("LDR {} @SP", reg));
  }

  /// resolves variables
  fn resolve_var(&self, name: &str) -> usize {
    for scope in self.scopes.iter().rev() {
      if let Some(&offset) = scope.get(name) {
        return offset;
      }
    }
    panic!("Undefined variable: {}", name);
  }

  pub fn generate(mut self, funcs: &[Function]) -> String {
    self.out.push_str(".org 16\n");
    self.line("SET @SP 61184"); // inits stack pointer
    self.line("SET @L 61184"); // inits frame pointer

    // pushes program end to stack so program can end
    self.line("SET @A _program_end");
    self.push("@A");
    self.line("SET @PC main");
    self.label("_program_end");
    self.line("STR 15 @A"); // prints return value of main()
    self.line("HLT");
    self.out.push('\n');

    // generate assembly for functions
    for func in funcs {
      self.gen_function(func);
    }

    // return assembly
    self.out
  }

  fn gen_addr(&mut self, expr: &Expr) {
    match expr {
      Expr::Ident(name) => {
        let offset = self.resolve_var(name);
        self.line(&format!("SUM @A @L {}", offset));
        self.push("@A");
      } 

      Expr::Unary { op: TokenKind::Star, expr: inner } => {
        self.gen_expr(inner); // because *(&ptr) == ptr
      }

      Expr::Index { target, index } => {
        self.gen_expr(target);
        self.gen_expr(index); // eval both sides

        self.pop("@B"); // index
        self.pop("@A"); // base

        self.line("SUM @A @A @B");
        self.push("@A");
      }

      _ => panic!("Cannot take address of expression: {:#?}", expr)
    }
  }

  fn gen_function(&mut self, func: &Function) {
    self.next_offset = 0;
    self.scopes.clear();
    self.scopes.push(HashMap::new()); // fn scope
    self.break_labels.clear();
    self.continue_labels.clear();
    self.label(&func.name); // create new label
    self.push("@L"); // save old fn pointer to stack
    self.line("SET @L @SP"); // set frame pointer to next stack val

    for stmt in &func.body {
      self.gen_stmt(stmt, &func.name);
    }

    self.scopes.pop();

    self.label(&format!("_epilogue_{}", func.name));
    self.line("SET @SP @L"); // wipe local vars
    self.pop("@L"); // reset frame pointer
    self.pop("@B"); // set @B to return address
    self.line("SET @PC @B"); // go to return address
    self.out.push('\n');
  }

  fn gen_stmt(&mut self, stmt: &Stmt, fn_name: &str) {
    match stmt {
      Stmt::Return(expr) => {
        if let Some(e) = expr {
          self.gen_expr(e);
          self.pop("@A"); // return value goes into @A
        }
        // move to end of function
        self.line(&format!("SET @PC _epilogue_{}", fn_name));
      }

      Stmt::Break => {
        let target = self
          .break_labels
          .last()
          .expect("Break used outside of loop");
        self.line(&format!("SET @PC {}", target));
      }

      Stmt::Continue => {
        let target = self
          .continue_labels
          .last()
          .expect("Continue used outside of loop");
        self.line(&format!("SET @PC {}", target));
      }

      Stmt::If {
        cond,
        then_branch,
        else_branch,
      } => {
        self.gen_expr(cond);
        self.pop("@A");

        let false_label = self.new_label("false_label");
        let end_label = self.new_label("end_label");

        // jumps to false_label if cond == false
        self.line(&format!("JIQ {} @A @Z", false_label));
        // generates statements for then_branch
        self.gen_stmt(then_branch, fn_name);

        if let Some(e) = else_branch {
          // if there is an else branch
          // jump to else branch, creates false & end labels
          self.line(&format!("SET @PC {}", end_label));
          self.label(&false_label);
          self.gen_stmt(e, fn_name);
          self.label(&end_label);
        } else {
          self.label(&false_label);
        }
      }

      Stmt::Block(stmts) => {
        self.scopes.push(HashMap::new());
        for stmt in stmts {
          self.gen_stmt(stmt, fn_name);
        }
        self.scopes.pop();
      }

      Stmt::VarDecl { ty, name, init } => {
        let offset = self.next_offset;
        self.next_offset += 1;
        self
          .scopes
          .last_mut()
          .expect("No active scope")
          .insert(name.clone(), offset);

        if let Some(expr) = init {
          // generate expression
          self.gen_expr(expr);
        } else {
          // reserve the address
          self.line("SUM @SP @SP 1");
        }
      }

      Stmt::While { cond, body } => {
        let while_start = self.new_label("while_start");
        let while_end = self.new_label("while_end");

        self.break_labels.push(while_end.clone());
        self.continue_labels.push(while_start.clone());
        self.label(&while_start);
        self.gen_expr(cond);
        self.pop("@A"); // put condition value into @A
        //self.label(&while_true);
        self.line(&format!("JIQ {} @A @Z", while_end));
        self.gen_stmt(body, fn_name);
        self.line(&format!("SET @PC {}", while_start));
        self.label(&while_end);
        self.break_labels.pop();
        self.continue_labels.pop();
      }

      Stmt::Expr(expr) => {
        self.gen_expr(expr);
      }

      _ => todo!("Statement not implemented yet: {:?}", stmt),
    }
  }

  fn gen_expr(&mut self, expr: &Expr) {
    match expr {
      Expr::Int(n) => {
        self.line(&format!("SET @A {}", *n));
        self.push("@A");
      }
      Expr::Char(c) => {
        self.line(&format!("SET @A {}", *c as u16));
        self.push("@A");
      }

      Expr::Ident(s) => {
        let offset = self.resolve_var(s);
        self.line(&format!("SUM @B @L {}", offset)); // @B = address
        self.line("LDR @A @B"); // @A = value
        self.push("@A");
      }

      // binary expressions
      Expr::Binary { op, left, right } => {
        if let TokenKind::Assign = op {
          self.gen_expr(right); // get value of right
          self.gen_addr(left);  // get ram address of left
          self.pop("@A");       // @A = destination address
          self.pop("@B");       // @B = value to store
          self.line("STR @A @B");
          self.push("@B");      // assignment evaluates to the assigned value
          return;
        }


        self.gen_expr(left);
        self.gen_expr(right);
        self.pop("@B");
        self.pop("@A");

        match op {
          TokenKind::Lt => {
            self.gen_cmp(TokenKind::Lt);
          }
          TokenKind::Gt => {
            self.gen_cmp(TokenKind::Gt);
          }
          TokenKind::Plus => {
            self.line("SUM @A @A @B");
            self.push("@A");
          }
          _ => todo!("Operation not implemented yet: {:#?}", op),
        }
      }

      // unary
      Expr::Unary { op, expr } => match op {
        TokenKind::Amp => {
          self.gen_addr(expr);
        }

        TokenKind::Star => {
          self.gen_expr(expr);
          self.pop("@B"); // address
          self.line("LDR @A @B"); // put value from ram[@B] => @A
          self.push("@A");
        }

        _ => todo!("Unary op: {:?}", op),
      }

      Expr::Index { target, index } => {
        self.gen_addr(expr); // target + index
        self.pop("@B"); // put addr into @B
        self.line("LDR @A @B");
        self.push("@A");

      }
      _ => todo!("Expression not implemented yet: {:?}", expr),
    }
  }

  fn gen_cmp(&mut self, op: TokenKind) {
    match op {
      TokenKind::Lt => {
        let true_label = self.new_label("less_than");
        let end_label = self.new_label("end_cmp");
        self.line(&format!("JLT {} @A @B", true_label));
        self.line("SET @A 0"); // push 0 to stack for expr
        self.line(&format!("SET @PC {}", end_label));

        self.label(&true_label);
        self.line("SET @A 1"); // push 1 to stack for expr
        self.label(&end_label);
        self.push("@A");
      }
      TokenKind::Gt => {
        let true_label = self.new_label("less_than");
        let end_label = self.new_label("end_cmp");
        self.line(&format!("JLT {} @B @A", true_label));
        self.line("SET @A 0"); // push 0 to stack for expr
        self.line(&format!("SET @PC {}", end_label));

        self.label(&true_label);
        self.line("SET @A 1"); // push 1 to stack for expr
        self.label(&end_label);
        self.push("@A");
      }
      _ => todo!("Operation not implemented yet: {:#?}", op),
    }
  }
}
