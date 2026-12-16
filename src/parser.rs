use crate::angles::AngleMode;
use crate::hash::keyword_hash;
use crate::lexer::{KW_DEG, KW_RAD, Token, Tokenizer};

const KW_LN: u64 = keyword_hash(b"ln");
const KW_LOG: u64 = keyword_hash(b"log");

const KW_SIN: u64 = keyword_hash(b"sin");
const KW_COS: u64 = keyword_hash(b"cos");
const KW_TAN: u64 = keyword_hash(b"tan");

const KW_SEC: u64 = keyword_hash(b"sec");
const KW_CSC: u64 = keyword_hash(b"csc");
const KW_COT: u64 = keyword_hash(b"cot");

const KW_SQRT: u64 = keyword_hash(b"sqrt");
const KW_CBRT: u64 = keyword_hash(b"cbrt");

const KW_PI: u64 = keyword_hash(b"pi");
const KW_E: u64 = keyword_hash(b"e");

const KW_ASIN: u64 = keyword_hash(b"asin");
const KW_ACOS: u64 = keyword_hash(b"acos");
const KW_ATAN: u64 = keyword_hash(b"atan");

const KW_ACSC: u64 = keyword_hash(b"acsc");
const KW_ASEC: u64 = keyword_hash(b"asec");
const KW_ACOT: u64 = keyword_hash(b"acot");

const KW_SINH: u64 = keyword_hash(b"sinh");
const KW_COSH: u64 = keyword_hash(b"cosh");
const KW_TANH: u64 = keyword_hash(b"tanh");

const KW_SECH: u64 = keyword_hash(b"sech");
const KW_COTH: u64 = keyword_hash(b"coth");
const KW_CSCH: u64 = keyword_hash(b"csch");

const KW_ASINH: u64 = keyword_hash(b"asinh");
const KW_ACOSH: u64 = keyword_hash(b"acosh");
const KW_ATANH: u64 = keyword_hash(b"atanh");

const KW_ACOTH: u64 = keyword_hash(b"acoth");
const KW_ACSCH: u64 = keyword_hash(b"acsch");
const KW_ASECH: u64 = keyword_hash(b"asech");

pub const BP_EQUALS: u8 = 5;
pub const BP_ADD: u8 = 10;
pub const BP_MUL: u8 = 20;
pub const BP_EXP: u8 = 30;
pub const BP_UNARY: u8 = 25;
pub const BP_FACTORIAL: u8 = 40;

const fn lbp(token: &Token) -> u8 {
    match token {
        Token::Equals => BP_EQUALS,
        Token::Plus | Token::Minus => BP_ADD,
        Token::Multiply | Token::Divide | Token::LeftParenthesis => BP_MUL,
        Token::Exponent => BP_EXP,
        Token::Factorial => BP_FACTORIAL,
        // Number, Variable, RightParenthesis, EndOfFile
        _ => 0,
    }
}
const fn rbp(token: &Token) -> u8 {
    match token {
        Token::Equals => BP_EQUALS - 1,
        Token::Plus | Token::Minus => BP_ADD,
        Token::Multiply | Token::Divide => BP_MUL,
        Token::Exponent => BP_EXP - 1,
        // Number, Variable, Factorial, LeftParenthesis, RightParenthesis, EndOfFile
        _ => 0,
    }
}

const MAX_DEPTH: u8 = 128;

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Number(f64),
    Constant(f64),
    Variable(u32, u32, u64),

    Neg(u32),

    Add(u32, u32),
    Sub(u32, u32),
    Mul(u32, u32),
    Div(u32, u32),
    Pow(u32, u32),

    Deg(u32),
    Rad(u32),

    Sin(u32),
    Cos(u32),
    Tan(u32),

    Sec(u32),
    Csc(u32),
    Cot(u32),

    Asin(u32),
    Acos(u32),
    Atan(u32),

    Acsc(u32),
    Asec(u32),
    Acot(u32),

    Sinh(u32),
    Cosh(u32),
    Tanh(u32),

    Sech(u32),
    Csch(u32),
    Coth(u32),

    Asinh(u32),
    Acosh(u32),
    Atanh(u32),

    Asech(u32),
    Acsch(u32),
    Acoth(u32),

    Ln(u32),
    Log(u32),
    LogBase(u32, u32),

    Sqrt(u32),
    Cbrt(u32),
    Root(u32, u32),

    Factorial(u32),

    Equation(u32, u32),
}

