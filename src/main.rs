mod get_open_window;
mod state;
mod calendar_upload;

use tokio::sync::mpsc;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    rustls::crypto::ring::default_provider().install_default().unwrap();
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    // creates a new thread for state management
    std::thread::spawn(move || {
        let _ = get_open_window::listen_changes(|name| {
            let _ = tx.send(name);
        });
    });

    let mut last_seen: Option<String> = None;
    let mut heartbeat = tokio::time::interval(Duration::from_secs(15));
    // creats a loop, every 15 seconds it updates the state, however if the window changes in between it
    // will update the state the second that happens
    loop{
        tokio::select! {
            maybe_name = rx.recv() => {
                if let Some(name) = maybe_name {
                    last_seen = Some(name.clone());
                    state::set_state(name).await;
                } else {
                    break;
                }   
            }

            _ = heartbeat.tick() => {
                if let Some(name) = last_seen.clone(){
                    state::set_state(name).await;
                }
            }
        }
    }

    Ok(())
}
