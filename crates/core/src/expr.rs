// SPDX-License-Identifier: Apache-2.0
//! A tiny, sandboxed expression language used by game definitions.
//!
//! Game files describe scoring with short formulas such as
//! `if(is_taker, base * (players - 1), -base)`. This module parses and
//! evaluates them. It is deliberately small: numbers, booleans, arithmetic,
//! comparisons, `and`/`or`/`not`, a fixed set of functions and player
//! aggregates. There are no loops, no assignments and no access to anything
//! outside the values the engine provides, so a game file can never run
//! arbitrary code.

use std::fmt;

/// A value produced by an expression.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    Num(f64),
    Bool(bool),
}

impl Value {
    /// Numeric view: `true` is 1, `false` is 0.
    pub fn as_num(self) -> f64 {
        match self {
            Value::Num(n) => n,
            Value::Bool(b) => f64::from(u8::from(b)),
        }
    }

    /// Boolean view: any non-zero number is true.
    pub fn as_bool(self) -> bool {
        match self {
            Value::Num(n) => n != 0.0,
            Value::Bool(b) => b,
        }
    }
}

impl From<f64> for Value {
    fn from(n: f64) -> Self {
        Value::Num(n)
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Value::Bool(b)
    }
}

/// Aggregates computed over every player (or every other player) of a round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aggregate {
    SumOf,
    MinOf,
    MaxOf,
    CountOf,
    OthersSum,
    OthersMin,
    OthersMax,
}

impl Aggregate {
    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "sum_of" => Self::SumOf,
            "min_of" => Self::MinOf,
            "max_of" => Self::MaxOf,
            "count_of" => Self::CountOf,
            "others_sum" => Self::OthersSum,
            "others_min" => Self::OthersMin,
            "others_max" => Self::OthersMax,
            _ => return None,
        })
    }
}

/// Plain functions available in every expression.
pub const FUNCTIONS: &[&str] = &[
    "if", "min", "max", "abs", "floor", "ceil", "round", "clamp", "pick",
];

/// Aggregate functions, evaluated by the engine over players.
pub const AGGREGATES: &[&str] = &[
    "sum_of",
    "min_of",
    "max_of",
    "count_of",
    "others_sum",
    "others_min",
    "others_max",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
}

/// Parsed expression tree.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Bool(bool),
    Var(String),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ExprError {
    #[error("syntax error at position {pos}: {msg}")]
    Syntax { pos: usize, msg: String },
    #[error("unknown variable `{0}`")]
    UnknownVariable(String),
    #[error("unknown function `{0}`")]
    UnknownFunction(String),
    #[error("function `{name}` expects {expected} argument(s), got {got}")]
    Arity {
        name: String,
        expected: String,
        got: usize,
    },
    #[error("division by zero")]
    DivisionByZero,
    #[error("`pick` index {0} is out of range")]
    PickOutOfRange(i64),
    #[error("aggregate `{0}` is not available here")]
    AggregateUnavailable(String),
}

/// Values the engine exposes to an expression.
pub trait Scope {
    fn var(&self, name: &str) -> Option<Value>;

    /// Evaluates `arg` for each player (or each other player) and combines the
    /// results. Scopes that have no notion of players return an error.
    fn aggregate(&self, kind: Aggregate, arg: &Expr) -> Result<Value, ExprError> {
        let _ = arg;
        Err(ExprError::AggregateUnavailable(format!("{kind:?}")))
    }
}

// ---------------------------------------------------------------------------
// Lexer
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Op(&'static str),
    LParen,
    RParen,
    Comma,
}