pub struct Parser<'src> {
    tokens: &'src [Token],
    src: &'src str,
    position: usize,
    angle: AngleMode,
    depth: u8,
}

impl<'src> Parser<'src> {
    pub fn new(tokens: &'src [Token], src: &'src str) -> Self {
        Parser {
            tokens,
            src,
            position: 0,
            angle: AngleMode::default(),
            depth: 0,
        }
    }

    /// Sets the angle unit
    pub fn set_angle(mut self, mode: AngleMode) -> Self {
        self.angle = mode;
        self
    }

    /// Parses the full token stream into a single expression, consuming the parser.
    /// Appends the nodes to `arena` and returns the index of the root node.
    ///
    /// # Errors:
    /// Returns `Err` if the tokens don't form a valid expression, or if any non-`Token::EndOfFile`
    /// token remains afterwards (e.g. the `4` in `"2+3 4"`).
    ///
    /// # Example:
    /// ```rust
    /// use expression::lexer::Tokenizer;
    /// use expression::parser::{Node, Parser};
    ///
    /// let mut tokens = Vec::new();
    /// let mut arena = Vec::new();
    /// let src = "x^2+2*x=2*x-3";
    /// Tokenizer::new(src).tokenize(&mut tokens).unwrap();
    /// let root = Parser::new(&tokens, src).parse(&mut arena).unwrap();
    ///
    /// assert!(matches!(arena[root as usize], Node::Equation(_, _)));
    /// ```
    pub fn parse(mut self, arena: &mut Vec<Node>) -> Result<u32, String> {
        let root = self.pratt_parse(arena, 0)?;
        if !matches!(self.peek(), Token::EndOfFile) {
            return Err(unexpected_trailing_error(self.peek(), self.src));
        }
        Ok(root)
    }

    /// Parses an expression, consuming infix operators while their `lbp`
    /// exceeds `rbp`. Pushes the nodes it creates onto `arena` and returns the
    /// index of the expression's root node.
    ///
    /// # Errors:
    /// Returns `Err` if the token stream doesn't form a valid expression
    /// from the current position, or nests deeper than `MAX_DEPTH`.
    fn pratt_parse(&mut self, arena: &mut Vec<Node>, rbp: u8) -> Result<u32, String> {
        if self.depth >= MAX_DEPTH {
            return Err(too_deeply_nested_error());
        }
        self.depth += 1;
        let left = self.nud(arena)?;
        let expression = self.parse_infix(arena, left, rbp)?;
        self.depth -= 1;
        Ok(expression)
    }

    /// Extends `left` with every following operator whose `lbp` exceeds `rbp`.
    /// Returns the index of the resulting root node, or `left` unchanged if no
    /// operator applies.
    ///
    /// # Errors:
    /// Returns `Err` if any [`Self::led`] call fails.
    fn parse_infix(
        &mut self,
        arena: &mut Vec<Node>,
        mut left: u32,
        rbp: u8,
    ) -> Result<u32, String> {
        while lbp(self.peek()) > rbp {
            left = self.led(arena, left)?;
        }
        Ok(left)
    }

