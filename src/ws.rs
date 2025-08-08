//! Websocket client for Brokenithm Plus

// This module connects to Backflow and sends the IR state to it.

use crate::{IrState, proto};
use futures_util::SinkExt;
use tokio::sync::mpsc::Receiver;

pub struct WebsocketClient {
    pub state_rx: Receiver<IrState>,
    pub endpoint: String, // The WebSocket endpoint to connect to
    last_state: Option<IrState>,
    connection: tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
    pub device_id: String,
}

impl WebsocketClient {
    pub async fn new(state_rx: Receiver<IrState>, endpoint: String, device_id: String) -> Self {
        let connection = Self::connect_with_retry(&endpoint).await;
        Self {
            state_rx,
            endpoint,
            last_state: None,
            connection,
            device_id,
        }
    }

    async fn connect_with_retry(
        endpoint: &str,
    ) -> tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>
    {
        use http::{header::HeaderName, header::HeaderValue};
        use tokio_tungstenite::tungstenite::client::IntoClientRequest;

        loop {
            let mut req = endpoint
                .into_client_request()
                .expect("Invalid WebSocket URL");
            req.headers_mut().insert(
                HeaderName::from_static("x-backflow-write-only"),
                HeaderValue::from_static("true"),
            );
            match tokio_tungstenite::connect_async(req).await {
                Ok((connection, response)) => {
                    tracing::info!("Connected to WebSocket: {}", response.status());
                    return connection;
                }
                Err(e) => {
                    tracing::error!(
                        "Failed to connect to WebSocket: {}, retrying in 1 second...",
                        e
                    );
                    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                }
            }
        }
    }

    pub async fn run(&mut self) {
        while let Some(state) = self.state_rx.recv().await {
            let delta = self.get_delta(&state);
            if delta.is_empty() {
                continue; // No change, skip sending
            }

            let packet = deltas_to_input_event_packet(delta, &self.device_id);
            let serialized_packet = match serde_json::to_string(&packet) {
                Ok(s) => s,
                Err(e) => {
                    tracing::error!("Failed to serialize InputEventPacket: {}", e);
                    continue;
                }
            };

            if let Err(e) = self
                .connection
                .send(tokio_tungstenite::tungstenite::Message::Text(
                    serialized_packet.into(),
                ))
                .await
            {
                tracing::error!(
                    "Failed to send message over WebSocket: {}, reconnecting...",
                    e
                );
                self.connection = Self::connect_with_retry(&self.endpoint).await;
                // Try to send the message again after reconnection
                if let Err(e) = self
                    .connection
                    .send(tokio_tungstenite::tungstenite::Message::Text(
                        serde_json::to_string(&packet).unwrap().into(),
                    ))
                    .await
                {
                    tracing::error!("Failed to send message after reconnection: {}", e);
                    continue;
                }
            }

            self.last_state = Some(state.clone());
        }
    }

    pub fn get_delta(&self, new_state: &IrState) -> Vec<(u32, bool)> {
        if let Some(last) = &self.last_state {
            last.values
                .iter()
                .zip(new_state.values.iter())
                .enumerate()
                .filter_map(|(index, (old, new))| {
                    if old != new {
                        Some((index as u32, *new))
                    } else {
                        None
                    }
                })
                .collect()
        } else {
            // If no previous state, return all indices with their current values
            new_state
                .values
                .iter()
                .enumerate()
                .map(|(index, &value)| (index as u32, value))
                .collect()
        }
    }
}

fn deltas_to_input_event_packet(
    deltas: Vec<(u32, bool)>,
    device_id: &str,
) -> proto::InputEventPacket {
    let events = deltas
        .into_iter()
        .map(|(pin, value)| {
            let key_name = format!("CHUNIIO_IR_{pin}");
            if value {
                proto::InputEvent::Keyboard(proto::KeyboardEvent::KeyPress { key: key_name })
            } else {
                proto::InputEvent::Keyboard(proto::KeyboardEvent::KeyRelease { key: key_name })
            }
        })
        .collect();

    proto::InputEventPacket {
        device_id: device_id.to_string(),
        timestamp: chrono::Utc::now().timestamp_millis() as u64,
        events,
    }
}
