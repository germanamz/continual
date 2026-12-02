//! One of a terminal's two outputs: where its bytes go, and whether the last line
//! written there has ended.

use std::io::Write;

/// One output of a terminal.
///
/// Every write is flushed, so what is written has reached the output before the
/// operation returns. What the output does not take is lost: no operation fails, and
/// each write is tried whatever became of the one before.
pub(crate) struct Output<Writer> {
    writer: Writer,
    /// Whether the last line written was left without a line feed.
    has_unended_line: bool,
}

impl<Writer: Write> Output<Writer> {
    /// An output that writes to `writer`, to which nothing was written yet.
    pub(crate) fn new(writer: Writer) -> Self {
        Self {
            writer,
            has_unended_line: false,
        }
    }

    /// Writes `bytes` as they are.
    pub(crate) fn write(&mut self, bytes: &[u8]) {
        let writer = &mut self.writer;
        // No operation of a report fails: what the output does not take is lost.
        let _ = writer.write_all(bytes).and_then(|()| writer.flush());
        if let Some(&last) = bytes.last() {
            self.has_unended_line = last != b'\n';
        }
    }

    /// Writes `line` as a whole line of the terminal's own: after a line feed when
    /// the last line written was left unended, and with a line feed at its end.
    pub(crate) fn write_line(&mut self, line: &str) {
        let start = if self.has_unended_line { "\n" } else { "" };
        self.write(format!("{start}{line}\n").as_bytes());
    }
}
