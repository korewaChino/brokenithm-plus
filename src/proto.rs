use serde::{Deserialize, Serialize};

/// Represents a packet of input events, sent over a network or any other communication channel.
/// (i.e WebSocket, Unix Domain Socket, etc.)
///
/// The packet contains a device identifier, timestamp and a list of input events to be processed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputEventPacket {
    /// The device identifier for this packet, used for routing events.
    pub device_id: String,

    /// The timestamp of the packet, in epoch milliseconds.
    pub timestamp: u64,

    /// List of input events that occured in this packet.
    pub events: Vec<InputEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InputEvent {
    /// A keyboard event, such as a key press or release.
    Keyboard(KeyboardEvent),
}

/// A keyboard event, such as a key press or release.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KeyboardEvent {
    /// A key press event.
    /// The `key` is the keymap code of the key that was pressed.
    ///
    /// This is an evdev code, which is usually a string representation of the key.
    KeyPress { key: String },
    /// A key release event.
    /// The `key` is the keymap code of the key that was released.
    KeyRelease { key: String },
}
