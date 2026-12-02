//! The contract of [`Report`](continual_engine::pipeline::Report), run against the
//! fake, and shown to fail a report that breaks each part of it.
//!
//! To the suite a report is what it is told and what is read back from it, so each
//! broken report here is the fake, read back wrong in one way.

use continual_engine::testing::{FakeReport, Reported, Written, report_contract};

/// `bytes` with every `from` in it replaced by `to`.
fn replaced(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let mut replaced = Vec::new();
    let mut rest = bytes;
    while let Some((first, after_first)) = rest.split_first() {
        if let Some(after_from) = rest.strip_prefix(from) {
            replaced.extend_from_slice(to);
            rest = after_from;
        } else {
            replaced.push(*first);
            rest = after_first;
        }
    }
    replaced
}

/// What `fake` has written, with every `from` in either output replaced by `to`.
fn written_with(fake: &FakeReport, from: &[u8], to: &[u8]) -> Written {
    let written = fake.written();
    Written {
        standard_output: replaced(&written.standard_output, from, to),
        standard_error: replaced(&written.standard_error, from, to),
    }
}

/// Whether the run `fake` was given holds several entries.
fn shows_several_entries(fake: &FakeReport) -> bool {
    let reported = fake.reported();
    matches!(reported.first(), Some(Reported::Entries(entries)) if entries.len() > 1)
}

fn has_shown_a_failure(fake: &FakeReport) -> bool {
    let reported = fake.reported();
    let mut reported = reported.iter();
    reported.any(|reported| matches!(reported, Reported::Failure(_)))
}

fn has_shown_the_verdict(fake: &FakeReport) -> bool {
    let reported = fake.reported();
    let mut reported = reported.iter();
    reported.any(|reported| matches!(reported, Reported::Verdict(_)))
}

#[test]
fn the_fake_report_passes_the_contract() {
    report_contract(FakeReport::default, FakeReport::written);
}

#[test]
#[should_panic(expected = "a line is written at once, as it is, to the output of its stream")]
fn the_contract_fails_a_report_that_keeps_its_lines_until_the_verdict() {
    report_contract(FakeReport::default, |fake| {
        if has_shown_the_verdict(fake) {
            fake.written()
        } else {
            Written::default()
        }
    });
}

#[test]
#[should_panic(expected = "a run of a single entry passes its lines through byte for byte")]
fn the_contract_fails_a_report_that_ends_an_unended_line_of_a_single_entry() {
    report_contract(FakeReport::default, |fake| {
        let mut written = fake.written();
        if written.standard_output.ends_with(b"two") {
            written.standard_output.push(b'\n');
        }
        written
    });
}

#[test]
#[should_panic(expected = "a report adds to what it has written and takes nothing back")]
fn the_contract_fails_a_report_that_takes_back_what_it_has_written() {
    report_contract(FakeReport::default, |fake| {
        if has_shown_a_failure(fake) {
            Written::default()
        } else {
            fake.written()
        }
    });
}

#[test]
#[should_panic(expected = "a line of the report's own never joins a line its tool left unended")]
fn the_contract_fails_a_report_that_writes_its_own_line_onto_an_unended_one() {
    report_contract(FakeReport::default, |fake| {
        if shows_several_entries(fake) {
            fake.written()
        } else {
            written_with(fake, b"problem\n", b"problem")
        }
    });
}

#[test]
#[should_panic(expected = "a report writes what is its own as whole lines")]
fn the_contract_fails_a_report_that_leaves_a_line_of_its_own_unended() {
    report_contract(FakeReport::default, |fake| {
        let mut written = fake.written();
        if has_shown_the_verdict(fake) {
            written.standard_error.pop();
        }
        written
    });
}

#[test]
#[should_panic(expected = "a line is written to the output of its stream and to no other")]
fn the_contract_fails_a_report_that_writes_a_line_of_several_entries_to_the_other_output() {
    report_contract(FakeReport::default, |fake| {
        let written = fake.written();
        if shows_several_entries(fake) {
            Written {
                standard_output: written.standard_error,
                standard_error: written.standard_output,
            }
        } else {
            written
        }
    });
}

#[test]
#[should_panic(expected = "a line of several entries ends as its tool wrote it")]
fn the_contract_fails_a_report_that_leaves_an_unended_line_of_several_entries_unended() {
    report_contract(FakeReport::default, |fake| {
        let mut written = fake.written();
        if written.standard_error.ends_with(b"| problem\n") {
            written.standard_error.pop();
        }
        written
    });
}

#[test]
#[should_panic(expected = "a line of several entries is written as one line")]
fn the_contract_fails_a_report_that_writes_a_line_of_several_entries_on_two_lines() {
    report_contract(FakeReport::default, |fake| {
        written_with(fake, b" | ", b"\n")
    });
}

#[test]
#[should_panic(expected = "a line of several entries names the step of its entry before the line")]
fn the_contract_fails_a_report_that_names_no_step_before_a_line_of_several_entries() {
    report_contract(FakeReport::default, |fake| {
        written_with(fake, b"clippy | ", b"")
    });
}

#[test]
#[should_panic(expected = "why an entry failed is shown at once, with the step of the entry")]
fn the_contract_fails_a_report_that_shows_no_failure() {
    report_contract(FakeReport::default, |fake| {
        written_with(fake, b"clippy failed\n", b"")
    });
}

#[test]
#[should_panic(expected = "the verdict names each failed entry")]
fn the_contract_fails_a_report_whose_verdict_names_no_failed_entry() {
    report_contract(FakeReport::default, |fake| {
        written_with(fake, b"failed: clippy", b"failed: ")
    });
}

#[test]
#[should_panic(expected = "the verdict names each skipped entry")]
fn the_contract_fails_a_report_whose_verdict_names_no_skipped_entry() {
    report_contract(FakeReport::default, |fake| {
        written_with(fake, b"skipped: test", b"skipped: ")
    });
}
