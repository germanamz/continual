//! Behaviour of [`CheckName`], the name that identifies a check in a pipeline: it accepts
//! and rejects through the name rule of `continual-vocabulary`, whose own tests hold every
//! case of the rule.

use continual_registry::CheckName;
use continual_vocabulary::NameError::MisplacedHyphen;

fn text_of(input: &str) -> String {
    match CheckName::parse(input) {
        Ok(name) => name.as_str().to_owned(),
        Err(error) => panic!("{input:?} should parse, got: {error}"),
    }
}

#[test]
fn a_lowercase_word_is_a_check_name() {
    assert_eq!(text_of("comments"), "comments");
}

#[test]
fn display_round_trips_the_parsed_text() {
    for input in ["arch", "lint-2"] {
        let name = CheckName::parse(input).unwrap();
        assert_eq!(name.to_string(), input);
    }
}

#[test]
fn from_str_agrees_with_parse() {
    assert_eq!("arch".parse::<CheckName>(), CheckName::parse("arch"));
    assert_eq!("".parse::<CheckName>(), CheckName::parse(""));
}

#[test]
fn consecutive_hyphens_are_rejected() {
    assert_eq!(
        CheckName::parse("test--changes"),
        Err(MisplacedHyphen { index: 5 })
    );
}
