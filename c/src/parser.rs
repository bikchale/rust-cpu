use crate::lexer::{Token, TokenKind};

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    Char,
    Void,
    Float,
    Double,
    Pointer(Box<Type>),
    Array(Box<Type>, usize),
}

#[derive(Debug, Clone)]
pub enum Stmt { // statement
    VarDecl {
        ty: Type,
        name: String,
        init: Option<Expr>,
    },
    Expr(Expr),
    Return(Option<Expr>),
    If {
        cond: Expr,
        then_branch: Box<Stmt>,
        else_branch: Option<Box<Stmt>>,
    },
    While {
        cond: Expr,
        body: Box<Stmt>,
    },
    For {
        init: Option<Box<Stmt>>,
        cond: Option<Expr>,
        step: Option<Expr>,
        body: Box<Stmt>,
    },
    Break,
    Continue,
    Block(Vec<Stmt>),
}

#[derive(Debug, Clone)]
pub struct Param {
    pub ty: Type,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct Function {
    pub return_type: Type,
    pub name: String,
    pub params: Vec<Param>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Int(i64),
    Float(f64),
    String(String),
    Char(char),
    Ident(String),
    Unary { op: TokenKind, expr: Box<Expr> },
    Binary { op: TokenKind, left: Box<Expr>, right: Box<Expr> },
    Call { callee: Box<Expr>, args: Vec<Expr> },
    Index { target: Box<Expr>, index: Box<Expr> },
}

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    /// Entry point: parse an entire C file into a list of functions
    pub fn parse_program(&mut self) -> Result<Vec<Function>, String> {
        let mut funcs = Vec::new();
        while *self.peek() != TokenKind::Eof {
            funcs.push(self.parse_function()?);
        }
        Ok(funcs)
    }

    fn expect(&mut self, expected: TokenKind) -> Result<Token, String> {
        let tok = self.next();
        if tok.kind == expected {
            Ok(tok)
        } else {
            Err(format!("Line {}: expected {:?}, found {:?}", tok.line, expected, tok.kind))
        }
    }

    fn expect_ident(&mut self) -> Result<String, String> {
        let tok = self.next();
        match tok.kind {
            TokenKind::Ident(name) => Ok(name),
            other => Err(format!("Line {}: expected identifier, found {:?}", tok.line, other)),
        }
    }

    /// Parses a base type plus any trailing `*` pointer stars (e.g., `int`, `char **`)
    fn parse_type(&mut self) -> Result<Type, String> {
        let tok = self.next();
        let mut ty = match tok.kind {
            TokenKind::Int => Type::Int,
            TokenKind::Char => Type::Char,
            TokenKind::Void => Type::Void,
            TokenKind::Float => Type::Float,
            TokenKind::Double => Type::Double,
            other => return Err(format!("Line {}: expected type, found {:?}", tok.line, other)),
        };

        while *self.peek() == TokenKind::Star {
            self.next();
            ty = Type::Pointer(Box::new(ty));
        }
        Ok(ty)
    }

    fn is_type_start(&self) -> bool {
        matches!(
            self.peek(),
            TokenKind::Int | TokenKind::Char | TokenKind::Void | TokenKind::Float | TokenKind::Double
        )
    }

    /// Parses `int add_offset(int x, int *y) { ... }`
    fn parse_function(&mut self) -> Result<Function, String> {
        let return_type = self.parse_type()?;
        let name = self.expect_ident()?;
        self.expect(TokenKind::LParen)?;

        let mut params = Vec::new();
        if *self.peek() != TokenKind::RParen {
            loop {
                // Handle `int main(void)`
                if *self.peek() == TokenKind::Void && self.tokens.get(self.pos + 1).map(|t| &t.kind) == Some(&TokenKind::RParen) {
                    self.next();
                    break;
                }
                let ty = self.parse_type()?;
                let param_name = self.expect_ident()?;
                params.push(Param { ty, name: param_name });

                if *self.peek() == TokenKind::Comma {
                    self.next();
                } else {
                    break;
                }
            }
        }
        self.expect(TokenKind::RParen)?;

        let Stmt::Block(body) = self.parse_block()? else {
            unreachable!()
        };

        Ok(Function { return_type, name, params, body })
    }

