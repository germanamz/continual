//! Behaviour of the tokenizer: the words and the shell operators a command line is split
//! into, what quotes and a backslash keep together, and where each token is.

use core::error::Error;

use continual_shell_words::{Operator, SplitError, Token, TokenKind, split};

/// What `line` is split into, without the position of each token.
fn kinds(line: &str) -> Vec<TokenKind> {
    match split(line) {
        Ok(tokens) => tokens.into_iter().map(|token| token.kind).collect(),
        Err(error) => panic!("`{line}` is not split: {error:?}"),
    }
}

/// Where each token of `line` starts.
fn positions(line: &str) -> Vec<usize> {
    match split(line) {
        Ok(tokens) => tokens.into_iter().map(|token| token.position).collect(),
        Err(error) => panic!("`{line}` is not split: {error:?}"),
    }
}

/// The word a program receives as `text`.
fn word(text: &str) -> TokenKind {
    TokenKind::Word(text.to_owned())
}

/// The token that is `operator`.
fn operator(operator: Operator) -> TokenKind {
    TokenKind::Operator(operator)
}

/// What a line that holds each operator once, between two words, is split into.
fn every_operator_between_words() -> Vec<TokenKind> {
    vec![
        word("a"),
        operator(Operator::AndIf),
        word("b"),
        operator(Operator::OrIf),
        word("c"),
        operator(Operator::Semicolon),
        word("d"),
        operator(Operator::Pipe),
        word("e"),
        operator(Operator::Ampersand),
        word("f"),
        operator(Operator::Less),
        word("g"),
        operator(Operator::Greater),
        word("h"),
        operator(Operator::OpenParenthesis),
        word("i"),
        operator(Operator::CloseParenthesis),
    ]
}

#[test]
fn words_are_split_on_spaces_and_tabs() {
    assert_eq!(
        kinds("cargo fmt\t--all"),
        [word("cargo"), word("fmt"), word("--all")]
    );
}

#[test]
fn blanks_in_a_row_and_at_either_end_split_nothing_more() {
    assert_eq!(kinds(" \tcargo \t  fmt\t "), [word("cargo"), word("fmt")]);
}

#[test]
fn a_line_without_a_word_holds_no_token() {
    assert_eq!(kinds(""), Vec::new());
    assert_eq!(kinds(" \t "), Vec::new());
}

