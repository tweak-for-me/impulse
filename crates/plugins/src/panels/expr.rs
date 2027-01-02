//! What a view reads: paths, and the few operators over them.

use anyhow::{Context, Result, bail, ensure};
use model::panels::{Comparison, Expr, Format, MAX_TEXT, Math, Part, Path, Scalar, valid_text};
use serde_json::Value;

use super::fields::{Fields, name};

const IN_ONE: usize = 64;
const IN_ALL: usize = 8_192;

/// How many expressions a view has made so far.
#[derive(Default)]
pub(super) struct Expressions(usize);

impl Expressions {
    /// `row`: whether it is a list's, where `row.` is the row's.
    pub fn read(&mut self, value: Value, row: bool) -> Result<Expr> {
        let limit = (self.0 + IN_ONE).min(IN_ALL);
        self.expr(value, row, limit, 1)
    }

    fn expr(&mut self, value: Value, row: bool, limit: usize, depth: usize) -> Result<Expr> {
        ensure!(depth <= 8 && self.0 < limit, "an expression has at most {IN_ONE} parts, 8 deep");
        self.0 += 1;
        match value {
            Value::Bool(on) => Ok(Expr::Literal(Scalar::Bool(on))),
            Value::String(text) => {
                ensure!(valid_text(&text), "a text is one line of at most {MAX_TEXT} bytes");
                Ok(Expr::Literal(Scalar::Text(text.into())))
            }
            Value::Number(_) => Ok(Expr::Literal(Scalar::number(&value).context("a number is out of range")?)),
            Value::Object(_) => self.shown(Fields::new(value, "an expression")?, row, limit, depth),
            _ => bail!("an expression is a text, a number, a flag, {{path}} or one operator"),
        }
    }

    /// `format` may stand beside a path or an operator that makes a number.
    fn shown(&mut self, mut fields: Fields, row: bool, limit: usize, depth: usize) -> Result<Expr> {
        #[derive(Clone, Copy)]
        enum As {
            Is,
            Count,
            In(Format),
        }
        const FORMATS: [(&str, As); 5] = [
            ("count", As::Count),
            ("whole", As::In(Format::Whole)),
            ("decimal", As::In(Format::Decimal)),
            ("percent", As::In(Format::Percent)),
            ("clock", As::In(Format::Clock)),
        ];

        let format = fields.choice("format", As::Is, &FORMATS)?;
        let value = match fields.optional("path") {
            Some(value) => {
                fields.end("a path")?;
                Expr::Read(path(value, row)?)
            }
            None => {
                let (op, value) = fields.only()?;
                self.operator(&op, value, row, limit, depth)?
            }
        };
        match (format, value) {
            (As::Is, value) => Ok(value),
            (As::Count, Expr::Read(path)) => Ok(Expr::Count(path)),
            (As::Count, _) => bail!("count is of a path to a list"),
            (As::In(format), value) => Ok(Expr::Show(Box::new(number(value)?), format)),
        }
    }

