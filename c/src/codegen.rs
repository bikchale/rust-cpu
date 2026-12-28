use std::collections::HashMap;
use crate::lexer::TokenKind;
use crate::parser::{Expr, Function, Stmt};

pub struct Codegen {
    out: String,
    label_id: usize,
    locals: HashMap<String, i16>,
    next_local_offset: u16,
    current_fn_epilogue: String,
}

impl Codegen {
    pub fn new() -> Self {
        Self {
            out: String::new(),
            label_id: 0,
            locals: HashMap::new(),
            next_local_offset: 0xFE00, // 65024
            current_fn_epilogue: String::new(),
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

    pub fn generate(mut self, funcs: &[Function]) -> String {
        self.out.push_str(".org 16\n");
        self.line("SET @SP 65024");
        self.line("SET @L 65024");

        // Call main() and halt when it returns
        self.line("SET @A _program_end");
        self.push("@A");
        self.line("SET @PC main");
        self.label("_program_end");
        self.line("HLT");
        self.out.push('\n');

        for func in funcs {
            self.gen_function(func);
        }
        self.out
    }

    fn gen_function(&mut self, func: &Function) {
        self.locals.clear();
        self.next_local_offset = 0;
        self.current_fn_epilogue = format!("_epilogue_{}", func.name);

        self.label(&func.name);
        self.push("@L");
        self.line("SET @L @SP");

        let n_params = func.params.len() as i16;
        for (i, param) in func.params.iter().enumerate() {
            let offset = -(n_params - i as i16 + 2);
            self.locals.insert(param.name.clone(), offset);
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
            Stmt::VarDecl { name, init, .. } => {
                let offset = self.next_local_offset;
                self.next_local_offset += 1;
                self.locals.insert(name.clone(), offset as i16);

                if let Some(expr) = init {
                    self.gen_expr(expr);
                } else {
                    self.push("@Z");
                }
            }



            Stmt::Expr(expr) => {
                self.gen_expr(expr);
                self.pop("@A");
            }

            Stmt::If { cond, then_branch, else_branch } => {
                let else_lbl = self.new_label("else");
                let end_lbl = self.new_label("endif");

                self.gen_expr(cond);
                self.pop("@A");
                // Only ONE immediate (`else_lbl`) because zero is `@Z`!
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
                self.gen_expr(cond);
                self.pop("@A");
                // Only ONE immediate (`end_lbl`) because zero is `@Z`!
                self.line(&format!("JIQ {} @A @Z", end_lbl));

                self.gen_stmt(body);
                self.line(&format!("SET @PC {}", start_lbl));
                self.label(&end_lbl);
            }
            Stmt::For { init, cond, step, body } => {
                let start_lbl = self.new_label("for");
                let end_lbl = self.new_label("endfor");

                if let Some(init_stmt) = init {
                    self.gen_stmt(init_stmt);
                }

                self.label(&start_lbl);
                if let Some(cond_expr) = cond {
                    self.gen_expr(cond_expr);
                    self.pop("@A");
                    self.line(&format!("JIQ {} @A @Z", end_lbl));
                }

                self.gen_stmt(body);

                if let Some(step_expr) = step {
                    self.gen_expr(step_expr);
                    self.pop("@A"); // Discard step expression result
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
                    self.gen_expr(e);
                    self.pop("@A");
                }
                let epilogue = self.current_fn_epilogue.clone();
                self.line(&format!("SET @PC {}", epilogue));
            }

            _ => {}
        }
    }

    fn gen_addr(&mut self, expr: &Expr) {
        match expr {
            Expr::Ident(name) => {
                let offset = *self.locals.get(name)
                    .unwrap_or_else(|| panic!("Undefined variable: {}", name));
                if offset >= 0 {
                    self.line(&format!("SUM @A @L {}", offset));
                } else {
                    self.line(&format!("DIF @A @L {}", -offset));
                }
                self.push("@A");
            }

            Expr::Unary { op: TokenKind::Star, expr: inner } => {
                self.gen_expr(inner);
            }
            Expr::Index { target, index } => {
                self.gen_expr(target);
                self.gen_expr(index);
                self.pop("@B");
                self.pop("@A");
                self.line("SUM @A @A @B");
                self.push("@A");
            }
            _ => panic!("Cannot take address of expression: {:?}", expr),
        }
    }

    fn gen_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Int(n) => {
                self.line(&format!("SET @A {}", n));
                self.push("@A");
            }

            Expr::Char(c) => {
                self.line(&format!("SET @A {}", *c as u16));
                self.push("@A");
            }

            Expr::Ident(_) => {
                self.gen_addr(expr);
                self.pop("@A");
                self.line("LDR @A @A");
                self.push("@A");
            }

            Expr::Unary { op: TokenKind::Amp, expr } => {
                self.gen_addr(expr);
            }

            Expr::Unary { op: TokenKind::Star, expr } => {
                self.gen_expr(expr);
                self.pop("@A");
                self.line("LDR @A @A");
                self.push("@A");
            }

            Expr::Index { .. } => {
                self.gen_addr(expr);
                self.pop("@A");
                self.line("LDR @A @A");
                self.push("@A");
            }

            Expr::Unary { op: TokenKind::Minus, expr } => {
                self.gen_expr(expr);
                self.pop("@A");
                self.line("DIF @A @Z @A"); // 0 - @A using @Z
                self.push("@A");
            }

            Expr::Unary { op: TokenKind::Tilde, expr } => {
                self.gen_expr(expr);
                self.pop("@A");
                self.line("NOT @A @A");
                self.push("@A");
            }

            Expr::Binary { op: TokenKind::Assign, left, right } => {
                self.gen_addr(left);
                self.gen_expr(right);
                self.pop("@B");
                self.pop("@A");
                self.line("STR @A @B");
                self.push("@B");
            }

            Expr::Binary { op, left, right } => {
                self.gen_expr(left);
                self.gen_expr(right);
                self.pop("@B");
                self.pop("@A");

                match op {
                    TokenKind::Plus  => self.line("SUM @A @A @B"),
                    TokenKind::Minus => self.line("DIF @A @A @B"),
                    TokenKind::AndAnd   => self.line("AND @A @A @B"),
                    TokenKind::Pipe  => self.line("OOR @A @A @B"),
                    TokenKind::Caret => self.line("XOR @A @A @B"),
                    TokenKind::Star  => {
                        let loop_lbl = self.new_label("mul_loop");
                        let skip_lbl = self.new_label("mul_skip");
                        let done_lbl = self.new_label("mul_done");

                        self.line("SET @C @Z");
                        self.line("SET @D 1");
                        self.label(&loop_lbl);
                        self.line(&format!("JIQ {} @B @Z", done_lbl));
                        self.line("AND @E @B @D");
                        self.line(&format!("JIQ {} @E @Z", skip_lbl));
                        self.line("SUM @C @C @A");
                        self.label(&skip_lbl);
                        self.line("SFT @A @A @Z"); // @Z = 0 -> shift left
                        self.line("SFT @B @B @D"); // @D = 1 -> shift right
                        self.line(&format!("SET @PC {}", loop_lbl));
                        self.label(&done_lbl);
                        self.line("SET @A @C");
                    }
                    TokenKind::Lt => {
                        let t = self.new_label("lt_true");
                        let done = self.new_label("lt_done");
                        self.line(&format!("JLT {} @A @B", t));
                        self.line("SET @A @Z");
                        self.line(&format!("SET @PC {}", done));
                        self.label(&t);
                        self.line("SET @A 1");
                        self.label(&done);
                    }
                    TokenKind::Eq => {
                        let t = self.new_label("eq_true");
                        let done = self.new_label("eq_done");
                        self.line(&format!("JIQ {} @A @B", t));
                        self.line("SET @A @Z");
                        self.line(&format!("SET @PC {}", done));
                        self.label(&t);
                        self.line("SET @A 1");
                        self.label(&done);
                    }
                    TokenKind::Ne => {
                        let t = self.new_label("ne_true");
                        let done = self.new_label("ne_done");
                        self.line(&format!("JIQ {} @A @B", t));
                        self.line("SET @A 1"); // Not equal -> 1
                        self.line(&format!("SET @PC {}", done));
                        self.label(&t);
                        self.line("SET @A @Z"); // Equal -> 0
                        self.label(&done);
                    }
                    TokenKind::Gt => {
                        let t = self.new_label("gt_true");
                        let done = self.new_label("gt_done");
                        self.line(&format!("JLT {} @B @A", t)); // a > b is just b < a!
                        self.line("SET @A @Z");
                        self.line(&format!("SET @PC {}", done));
                        self.label(&t);
                        self.line("SET @A 1");
                        self.label(&done);
                    }

                    _ => panic!("Operator not implemented yet: {:?}", op),
                }
                self.push("@A");
            }

            Expr::Call { callee, args } => {
                let Expr::Ident(fn_name) = callee.as_ref() else {
                    panic!("Only direct function calls supported");
                };

                for arg in args {
                    self.gen_expr(arg);
                }

                let ret_lbl = self.new_label("call_ret");
                self.line(&format!("SET @A {}", ret_lbl));
                self.push("@A");
                self.line(&format!("SET @PC {}", fn_name));

                self.label(&ret_lbl);

                if !args.is_empty() {
                    self.line(&format!("DIF @SP @SP {}", args.len()));
                }
                self.push("@A");
            }


            _ => panic!("Expression not implemented yet: {:?}", expr),
        }
    }
}

