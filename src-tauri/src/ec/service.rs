use super::client::{Capabilities, EcClient, StatusSnapshot};
use crate::custom_fan::calculate_fan_percentage;
use crate::store;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FanMode {
    Default,
    Auto,
    Max,
    Custom,
}

pub struct EcService {
    client: Mutex<Option<EcClient>>,
    caps: Mutex<Capabilities>,
    fan_mode: Mutex<FanMode>,
    curve: Mutex<Vec<u8>>,
    last_heartbeat: Mutex<Instant>,
    last_duty: Mutex<u8>,
    last_loop: Mutex<Instant>,
    running: AtomicBool,
}

impl EcService {
    pub fn new() -> Arc<Self> {
        let service = Arc::new(Self {
            client: Mutex::new(None),
            caps: Mutex::new(Capabilities::default()),
            fan_mode: Mutex::new(fan_mode_from_store()),
            curve: Mutex::new(vec![0, 10, 25, 40, 60, 80, 95, 100, 100, 100, 100, 100]),
            last_heartbeat: Mutex::new(Instant::now()),
            last_duty: Mutex::new(0),
            last_loop: Mutex::new(Instant::now()),
            running: AtomicBool::new(true),
        });
        service.reconnect();
        service.clone().spawn_watchdog();
        service
    }

    pub fn reconnect(&self) {
        match EcClient::connect() {
            Ok(client) => {
                let caps = client.probe();
                *self.caps.lock().unwrap() = caps;
                *self.client.lock().unwrap() = Some(client);
            }
            Err(_) => {
                *self.caps.lock().unwrap() = Capabilities {
                    board: super::client::board_name(),
                    activity_light: crate::activity_light::present(),
                    ..Default::default()
                };
                *self.client.lock().unwrap() = None;
            }
        }
    }

    fn spawn_watchdog(self: Arc<Self>) {
        thread::spawn(move || {
            while self.running.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_secs(1));
                let gap = self.last_loop.lock().unwrap().elapsed();
                *self.last_loop.lock().unwrap() = Instant::now();
                if gap > Duration::from_secs(5) {
                    self.reapply_after_resume();
                }
                *self.last_heartbeat.lock().unwrap() = Instant::now();
                let mode = *self.fan_mode.lock().unwrap();
                if mode != FanMode::Custom {
                    continue;
                }
                if let Some(client) = self.client.lock().unwrap().as_ref() {
                    let snapshot = client.snapshot();
                    if let Some(temp) = snapshot.max_temp {
                        let curve = self.curve.lock().unwrap().clone();
                        let duty = calculate_fan_percentage(temp as u16, curve).max(1);
                        let previous = *self.last_duty.lock().unwrap();
                        if previous == 0 || duty.abs_diff(previous) >= 5 || duty == 100 {
                            let _ = client.set_fan_duty(duty);
                            *self.last_duty.lock().unwrap() = duty;
                        }
                    }
                }
            }
        });
    }

    pub fn capabilities(&self) -> Capabilities {
        let connected = self.caps.lock().unwrap().connected;
        if !connected {
            self.reconnect();
        }
        self.caps.lock().unwrap().clone()
    }

    pub fn status(&self) -> StatusSnapshot {
        *self.last_heartbeat.lock().unwrap() = Instant::now();
        let missing = self.client.lock().unwrap().is_none();
        if missing {
            self.reconnect();
        }
        let mut snapshot = self
            .client
            .lock()
            .unwrap()
            .as_ref()
            .map(|c| c.snapshot())
            .unwrap_or_default();
        // Older ECs can enable thermal auto but cannot report it. Use the
        // last applied fan mode so overview Auto matches the Fans page.
        let fallback_auto = matches!(
            *self.fan_mode.lock().unwrap(),
            FanMode::Default | FanMode::Auto
        );
        for fan in &mut snapshot.fans {
            if fan.auto.is_none() {
                fan.auto = Some(fallback_auto);
            }
        }
        snapshot
    }

    pub fn set_fan_mode(&self, mode: &str, curve: Option<Vec<u8>>) -> Result<(), String> {
        if let Some(curve) = curve {
            *self.curve.lock().unwrap() = curve;
        }
        if mode == "default" {
            let was_custom = *self.fan_mode.lock().unwrap() == FanMode::Custom;
            *self.fan_mode.lock().unwrap() = FanMode::Default;
            if was_custom {
                if let Some(client) = self.client.lock().unwrap().as_ref() {
                    let _ = client.set_fan_auto();
                }
            }
            return Ok(());
        }
        let client = self.client.lock().unwrap();
        let client = client.as_ref().ok_or("EC is not connected")?;
        match mode {
            "auto" => {
                *self.fan_mode.lock().unwrap() = FanMode::Auto;
                client.set_fan_auto()
            }
            "max" => {
                *self.fan_mode.lock().unwrap() = FanMode::Max;
                client.set_fan_duty(100)
            }
            "custom" => {
                *self.fan_mode.lock().unwrap() = FanMode::Custom;
                *self.last_heartbeat.lock().unwrap() = Instant::now();
                Ok(())
            }
            _ => Err("Unknown fan mode".into()),
        }
    }

    pub fn restore_auto(&self) {
        if *self.fan_mode.lock().unwrap() == FanMode::Custom {
            let _ = self.set_fan_mode("auto", None);
        }
    }

    pub fn with_client<T>(
        &self,
        f: impl FnOnce(&EcClient) -> Result<T, String>,
    ) -> Result<T, String> {
        let guard = self.client.lock().unwrap();
        let client = guard.as_ref().ok_or("EC is not connected")?;
        f(client)
    }

    pub fn persist_charge(&self) {
        if let Ok(charge) = self.with_client(|c| Ok(c.charge_control())) {
            if charge.sustain_enabled {
                store::set("charge_override", "true");
                store::set("charge_lower", &charge.lower.to_string());
                store::set("charge_upper", &charge.upper.to_string());
            }
        }
    }

    pub fn reapply_after_resume(&self) {
        *self.fan_mode.lock().unwrap() = fan_mode_from_store();
        let mode = store::get("fan_mode");
        if mode == "custom" {
            let _ = self.set_fan_mode("custom", None);
        }
        let override_limits = store::get("charge_override");
        if override_limits == "false" {
            let _ = self.with_client(|c| c.clear_charge_limits());
        } else if override_limits == "true" || override_limits.is_empty() {
            if let (Ok(lower), Ok(upper)) = (
                store::get("charge_lower").parse::<i8>(),
                store::get("charge_upper").parse::<i8>(),
            ) {
                let _ = self.with_client(|c| c.set_charge_limits(lower, upper));
            }
        }
    }
}

fn fan_mode_from_store() -> FanMode {
    match store::get("fan_mode").as_str() {
        "auto" => FanMode::Auto,
        "custom" => FanMode::Custom,
        "max" => FanMode::Max,
        _ => FanMode::Default,
    }
}