fn lex(src: &str) -> Result<Vec<(usize, Tok)>, ExprError> {
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        if c.is_ascii_digit() || (c == '.' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)) {
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            let text = &src[start..i];
            let n = text.parse::<f64>().map_err(|_| ExprError::Syntax {
                pos: start,
                msg: format!("invalid number `{text}`"),
            })?;
            out.push((start, Tok::Num(n)));
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            out.push((start, Tok::Ident(src[start..i].to_string())));
            continue;
        }
        let two = src.get(i..i + 2).unwrap_or("");
        let op: Option<&'static str> = match two {
            "==" => Some("=="),
            "!=" => Some("!="),
            "<=" => Some("<="),
            ">=" => Some(">="),
            "&&" => Some("and"),
            "||" => Some("or"),
            _ => None,
        };
        if let Some(op) = op {
            out.push((start, Tok::Op(op)));
            i += 2;
            continue;
        }
        let tok = match c {
            '+' => Tok::Op("+"),
            '-' => Tok::Op("-"),
            '*' => Tok::Op("*"),
            '/' => Tok::Op("/"),
            '%' => Tok::Op("%"),
            '<' => Tok::Op("<"),
            '>' => Tok::Op(">"),
            '!' => Tok::Op("not"),
            '(' => Tok::LParen,
            ')' => Tok::RParen,
            ',' => Tok::Comma,
            _ => {
                return Err(ExprError::Syntax {
                    pos: start,
                    msg: format!("unexpected character `{c}`"),
                })
            }
        };
        out.push((start, tok));
        i += 1;
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Parser (precedence climbing)
// ---------------------------------------------------------------------------

/// Longest accepted expression, in bytes. Real rules stay under 200.
pub const MAX_EXPR_LEN: usize = 1000;
/// Deepest accepted nesting of parentheses, calls and unary operators.
pub const MAX_EXPR_DEPTH: usize = 32;