    /// Parses a primary expression (number, constant, variable, unary minus,
    /// function call, or parenthesized group) starting at the current token.
    ///
    /// Pushes the nodes it creates onto `arena` and returns the index of the
    /// node for the whole primary expression.
    ///
    /// # Errors:
    /// - The current token can't start an expression, e.g. an infix operator or
    ///   `EndOfFile` in prefix position (`"*2"`, `"1+"`).
    /// - A number literal is outside the `f64` range (`"1E999"`).
    /// - `Deg`/`Rad` appears outside a trig argument (`"Deg = 5"`).
    /// - A `log_`/`root_` subscript is empty or invalid (`"log_(8)"`).
    /// - A function call or group is missing its closing `)` (`"sin(30"`).
    /// - Nesting exceeds `MAX_DEPTH`.
    ///
    /// # Example:
    /// | Input       | Result                                                        |
    /// |-------------|---------------------------------------------------------------|
    /// | `3.5`       | `Number(3.5)`                                                 |
    /// | `pi`, `e`   | `Constant(..)`                                                |
    /// | `x`         | `Variable(..)`                                                |
    /// | `x(3)`      | `Variable(..)`; `(` is left for [`Self::led`] (implicit `*`)  |
    /// | `sin(30)`   | `Sin(Deg(30))`; the wrapper follows the parser's angle mode   |
    /// | `sin(1 Rad)`| `Sin(Rad(1))`; an explicit suffix overrides the mode          |
    /// | `sqrt(x)`   | `Sqrt(x)` (likewise `ln`, `cbrt`, `cosh`, ...)                |
    /// | `log_2(8)`  | `LogBase(2, 8)`                                               |
    /// | `root_3(8)` | `Root(3, 8)`                                                  |
    /// | `-x`        | `Neg(x)`; binds tighter than `*`/`/`, looser than `^` ([`BP_UNARY`]) |
    /// | `(1+2)`     | the inner `Add(..)`; no wrapper node                          |
    fn nud(&mut self, arena: &mut Vec<Node>) -> Result<u32, String> {
        let token = self.consume();
        match token {
            Token::Number { start, end } => {
                let raw = &self.src[start as usize..end as usize];
                let value: f64 = raw.parse().unwrap();
                if !value.is_finite() {
                    return Err(number_out_of_range(raw));
                }
                Ok(push_node(arena, Node::Number(value)))
            }

            Token::Variable { start, end, hash } => {
                if hash == KW_PI {
                    return Ok(push_node(arena, Node::Constant(std::f64::consts::PI)));
                }
                if hash == KW_E {
                    return Ok(push_node(arena, Node::Constant(std::f64::consts::E)));
                }
                if hash == KW_DEG || hash == KW_RAD {
                    return Err(
                        "Deg/Rad is only valid at the end of a trig function's argument"
                            .to_string(),
                    );
                }
                if matches!(self.peek(), Token::LeftParenthesis) {
                    let name = &self.src[start as usize..end as usize];

                    if name.starts_with("log_") {
                        let base = self.parse_subscript(arena, start, end, "log_", "base")?;
                        self.advance(); // eat '('
                        let arg = self.pratt_parse(arena, 0)?;
                        self.expect_right_parenthesis()?;
                        return Ok(push_node(arena, Node::LogBase(base, arg)));
                    }
                    if name.starts_with("root_") {
                        let index = self.parse_subscript(arena, start, end, "root_", "index")?;
                        self.advance(); // eat '('
                        let arg = self.pratt_parse(arena, 0)?;
                        self.expect_right_parenthesis()?;
                        return Ok(push_node(arena, Node::Root(index, arg)));
                    }

                    if function_node(hash, 0).is_some() {
                        self.advance(); // eat '('
                        let mut arg = self.pratt_parse(arena, 0)?;
                        if is_forward_trig(hash) {
                            arg = self.parse_angle_unit(arena, arg);
                        }
                        self.expect_right_parenthesis()?;
                        if let Some(node) = function_node(hash, arg) {
                            return Ok(push_node(arena, node));
                        }
                    }
                }

                Ok(push_node(arena, Node::Variable(start, end, hash)))
            }

            Token::Minus => {
                let inner = self.pratt_parse(arena, BP_UNARY)?;
                Ok(push_node(arena, Node::Neg(inner)))
            }

            Token::LeftParenthesis => {
                let inner = self.pratt_parse(arena, 0)?;
                self.expect_right_parenthesis()?;
                Ok(inner)
            }

            other => Err(unexpected_prefix_error(&other)),
        }
    }

