use clap::Parser;
use std::collections::BTreeMap;
use tokio::sync::mpsc::{self, Receiver, Sender};
use tokio_gpiod::{Chip, Options};
use tracing::level_filters::LevelFilter;
use tracing_subscriber::util::SubscriberInitExt;
mod cli;
mod proto;
mod ws;

#[derive(Default, Debug, Clone)]
pub struct IrState {
    pub values: [bool; 6],
}

impl IrState {
    pub fn update(&mut self, new_values: [bool; 6]) {
        self.values = new_values;
    }
}
pub struct BrokenithmPlusState {
    pub state_rx: Receiver<IrState>,
    pub state_tx: Sender<IrState>,
}

impl BrokenithmPlusState {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<IrState>(32);
        Self {
            state_rx: rx,
            state_tx: tx,
        }
    }
}

impl Default for BrokenithmPlusState {
    fn default() -> Self {
        Self::new()
    }
}

pub const GPIO_MAPPING: &[(u32, &str)] = &[
    (17, "CHUNIIO_IR_1"),
    (27, "CHUNIIO_IR_2"),
    (22, "CHUNIIO_IR_3"),
    (23, "CHUNIIO_IR_4"),
    (24, "CHUNIIO_IR_5"),
    (25, "CHUNIIO_IR_6"),
];

pub const POLLING_RATE: f64 = 500.0; // 60 Hz

pub fn gpio_mapping() -> BTreeMap<u32, String> {
    GPIO_MAPPING
        .iter()
        .map(|&(pin, name)| (pin, name.to_string()))
        .collect()
}

fn hz_to_sleep_duration(hz: f64) -> std::time::Duration {
    let secs = 1.0 / hz;
    std::time::Duration::from_secs_f64(secs)
}

fn tracing_subscriber_hook() {
    // Initialize the tracing subscriber
    let fmt = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::builder()
                .with_default_directive(LevelFilter::INFO.into())
                .from_env_lossy(),
        )
        .with_thread_ids(true)
        .with_thread_names(true)
        .with_file(true)
        .with_line_number(true)
        .finish();

    fmt.init();
}

async fn gpio_polling_task(state_tx: Sender<IrState>) -> std::io::Result<()> {
    let ordered_keys: Vec<u32> = GPIO_MAPPING.iter().map(|&(pin, _)| pin).collect();

    let chip = Chip::new("gpiochip0").await?;
    let opts = Options::input(ordered_keys.clone())
        .bias(gpiod::Bias::PullUp)
        .active(gpiod::Active::Low)
        .consumer("chuniiogpio");
    let inputs = chip.request_lines(opts).await?;

    let mut ir_state = IrState::default();

    loop {
        let values = inputs.get_values([false; 6]).await?;
        ir_state.update(values);

        if state_tx.send(ir_state.clone()).await.is_err() {
            tracing::warn!("Failed to send IR state - receiver dropped");
            break;
        }

        tokio::time::sleep(hz_to_sleep_duration(POLLING_RATE)).await;
    }

    Ok(())
}

#[tokio::main]
async fn main() -> stable_eyre::Result<()> {
    tracing_subscriber_hook();
    stable_eyre::install()?;
    dotenvy::dotenv().ok();

    // Initialize CLI parser
    let app = cli::BrokenithmPlusApp::parse();

    // Use BTreeMap for lookup and Vec for order
    let gpio_map = gpio_mapping();
    let ordered_keys: Vec<u32> = GPIO_MAPPING.iter().map(|&(pin, _)| pin).collect();
    tracing::info!(
        "GPIO Mapping: {:?}",
        ordered_keys
            .iter()
            .map(|k| (k, &gpio_map[k]))
            .collect::<Vec<_>>()
    );

    let brokenithm_plus_state = BrokenithmPlusState::new();

    // Spawn GPIO polling task
    let gpio_tx = brokenithm_plus_state.state_tx.clone();
    tokio::spawn(async move {
        if let Err(e) = gpio_polling_task(gpio_tx).await {
            tracing::error!("GPIO polling task failed: {}", e);
        }
    });

    // Spawn WebSocket client task
    let ws_endpoint = app.dest_endpoint.clone();
    let device_id = app.device_id.clone();
    tokio::spawn(async move {
        let mut ws_client =
            ws::WebsocketClient::new(brokenithm_plus_state.state_rx, ws_endpoint, device_id).await;
        ws_client.run().await;
    });

    // Keep main thread alive
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    }
}
