use crate::angles::{cos_deg, sin_deg, tan_deg};
use crate::parser::Node;
use crate::variables::{VARIABLE_LIMIT, VariableValues, collect_variables};

#[derive(Debug)]
pub enum EvaluationError {
    UnboundVariable,
    Domain(&'static str),
}

impl std::fmt::Display for EvaluationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvaluationError::UnboundVariable => {
                write!(f, "Unbound variable")
            }
            EvaluationError::Domain(msg) => {
                write!(f, "{msg}")
            }
        }
    }
}

/// Evaluates an expression if all variables are in-bound and returns the result as `f64`.
///
/// Returns `Err` via `EvaluationMessages`.
pub fn evaluate(arena: &[Node], index: u32, vars: &VariableValues) -> Result<f64, EvaluationError> {
    match &arena[index as usize] {
        Node::Number(v) => Ok(*v),
        Node::Constant(v) => Ok(*v),

        Node::Variable(_, _, hash) => vars.get(*hash).ok_or(EvaluationError::UnboundVariable),

        Node::Equation(_, _) => Err(EvaluationError::Domain("Cannot evaluate an equation here")),

        Node::Neg(a) => Ok(-evaluate(arena, *a, vars)?),

        Node::Add(a, b) => domain(
            evaluate(arena, *a, vars)? + evaluate(arena, *b, vars)?,
            "Sum is too large to represent",
        ),
        Node::Sub(a, b) => domain(
            evaluate(arena, *a, vars)? - evaluate(arena, *b, vars)?,
            "Difference is too large to represent",
        ),
        Node::Mul(a, b) => domain(
            evaluate(arena, *a, vars)? * evaluate(arena, *b, vars)?,
            "Product is too large to represent",
        ),
        Node::Div(a, b) => {
            let x = evaluate(arena, *a, vars)?;
            let y = evaluate(arena, *b, vars)?;
            if y == 0.0 {
                return Err(EvaluationError::Domain("Cannot divide by 0"));
            }
            domain(x / y, "Quotient is too large to represent")
        }
        Node::Pow(a, b) => {
            let x = evaluate(arena, *a, vars)?;
            let y = evaluate(arena, *b, vars)?;
            let r = x.powf(y);
            if r.is_nan() {
                Err(EvaluationError::Domain(
                    "Negative base with a non-integer exponent",
                ))
            } else if r.is_infinite() && x == 0.0 {
                Err(EvaluationError::Domain(
                    "0 cannot be raised to a negative power",
                ))
            } else {
                domain(r, "Power is too large to represent")
            }
        }

        Node::Deg(a) => Ok(evaluate(arena, *a, vars)?.to_radians()),
        Node::Rad(a) => Ok(evaluate(arena, *a, vars)?),

        Node::Sin(a) => eval_angle(arena, *a, vars, f64::sin, sin_deg),
        Node::Cos(a) => eval_angle(arena, *a, vars, f64::cos, cos_deg),
        Node::Tan(a) => eval_angle(arena, *a, vars, f64::tan, tan_deg),

        Node::Sec(a) => eval_angle(arena, *a, vars, |v| 1.0 / v.cos(), |v| 1.0 / cos_deg(v)),
        Node::Csc(a) => eval_angle(arena, *a, vars, |v| 1.0 / v.sin(), |v| 1.0 / sin_deg(v)),
        Node::Cot(a) => eval_angle(
            arena,
            *a,
            vars,
            |v| v.cos() / v.sin(),
            |v| cos_deg(v) / sin_deg(v),
        ),

        Node::Asin(a) => domain(evaluate(arena, *a, vars)?.asin(), "asin(x) needs |x| <= 1"),
        Node::Acos(a) => domain(evaluate(arena, *a, vars)?.acos(), "acos(x) needs |x| <= 1"),
        Node::Atan(a) => Ok(evaluate(arena, *a, vars)?.atan()),

        Node::Asec(a) => domain(
            (1.0 / evaluate(arena, *a, vars)?).acos(),
            "asec(x) needs |x| >= 1",
        ),
        Node::Acsc(a) => domain(
            (1.0 / evaluate(arena, *a, vars)?).asin(),
            "acsc(x) needs |x| >= 1",
        ),
        Node::Acot(a) => Ok((1.0 / evaluate(arena, *a, vars)?).atan()),

        Node::Sinh(a) => domain(
            evaluate(arena, *a, vars)?.sinh(),
            "sinh(x) is too large: |x| must be below about 710",
        ),
        Node::Cosh(a) => domain(
            evaluate(arena, *a, vars)?.cosh(),
            "cosh(x) is too large: |x| must be below about 710",
        ),
        Node::Tanh(a) => Ok(evaluate(arena, *a, vars)?.tanh()),

        Node::Sech(a) => Ok(1.0 / evaluate(arena, *a, vars)?.cosh()),
        Node::Csch(a) => domain(
            1.0 / evaluate(arena, *a, vars)?.sinh(),
            "csch() is undefined at 0",
        ),
        Node::Coth(a) => domain(
            1.0 / evaluate(arena, *a, vars)?.tanh(),
            "coth() is undefined at 0",
        ),

        Node::Asinh(a) => Ok(evaluate(arena, *a, vars)?.asinh()),
        Node::Acosh(a) => domain(evaluate(arena, *a, vars)?.acosh(), "acosh(x) needs x >= 1"),
        Node::Atanh(a) => domain(evaluate(arena, *a, vars)?.atanh(), "atanh(x) needs |x| < 1"),

        Node::Asech(a) => domain(
            (1.0 / evaluate(arena, *a, vars)?).acosh(),
            "asech(x) needs 0 < x <= 1",
        ),
        Node::Acsch(a) => domain(
            (1.0 / evaluate(arena, *a, vars)?).asinh(),
            "acsch() is undefined at 0",
        ),
        Node::Acoth(a) => domain(
            (1.0 / evaluate(arena, *a, vars)?).atanh(),
            "acoth(x) needs |x| > 1",
        ),

        Node::Ln(a) => domain(evaluate(arena, *a, vars)?.ln(), "ln(x) needs x > 0"),
        Node::Log(a) => domain(evaluate(arena, *a, vars)?.log10(), "log(x) needs x > 0"),
        Node::LogBase(base, arg) => {
            let b = evaluate(arena, *base, vars)?;
            let x = evaluate(arena, *arg, vars)?;
            if b <= 0.0 || b == 1.0 || x <= 0.0 {
                return Err(EvaluationError::Domain(
                    "log_b(x) needs b > 0, b != 1 and x > 0",
                ));
            }
            Ok(x.log(b))
        }

        Node::Sqrt(a) => domain(evaluate(arena, *a, vars)?.sqrt(), "sqrt(x) needs x >= 0"),
        Node::Cbrt(a) => Ok(evaluate(arena, *a, vars)?.cbrt()),
        Node::Root(n, x) => {
            let n = evaluate(arena, *n, vars)?;
            let x = evaluate(arena, *x, vars)?;
            if n == 0.0 {
                return Err(EvaluationError::Domain("Root index cannot be 0"));
            }
            let r = nth_root(n, x);
            if r.is_nan() {
                Err(EvaluationError::Domain(
                    "Root of a negative number needs an odd integer index",
                ))
            } else {
                domain(r, "Root is too large to represent")
            }
        }

        Node::Factorial(a) => factorial(evaluate(arena, *a, vars)?).ok_or(EvaluationError::Domain(
            "Factorial is only defined for integers from 0-170",
        )),
    }
}

