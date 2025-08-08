use clap::Parser;
#[derive(Parser, Debug)]

/// Brokentithm+
///
/// A GPIO-based IR virtual controller for Backflow, for CHUNITHM and similar games.
pub struct BrokenithmPlusApp {
    // ws://192.168.1.34:8000/ws
    #[clap(long, env = "DEST_ENDPOINT")]
    pub dest_endpoint: String,
    #[clap(long, env = "DEVICE_ID", default_value = "backflow-web-chuni")]
    pub device_id: String,
}