    /// Parses the infix/postfix continuation of `left`, using the just-consumed
    /// token as the operator.
    ///
    /// Pushes the nodes it creates onto `arena` and returns the index of the
    /// node combining `left` with its right operand (if any).
    ///
    /// # Errors:
    /// - The right operand fails to parse (`"1+"`).
    /// - `Token::LeftParenthesis` is not followed by a matching `)` (`"2(3"`).
    /// - The consumed token isn't a valid infix operator (not reachable through
    ///   [`Self::parse_infix`], which only passes tokens with a non-zero `lbp`).
    ///
    /// # Example:
    /// | Token          | Associativity | Result                                          |
    /// |----------------|---------------|-------------------------------------------------|
    /// | `=`            | right         | `Equation(left, right)`                         |
    /// | `+` `-` `*` `/`| left          | `Add` / `Sub` / `Mul` / `Div`                   |
    /// | `^`            | right         | `Pow(left, right)`                              |
    /// | `(`            | implicit `*`  | `Mul(left, group)`; `^`/`!` bind to the group first, so `2(3)^2` is `2*(3^2)` |
    /// | `!`            | postfix       | `Factorial(left)`                               |
    fn led(&mut self, arena: &mut Vec<Node>, left: u32) -> Result<u32, String> {
        let token = self.consume();
        match token {
            Token::Equals => {
                let right = self.pratt_parse(arena, rbp(&token))?;
                Ok(push_node(arena, Node::Equation(left, right)))
            }
            Token::Plus => {
                let right = self.pratt_parse(arena, rbp(&token))?;
                Ok(push_node(arena, Node::Add(left, right)))
            }
            Token::Minus => {
                let right = self.pratt_parse(arena, rbp(&token))?;
                Ok(push_node(arena, Node::Sub(left, right)))
            }
            Token::Multiply => {
                let right = self.pratt_parse(arena, rbp(&token))?;
                Ok(push_node(arena, Node::Mul(left, right)))
            }
            Token::Divide => {
                let right = self.pratt_parse(arena, rbp(&token))?;
                Ok(push_node(arena, Node::Div(left, right)))
            }
            Token::Exponent => {
                let right = self.pratt_parse(arena, rbp(&token))?;
                Ok(push_node(arena, Node::Pow(left, right)))
            }
            Token::LeftParenthesis => {
                let group = self.pratt_parse(arena, 0)?;
                self.expect_right_parenthesis()?;
                // `^` and `!` bind to the group first: 2(3)^2 is 2*(3^2)
                let right = self.parse_infix(arena, group, BP_MUL)?;
                Ok(push_node(arena, Node::Mul(left, right)))
            }
            Token::Factorial => Ok(push_node(arena, Node::Factorial(left))),
            other => Err(unexpected_infix_error(&other)),
        }
    }

    /// Returns `Token` at the current `position` and advances `position` by 1.
    #[inline]
    fn consume(&mut self) -> Token {
        let token = self.peek().clone();
        self.position += 1;
        token
    }

    /// Returns `Token` at the current `position`.
    #[inline]
    fn peek(&self) -> &Token {
        self.tokens.get(self.position).unwrap_or(&Token::EndOfFile)
    }

    /// Skips to the next position.
    #[inline]
    fn advance(&mut self) {
        self.position += 1;
    }

    /// Parses the subscript after `prefix` (e.g. the `2` in `log_2`) as its own
    /// expression and returns its arena index. `start`/`end` span the full variable;
    /// the subscript's token offsets are shifted to match `self.src` so errors point at the right place.
    ///
    /// # Errors:
    /// Returns `Err` if nothing follows `prefix` ("Expected {label} after {prefix}"),
    /// or if the subscript fails to tokenize or parse.
    fn parse_subscript(
        &mut self,
        arena: &mut Vec<Node>,
        start: u32,
        end: u32,
        prefix: &str,
        label: &str,
    ) -> Result<u32, String> {
        let sub_start = start + prefix.len() as u32;
        if sub_start >= end {
            return Err(format!("Expected {label} after {prefix}"));
        }

        let sub_src = &self.src[sub_start as usize..end as usize];
        let mut tokens = Vec::new();
        Tokenizer::new(sub_src)
            .tokenize(&mut tokens)
            .map_err(|e| format!("Invalid {label}: {e}"))?;
        offset_tokens(&mut tokens, sub_start);

        let mut parser = Parser::new(&tokens, self.src).set_angle(self.angle);
        parser.depth = self.depth;
        parser.parse(arena)
    }