/// Real n-th root. Odd integer `n` accepts negative `x` (root_3(-8) = -2);
/// otherwise a negative `x` gives NaN. `n == 0` gives NaN.
pub fn nth_root(n: f64, x: f64) -> f64 {
    if n == 0.0 {
        return f64::NAN;
    }
    if n == 2.0 {
        return x.sqrt();
    }
    if n == 3.0 {
        return x.cbrt();
    }
    if x < 0.0 {
        let odd_integer = n.fract() == 0.0 && (n % 2.0).abs() == 1.0;
        return if odd_integer {
            -(-x).powf(1.0 / n)
        } else {
            f64::NAN
        };
    }
    x.powf(1.0 / n)
}

/// n! for integers 0..=170. Returns `None` for negatives, non-integers, NaN,
/// and anything above 170 (which overflows f64). Exact up to 22!, then
/// accurate to within a few ulps.
pub fn factorial(x: f64) -> Option<f64> {
    if x < 0.0 || x.fract() != 0.0 || x > 170.0 {
        return None;
    }
    let mut acc = 1.0;
    for i in 2..=(x as u8) {
        acc *= i as f64;
    }
    Some(acc)
}

/// Tries to interpret the expression at `root` to assign value to a variable .
///
/// If `root` is `Node::Equation` whose left-hand side is a bare variable, it's right-hand side is
/// evaluated and store in `vars`.
///
/// Returns:
/// - `Ok(Some((start, end, value)))` : Successful assignment of value.
///
///  `start` & `end` are the byte offsets of variable in the source text.
///  `value` is the assigned value.
///
/// - `Ok(None)` — Unsuccessful assignment of value
///
/// # Errors
/// - The right-hand side fails to evaluate (e.g. an unbound variable).
/// - `VARIABLE_LIMIT` is exceeded.
pub fn try_assign(
    arena: &[Node],
    root: u32,
    vars: &mut VariableValues,
) -> Result<Option<(u32, u32, f64)>, String> {
    let Node::Equation(lhs, rhs) = &arena[root as usize] else {
        return Ok(None);
    };
    let (lhs, rhs) = (*lhs, *rhs);
    let (var_start, var_end, var_hash) = match &arena[lhs as usize] {
        Node::Variable(start, end, hash) => (*start, *end, *hash),
        _ => return Ok(None),
    };
    let value = evaluate(arena, rhs, vars).map_err(|e| e.to_string())?;
    vars.set(var_hash, value)?;
    Ok(Some((var_start, var_end, value)))
}

