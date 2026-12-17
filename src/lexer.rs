use crate::hash::{EMPTY, keyword_hash, update};

pub const KW_DEG: u64 = keyword_hash(b"Deg");
pub const KW_RAD: u64 = keyword_hash(b"Rad");

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Token {
    Number { start: u32, end: u32 },
    Variable { start: u32, end: u32, hash: u64 },
    Plus,
    Minus,
    Multiply,
    Divide,
    Exponent,
    LeftParenthesis,
    RightParenthesis,
    Equals,
    Factorial,
    EndOfFile,
}

pub struct Tokenizer<'src> {
    src: &'src str,
    pos: usize,
}

impl<'src> Tokenizer<'src> {
    pub fn new(input: &'src str) -> Self {
        Tokenizer { src: input, pos: 0 }
    }

    /// Tokenizes the `Tokenizer`'s source string into a Vector of `Token`, replacing any existing contents.
    ///
    /// `Token::EndOfFile` is always appended as the final token - marking the end of input.
    ///
    /// A number immediately followed by an Variable with no operator between
    /// them implicitly inserts `Token::Multiply` between them.
    ///
    /// E.g., "2x" -> (`Token::Number`, `Token::Multiply`, `Token::Variable`)
    ///
    /// # Errors
    /// Returns `Err` if the source contains a byte that isn't valid `Token` variant.
    ///
    /// # Example:
    /// ```rust
    /// use expression::lexer::{Token, Tokenizer};
    ///
    /// let src = "2x+3";
    /// let mut expression = Tokenizer::new(src);
    /// let mut tokens = Vec::new();
    /// expression.tokenize(&mut tokens).unwrap();
    ///
    /// assert_eq!(tokens.len(), 6);
    /// assert_eq!(tokens[0], Token::Number { start: 0, end: 1 });
    /// assert_eq!(tokens[1], Token::Multiply);
    /// assert!(matches!(tokens[2], Token::Variable { .. }));
    /// assert_eq!(tokens[3], Token::Plus);
    /// assert_eq!(tokens[4], Token::Number { start: 3, end: 4 });
    /// assert_eq!(tokens[5], Token::EndOfFile);
    /// ```
    pub fn tokenize(&mut self, tokens: &mut Vec<Token>) -> Result<(), String> {
        self.pos = 0;
        tokens.clear();
        tokens.reserve(self.src.len() / 2 + 2);
        loop {
            let byte = match self.current() {
                None => {
                    tokens.push(Token::EndOfFile);
                    break;
                }
                Some(b) => b,
            };

            match byte {
                b' ' | b'\t' | b'\n' | b'\r' => {
                    self.advance();
                }

                b'0'..=b'9' | b'.' => {
                    let token = self.read_number()?;
                    // implicit multiply: "2x" → Number Asterisk Variable
                    // doesn't perform for "Deg" and "Rad"
                    let implicit = self.current().is_some_and(is_variable)
                        && !matches!(self.peek_hash(), KW_DEG | KW_RAD);
                    tokens.push(token);
                    if implicit {
                        tokens.push(Token::Multiply);
                    }
                }

                b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                    tokens.push(self.read_variable());
                }

                b'+' => {
                    self.advance();
                    tokens.push(Token::Plus);
                }

                b'-' => {
                    self.advance();
                    tokens.push(Token::Minus);
                }

                b'*' => {
                    self.advance();
                    tokens.push(Token::Multiply);
                }

                b'/' => {
                    self.advance();
                    tokens.push(Token::Divide);
                }

                b'^' => {
                    self.advance();
                    tokens.push(Token::Exponent);
                }

                b'(' => {
                    self.advance();
                    tokens.push(Token::LeftParenthesis);
                }

                b')' => {
                    self.advance();
                    tokens.push(Token::RightParenthesis);
                }

                b'!' => {
                    self.advance();
                    tokens.push(Token::Factorial);
                }

                b'=' => {
                    self.advance();
                    tokens.push(Token::Equals);
                }

                _ => {
                    let character = self.src[self.pos..].chars().next().unwrap();
                    return Err(unknown_character_error(character));
                }
            }
        }
        Ok(())
    }

    #[inline]
    fn bytes(&self) -> &[u8] {
        self.src.as_bytes()
    }

    /// Returns the byte at `pos`, or `None` if `pos >= src.len()`.
    #[inline]
    fn current(&self) -> Option<u8> {
        self.bytes().get(self.pos).copied()
    }

    /// Advances the current position by one byte.
    ///
    /// Callers must ensure this doesn't advance past `src.len()` if they intend to call `current()` or similar afterward without first checking for `None`.
    #[inline]
    fn advance(&mut self) {
        self.pos += 1;
    }

    /// Returns the byte after `pos` without consuming anything, or `None` at end of input.
    #[inline]
    fn peek_next(&self) -> Option<u8> {
        self.bytes().get(self.pos + 1).copied()
    }

    /// Hashes the variable starting at `self.pos` without consuming it.
    #[inline]
    fn peek_hash(&self) -> u64 {
        let mut hash = EMPTY;
        let mut i = self.pos;
        while let Some(&byte) = self.bytes().get(i) {
            if !is_variable(byte) {
                break;
            }
            hash = update(hash, byte);
            i += 1;
        }
        hash
    }

    /// Reads a numeric literal from the current position, consuming digits and at most one decimal point in any order.
    ///
    /// E.g., `.5` and `5.` are both valid
    ///
    /// Stops at the first byte that is neither an ASCII digit nor an unseen "`.`"
    ///
    /// Returns `Token::Number` spanning the consumed range.
    ///
    /// # Errors
    /// - Returns `Err` if a second `.` is encounterd.
    /// - Returns `Err` if no digits was consumed at all. (E.g. a lone `.` with no digits before or after it)
    #[inline]
    fn read_number(&mut self) -> Result<Token, String> {
        let start = self.pos as u32;
        let mut dot_seen = false;
        let mut digit_seen = false;

        while let Some(byte) = self.current() {
            if byte.is_ascii_digit() {
                digit_seen = true;
                self.advance();
            } else if byte == b'.' && !dot_seen {
                dot_seen = true;
                self.advance();
            } else if byte == b'.' {
                return Err(invalid_second_dot_error(self.src, start, self.pos));
            } else {
                break;
            }
        }
        if !digit_seen {
            return Err(no_digit_error());
        }
        self.read_exponent();
        Ok(Token::Number {
            start,
            end: self.pos as u32,
        })
    }

    /// Reads variable from the current position, consuming bytes
    /// for which `is_variable()` returns true.
    ///
    /// Stops at the first byte that is not a valid Variable character.
    ///
    /// Returns `Token::Variable` spanning the consumed range, along with
    /// an FNV-1a hash of the Variable's bytes
    #[inline]
    fn read_variable(&mut self) -> Token {
        let start = self.pos as u32;
        let mut hash = EMPTY;
        let mut subscript = false;
        let mut dot_seen = false;

        while let Some(byte) = self.current() {
            if is_variable(byte) {
                hash = update(hash, byte);
                self.advance();
                if hash == keyword_hash(b"log_") {
                    subscript = true;
                }
            } else if subscript
                && !dot_seen
                && byte == b'.'
                && self.peek_next().is_some_and(|b| b.is_ascii_digit())
            {
                dot_seen = true;
                hash = update(hash, byte);
                self.advance();
            } else {
                break;
            }
        }

        Token::Variable {
            start,
            end: self.pos as u32,
            hash,
        }
    }

    /// Consumes an exponent suffix (`E`, optional sign, one or more digits) if one is present.
    /// Leaves `self.pos` untouched when `E` isn't followed by a valid exponent, so `2Ex`
    /// still lexes as `2 * Ex`.
    #[inline]
    fn read_exponent(&mut self) {
        if self.current() != Some(b'E') {
            return;
        }
        let mut i = self.pos + 1;
        if matches!(self.bytes().get(i).copied(), Some(b'+' | b'-')) {
            i += 1;
        }
        if !self.bytes().get(i).is_some_and(|b| b.is_ascii_digit()) {
            return;
        }
        while self.bytes().get(i).is_some_and(|b| b.is_ascii_digit()) {
            i += 1;
        }
        self.pos = i;
    }
}