    /// Called after a forward-trig argument is parsed. Consumes a trailing `Deg`/`Rad`
    /// if present, otherwise falls back to the parser's default mode.
    /// Returns the index of the `Deg`/`Rad` node wrapping `arg`.
    fn parse_angle_unit(&mut self, arena: &mut Vec<Node>, arg: u32) -> u32 {
        let unit = match self.peek() {
            Token::Variable { hash, .. } if *hash == KW_DEG => Some(AngleMode::Degrees),
            Token::Variable { hash, .. } if *hash == KW_RAD => Some(AngleMode::Radians),
            _ => None,
        };
        let mode = match unit {
            Some(angle) => {
                self.advance();
                angle
            }
            None => self.angle,
        };
        push_node(
            arena,
            match mode {
                AngleMode::Degrees => Node::Deg(arg),
                AngleMode::Radians => Node::Rad(arg),
            },
        )
    }

    /// Consumes the current token if it's `Token::RightParenthesis`
    ///
    /// # Errors:
    /// Returns `Err` if the current token is not `Token::RightParenthesis`.
    #[inline]
    fn expect_right_parenthesis(&mut self) -> Result<(), String> {
        if !matches!(self.peek(), Token::RightParenthesis) {
            return Err(expected_right_parenthesis_error(self.peek()));
        }
        self.advance();
        Ok(())
    }
}

/// Appends a `Node` to `arena` and returns its index.
///
/// Arena indices are `u32`; parsing an expression that produces more than `u32::MAX` nodes will silently wrap.
#[inline]
fn push_node(arena: &mut Vec<Node>, node: Node) -> u32 {
    let index = arena.len() as u32;
    arena.push(node);
    index
}

/// Shifts every `Token::Number` and `Token::Variable`'s `start`/`end`
/// span by `offset`, in place.
///
/// Used after tokenizing a source substring (e.g. a `log_<base>` slice)
/// so its tokens' spans line up with the original full source instead
/// of being relative to the substring.
///
/// Tokens with no span (operators, parentheses, `EndOfFile`, etc.) are
/// left unchanged.
#[inline]
fn offset_tokens(tokens: &mut [Token], offset: u32) {
    for token in tokens {
        match token {
            Token::Number { start, end } | Token::Variable { start, end, .. } => {
                *start += offset;
                *end += offset;
            }
            _ => {}
        }
    }
}

/// Resolves a function hash to its corresponding `Node`.
///
/// The supplied `arg` is stored in the resulting `Node`.
///
/// Returns `None` if the supplied `hash` doesn't match any of the supported functions' hash.
#[inline]
fn function_node(hash: u64, arg: u32) -> Option<Node> {
    Some(match hash {
        KW_SIN => Node::Sin(arg),
        KW_COS => Node::Cos(arg),
        KW_TAN => Node::Tan(arg),

        KW_LN => Node::Ln(arg),
        KW_LOG => Node::Log(arg),

        KW_SQRT => Node::Sqrt(arg),
        KW_CBRT => Node::Cbrt(arg),

        KW_SEC => Node::Sec(arg),
        KW_CSC => Node::Csc(arg),
        KW_COT => Node::Cot(arg),

        KW_ASIN => Node::Asin(arg),
        KW_ACOS => Node::Acos(arg),
        KW_ATAN => Node::Atan(arg),

        KW_ACSC => Node::Acsc(arg),
        KW_ASEC => Node::Asec(arg),
        KW_ACOT => Node::Acot(arg),

        KW_SINH => Node::Sinh(arg),
        KW_COSH => Node::Cosh(arg),
        KW_TANH => Node::Tanh(arg),

        KW_SECH => Node::Sech(arg),
        KW_CSCH => Node::Csch(arg),
        KW_COTH => Node::Coth(arg),

        KW_ASINH => Node::Asinh(arg),
        KW_ACOSH => Node::Acosh(arg),
        KW_ATANH => Node::Atanh(arg),

        KW_ASECH => Node::Asech(arg),
        KW_ACSCH => Node::Acsch(arg),
        KW_ACOTH => Node::Acoth(arg),
        _ => return None,
    })
}

