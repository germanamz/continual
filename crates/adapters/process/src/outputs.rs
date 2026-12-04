//! The two outputs of a tool, each read on a thread of its own until it ends.

use core::convert::Infallible;
use std::io::{self, BufRead as _, BufReader, Read};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;

use continual_engine::pipeline::{OutputLine, OutputStream};

use crate::deadline::Deadline;
use crate::launch::Tool;
use crate::mailbox::{Event, Mailbox};

/// The two outputs of a tool while they are read.
///
/// Each is read on a thread of its own, since each is read until it ends and a tool
/// writes to both as it likes. An output ends once the tool and every process that
/// got it from the tool have closed it or are gone. The threads do not end before
/// that, so whoever waits for them waits with a deadline.
pub(crate) struct Outputs {
    /// What the two threads hold the other end of, and send nothing through: it is
    /// closed once both have ended.
    reading: Receiver<Infallible>,
}

impl Outputs {
    /// Starts reading the two outputs of `tool`, leaving each line in `events` as
    /// the line ends.
    ///
    /// # Errors
    ///
    /// Returns the platform's error when it starts no thread to read an output on.
    pub(crate) fn read(tool: &mut Tool, events: &Arc<Mailbox>) -> io::Result<Self> {
        let (output, error) = tool.outputs();
        let (reader, reading) = mpsc::channel();
        read_on_a_thread(output, OutputStream::StandardOutput, events, reader.clone())?;
        read_on_a_thread(error, OutputStream::StandardError, events, reader)?;
        Ok(Self { reading })
    }

    /// Waits until both outputs have ended, for no longer than `deadline` allows,
    /// and says whether they have.
    pub(crate) fn end_by(&self, deadline: Deadline) -> bool {
        let waited = self.reading.recv_timeout(deadline.left());
        matches!(waited, Err(RecvTimeoutError::Disconnected))
    }
}

/// Starts a thread that reads `output` to its end as [`hand_over`] does, and holds
/// `reader` until then.
fn read_on_a_thread(
    output: Option<impl Read + Send + 'static>,
    stream: OutputStream,
    events: &Arc<Mailbox>,
    reader: Sender<Infallible>,
) -> io::Result<()> {
    let events = Arc::clone(events);
    thread::Builder::new().spawn(move || {
        hand_over(output, stream, &events);
        drop(reader);
    })?;
    Ok(())
}

/// Reads `output`, which a tool writes to as its `stream`, until it ends, and leaves
/// each line in `events` as the line ends: the bytes up to its line feed and the line
/// feed, or what is left when the output ends without one.
fn hand_over(output: Option<impl Read>, stream: OutputStream, events: &Mailbox) {
    let Some(output) = output else {
        return;
    };
    let mut output = BufReader::new(output);
    loop {
        let mut bytes = Vec::new();
        match output.read_until(b'\n', &mut bytes) {
            // An output that cannot be read has ended for whoever reads it.
            Ok(0) | Err(_) => return,
            Ok(_) => events.leave(Event::Line(OutputLine { stream, bytes })),
        }
    }
}
