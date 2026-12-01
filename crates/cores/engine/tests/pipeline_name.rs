//! Behaviour of [`PipelineName`], the name a pipeline has in `continual.toml`: it accepts
//! and rejects through the name rule of `continual-vocabulary`, whose own tests hold
//! every case of the rule.

use continual_engine::workspace::PipelineName;
use continual_vocabulary::NameError::MisplacedHyphen;

fn text_of(input: &str) -> String {
    match PipelineName::parse(input) {
        Ok(name) => name.as_str().to_owned(),
        Err(error) => panic!("{input:?} should parse, got: {error}"),
    }
}

#[test]
fn a_lowercase_word_is_a_pipeline_name() {
    assert_eq!(text_of("ci"), "ci");
}

#[test]
fn consecutive_hyphens_are_rejected() {
    assert_eq!(
        PipelineName::parse("ci--full"),
        Err(MisplacedHyphen { index: 3 })
    );
}
