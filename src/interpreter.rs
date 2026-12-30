use anyhow::{Error, Ok, bail};

use crate::{
    scanner::{Object, TokenType},
    syntax_tree::Expr,
};

pub struct Interpreter {}

impl Interpreter {
    pub fn new() -> Self {
        Self {}
    }

    pub fn eval(&self, expression: &Expr) -> Result<Object, Error> {
        match &expression {
            Expr::Unary { operator, right } => {
                let right = self.eval(right)?;
                match (&operator.typ, right) {
                    (TokenType::Minus, Object::Number(n)) => Ok(Object::Number(-n)),

                    (TokenType::Bang, Object::String(s)) => Ok(Object::Boolean(s.is_empty())),
                    (TokenType::Bang, Object::Number(_)) => Ok(Object::Boolean(false)),
                    (TokenType::Bang, Object::Boolean(b)) => Ok(Object::Boolean(!b)),
                    (TokenType::Bang, Object::Nil) => Ok(Object::Boolean(true)),

                    (op, value) => bail!("invalid operand for unary {op}: {value}"),
                }
            }
            Expr::Binary {
                left,
                operator,
                right,
            } => {
                let left = self.eval(left)?;
                let right = self.eval(right)?;

                match (&operator.typ, left, right) {
                    (TokenType::Minus, Object::Number(a), Object::Number(b)) => {
                        Ok(Object::Number(a - b))
                    }
                    (TokenType::Star, Object::Number(a), Object::Number(b)) => {
                        Ok(Object::Number(a * b))
                    }
                    (TokenType::Slash, Object::Number(a), Object::Number(b)) => {
                        Ok(Object::Number(a / b))
                    }

                    (TokenType::Plus, Object::Number(a), Object::Number(b)) => {
                        Ok(Object::Number(a + b))
                    }
                    (TokenType::Plus, Object::String(a), Object::String(b)) => {
                        Ok(Object::String(a + &b))
                    }

                    (TokenType::Greater, Object::Number(a), Object::Number(b)) => {
                        Ok(Object::Boolean(a > b))
                    }

                    (TokenType::GreaterEqual, Object::Number(a), Object::Number(b)) => {
                        Ok(Object::Boolean(a >= b))
                    }

                    (TokenType::Less, Object::Number(a), Object::Number(b)) => {
                        Ok(Object::Boolean(a < b))
                    }

                    (TokenType::LessEqual, Object::Number(a), Object::Number(b)) => {
                        Ok(Object::Boolean(a <= b))
                    }

                    (TokenType::EqualEqual, a, b) => Ok(Object::Boolean(a == b)),
                    (TokenType::BangEqual, a, b) => Ok(Object::Boolean(a != b)),

                    (op, a, b) => bail!("invalid operands for {op}: {a} and {b}"),
                }
            }
            Expr::Grouping(e) => Ok(self.eval(e)?),
            Expr::Literal(o) => Ok(o.clone()),
            Expr::ExprStmt(expr) => {
                bail!("stmt not supported yet")
            }
            Expr::PrintStmt(expr) => {
                println!("{}", self.eval(expr)?);
                Ok(Object::Boolean(true))
            }
        }
    }
}
