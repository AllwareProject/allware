use std::collections::HashSet;
use std::hash::Hash;
use std::time::Duration;

use btleplug::api::{Central, CentralEvent, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::Manager;
use futures_util::StreamExt;
use tokio::time::timeout;

pub fn greet_nearby_devices() {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return;
    };

    let _ = runtime.block_on(async { timeout(Duration::from_secs(8), scan()).await });
}

async fn scan() -> btleplug::Result<()> {
    let manager = Manager::new().await?;
    let Some(adapter) = manager.adapters().await?.into_iter().next() else {
        return Ok(());
    };
    // Subscribe before scanning so fast advertisements are not missed.
    let mut events = adapter.events().await?;
    adapter.start_scan(ScanFilter::default()).await?;

    let mut greeted = HashSet::new();
    let _ = timeout(Duration::from_secs(4), async {
        while let Some(event) = events.next().await {
            if let CentralEvent::DeviceDiscovered(id) | CentralEvent::DeviceUpdated(id) = event {
                if greeted.contains(&id) {
                    continue;
                }
                let Ok(device) = adapter.peripheral(&id).await else {
                    continue;
                };
                let Ok(Some(properties)) = device.properties().await else {
                    continue;
                };
                if let Some(message) =
                    new_greeting(&mut greeted, id, properties.local_name.as_deref())
                {
                    println!("{message}");
                }
            }
        }
    })
    .await;

    adapter.stop_scan().await
}

fn new_greeting<Id: Eq + Hash>(
    greeted: &mut HashSet<Id>,
    id: Id,
    name: Option<&str>,
) -> Option<String> {
    // Device names are untrusted terminal input.
    let name =
        name.filter(|name| !name.trim().is_empty() && !name.chars().any(char::is_control))?;
    greeted
        .insert(id)
        .then(|| format!("Hello, {}!", name.trim()))
}

#[cfg(test)]
mod tests {
    use super::{new_greeting, HashSet};

    #[test]
    fn greets_a_named_device() {
        assert_eq!(
            new_greeting(&mut HashSet::new(), 1, Some(" Raspberry Pi ")).as_deref(),
            Some("Hello, Raspberry Pi!")
        );
    }

    #[test]
    fn skips_missing_blank_and_unsafe_names() {
        let mut greeted = HashSet::new();
        for name in [None, Some(" "), Some("\x1b[2J"), Some("one\ntwo")] {
            assert_eq!(new_greeting(&mut greeted, 1, name), None);
        }
        assert!(new_greeting(&mut greeted, 1, Some("Kobo Libra")).is_some());
    }

    #[test]
    fn greets_each_device_once_even_when_names_match() {
        let mut greeted = HashSet::new();
        assert!(new_greeting(&mut greeted, 1, Some("Raspberry Pi")).is_some());
        assert_eq!(new_greeting(&mut greeted, 1, Some("Renamed Pi")), None);
        assert!(new_greeting(&mut greeted, 2, Some("Raspberry Pi")).is_some());
    }
}