#[inline]
fn eval_angle(
    arena: &[Node],
    index: u32,
    vars: &VariableValues,
    f_rad: fn(f64) -> f64,
    f_deg: fn(f64) -> f64,
) -> Result<f64, EvaluationError> {
    let v = match &arena[index as usize] {
        Node::Deg(inner) => f_deg(evaluate(arena, *inner, vars)?),
        Node::Rad(inner) => f_rad(evaluate(arena, *inner, vars)?),
        _ => f_rad(evaluate(arena, index, vars)?),
    };
    domain(v, "Trig function is undefined at this angle")
}

/// `v` if finite, otherwise a domain error carrying `msg`. For functions where NaN or
/// ±inf means "undefined here" (sqrt(-1), ln(0), tan(90), ...).
#[inline]
fn domain(v: f64, msg: &'static str) -> Result<f64, EvaluationError> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(EvaluationError::Domain(msg))
    }
}

pub enum EvaluationResult {
    Verified {
        lhs: f64,
        rhs: f64,
    },
    Solved {
        name: String,
        values: [f64; 2],
        count: u8,
    },
    Value(f64),
}

/// Evaluates the node at `root` in `arena`, handling both plain expressions and equations.
///
/// If `root` is not an `Node::Equation`, it is evaluated directly via [`evaluate`] and
/// returned as `EvaluationResult::Value`.
///
/// If `root` is an `Node::Equation`, all distinct variables referenced in `arena` are
/// collected via [`collect_variables`], then filtered down to those not already bound in
/// `vars` via [`retain`]:
///
/// - **0 free variables**: both sides are evaluated and returned as `EvaluationResult::Verified`.
/// - **1 free variable**: the equation is solved for it via [`newton`] (trying a few initial
///   guesses), and the result is returned as `EvaluationResult::Solved`.\
///   If `-solution` is also a root (e.g. `x^2 = 4` → `±2`), both values are included.
/// - **2 + free variables**: evaluation is ambiguous, so an `Err` is returned listing the
///   unassigned variable names.
///
/// # Errors
/// - The variable limit (`VARIABLE_LIMIT`) is exceeded during collection.
/// - Evaluation of either side fails.
/// - `newton` fails to converge for a single free variable.
/// - More than one variable remains unassigned.
pub fn evaluate_or_solve(
    arena: &[Node],
    root: u32,
    vars: &VariableValues,
    src: &str,
) -> Result<EvaluationResult, String> {
    let (lhs_idx, rhs_idx) = match &arena[root as usize] {
        Node::Equation(l, r) => (*l, *r),
        _ => {
            let v = evaluate(arena, root, vars).map_err(|e| e.to_string())?;
            return Ok(EvaluationResult::Value(v));
        }
    };

    let mut free = collect_variables(arena, root);
    if free.overflow() {
        return Err(format!(
            "Cannot evaluate: variable limit ({VARIABLE_LIMIT}) exceeded"
        ));
    }
    free.retain(|(hash, _, _)| vars.get(*hash).is_none());

    match free.len() {
        0 => {
            let lhs_val = evaluate(arena, lhs_idx, vars).map_err(|e| e.to_string())?;
            let rhs_val = evaluate(arena, rhs_idx, vars).map_err(|e| e.to_string())?;
            Ok(EvaluationResult::Verified {
                lhs: lhs_val,
                rhs: rhs_val,
            })
        }

        1 => {
            let &(unknown_hash, start, end) = free.iter().next().unwrap();
            let name = src[start as usize..end as usize].to_string();

            let mut probe = vars.fork_probe(unknown_hash)?;
            let mut f = |x: f64| -> Result<f64, String> {
                probe.set_last(x);
                let l = evaluate(arena, lhs_idx, &probe).map_err(|e| e.to_string())?;
                let r = evaluate(arena, rhs_idx, &probe).map_err(|e| e.to_string())?;
                Ok(l - r)
            };

            let solution = newton_raphson(&mut f, 1.0)
                .or_else(|_| newton_raphson(&mut f, 0.0))
                .or_else(|_| newton_raphson(&mut f, -1.0))
                .or_else(|_| newton_raphson(&mut f, 10.0))
                .map_err(|_| {
                    format!("Could not solve for '{name}'; try assigning an initial guess manually")
                })?;

            const ROOT_TOL: f64 = 1e-6;
            let neg = -solution;
            let has_neg_root =
                solution.abs() > ROOT_TOL && f(neg).map(|v| v.abs() < ROOT_TOL).unwrap_or(false);

            let (values, count) = if has_neg_root {
                ([solution, neg], 2u8)
            } else {
                ([solution, 0.0], 1u8)
            };

            Ok(EvaluationResult::Solved {
                name,
                values,
                count,
            })
        }

        _ => {
            let mut msg = format!(
                "Cannot evaluate: {} variable{} still unassigned: ",
                free.len(),
                if free.len() == 1 { "" } else { "s" },
            );
            for (i, (_, start, end)) in free.iter().enumerate() {
                if i > 0 {
                    msg.push_str(", ");
                }
                msg.push_str(&src[*start as usize..*end as usize]);
            }
            msg.push_str(
                ".\nAssign values with  name=value  or leave exactly one free for solving.",
            );
            Err(msg)
        }
    }
}