struct Parser {
    toks: Vec<(usize, Tok)>,
    pos: usize,
    len: usize,
    depth: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos).map(|(_, t)| t)
    }

    fn here(&self) -> usize {
        self.toks.get(self.pos).map_or(self.len, |(p, _)| *p)
    }

    fn err<T>(&self, msg: impl Into<String>) -> Result<T, ExprError> {
        Err(ExprError::Syntax {
            pos: self.here(),
            msg: msg.into(),
        })
    }

    /// Bounds recursion, so a hostile game file cannot overflow the stack.
    fn nested<T>(
        &mut self,
        f: impl FnOnce(&mut Self) -> Result<T, ExprError>,
    ) -> Result<T, ExprError> {
        if self.depth >= MAX_EXPR_DEPTH {
            return self.err(format!("nested deeper than {MAX_EXPR_DEPTH} levels"));
        }
        self.depth += 1;
        let r = f(self);
        self.depth -= 1;
        r
    }

    fn is_word(&self, word: &str) -> bool {
        matches!(self.peek(), Some(Tok::Ident(w)) if w == word)
            || matches!(self.peek(), Some(Tok::Op(o)) if *o == word)
    }

    fn or(&mut self) -> Result<Expr, ExprError> {
        let mut lhs = self.and()?;
        while self.is_word("or") {
            self.pos += 1;
            let rhs = self.and()?;
            lhs = Expr::Binary(BinOp::Or, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn and(&mut self) -> Result<Expr, ExprError> {
        let mut lhs = self.not()?;
        while self.is_word("and") {
            self.pos += 1;
            let rhs = self.not()?;
            lhs = Expr::Binary(BinOp::And, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn not(&mut self) -> Result<Expr, ExprError> {
        if self.is_word("not") {
            self.pos += 1;
            return Ok(Expr::Unary(UnOp::Not, Box::new(self.nested(Self::not)?)));
        }
        self.cmp()
    }

    fn cmp(&mut self) -> Result<Expr, ExprError> {
        let lhs = self.add()?;
        let op = match self.peek() {
            Some(Tok::Op("==")) => BinOp::Eq,
            Some(Tok::Op("!=")) => BinOp::Ne,
            Some(Tok::Op("<")) => BinOp::Lt,
            Some(Tok::Op("<=")) => BinOp::Le,
            Some(Tok::Op(">")) => BinOp::Gt,
            Some(Tok::Op(">=")) => BinOp::Ge,
            _ => return Ok(lhs),
        };
        self.pos += 1;
        let rhs = self.add()?;
        Ok(Expr::Binary(op, Box::new(lhs), Box::new(rhs)))
    }

    fn add(&mut self) -> Result<Expr, ExprError> {
        let mut lhs = self.mul()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Op("+")) => BinOp::Add,
                Some(Tok::Op("-")) => BinOp::Sub,
                _ => return Ok(lhs),
            };
            self.pos += 1;
            let rhs = self.mul()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
    }

    fn mul(&mut self) -> Result<Expr, ExprError> {
        let mut lhs = self.unary()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Op("*")) => BinOp::Mul,
                Some(Tok::Op("/")) => BinOp::Div,
                Some(Tok::Op("%")) => BinOp::Rem,
                _ => return Ok(lhs),
            };
            self.pos += 1;
            let rhs = self.unary()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
    }

    fn unary(&mut self) -> Result<Expr, ExprError> {
        if matches!(self.peek(), Some(Tok::Op("-"))) {
            self.pos += 1;
            return Ok(Expr::Unary(UnOp::Neg, Box::new(self.nested(Self::unary)?)));
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, ExprError> {
        let Some(tok) = self.peek().cloned() else {
            return self.err("unexpected end of expression");
        };
        self.pos += 1;
        match tok {
            Tok::Num(n) => Ok(Expr::Num(n)),
            Tok::LParen => {
                let e = self.nested(Self::or)?;
                if self.peek() != Some(&Tok::RParen) {
                    return self.err("expected `)`");
                }
                self.pos += 1;
                Ok(e)
            }
            Tok::Ident(name) => match name.as_str() {
                "true" => Ok(Expr::Bool(true)),
                "false" => Ok(Expr::Bool(false)),
                "and" | "or" | "not" => self.err(format!("unexpected keyword `{name}`")),
                _ if self.peek() == Some(&Tok::LParen) => {
                    self.pos += 1;
                    let mut args = Vec::new();
                    if self.peek() != Some(&Tok::RParen) {
                        loop {
                            args.push(self.nested(Self::or)?);
                            match self.peek() {
                                Some(Tok::Comma) => self.pos += 1,
                                Some(Tok::RParen) => break,
                                _ => return self.err("expected `,` or `)`"),
                            }
                        }
                    }
                    self.pos += 1;
                    Ok(Expr::Call(name, args))
                }
                _ => Ok(Expr::Var(name)),
            },
            Tok::Op(op) => {
                self.pos -= 1;
                self.err(format!("unexpected `{op}`"))
            }
            Tok::RParen | Tok::Comma => {
                self.pos -= 1;
                self.err("unexpected separator")
            }
        }
    }
}

impl Expr {
    /// Parses an expression and checks function names and arities.
    pub fn parse(src: &str) -> Result<Expr, ExprError> {
        if src.len() > MAX_EXPR_LEN {
            return Err(ExprError::Syntax {
                pos: MAX_EXPR_LEN,
                msg: format!("longer than {MAX_EXPR_LEN} characters"),
            });
        }
        let toks = lex(src)?;
        let mut p = Parser {
            toks,
            pos: 0,
            len: src.len(),
            depth: 0,
        };
        let e = p.or()?;
        if p.pos != p.toks.len() {
            return p.err("unexpected trailing input");
        }
        e.check_calls()?;
        Ok(e)
    }

    fn check_calls(&self) -> Result<(), ExprError> {
        match self {
            Expr::Num(_) | Expr::Bool(_) | Expr::Var(_) => Ok(()),
            Expr::Unary(_, e) => e.check_calls(),
            Expr::Binary(_, l, r) => {
                l.check_calls()?;
                r.check_calls()
            }
            Expr::Call(name, args) => {
                let arity = |expected: &str, ok: bool| {
                    if ok {
                        Ok(())
                    } else {
                        Err(ExprError::Arity {
                            name: name.clone(),
                            expected: expected.to_string(),
                            got: args.len(),
                        })
                    }
                };
                match name.as_str() {
                    "if" | "clamp" => arity("3", args.len() == 3),
                    "abs" | "floor" | "ceil" | "round" => arity("1", args.len() == 1),
                    "min" | "max" => arity("at least 1", !args.is_empty()),
                    "pick" => arity("at least 2", args.len() >= 2),
                    n if AGGREGATES.contains(&n) => arity("1", args.len() == 1),
                    _ => Err(ExprError::UnknownFunction(name.clone())),
                }?;
                args.iter().try_for_each(Expr::check_calls)
            }
        }
    }

    /// Names of every variable the expression reads, including inside
    /// aggregates (which are evaluated in a player's scope).
    pub fn variables(&self) -> Vec<String> {
        let mut out = Vec::new();
        self.collect_vars(&mut out);
        out.sort();
        out.dedup();
        out
    }

    fn collect_vars(&self, out: &mut Vec<String>) {
        match self {
            Expr::Num(_) | Expr::Bool(_) => {}
            Expr::Var(v) => out.push(v.clone()),
            Expr::Unary(_, e) => e.collect_vars(out),
            Expr::Binary(_, l, r) => {
                l.collect_vars(out);
                r.collect_vars(out);
            }
            Expr::Call(_, args) => args.iter().for_each(|a| a.collect_vars(out)),
        }
    }

    /// Whether the expression calls an aggregate function.
    pub fn uses_aggregates(&self) -> bool {
        match self {
            Expr::Num(_) | Expr::Bool(_) | Expr::Var(_) => false,
            Expr::Unary(_, e) => e.uses_aggregates(),
            Expr::Binary(_, l, r) => l.uses_aggregates() || r.uses_aggregates(),
            Expr::Call(name, args) => {
                AGGREGATES.contains(&name.as_str()) || args.iter().any(Expr::uses_aggregates)
            }
        }
    }

    /// Evaluates the expression against a scope.
    pub fn eval(&self, scope: &dyn Scope) -> Result<Value, ExprError> {
        match self {
            Expr::Num(n) => Ok(Value::Num(*n)),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Var(name) => scope
                .var(name)
                .ok_or_else(|| ExprError::UnknownVariable(name.clone())),
            Expr::Unary(UnOp::Neg, e) => Ok(Value::Num(-e.eval(scope)?.as_num())),
            Expr::Unary(UnOp::Not, e) => Ok(Value::Bool(!e.eval(scope)?.as_bool())),
            Expr::Binary(BinOp::And, l, r) => Ok(Value::Bool(
                l.eval(scope)?.as_bool() && r.eval(scope)?.as_bool(),
            )),
            Expr::Binary(BinOp::Or, l, r) => Ok(Value::Bool(
                l.eval(scope)?.as_bool() || r.eval(scope)?.as_bool(),
            )),
            Expr::Binary(op, l, r) => {
                let a = l.eval(scope)?;
                let b = r.eval(scope)?;
                let (x, y) = (a.as_num(), b.as_num());
                Ok(match op {
                    BinOp::Add => Value::Num(x + y),
                    BinOp::Sub => Value::Num(x - y),
                    BinOp::Mul => Value::Num(x * y),
                    BinOp::Div if y == 0.0 => return Err(ExprError::DivisionByZero),
                    BinOp::Div => Value::Num(x / y),
                    BinOp::Rem if y == 0.0 => return Err(ExprError::DivisionByZero),
                    BinOp::Rem => Value::Num(x % y),
                    BinOp::Eq => Value::Bool(approx_eq(x, y)),
                    BinOp::Ne => Value::Bool(!approx_eq(x, y)),
                    BinOp::Lt => Value::Bool(x < y),
                    BinOp::Le => Value::Bool(x <= y || approx_eq(x, y)),
                    BinOp::Gt => Value::Bool(x > y),
                    BinOp::Ge => Value::Bool(x >= y || approx_eq(x, y)),
                    BinOp::And | BinOp::Or => unreachable!("handled above"),
                })
            }
            Expr::Call(name, args) => call(name, args, scope),
        }
    }

    /// Evaluates and returns a number.
    pub fn eval_num(&self, scope: &dyn Scope) -> Result<f64, ExprError> {
        Ok(self.eval(scope)?.as_num())
    }

    /// Evaluates and returns a boolean.
    pub fn eval_bool(&self, scope: &dyn Scope) -> Result<bool, ExprError> {
        Ok(self.eval(scope)?.as_bool())
    }
}

fn approx_eq(x: f64, y: f64) -> bool {
    (x - y).abs() < 1e-9
}

fn call(name: &str, args: &[Expr], scope: &dyn Scope) -> Result<Value, ExprError> {
    let num = |i: usize| args[i].eval(scope).map(Value::as_num);
    Ok(match name {
        // `if` is lazy: only the selected branch is evaluated.
        "if" => {
            if args[0].eval(scope)?.as_bool() {
                return args[1].eval(scope);
            }
            return args[2].eval(scope);
        }
        "min" | "max" => {
            let mut acc = num(0)?;
            for i in 1..args.len() {
                let v = num(i)?;
                acc = if name == "min" {
                    acc.min(v)
                } else {
                    acc.max(v)
                };
            }
            Value::Num(acc)
        }
        "abs" => Value::Num(num(0)?.abs()),
        "floor" => Value::Num(num(0)?.floor()),
        "ceil" => Value::Num(num(0)?.ceil()),
        "round" => Value::Num(num(0)?.round()),
        "clamp" => Value::Num(num(0)?.clamp(num(1)?, num(2)?.max(num(1)?))),
        "pick" => {
            // pick(i, a0, a1, ...) returns the i-th value (0-based).
            let raw = num(0)?;
            let idx = raw.round() as i64;
            if idx < 0 || idx as usize >= args.len() - 1 {
                return Err(ExprError::PickOutOfRange(idx));
            }
            return args[idx as usize + 1].eval(scope);
        }
        other => match Aggregate::from_name(other) {
            Some(kind) => return scope.aggregate(kind, &args[0]),
            None => return Err(ExprError::UnknownFunction(other.to_string())),
        },
    })
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Num(n) => write!(f, "{n}"),
            Expr::Bool(b) => write!(f, "{b}"),
            Expr::Var(v) => write!(f, "{v}"),
            Expr::Unary(UnOp::Neg, e) => write!(f, "-({e})"),
            Expr::Unary(UnOp::Not, e) => write!(f, "not ({e})"),
            Expr::Binary(op, l, r) => {
                let s = match op {
                    BinOp::Add => "+",
                    BinOp::Sub => "-",
                    BinOp::Mul => "*",
                    BinOp::Div => "/",
                    BinOp::Rem => "%",
                    BinOp::Eq => "==",
                    BinOp::Ne => "!=",
                    BinOp::Lt => "<",
                    BinOp::Le => "<=",
                    BinOp::Gt => ">",
                    BinOp::Ge => ">=",
                    BinOp::And => "and",
                    BinOp::Or => "or",
                };
                write!(f, "({l} {s} {r})")
            }
            Expr::Call(name, args) => {
                write!(f, "{name}(")?;
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{a}")?;
                }
                write!(f, ")")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    struct Vars(HashMap<&'static str, Value>);

    impl Scope for Vars {
        fn var(&self, name: &str) -> Option<Value> {
            self.0.get(name).copied()
        }
    }

    fn eval(src: &str) -> Result<Value, ExprError> {
        let vars = Vars(HashMap::from([
            ("points", Value::Num(42.0)),
            ("players", Value::Num(4.0)),
            ("is_taker", Value::Bool(true)),
            ("zero", Value::Num(0.0)),
        ]));
        Expr::parse(src)?.eval(&vars)
    }

    #[test]
    fn arithmetic_follows_precedence() {
        assert_eq!(eval("1 + 2 * 3").unwrap(), Value::Num(7.0));
        assert_eq!(eval("(1 + 2) * 3").unwrap(), Value::Num(9.0));
        assert_eq!(eval("-2 * -3").unwrap(), Value::Num(6.0));
        assert_eq!(eval("10 - 4 - 3").unwrap(), Value::Num(3.0));
        assert_eq!(eval("7 % 3").unwrap(), Value::Num(1.0));
    }

    #[test]
    fn variables_and_booleans() {
        assert_eq!(eval("points / 2").unwrap(), Value::Num(21.0));
        assert_eq!(
            eval("is_taker and players == 4").unwrap(),
            Value::Bool(true)
        );
        assert_eq!(eval("not is_taker or false").unwrap(), Value::Bool(false));
        assert_eq!(eval("is_taker * 10").unwrap(), Value::Num(10.0));
        assert_eq!(
            eval("!is_taker || points >= 42").unwrap(),
            Value::Bool(true)
        );
    }

    #[test]
    fn functions() {
        assert_eq!(eval("if(points > 40, 1, 2)").unwrap(), Value::Num(1.0));
        assert_eq!(eval("min(3, 1, 2) + max(3, 9)").unwrap(), Value::Num(10.0));
        assert_eq!(
            eval("abs(-5) + floor(2.7) + ceil(2.1) + round(2.5)").unwrap(),
            Value::Num(13.0)
        );
        assert_eq!(eval("clamp(150, 0, 100)").unwrap(), Value::Num(100.0));
        assert_eq!(eval("pick(2, 56, 51, 41, 36)").unwrap(), Value::Num(41.0));
    }

    #[test]
    fn hostile_expressions_are_bounded() {
        let deep = format!("{}1{}", "(".repeat(5000), ")".repeat(5000));
        assert!(Expr::parse(&deep).is_err());
        assert!(Expr::parse(&format!("{}1", "-".repeat(900))).is_err());
        assert!(Expr::parse(&format!("{}true", "not ".repeat(200))).is_err());
        let nested_calls = format!("{}1{}", "abs(".repeat(100), ")".repeat(100));
        assert!(Expr::parse(&nested_calls).is_err());
        assert!(Expr::parse(&format!("{}1", "1+".repeat(600))).is_err());
        // Within the bounds, still fine.
        let ok = format!("{}1{}", "(".repeat(20), ")".repeat(20));
        assert_eq!(eval(&ok).unwrap(), Value::Num(1.0));
    }

    #[test]
    fn if_is_lazy() {
        // The untaken branch would divide by zero.
        assert_eq!(eval("if(zero == 0, 1, 1 / zero)").unwrap(), Value::Num(1.0));
    }

    #[test]
    fn errors_are_reported() {
        assert_eq!(
            eval("unknown + 1"),
            Err(ExprError::UnknownVariable("unknown".into()))
        );
        assert_eq!(eval("1 / zero"), Err(ExprError::DivisionByZero));
        assert_eq!(eval("pick(9, 1, 2)"), Err(ExprError::PickOutOfRange(9)));
        assert!(matches!(Expr::parse("1 +"), Err(ExprError::Syntax { .. })));
        assert!(matches!(
            Expr::parse("(1 + 2"),
            Err(ExprError::Syntax { .. })
        ));
        assert!(matches!(
            Expr::parse("1 $ 2"),
            Err(ExprError::Syntax { .. })
        ));
        assert_eq!(
            Expr::parse("frobnicate(1)"),
            Err(ExprError::UnknownFunction("frobnicate".into()))
        );
        assert!(matches!(
            Expr::parse("if(1, 2)"),
            Err(ExprError::Arity { .. })
        ));
    }

    #[test]
    fn aggregates_need_a_player_scope() {
        assert!(matches!(
            eval("sum_of(points)"),
            Err(ExprError::AggregateUnavailable(_))
        ));
        assert!(Expr::parse("others_min(points)").unwrap().uses_aggregates());
    }

    #[test]
    fn lists_variables() {
        let e = Expr::parse("if(is_taker, base * (players - 1), -base)").unwrap();
        assert_eq!(e.variables(), vec!["base", "is_taker", "players"]);
    }
}