/// Returns true if `c` can appear inside a variable name.
#[inline]
fn is_variable(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

// Error handles ----------------------------------------------------------
#[cold]
#[inline(never)]
fn invalid_second_dot_error(src: &str, start: u32, pos: usize) -> String {
    format!(
        "Invalid number: Unexpected second '.' in '{}'",
        &src[start as usize..=pos]
    )
}

#[cold]
#[inline(never)]
fn no_digit_error() -> String {
    "Invalid number: Expected at least one digit".to_string()
}

#[cold]
#[inline(never)]
fn unknown_character_error(character: char) -> String {
    format!("Unknown character: '{}'", character)
}
//-----------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn tok(s: &str) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();
        Tokenizer::new(s).tokenize(&mut tokens)?;
        Ok(tokens)
    }

    #[test]
    fn test_operators() {
        let tokens = tok("+ - * / ^ ( ) !").unwrap();
        assert!(matches!(tokens[0], Token::Plus));
        assert!(matches!(tokens[1], Token::Minus));
        assert!(matches!(tokens[2], Token::Multiply));
        assert!(matches!(tokens[3], Token::Divide));
        assert!(matches!(tokens[4], Token::Exponent));
        assert!(matches!(tokens[5], Token::LeftParenthesis));
        assert!(matches!(tokens[6], Token::RightParenthesis));
        assert!(matches!(tokens[7], Token::Factorial));
    }

    #[test]
    fn test_fn_tokenize() {
        let tokens = tok("2x+3").unwrap();

        assert_eq!(tokens.len(), 6);
        assert_eq!(tokens[0], Token::Number { start: 0, end: 1 });
        assert_eq!(tokens[1], Token::Multiply);
        assert!(matches!(tokens[2], Token::Variable { .. }));
        assert_eq!(tokens[3], Token::Plus);
        assert_eq!(tokens[4], Token::Number { start: 3, end: 4 });
        assert_eq!(tokens[5], Token::EndOfFile);
    }

    #[test]
    fn test_fn_read_number() {
        let mut expression = Tokenizer::new("1234");
        let result = expression.read_number().unwrap();
        assert_eq!(result, Token::Number { start: 0, end: 4 });
    }

    #[test]
    fn test_unit_keyword_suppresses_implicit_multiply() {
        let tokens = tok("30Deg").unwrap();
        // Number, Variable(Deg), EndOfFile — no Multiply
        assert_eq!(tokens.len(), 3);
        assert_eq!(
            tokens[1],
            Token::Variable {
                start: 2,
                end: 5,
                hash: KW_DEG
            }
        );

        let tokens = tok("2Degrees").unwrap();
        assert_eq!(tokens[1], Token::Multiply);
    }

    #[test]
    fn test_fn_read_variable() {
        let result = Tokenizer::new("x9+1").read_variable();
        assert!(matches!(
            result,
            Token::Variable {
                start: 0,
                end: 2,
                ..
            }
        ));
    }

    #[test]
    fn test_bare_dot_errors() {
        let mut tokens = Vec::new();
        let result = Tokenizer::new(".").tokenize(&mut tokens);
        assert!(result.is_err());
    }

    #[test]
    fn test_variable_hash_stability() {
        let t1 = tok("foo").unwrap();
        let t2 = tok("foo").unwrap();
        assert!(matches!(t1[0], Token::Variable { .. }));
        assert_eq!(t1[0], t2[0]);
    }

    #[test]
    fn test_implicit_multiply() {
        let tokens = tok("2x").unwrap();
        assert!(matches!(tokens[0], Token::Number { .. }));
        assert!(matches!(tokens[1], Token::Multiply));
        assert!(matches!(tokens[2], Token::Variable { .. }));
    }

    #[test]
    fn test_if_correct_hash() {
        let tokens = tok("sin").unwrap();
        assert_eq!(
            tokens[0],
            Token::Variable {
                start: 0,
                end: 3,
                hash: keyword_hash(b"sin"),
            }
        );
    }

    #[test]
    fn test_whitespace_skipped() {
        let tokens = tok("  \t1\n+\t2  ").unwrap();
        // Number(1), Plus, Number(2), EndOfFile
        assert_eq!(tokens.len(), 4);
    }

    #[test]
    fn test_scientific_notation() {
        // one Number token spanning the whole literal
        let tokens = tok("2E3").unwrap();
        assert_eq!(tokens.len(), 2); // Number, EndOfFile
        assert_eq!(tokens[0], Token::Number { start: 0, end: 3 });

        let tokens = tok("1.5E-3").unwrap();
        assert_eq!(tokens[0], Token::Number { start: 0, end: 6 });

        let tokens = tok("2E+3").unwrap();
        assert_eq!(tokens[0], Token::Number { start: 0, end: 4 });
    }

    #[test]
    fn test_e_without_digits() {
        let tokens = tok("2E").unwrap();
        assert!(matches!(tokens[1], Token::Multiply));
        let tokens = tok("2Ex").unwrap();
        assert!(matches!(tokens[1], Token::Multiply));
        // lowercase e is never an exponent marker
        let tokens = tok("2e3").unwrap();
        assert!(matches!(tokens[1], Token::Multiply));
    }
}
