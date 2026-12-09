//! Continual's tokenizer: splits a command line into words and shell operators the way a
//! POSIX shell reads it, and runs nothing.
//!
//! A step's `run` and the command an agent wants to run are each one line of text, and
//! [`split`] reads both, so quotes mean the same in each. Shell syntax is a format, and
//! this crate only translates it: what an operator means to a caller is the caller's.
//!
//! - **Words.** Spaces and tabs outside quotes separate words. A word is handed over as
//!   the text a program receives, without the quotes and the backslashes that kept it
//!   together. Quoted and bare text side by side are one word, and empty quotes are an
//!   empty word.
//! - **Single quotes** keep every character between them as written, a backslash
//!   included, so no single quote stands between single quotes.
//! - **Double quotes** keep every character between them as written, but for the
//!   backslash: before a double quote, a backslash, a dollar sign or a backtick it
//!   stands for that character, and before any other it is kept with it.
//! - **A backslash** outside quotes keeps the character after it as a character of a
//!   word, whichever it is.
//! - **Operators.** `&&`, `||`, `;`, `|`, `&`, `<`, `>`, `(` and `)` outside quotes are
//!   tokens of their own, with or without blanks around them. No other operator is
//!   known, so `>>` is two `>`.
//! - **Nothing else is special.** A dollar sign, a backtick, `#`, `*` and a line feed are
//!   characters of a word like any other: nothing is expanded and no comment is read.

use core::error::Error;
use core::fmt;
use core::iter::Peekable;
use core::str::CharIndices;

/// Splits `line` into its tokens, in the order written: each word and each shell operator
/// with the position it starts at, as the crate's documentation says a line is read.
///
/// A line that holds no word and no operator is no token. Nothing is run or looked up,
/// so the same line is always split the same way.
///
/// # Errors
///
/// [`SplitError::UnclosedQuote`] when a quote is opened and never closed, and
/// [`SplitError::TrailingBackslash`] when a backslash outside quotes ends the line. Both
/// are found at the end of the line, so a line has one of them at most, and a line that
/// is not split hands over no token.
pub fn split(line: &str) -> Result<Vec<Token>, SplitError> {
    let mut splitter = Splitter {
        characters: line.char_indices().peekable(),
        tokens: Vec::new(),
        word: None,
    };
    while let Some((position, character)) = splitter.characters.next() {
        splitter.read(position, character)?;
    }
    splitter.end_word();
    Ok(splitter.tokens)
}

/// One token of a command line: a word or a shell operator, and where it starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// Where the token starts: how many bytes of the line come before its first
    /// character. A word that a quote or a backslash opens starts at that quote or
    /// backslash.
    pub position: usize,
    /// What the token is.
    pub kind: TokenKind,
}

/// What a token is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    /// A word, as the text a program receives: without the quotes and the backslashes
    /// that kept it together. It is empty when the line holds empty quotes.
    Word(String),
    /// A shell operator outside quotes.
    Operator(Operator),
}

/// A shell operator. It prints as it is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    /// `&&`
    AndIf,
    /// `||`
    OrIf,
    /// `;`
    Semicolon,
    /// `|`
    Pipe,
    /// `&`
    Ampersand,
    /// `<`
    Less,
    /// `>`
    Greater,
    /// `(`
    OpenParenthesis,
    /// `)`
    CloseParenthesis,
}

impl fmt::Display for Operator {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::AndIf => "&&",
            Self::OrIf => "||",
            Self::Semicolon => ";",
            Self::Pipe => "|",
            Self::Ampersand => "&",
            Self::Less => "<",
            Self::Greater => ">",
            Self::OpenParenthesis => "(",
            Self::CloseParenthesis => ")",
        })
    }
}

/// Why a command line is not split. Each position counts bytes from the start of the
/// line, as a token's does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitError {
    /// A single or a double quote is opened and never closed.
    UnclosedQuote {
        /// Where the quote opens.
        position: usize,
    },
    /// A backslash outside quotes ends the line, so it has no character to keep.
    TrailingBackslash {
        /// Where the backslash is.
        position: usize,
    },
}

impl fmt::Display for SplitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnclosedQuote { position } => write!(
                formatter,
                "the quote opened at byte offset {position} is never closed"
            ),
            Self::TrailingBackslash { position } => write!(
                formatter,
                "the backslash at byte offset {position} ends the line and keeps no character"
            ),
        }
    }
}

impl Error for SplitError {}

