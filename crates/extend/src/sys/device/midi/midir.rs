//
//! MIDI port connections.
//

use ::midir::{Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use devela::{Display, IoError, IoErrorKind, IoResult, MidiMessage};

#[doc = crate::_tags!(platform audio)]
/// An open [MIDI input](https://docs.rs/midir/0.11/midir/struct.MidiInputConnection.html).
#[doc = crate::_doc_meta!{
    location("sys/device/midi", struct MidirInput),
    #[cfg(target_pointer_width = "64")]
    test_size_of(MidirInput = 56|448; niche Option),
}]
/// Keep the connection alive to continue receiving packets. Drop it to disconnect.
#[must_use]
pub struct MidirInput {
    _connection: MidiInputConnection<()>,
}

impl MidirInput {
    /// Lists available inputs as backend ID and display name pairs.
    pub fn ports() -> IoResult<Vec<(String, String)>> {
        let input = MidiInput::new("devela").map_err(error)?;
        input.ports().iter().map(|p| Ok((p.id(), input.port_name(p).map_err(error)?))).collect()
    }

    /// Connects by ID from [`Self::ports`].
    ///
    /// The callback receives microseconds from a backend-specific origin,
    /// the decoded message when available, and the original borrowed packet.
    /// Keep the callback short. Copy any bytes needed after it returns.
    pub fn open(
        id: &str,
        mut receive: impl FnMut(u64, Option<MidiMessage>, &[u8]) + Send + 'static,
    ) -> IoResult<Self> {
        let mut input = MidiInput::new("devela").map_err(error)?;
        input.ignore(Ignore::None);
        let port = input
            .find_port_by_id(id)
            .ok_or_else(|| IoError::new(IoErrorKind::NotFound, "MIDI input unavailable"))?;
        let connection = input
            .connect(
                &port,
                "devela input",
                move |us, bytes, _| receive(us, MidiMessage::decode(bytes), bytes),
                (),
            )
            .map_err(error)?;
        Ok(Self { _connection: connection })
    }
}

#[doc = crate::_tags!(platform audio)]
/// An open [MIDI output](https://docs.rs/midir/0.11/midir/struct.MidiOutputConnection.html).
#[doc = crate::_doc_meta!{
    location("sys/device/midi", struct MidirOutput),
    #[cfg(target_pointer_width = "64")]
    test_size_of(MidirOutput = 64|512; niche Option),
}]
pub struct MidirOutput(MidiOutputConnection);

impl MidirOutput {
    /// Lists available outputs as backend ID and display name pairs.
    pub fn ports() -> IoResult<Vec<(String, String)>> {
        let output = MidiOutput::new("devela").map_err(error)?;
        output
            .ports()
            .iter()
            .map(|p| Ok((p.id(), output.port_name(p).map_err(error)?)))
            .collect()
    }

    /// Connects by ID from [`Self::ports`]. Drop the connection to disconnect.
    pub fn open(id: &str) -> IoResult<Self> {
        let output = MidiOutput::new("devela").map_err(error)?;
        let port = output
            .find_port_by_id(id)
            .ok_or_else(|| IoError::new(IoErrorKind::NotFound, "MIDI output unavailable"))?;
        output.connect(&port, "devela output").map(Self).map_err(error)
    }

    /// Validates and sends one short message immediately.
    pub fn send(&mut self, message: MidiMessage) -> IoResult<()> {
        let mut buf = [0; 3];
        let bytes = message
            .encode(&mut buf)
            .ok_or_else(|| IoError::new(IoErrorKind::InvalidInput, "invalid MIDI fields"))?;
        self.0.send(bytes).map_err(error)
    }
}

fn error(e: impl Display) -> IoError {
    IoError::other(e.to_string())
}