/// Finds a root of `f` using Newton's method with a numerically estimated derivative,
/// starting from the initial guess `x0`.
///
/// The derivative at each step is approximated via central differences (`STEP_SIZE`).
/// Iteration stops early once `|f(x)|` or the step size falls below `TOLERANCE`, and gives up
/// after `MAX_ITER` iterations.
///
/// # Errors
/// - `f` returns an error at any evaluated point.
/// - The estimated derivative becomes too small (near-zero slope).
/// - The method fails to converge within `MAX_ITER` iterations.
fn newton_raphson(f: &mut impl FnMut(f64) -> Result<f64, String>, x0: f64) -> Result<f64, String> {
    const MAX_ITER: usize = 64;
    const TOLERANCE: f64 = 1e-10;
    const STEP_SIZE: f64 = 1e-7;

    let mut x = x0;
    let mut fx = f(x)?;
    for _ in 0..MAX_ITER {
        if fx.abs() < TOLERANCE {
            return Ok(x);
        }
        let fpx = (f(x + STEP_SIZE)? - f(x - STEP_SIZE)?) / (2.0 * STEP_SIZE);
        if fpx.abs() < 1e-14 {
            return Err("Derivative too small".to_string());
        }
        let x_new = x - fx / fpx;
        if (x_new - x).abs() < TOLERANCE {
            return Ok(x_new);
        }
        x = x_new;
        fx = f(x)?;
    }
    Err("Did not converge".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Tokenizer;
    use crate::parser::Parser;
    use crate::variables::{VARIABLE_LIMIT, VariableValues};

    fn try_eval(src: &str) -> Result<f64, EvaluationError> {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let vars = VariableValues::new();
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let root = Parser::new(&tokens, src, &mut arena).parse().unwrap();
        evaluate(&arena, root, &vars)
    }

    fn parse_and_eval(src: &str) -> f64 {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let vars = VariableValues::new();
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let root = Parser::new(&tokens, src, &mut arena).parse().unwrap();
        evaluate(&arena, root, &vars).unwrap()
    }

    fn eval_err(src: &str) -> String {
        try_eval(src).unwrap_err().to_string()
    }

    #[test]
    fn test_addition() {
        assert!((parse_and_eval("1+2") - 3.0).abs() < 1e-10);
    }

    #[test]
    fn test_precedence() {
        assert!((parse_and_eval("2+3*4") - 14.0).abs() < 1e-10);
    }

    #[test]
    fn test_right_assoc_pow() {
        assert!((parse_and_eval("2^3^2") - 512.0).abs() < 1e-10);
    }

    #[test]
    fn test_parentheses() {
        assert!((parse_and_eval("(2+3)*4") - 20.0).abs() < 1e-10);
    }

    #[test]
    fn test_division() {
        assert!((parse_and_eval("10.0/4.0") - 2.5).abs() < 1e-10);
    }

    #[test]
    fn test_decimal_edges() {
        assert!((parse_and_eval(".5+.25") - 0.75).abs() < 1e-10);
        assert!((parse_and_eval("5.+.5") - 5.5).abs() < 1e-10);
    }

    #[test]
    fn test_unary_minus() {
        assert!((parse_and_eval("-3+5") - 2.0).abs() < 1e-10);
        assert!((parse_and_eval("-(2+3)") - (-5.0)).abs() < 1e-10);
    }

    #[test]
    fn test_constants() {
        assert!((parse_and_eval("pi") - std::f64::consts::PI).abs() < 1e-12);
        assert!((parse_and_eval("e") - std::f64::consts::E).abs() < 1e-12);
    }

    #[test]
    fn test_sin() {
        assert!(parse_and_eval("sin(0)").abs() < 1e-10);
    }

    #[test]
    fn test_cos() {
        assert!((parse_and_eval("cos(0)") - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_sqrt() {
        assert!((parse_and_eval("sqrt(9)") - 3.0).abs() < 1e-10);
    }

    #[test]
    fn test_ln() {
        assert!((parse_and_eval("ln(e)") - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_plain_log_is_base_ten() {
        assert!((parse_and_eval("log(100)") - 2.0).abs() < 1e-10);
    }

    #[test]
    fn test_log_base_two() {
        assert!((parse_and_eval("log_2(8)") - 3.0).abs() < 1e-10);
    }

    #[test]
    fn test_log_base_ten() {
        assert!((parse_and_eval("log_10(100)") - 2.0).abs() < 1e-10);
    }

    #[test]
    fn test_nested_calls() {
        assert!((parse_and_eval("sqrt(sin(0)^2+cos(0)^2)") - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_complex() {
        assert!((parse_and_eval("2+3*(4-1)^2") - 29.0).abs() < 1e-10);
    }

    #[test]
    fn test_simple_assign() {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let mut vars = VariableValues::new();
        let src = "x=42";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let root = Parser::new(&tokens, src, &mut arena).parse().unwrap();
        let result = try_assign(&arena, root, &mut vars).unwrap();
        assert!(result.is_some());
        let (start, end, val) = result.unwrap();
        assert_eq!(&src[start as usize..end as usize], "x");
        assert!((val - 42.0).abs() < 1e-10);
    }

    #[test]
    fn test_assign_then_use() {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let mut vars = VariableValues::new();
        // Assign x=3
        let src = "x=3";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let root = Parser::new(&tokens, src, &mut arena).parse().unwrap();
        try_assign(&arena, root, &mut vars).unwrap();
        // evaluate x*x
        arena.clear();
        let src2 = "x*x";
        Tokenizer::new(src2).tokenize(&mut tokens).unwrap();
        let root2 = Parser::new(&tokens, src2, &mut arena).parse().unwrap();
        assert!((evaluate(&arena, root2, &vars).unwrap() - 9.0).abs() < 1e-10);
    }

    #[test]
    fn test_solve_linear() {
        // x+2=5  →  x=3
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let vars = VariableValues::new();
        let src = "x+2=5";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let root = Parser::new(&tokens, src, &mut arena).parse().unwrap();
        let result = evaluate_or_solve(&arena, root, &vars, src).unwrap();
        if let EvaluationResult::Solved { name, values, .. } = result {
            assert_eq!(name, "x");
            assert!((values[0] - 3.0).abs() < 1e-8);
        } else {
            panic!("expected Solved");
        }
    }

    #[test]
    fn test_solve_quadratic() {
        // x^2=9  →  x=3 or x=-3 (Newton from x0=1 → 3)
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let vars = VariableValues::new();
        let src = "x^2=9";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let root = Parser::new(&tokens, src, &mut arena).parse().unwrap();
        let result = evaluate_or_solve(&arena, root, &vars, src).unwrap();
        if let EvaluationResult::Solved { values, count, .. } = result {
            assert_eq!(count, 2, "expected two roots for x^2=9");
            for i in 0..count as usize {
                assert!(
                    (values[i].abs() - 3.0).abs() < 1e-8,
                    "root {} = {} not ≈ ±3",
                    i,
                    values[i]
                );
            }
        } else {
            panic!("expected Solved");
        }
    }

    #[test]
    fn test_too_many_free_vars_error() {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let vars = VariableValues::new();
        let src = "x+y=5";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let root = Parser::new(&tokens, src, &mut arena).parse().unwrap();
        assert!(evaluate_or_solve(&arena, root, &vars, src).is_err());
    }

    #[test]
    fn test_varstore_limit() {
        let mut vars = VariableValues::new();
        // Fill all VARIABLE_LIMIT slots with distinct hashes.
        for i in 0..VARIABLE_LIMIT {
            vars.set(i as u64 + 1, i as f64).unwrap(); // hash 0 is the zero-init sentinel; use 1..=64
        }
        // One more new key must be rejected.
        assert!(vars.set(VARIABLE_LIMIT as u64 + 1, 1.0).is_err());
        // Updating an existing key is always ok.
        vars.set(1u64, 99.0).unwrap();
    }

    #[test]
    fn test_trig_defaults_to_degrees() {
        assert_eq!(parse_and_eval("sin(30)"), 0.5);
        assert_eq!(parse_and_eval("cos(90)"), 0.0);
        assert!((parse_and_eval("sin(pi Rad)")).abs() < 1e-12);
        assert_eq!(parse_and_eval("sin(90 Deg)"), 1.0);
    }
    #[test]
    fn test_roots() {
        assert!((parse_and_eval("root_3(27)") - 3.0).abs() < 1e-10);
        assert!((parse_and_eval("root_3(-8)") + 2.0).abs() < 1e-10);
        assert!((parse_and_eval("root_2(16)") - 4.0).abs() < 1e-10);
        assert!((parse_and_eval("root_4(16)") - 2.0).abs() < 1e-10);
        assert!((parse_and_eval("cbrt(27)") - 3.0).abs() < 1e-10);
        assert!((parse_and_eval("cbrt(-8)") + 2.0).abs() < 1e-10);
        assert!(try_eval("root_4(-16)").is_err());
    }
    #[test]
    fn test_factorial() {
        assert_eq!(parse_and_eval("0!"), 1.0);
        assert_eq!(parse_and_eval("1!"), 1.0);
        assert_eq!(parse_and_eval("5!"), 120.0);
        assert_eq!(parse_and_eval("(2+3)!"), 120.0);
        assert_eq!(parse_and_eval("3!!"), 720.0);
        assert_eq!(parse_and_eval("-3!"), -6.0);
        assert!((parse_and_eval("2^3!") - 64.0).abs() < 1e-10);
        assert!(parse_and_eval("170!").is_finite());
    }

    #[test]
    fn test_factorial_domain_errors() {
        assert!(try_eval("(-1)!").is_err()); // note: -1! is -(1!) = -1, which is valid
        assert!(try_eval("2.5!").is_err());
        assert!(try_eval("171!").is_err());
    }

    #[test]
    fn test_scientific_notation() {
        assert!((parse_and_eval("2E3") - 2000.0).abs() < 1e-9);
        assert!((parse_and_eval("1.5E3") - 1500.0).abs() < 1e-9);
        assert!((parse_and_eval("2E-3") - 0.002).abs() < 1e-15);
        assert!((parse_and_eval("2E+3") - 2000.0).abs() < 1e-9);
        assert!((parse_and_eval(".5E1") - 5.0).abs() < 1e-12);
        assert!((parse_and_eval("1E3+1") - 1001.0).abs() < 1e-9);
        // Euler's constant is untouched
        assert!((parse_and_eval("2e") - 2.0 * std::f64::consts::E).abs() < 1e-12);
    }

    #[test]
    fn test_division_by_zero() {
        assert_eq!(eval_err("1/0"), "Division by zero");
        assert_eq!(eval_err("0/0"), "Division by zero");
        assert_eq!(eval_err("0^-1"), "Division by zero");
    }

    #[test]
    fn test_domain_errors() {
        for src in [
            "sqrt(-1)",
            "ln(0)",
            "ln(-1)",
            "log(0)",
            "log_2(0)",
            "log_1(5)",
            "log_0(5)",
            "asin(2)",
            "acos(-2)",
            "acosh(0.5)",
            "atanh(1)",
            "asec(0.5)",
            "root_2(-4)",
            "root_0(5)",
            "(-8)^0.5",
            "tan(90)",
            "sec(90)",
            "csc(0)",
            "cot(0)",
            "csch(0)",
            "coth(0)",
        ] {
            assert!(try_eval(src).is_err(), "{src} should fail");
        }
    }

    #[test]
    fn test_overflow_errors() {
        assert_eq!(eval_err("10^400"), "Result is out of range");
        assert_eq!(eval_err("1E300*1E300"), "Result is out of range");
        assert_eq!(eval_err("sinh(1000)"), "Result is out of range");
    }

    #[test]
    fn test_valid_edge_cases_still_work() {
        assert_eq!(parse_and_eval("0^0"), 1.0);
        assert_eq!(parse_and_eval("0/5"), 0.0);
        assert_eq!(parse_and_eval("tan(45)"), 1.0);
        assert!((parse_and_eval("coth(1000)") - 1.0).abs() < 1e-12);
    }

    #[test]
    fn test_assign_past_limit() {
        let mut vars = VariableValues::new();
        let mut tokens = Vec::new();
        let mut arena = Vec::new();

        for i in 0..=VARIABLE_LIMIT {
            let a = (b'a' + (i / 26) as u8) as char;
            let b = (b'a' + (i % 26) as u8) as char;
            let src = format!("q{a}{b}=1");

            arena.clear();
            Tokenizer::new(&src).tokenize(&mut tokens).unwrap();
            let root = Parser::new(&tokens, &src, &mut arena).parse().unwrap();
            let result = try_assign(&arena, root, &mut vars);

            assert_eq!(
                result.is_err(),
                i == VARIABLE_LIMIT,
                "line {}: {src}",
                i + 1
            );
        }
    }
}