    fn operator(&mut self, op: &str, value: Value, row: bool, limit: usize, depth: usize) -> Result<Expr> {
        let mut next = |arg| self.expr(arg, row, limit, depth + 1);
        if op == "not" {
            return Ok(Expr::Not(Box::new(flag(next(value)?)?)));
        }
        if op == "tally" {
            let Value::Array(args) = value else { bail!("tally takes a path and a flag of each row") };
            let [rows, holds]: [Value; 2] = args.try_into().ok().context("tally takes a path and a flag of each row")?;
            let rows = whole_path(next(rows)?)?;
            return Ok(Expr::Tally(rows, Box::new(flag(self.expr(holds, true, limit, depth + 1)?)?)));
        }
        let Value::Array(args) = value else { bail!("an operator takes a list of operands") };
        if let "and" | "or" | "join" = op {
            ensure!((2..=8).contains(&args.len()), "{op} takes two to eight operands");
            let args: Vec<_> = args.into_iter().map(next).collect::<Result<_>>()?;
            if op == "join" {
                return Ok(Expr::Join(args));
            }
            let args = args.into_iter().map(flag).collect::<Result<_>>()?;
            return Ok(if op == "and" { Expr::And(args) } else { Expr::Or(args) });
        }
        if op == "if" {
            let [when, then, other]: [Value; 3] = args.try_into().ok().context("if takes a flag and two values")?;
            return Ok(Expr::If(Box::new([flag(next(when)?)?, next(then)?, next(other)?])));
        }
        enum Two {
            Compare(Comparison),
            Math(Math),
        }
        let two = match op {
            "eq" => Two::Compare(Comparison::Eq),
            "lt" => Two::Compare(Comparison::Lt),
            "gt" => Two::Compare(Comparison::Gt),
            "has" => Two::Compare(Comparison::Has),
            "add" => Two::Math(Math::Add),
            "sub" => Two::Math(Math::Sub),
            "mul" => Two::Math(Math::Mul),
            "div" => Two::Math(Math::Div),
            _ => bail!("an operator is one of not, and, or, if, eq, lt, gt, has, tally, join, add, sub, mul, div"),
        };
        let [left, right]: [Value; 2] = args.try_into().ok().with_context(|| format!("{op} takes two operands"))?;
        let (left, right) = (next(left)?, next(right)?);
        Ok(match two {
            Two::Compare(op @ (Comparison::Eq | Comparison::Has)) => Expr::Compare(op, Box::new([left, right])),
            Two::Compare(op) => Expr::Compare(op, Box::new([number(left)?, number(right)?])),
            Two::Math(op) => Expr::Math(op, Box::new([number(left)?, number(right)?])),
        })
    }
}

pub(super) fn flag(expr: Expr) -> Result<Expr> {
    match expr {
        Expr::Literal(Scalar::Bool(_)) | Expr::Read(_) | Expr::Compare(..) | Expr::And(_) | Expr::Or(_) | Expr::Not(_) | Expr::If(_) => {
            Ok(expr)
        }
        _ => bail!("expected a flag"),
    }
}

pub(super) fn number(expr: Expr) -> Result<Expr> {
    match expr {
        Expr::Literal(Scalar::Number(_)) | Expr::Read(_) | Expr::Count(_) | Expr::Tally(..) | Expr::Math(..) | Expr::If(_) => Ok(expr),
        _ => bail!("expected a number"),
    }
}

/// `row`: whether the row's fields may be named, `row.` first.
fn path(value: Value, row: bool) -> Result<Path> {
    let mut path = match value {
        // Names, and among them paths: what each has is the next name.
        Value::Array(steps) => {
            ensure!((2..=4).contains(&steps.len()) && steps[0].is_string(), "a path in steps is 2 to 4 of them, a text first");
            let mut led = Path { row: false, parts: Vec::new() };
            for step in steps {
                match step {
                    Value::Object(_) => {
                        let mut fields = Fields::new(step, "a step")?;
                        let inner = fields.take("path")?;
                        fields.end("a step")?;
                        ensure!(inner.is_string(), "a step's path is a text");
                        led.parts.push(Part::At(self::path(inner, row)?));
                    }
                    step => led.parts.extend(parts(step)?),
                }
            }
            led
        }
        value => Path { row: false, parts: parts(value)? },
    };
    if matches!(&path.parts[0], Part::Name(root) if root == "row") {
        ensure!(row && path.parts.len() > 1, "row.<field> is read only in a list");
        path.parts.remove(0);
        path.row = true;
    }
    Ok(path)
}

/// A field of the row, with no `row.` before it.
pub(super) fn field(value: Value) -> Result<Path> {
    Ok(Path { row: true, parts: parts(value)? })
}

fn parts(value: Value) -> Result<Vec<Part>> {
    let Value::String(path) = value else { bail!("a path is a text") };
    let parts: Vec<_> = path.split('.').map(str::to_owned).collect();
    ensure!(path.len() <= 256 && parts.len() <= 8 && parts.iter().all(|part| name(part)), "a path is up to 8 plain names and dots");
    Ok(parts.into_iter().map(Part::Name).collect())
}

/// Of a whole list or a long text, never a word of it.
pub(super) fn whole_path(expr: Expr) -> Result<Path> {
    match expr {
        Expr::Read(path) => Ok(path),
        _ => bail!("it is named by its path"),
    }
}