#[inline]
fn is_forward_trig(hash: u64) -> bool {
    matches!(hash, KW_SIN | KW_COS | KW_TAN | KW_SEC | KW_CSC | KW_COT)
}

// Error Handles-----------------------------------------------------------
#[cold]
#[inline(never)]
fn number_out_of_range(raw: &str) -> String {
    format!(
        "Number out of range: '{raw}'. Value must be within ±{:.16E}",
        f64::MAX
    )
}

#[cold]
#[inline(never)]
fn unexpected_prefix_error(token: &Token) -> String {
    format!("Unexpected token in expression: {:?}", token)
}

#[cold]
#[inline(never)]
fn unexpected_infix_error(token: &Token) -> String {
    format!("Unexpected token: {:?}", token)
}

#[cold]
#[inline(never)]
fn unexpected_trailing_error(token: &Token, src: &str) -> String {
    match token {
        Token::Number { start, end } | Token::Variable { start, end, .. } => {
            format!(
                "Unexpected trailing token: '{}'",
                &src[*start as usize..*end as usize]
            )
        }
        other => format!("Unexpected trailing token: {:?}", other),
    }
}

#[cold]
#[inline(never)]
fn expected_right_parenthesis_error(found: &Token) -> String {
    if let Token::Variable { hash, .. } = found
        && (*hash == KW_DEG || *hash == KW_RAD)
    {
        return "Deg/Rad must appear once, at the end of a trig function's argument".to_string();
    }
    format!("Expected ')', found {:?}", found)
}