    fn parse_block(&mut self) -> Result<Stmt, String> {
        self.expect(TokenKind::LBrace)?;
        let mut stmts = Vec::new();
        while *self.peek() != TokenKind::RBrace && *self.peek() != TokenKind::Eof {
            stmts.push(self.parse_stmt()?);
        }
        self.expect(TokenKind::RBrace)?;
        Ok(Stmt::Block(stmts))
    }

    /// Dispatches based on the leading token of a statement
    pub fn parse_stmt(&mut self) -> Result<Stmt, String> {
        // 1. Local variable declaration: `int *p = &x;`
        if self.is_type_start() {
            return self.parse_var_decl();
        }

        match self.peek() {
            // 2. Compound block: `{ ... }`
            TokenKind::LBrace => self.parse_block(),

            // 3. Return statement: `return expr;` or `return;`
            TokenKind::Return => {
                self.next();
                let val = if *self.peek() == TokenKind::Semi {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                self.expect(TokenKind::Semi)?;
                Ok(Stmt::Return(val))
            }

            // 4. If / Else: `if (cond) stmt else stmt`
            TokenKind::If => {
                self.next();
                self.expect(TokenKind::LParen)?;
                let cond = self.parse_expr()?;
                self.expect(TokenKind::RParen)?;
                let then_branch = Box::new(self.parse_stmt()?);
                let else_branch = if *self.peek() == TokenKind::Else {
                    self.next();
                    Some(Box::new(self.parse_stmt()?))
                } else {
                    None
                };
                Ok(Stmt::If { cond, then_branch, else_branch })
            }

            // 5. While loop: `while (cond) stmt`
            TokenKind::While => {
                self.next();
                self.expect(TokenKind::LParen)?;
                let cond = self.parse_expr()?;
                self.expect(TokenKind::RParen)?;
                let body = Box::new(self.parse_stmt()?);
                Ok(Stmt::While { cond, body })
            }

            // 6. For loop: `for (init; cond; step) stmt`
            TokenKind::For => {
                self.next();
                self.expect(TokenKind::LParen)?;

                let init = if *self.peek() == TokenKind::Semi {
                    self.next();
                    None
                } else if self.is_type_start() {
                    Some(Box::new(self.parse_var_decl()?)) // Consumes its own ';'
                } else {
                    let e = self.parse_expr()?;
                    self.expect(TokenKind::Semi)?;
                    Some(Box::new(Stmt::Expr(e)))
                };

                let cond = if *self.peek() == TokenKind::Semi {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                self.expect(TokenKind::Semi)?;

                let step = if *self.peek() == TokenKind::RParen {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                self.expect(TokenKind::RParen)?;

                let body = Box::new(self.parse_stmt()?);
                Ok(Stmt::For { init, cond, step, body })
            }

            TokenKind::Break => {
                self.next();
                self.expect(TokenKind::Semi)?;
                Ok(Stmt::Break)
            }

            TokenKind::Continue => {
                self.next();
                self.expect(TokenKind::Semi)?;
                Ok(Stmt::Continue)
            }

            // 7. Expression statement: `x = 5;`, `foo(a);`, `*p = 10;`
            _ => {
                let expr = self.parse_expr()?;
                self.expect(TokenKind::Semi)?;
                Ok(Stmt::Expr(expr))
            }
        }
    }

    fn parse_var_decl(&mut self) -> Result<Stmt, String> {
        let mut ty = self.parse_type()?;
        let name = self.expect_ident()?;

        // Parse optional `[size]` for stack arrays like `int palette_bar[4];`
        if *self.peek() == TokenKind::LBracket {
            self.next(); // consume '['
            let tok = self.next();
            let TokenKind::IntLit(len) = tok.kind else {
                return Err(format!("Line {}: expected integer array size, found {:?}", tok.line, tok.kind));
            };
            self.expect(TokenKind::RBracket)?;
            ty = Type::Array(Box::new(ty), len as usize);
        }

        let init = if *self.peek() == TokenKind::Assign {
            self.next();
            Some(self.parse_expr()?)
        } else {
            None
        };
        self.expect(TokenKind::Semi)?;
        Ok(Stmt::VarDecl { ty, name, init })
    }


    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &TokenKind {
        self.tokens.get(self.pos).map(|t| &t.kind).unwrap_or(&TokenKind::Eof)
    }

    fn next(&mut self) -> Token {
        let tok = self.tokens[self.pos].clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    /// Entry point for parsing any expression
    pub fn parse_expr(&mut self) -> Result<Expr, String> {
        self.expr_bp(0)
    }

    fn expr_bp(&mut self, min_bp: u8) -> Result<Expr, String> {
        // 1. Parse prefix / primary expression (nud)
        let tok = self.next();
        let mut lhs = match tok.kind {
            TokenKind::IntLit(n) => Expr::Int(n),
            TokenKind::FloatLit(f) => Expr::Float(f),
            TokenKind::StringLit(s) => Expr::String(s),
            TokenKind::CharLit(c) => Expr::Char(c),
            TokenKind::Ident(name) => Expr::Ident(name),

            // Grouping: (expr)
            TokenKind::LParen => {
                let inner = self.expr_bp(0)?;
                if *self.peek() != TokenKind::RParen {
                    return Err(format!("Line {}: expected ')'", tok.line));
                }
                self.next();
                inner
            }

            // Prefix unary operators: -x, !x, ~x, *ptr, &var
            op @ (TokenKind::Minus | TokenKind::Plus | TokenKind::Bang

                | TokenKind::Tilde | TokenKind::Star | TokenKind::Amp) => {
                let rhs = self.expr_bp(23)?; // High binding power for unary prefix
                Expr::Unary { op, expr: Box::new(rhs) }
            }

            other => return Err(format!("Line {}: unexpected token in expression: {:?}", tok.line, other)),
        };

        // 2. Loop over postfix & infix operators while their binding power >= min_bp (led)
        loop {
            let op = self.peek().clone();

            // Postfix: function call `fn(a, b)`
            if op == TokenKind::LParen {
                if 15 < min_bp { break; }
                self.next(); // consume '('
                let mut args = Vec::new();
                while *self.peek() != TokenKind::RParen && *self.peek() != TokenKind::Eof {
                    args.push(self.expr_bp(2)?); // BP 2 stops before ',' if comma op is added
                    if *self.peek() == TokenKind::Comma {
                        self.next();
                    } else {
                        break;
                    }
                }
                if *self.peek() != TokenKind::RParen {
                    return Err("Expected ')' after function arguments".into());
                }
                self.next();
                lhs = Expr::Call { callee: Box::new(lhs), args };
                continue;
            }

            // Postfix: array indexing `arr[i]`
            if op == TokenKind::LBracket {
                if 15 < min_bp { break; }
                self.next(); // consume '['
                let index = self.expr_bp(0)?;
                if *self.peek() != TokenKind::RBracket {
                    return Err("Expected ']'".into());
                }
                self.next();
                lhs = Expr::Index { target: Box::new(lhs), index: Box::new(index) };
                continue;
            }

            // Infix binary operators
            let Some((l_bp, r_bp)) = infix_binding_power(&op) else {
                break;
            };
            if l_bp < min_bp {
                break;
            }

            self.next(); // consume operator
            let rhs = self.expr_bp(r_bp)?;
            lhs = Expr::Binary {
                op,
                left: Box::new(lhs),
                right: Box::new(rhs),
            };
        }

        Ok(lhs)
    }
}

/// Maps binary operators to (left_bp, right_bp) following C precedence rules
fn infix_binding_power(op: &TokenKind) -> Option<(u8, u8)> {
    use TokenKind::*;
    let bp = match op {
        // Assignment (right-associative: l_bp == r_bp)
        Assign | PlusAssign | MinusAssign | StarAssign | SlashAssign => (2, 2),

        // Logical OR / AND
        OrOr   => (3, 4),
        AndAnd => (5, 6),

        // Bitwise OR / XOR / AND
        Pipe   => (7, 8),
        Caret  => (9, 10),
        Amp    => (11, 12),

        // Equality & Relational
        Eq | Ne           => (13, 14),
        Lt | Gt | Le | Ge => (15, 16),

        // Bitwise Shifts
        Shl | Shr => (17, 18),

        // Additive & Multiplicative
        Plus | Minus         => (19, 20),
        Star | Slash | Percent => (21, 22),

        // Member access: a.b and ptr->b
        Dot | Arrow => (25, 26),

        _ => return None,
    };
    Some(bp)
}