#[test]
fn single_quotes_keep_their_text_as_written() {
    assert_eq!(
        kinds(r#"echo 'a  b "c" \d $e `f`'"#),
        [word("echo"), word(r#"a  b "c" \d $e `f`"#)]
    );
    assert_eq!(kinds("'a\tb'"), [word("a\tb")]);
}

#[test]
fn double_quotes_keep_blanks_and_single_quotes() {
    assert_eq!(
        kinds(r#"echo "it's  a $b""#),
        [word("echo"), word("it's  a $b")]
    );
    assert_eq!(kinds("\"a\tb\""), [word("a\tb")]);
}

#[test]
fn a_backslash_in_double_quotes_stands_before_a_double_quote_a_backslash_a_dollar_and_a_backtick() {
    assert_eq!(kinds(r#""a\"b""#), [word(r#"a"b"#)]);
    assert_eq!(kinds(r#""a\\b""#), [word(r"a\b")]);
    assert_eq!(kinds(r#""a\$b""#), [word("a$b")]);
    assert_eq!(kinds(r#""a\`b""#), [word("a`b")]);
}

#[test]
fn a_backslash_in_double_quotes_is_kept_before_any_other_character() {
    assert_eq!(kinds(r#""a\nb""#), [word(r"a\nb")]);
    assert_eq!(kinds(r#""a\ b""#), [word(r"a\ b")]);
    assert_eq!(kinds(r#""a\'b""#), [word(r"a\'b")]);
}

#[test]
fn a_backslash_outside_quotes_keeps_the_character_after_it() {
    assert_eq!(kinds(r"a\ b c"), [word("a b"), word("c")]);
    assert_eq!(kinds("a\\\tb"), [word("a\tb")]);
    assert_eq!(kinds(r#"\"a \'b"#), [word(r#""a"#), word("'b")]);
    assert_eq!(kinds(r"a\\b \x"), [word(r"a\b"), word("x")]);
}

#[test]
fn quoted_and_bare_text_side_by_side_is_one_word() {
    assert_eq!(kinds(r#"a"b c"'d e'f\ g"#), [word("ab cd ef g")]);
}

#[test]
fn empty_quotes_are_an_empty_word() {
    assert_eq!(
        kinds(r#"a '' "" b"#),
        [word("a"), word(""), word(""), word("b")]
    );
    assert_eq!(kinds("''a"), [word("a")]);
}

#[test]
fn an_unclosed_single_quote_is_an_error_that_says_where_the_quote_opened() {
    assert_eq!(
        split("cargo 'fmt --all"),
        Err(SplitError::UnclosedQuote { position: 6 })
    );
    assert_eq!(
        split(r"'a\''"),
        Err(SplitError::UnclosedQuote { position: 4 })
    );
}

#[test]
fn an_unclosed_double_quote_is_an_error_that_says_where_the_quote_opened() {
    assert_eq!(
        split(r#"cargo fmt "--all"#),
        Err(SplitError::UnclosedQuote { position: 10 })
    );
    assert_eq!(
        split(r#"a "b\""#),
        Err(SplitError::UnclosedQuote { position: 2 })
    );
    assert_eq!(
        split(r#""a\"#),
        Err(SplitError::UnclosedQuote { position: 0 })
    );
}

#[test]
fn a_quote_of_the_other_kind_closes_no_quote() {
    assert_eq!(
        split(r#"'a""#),
        Err(SplitError::UnclosedQuote { position: 0 })
    );
    assert_eq!(
        split(r#" "a'"#),
        Err(SplitError::UnclosedQuote { position: 1 })
    );
}

#[test]
fn a_backslash_that_ends_the_line_is_an_error_that_says_where_it_is() {
    assert_eq!(
        split(r"cargo fmt \"),
        Err(SplitError::TrailingBackslash { position: 10 })
    );
    assert_eq!(
        split(r"a\\\"),
        Err(SplitError::TrailingBackslash { position: 3 })
    );
}

#[test]
fn operators_with_spaces_around_them_are_tokens_of_their_own() {
    assert_eq!(
        kinds("a && b || c ; d | e & f < g > h ( i )"),
        every_operator_between_words()
    );
}

#[test]
fn operators_without_spaces_around_them_are_tokens_of_their_own() {
    assert_eq!(
        kinds("a&&b||c;d|e&f<g>h(i)"),
        every_operator_between_words()
    );
}

#[test]
fn operators_inside_quotes_are_part_of_a_word() {
    assert_eq!(
        kinds(r#"'a && b || c; d | e & f < g > (h)' "a&&b||c;d|e&f<g>(h)""#),
        [
            word("a && b || c; d | e & f < g > (h)"),
            word("a&&b||c;d|e&f<g>(h)")
        ]
    );
}

#[test]
fn an_operator_after_a_backslash_is_part_of_a_word() {
    assert_eq!(
        kinds(r"a\&\&b \|\| \; \< \> \( \)"),
        [
            word("a&&b"),
            word("||"),
            word(";"),
            word("<"),
            word(">"),
            word("("),
            word(")")
        ]
    );
}

#[test]
fn operators_side_by_side_are_read_from_the_left_with_the_longest_first() {
    assert_eq!(
        kinds("&&&"),
        [operator(Operator::AndIf), operator(Operator::Ampersand)]
    );
    assert_eq!(
        kinds("|||"),
        [operator(Operator::OrIf), operator(Operator::Pipe)]
    );
    assert_eq!(
        kinds("&|&"),
        [
            operator(Operator::Ampersand),
            operator(Operator::Pipe),
            operator(Operator::Ampersand)
        ]
    );
    assert_eq!(
        kinds("& &"),
        [operator(Operator::Ampersand), operator(Operator::Ampersand)]
    );
}

#[test]
fn only_an_ampersand_and_a_pipe_double_into_one_operator() {
    for (line, single) in [
        (";;", Operator::Semicolon),
        ("<<", Operator::Less),
        (">>", Operator::Greater),
        ("((", Operator::OpenParenthesis),
        ("))", Operator::CloseParenthesis),
    ] {
        assert_eq!(kinds(line), [operator(single), operator(single)]);
    }
}

#[test]
fn each_token_carries_the_position_it_starts_at() {
    assert_eq!(
        split("cargo  fmt&& x"),
        Ok(vec![
            Token {
                position: 0,
                kind: word("cargo")
            },
            Token {
                position: 7,
                kind: word("fmt")
            },
            Token {
                position: 10,
                kind: operator(Operator::AndIf)
            },
            Token {
                position: 13,
                kind: word("x")
            },
        ])
    );
}

#[test]
fn a_word_starts_at_the_quote_or_the_backslash_that_opens_it() {
    assert_eq!(positions(r#"a 'b c' "d" \e"#), [0, 2, 8, 12]);
}

#[test]
fn a_word_keeps_its_position_through_the_quotes_and_backslashes_inside_it() {
    assert_eq!(positions(r#"ab'c d'e"f"\ g h"#), [0, 15]);
}

#[test]
fn operators_side_by_side_each_carry_their_own_position() {
    assert_eq!(positions("a&&&b"), [0, 1, 3, 4]);
    assert_eq!(positions(" >>"), [1, 2]);
}

#[test]
fn a_position_counts_bytes_from_the_start_of_the_line() {
    assert_eq!(positions("é ü&&ñ 'ö'"), [0, 3, 5, 7, 10]);
    assert_eq!(
        split("é 'ü"),
        Err(SplitError::UnclosedQuote { position: 3 })
    );
    assert_eq!(
        split(r"é \"),
        Err(SplitError::TrailingBackslash { position: 3 })
    );
}

#[test]
fn an_operator_prints_as_it_is_written() {
    let printed: Vec<String> = [
        Operator::AndIf,
        Operator::OrIf,
        Operator::Semicolon,
        Operator::Pipe,
        Operator::Ampersand,
        Operator::Less,
        Operator::Greater,
        Operator::OpenParenthesis,
        Operator::CloseParenthesis,
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    assert_eq!(printed, ["&&", "||", ";", "|", "&", "<", ">", "(", ")"]);
}

#[test]
fn an_error_prints_where_the_quote_opened_or_where_the_backslash_is() {
    let unclosed: &dyn Error = &SplitError::UnclosedQuote { position: 6 };
    assert_eq!(
        unclosed.to_string(),
        "the quote opened at byte offset 6 is never closed"
    );
    let trailing: &dyn Error = &SplitError::TrailingBackslash { position: 10 };
    assert_eq!(
        trailing.to_string(),
        "the backslash at byte offset 10 ends the line and keeps no character"
    );
}