#[cold]
#[inline(never)]
fn too_deeply_nested_error() -> String {
    format!("Expression is nested too deeply (limit: {MAX_DEPTH})")
}
//----------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Tokenizer;

    fn try_parse(src: &str) -> Result<(Vec<Node>, u32), String> {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        Tokenizer::new(src).tokenize(&mut tokens)?;
        let root = Parser::new(&tokens, src).parse(&mut arena)?;
        Ok((arena, root))
    }

    #[test]
    fn test_fn_function_node() {
        let node = function_node(KW_SIN, 30);
        assert_eq!(node, Some(Node::Sin(30)));
        assert_eq!(function_node(0, 30), None);
    }

    #[test]
    fn test_fn_consume() {
        let src = "2x+3";
        let mut tokens = Vec::new();
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let mut parser = Parser::new(&tokens, src);
        assert_eq!(parser.consume(), Token::Number { start: 0, end: 1 });
        assert_eq!(parser.position, 1);
    }

    #[test]
    fn test_fn_push() {
        let mut arena = Vec::new();
        assert_eq!(push_node(&mut arena, Node::Number(42.0)), 0);
        assert_eq!(arena.len(), 1);
    }

    #[test]
    fn test_fn_parse() {
        use std::assert_matches;
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let src = "x^2+2*x=2*x-3";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let root = Parser::new(&tokens, src).parse(&mut arena).unwrap();
        assert_matches!(arena[root as usize], Node::Equation(_, _));
    }

    #[test]
    fn test_log_base_number_parse() {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let src = "log_2(8)";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let root = Parser::new(&tokens, src).parse(&mut arena).unwrap();

        let Node::LogBase(base, arg) = arena[root as usize] else {
            panic!("Expected LogBase");
        };
        assert_eq!(arena[base as usize], Node::Number(2.0));
        assert_eq!(arena[arg as usize], Node::Number(8.0));
    }

    #[test]
    fn test_log_base_variables_parse() {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let src = "log_b(k)";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let root = Parser::new(&tokens, src).parse(&mut arena).unwrap();

        let Node::LogBase(base, arg) = arena[root as usize] else {
            panic!("Expected LogBase");
        };
        match arena[base as usize] {
            Node::Variable(start, end, _) => assert_eq!(&src[start as usize..end as usize], "b"),
            ref other => panic!("Expected base variable, got {other:?}"),
        }
        match arena[arg as usize] {
            Node::Variable(start, end, _) => assert_eq!(&src[start as usize..end as usize], "k"),
            ref other => panic!("Expected argument variable, got {other:?}"),
        }
    }

    #[test]
    fn test_log_base_symbolic_parse() {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let src = "log_x(k)";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let root = Parser::new(&tokens, src).parse(&mut arena).unwrap();

        assert!(matches!(arena[root as usize], Node::LogBase(_, _)));
    }

    #[test]
    fn test_plain_log_stays_base_ten_parse() {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let src = "log(100)";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let root = Parser::new(&tokens, src).parse(&mut arena).unwrap();

        assert!(matches!(arena[root as usize], Node::Log(_)));
    }

    #[test]
    fn test_empty_log_base_errors() {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let src = "log_(8)";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let err = Parser::new(&tokens, src).parse(&mut arena).unwrap_err();

        assert!(err.contains("Expected base after log_"));
    }

    #[test]
    fn test_grouped_log_base_errors() {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let src = "log_(2+1)(27)";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let err = Parser::new(&tokens, src).parse(&mut arena).unwrap_err();

        assert!(err.contains("Expected base after log_"));
    }

    #[test]
    fn test_empty_log_argument_errors() {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let src = "log_2()";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let err = Parser::new(&tokens, src).parse(&mut arena).unwrap_err();

        assert!(err.contains("Unexpected token in expression"));
    }

    #[test]
    fn test_bare_log_base_remains_variable() {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let src = "log_2";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let root = Parser::new(&tokens, src).parse(&mut arena).unwrap();

        assert!(matches!(arena[root as usize], Node::Variable(_, _, _)));
    }

    #[test]
    fn test_log_base_without_parentheses_errors() {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let src = "log_2 8";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let err = Parser::new(&tokens, src).parse(&mut arena).unwrap_err();

        assert!(err.contains("Unexpected trailing token"));
    }

    #[test]
    fn test_arena_capacity_preserved_on_error() {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        Tokenizer::new("1+2*3").tokenize(&mut tokens).unwrap();
        Parser::new(&tokens, "1+2*3").parse(&mut arena).unwrap();
        let cap = arena.capacity();
        arena.clear();
        Tokenizer::new("1+").tokenize(&mut tokens).unwrap();
        let _ = Parser::new(&tokens, "1+").parse(&mut arena);
        assert_eq!(arena.capacity(), cap);
    }

    #[test]
    fn test_trig_default_wraps_in_deg() {
        // Parser::new defaults to Degrees
        let (arena, root) = try_parse("sin(30)").unwrap();
        let Node::Sin(a) = arena[root as usize] else {
            panic!()
        };
        assert!(matches!(arena[a as usize], Node::Deg(_)));
    }

    #[test]
    fn test_explicit_rad_overrides_default() {
        let (arena, root) = try_parse("sin(pi Rad)").unwrap();
        let Node::Sin(a) = arena[root as usize] else {
            panic!()
        };
        assert!(matches!(arena[a as usize], Node::Rad(_)));
    }

    #[test]
    fn test_unit_rejections() {
        for src in [
            "sin(30 Deg Deg)",
            "sin(Deg)",
            "sin(30 Deg + 1)",
            "x(30 Deg)",
            "Deg = 5",
            "30 Deg",
            "sinh(30 Deg)",
        ] {
            assert!(try_parse(src).is_err());
        }
    }
    #[test]
    fn test_radians_mode_wraps_bare_trig_in_rad() {
        let mut tokens = Vec::new();
        let mut arena = Vec::new();
        let src = "sin(30)";
        Tokenizer::new(src).tokenize(&mut tokens).unwrap();
        let root = Parser::new(&tokens, src)
            .set_angle(AngleMode::Radians)
            .parse(&mut arena)
            .unwrap();
        let Node::Sin(a) = arena[root as usize] else {
            panic!()
        };
        assert!(matches!(arena[a as usize], Node::Rad(_)));
    }

    #[test]
    fn test_trailing_token_message_shows_text() {
        let err = try_parse("sin 30").unwrap_err();
        assert!(err.contains("'30'"), "got: {err}");
    }

    #[test]
    fn test_root_parse() {
        let (arena, root) = try_parse("root_3(8)").unwrap();
        let Node::Root(n, x) = arena[root as usize] else {
            panic!("Expected Root")
        };
        assert_eq!(arena[n as usize], Node::Number(3.0));
        assert_eq!(arena[x as usize], Node::Number(8.0));

        assert!(
            try_parse("root_(8)")
                .unwrap_err()
                .contains("Expected index after root_")
        );
    }

    #[test]
    fn test_cbrt_parse() {
        let (arena, root) = try_parse("cbrt(8)").unwrap();
        let Node::Cbrt(a) = arena[root as usize] else {
            panic!("Expected Cbrt")
        };
        assert_eq!(arena[a as usize], Node::Number(8.0));
    }

    #[test]
    fn test_factorial_precedence() {
        // -3! parses as -(3!)
        let (arena, root) = try_parse("-3!").unwrap();
        let Node::Neg(inner) = arena[root as usize] else {
            panic!("expected Neg")
        };
        assert!(matches!(arena[inner as usize], Node::Factorial(_)));

        // 2^3! parses as 2^(3!)
        let (arena, root) = try_parse("2^3!").unwrap();
        let Node::Pow(_, exp) = arena[root as usize] else {
            panic!("expected Pow")
        };
        assert!(matches!(arena[exp as usize], Node::Factorial(_)));

        // (2+1)! applies to the whole group
        let (arena, root) = try_parse("(2+1)!").unwrap();
        let Node::Factorial(inner) = arena[root as usize] else {
            panic!("expected Factorial")
        };
        assert!(matches!(arena[inner as usize], Node::Add(_, _)));

        // 3!! is (3!)!
        let (arena, root) = try_parse("3!!").unwrap();
        let Node::Factorial(inner) = arena[root as usize] else {
            panic!("expected Factorial")
        };
        assert!(matches!(arena[inner as usize], Node::Factorial(_)));
    }

    #[test]
    fn test_factorial_rejections() {
        assert!(try_parse("!3").is_err()); // nothing to apply to
        assert!(try_parse("3! 4").is_err()); // trailing token
    }

    #[test]
    fn test_number_out_of_range() {
        assert!(try_parse("1E999").is_err());
        assert!(try_parse("1E-999").is_err());
        assert!(try_parse("0.5E-400").is_err());
    }

    #[test]
    fn test_zero_literals_still_fine() {
        assert!(try_parse("0").is_ok());
        assert!(try_parse("0.000").is_ok());
        assert!(try_parse("0E-999").is_ok());
        assert!(try_parse("1E-320").is_ok()); // tiny but still nonzero
    }

    #[test]
    fn test_implicit_multiply_precedence() {
        // `^` and `!` apply to the group, not to the whole product
        for src in ["2(3)^2", "x(3)^2", "(2)(3)^2"] {
            let (arena, root) = try_parse(src).unwrap();
            let Node::Mul(_, right) = arena[root as usize] else {
                panic!("{src}: expected Mul");
            };
            assert!(matches!(arena[right as usize], Node::Pow(_, _)), "{src}");
        }

        let (arena, root) = try_parse("x(3)!").unwrap();
        let Node::Mul(_, right) = arena[root as usize] else {
            panic!("expected Mul");
        };
        assert!(matches!(arena[right as usize], Node::Factorial(_)));

        // x(3) in an exponent behaves like 2(3): (2^x)*3
        let (arena, root) = try_parse("2^x(3)").unwrap();
        let Node::Mul(left, _) = arena[root as usize] else {
            panic!("expected Mul");
        };
        assert!(matches!(arena[left as usize], Node::Pow(_, _)));
    }

    #[test]
    fn test_deep_nesting_errors() {
        for open in ["(", "-", "x(", "sin(", "2^", "log_2("] {
            let src = open.repeat(10_000);
            assert!(try_parse(&src).is_err());
        }
    }
}