/// The characters of a line still to read, the tokens read so far and the word being read.
struct Splitter<'line> {
    characters: Peekable<CharIndices<'line>>,
    tokens: Vec<Token>,
    word: Option<OpenWord>,
}

/// A word being read: where it starts and its text so far.
struct OpenWord {
    position: usize,
    text: String,
}

impl Splitter<'_> {
    /// Reads what starts with `character`, the character at `position` outside quotes.
    fn read(&mut self, position: usize, character: char) -> Result<(), SplitError> {
        match character {
            ' ' | '\t' => self.end_word(),
            '\'' => self.read_single_quoted(position)?,
            '"' => self.read_double_quoted(position)?,
            '\\' => self.read_escaped(position)?,
            _ => self.read_bare(position, character),
        }
        Ok(())
    }

    /// Ends the word being read, if one is, and keeps it as a token.
    fn end_word(&mut self) {
        if let Some(word) = self.word.take() {
            self.tokens.push(Token {
                position: word.position,
                kind: TokenKind::Word(word.text),
            });
        }
    }

    /// Reads the text after the single quote that opens at `opened`, up to the quote
    /// that closes it.
    fn read_single_quoted(&mut self, opened: usize) -> Result<(), SplitError> {
        self.word_at(opened);
        loop {
            match self.characters.next() {
                None => return Err(SplitError::UnclosedQuote { position: opened }),
                Some((_, '\'')) => return Ok(()),
                Some((_, character)) => self.word_at(opened).push(character),
            }
        }
    }

    /// The text of the word being read, which starts at `position` when none is.
    fn word_at(&mut self, position: usize) -> &mut String {
        let start = || OpenWord {
            position,
            text: String::new(),
        };
        &mut self.word.get_or_insert_with(start).text
    }

    /// Reads the text after the double quote that opens at `opened`, up to the quote
    /// that closes it.
    fn read_double_quoted(&mut self, opened: usize) -> Result<(), SplitError> {
        self.word_at(opened);
        loop {
            let kept = match self.characters.next() {
                None => return Err(SplitError::UnclosedQuote { position: opened }),
                Some((_, '"')) => return Ok(()),
                Some((_, '\\')) => self.escaped_in_double_quotes(),
                Some((_, character)) => character,
            };
            self.word_at(opened).push(kept);
        }
    }

    /// What a backslash inside double quotes stands for: the character after it when
    /// that is a double quote, a backslash, a dollar sign or a backtick, which it takes,
    /// and the backslash itself before any other.
    fn escaped_in_double_quotes(&mut self) -> char {
        self.characters
            .next_if(|&(_, next)| matches!(next, '"' | '\\' | '$' | '`'))
            .map_or('\\', |(_, next)| next)
    }

    /// Reads the character after the backslash at `backslash`, outside quotes, as a
    /// character of a word.
    fn read_escaped(&mut self, backslash: usize) -> Result<(), SplitError> {
        let Some((_, character)) = self.characters.next() else {
            return Err(SplitError::TrailingBackslash {
                position: backslash,
            });
        };
        self.word_at(backslash).push(character);
        Ok(())
    }

    /// Reads `character`, at `position`, which no quote and no backslash keeps: the
    /// start of an operator, which ends the word being read, or a character of a word.
    fn read_bare(&mut self, position: usize, character: char) {
        match self.operator_from(character) {
            Some(operator) => {
                self.end_word();
                self.tokens.push(Token {
                    position,
                    kind: TokenKind::Operator(operator),
                });
            }
            None => self.word_at(position).push(character),
        }
    }

    /// The operator that starts with `first`, when one does. It takes the second
    /// character of `&&` and of `||`.
    fn operator_from(&mut self, first: char) -> Option<Operator> {
        let doubled = matches!(first, '&' | '|')
            && self
                .characters
                .next_if(|&(_, next)| next == first)
                .is_some();
        match (first, doubled) {
            ('&', true) => Some(Operator::AndIf),
            ('&', false) => Some(Operator::Ampersand),
            ('|', true) => Some(Operator::OrIf),
            ('|', false) => Some(Operator::Pipe),
            (';', _) => Some(Operator::Semicolon),
            ('<', _) => Some(Operator::Less),
            ('>', _) => Some(Operator::Greater),
            ('(', _) => Some(Operator::OpenParenthesis),
            (')', _) => Some(Operator::CloseParenthesis),
            _ => None,
        }
    }
}
