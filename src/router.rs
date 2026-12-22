use crate::audio::Playback;
use cpal::{
    Device,
    traits::{DeviceTrait, HostTrait},
};
use std::{
    io::BufRead,
    sync::{
        Arc,
        atomic::AtomicU32,
        mpsc::{self, Receiver},
    },
    thread,
    time::Duration,
};

#[derive(Clone)]
struct Output {
    name: String,
    device: Device,
}
impl PartialEq for Output {
    fn eq(&self, b: &Self) -> bool {
        #[cfg(windows)]
        #[allow(irrefutable_let_patterns)]
        if let (cpal::platform::DeviceInner::Wasapi(a), cpal::platform::DeviceInner::Wasapi(b)) =
            (self.device.as_inner(), b.device.as_inner())
        {
            return a == b;
        }
        self.name == b.name
    }
}
fn voice(name: &str) -> bool {
    let n = name.to_lowercase();
    ["hands-free", "hands free", "manos libres"]
        .iter()
        .any(|s| n.contains(s))
}
fn newly_connected<T: PartialEq>(
    old: &[T],
    now: &[T],
    is_voice: impl Fn(&T) -> bool,
) -> Option<usize> {
    now.iter().position(|d| !old.contains(d) && !is_voice(d))
}
fn scan() -> anyhow::Result<(Vec<Output>, Option<Output>)> {
    let host = cpal::default_host();
    let wrap = |device: Device| Output {
        name: device.name().unwrap_or_else(|_| "Salida sin nombre".into()),
        device,
    };
    let mut devices: Vec<_> = host.output_devices()?.map(wrap).collect();
    devices.sort_by_key(|d| (voice(&d.name), d.name.to_lowercase()));
    Ok((devices, host.default_output_device().map(wrap)))
}
enum Event {
    Scan(Vec<Output>, Option<Output>),
    Cmd(String),
}
pub struct Router {
    devices: Vec<Output>,
    default: Option<Output>,
    active: Option<(Output, Playback)>,
    manual: bool,
    rx: Receiver<Event>,
    ms: u32,
    volume: Arc<AtomicU32>,
}
impl Router {
    pub fn new(ms: u32, volume: Arc<AtomicU32>, interactive: bool) -> anyhow::Result<Self> {
        let (devices, default) = scan()?;
        let (tx, rx) = mpsc::channel();
        if interactive {
            let input = tx.clone();
            thread::spawn(move || {
                let reader = std::io::stdin().lock();
                for line in reader.lines().map_while(Result::ok) {
                    if input.send(Event::Cmd(line.trim().to_lowercase())).is_err() {
                        break;
                    }
                }
            });
        }
        thread::spawn(move || {
            loop {
                thread::sleep(Duration::from_millis(950));
                if let Ok((list, default)) = scan() {
                    if tx.send(Event::Scan(list, default)).is_err() {
                        break;
                    }
                }
            }
        });
        let mut r = Self {
            devices,
            default,
            active: None,
            manual: false,
            rx,
            ms,
            volume,
        };
        r.fallback();
        r.menu();
        Ok(r)
    }
    fn current(&self) -> Option<&Output> {
        self.active.as_ref().map(|a| &a.0)
    }
    fn menu(&self) {
        eprintln!(
            "\nWaveRelay | Salida de audio | {}",
            if self.manual { "Manual" } else { "Automático" }
        );
        for (i, d) in self.devices.iter().enumerate() {
            eprintln!(
                " {}  {}  {}{}",
                if Some(d) == self.current() { ">" } else { " " },
                i + 1,
                d.name,
                if voice(&d.name) { " (llamadas)" } else { "" }
            );
        }
        if self.active.is_none() {
            eprintln!("Sin salida disponible. Esperando conexión...")
        }
        if std::env::var_os("WAVERELAY_KEYS").is_some() && self.devices.len() < 10 {
            eprintln!(
                "Pulsa el número de salida (sin Enter) | 0 = automático | L = lista | Ctrl+C = salir"
            );
        } else {
            eprintln!(
                "Número + Enter = fijar salida | 0 = automático | L = lista | Ctrl+C = salir"
            );
        }
    }
    fn switch(&mut self, d: Output) -> bool {
        if self.current() == Some(&d) {
            return true;
        }
        match Playback::open(self.ms, self.volume.clone(), &d.device) {
            Ok(p) => {
                eprintln!("Salida activa: {}", d.name);
                self.active = Some((d, p));
                true
            }
            Err(e) => {
                eprintln!("No se pudo abrir {}: {e:#}", d.name);
                false
            }
        }
    }
    fn fallback(&mut self) {
        self.manual = false;
        if let Some(d) = self.default.clone().filter(|d| self.devices.contains(d)) {
            if self.switch(d) {
                return;
            }
        }
        if self.active.is_none() {
            for d in self.devices.clone() {
                if self.switch(d) {
                    break;
                }
            }
        }
    }
    fn command(&mut self, s: &str) {
        match s {
            "0" | "auto" | "a" => self.fallback(),
            "l" | "lista" | "" => {}
            _ => match s
                .parse::<usize>()
                .ok()
                .and_then(|i| i.checked_sub(1))
                .and_then(|i| self.devices.get(i))
                .cloned()
            {
                Some(d) => {
                    if self.switch(d) {
                        self.manual = true
                    }
                }
                None => eprintln!("Elige un número de la lista."),
            },
        }
        self.menu()
    }
    fn update(&mut self, list: Vec<Output>, default: Option<Output>) {
        let changed = self.devices != list;
        let default_changed = self.default != default;
        let new = newly_connected(&self.devices, &list, |d| voice(&d.name));
        self.devices = list;
        self.default = default;
        let lost = self
            .active
            .as_ref()
            .is_some_and(|(d, p)| !self.devices.contains(d) || p.failed());
        if lost {
            self.active = None;
            self.manual = false
        }
        if !self.manual {
            if let Some(i) = new {
                self.switch(self.devices[i].clone());
            } else if default_changed && self.default.as_ref().is_some_and(|d| !voice(&d.name)) {
                self.fallback()
            }
        }
        let waiting = self.active.is_none();
        if waiting && !self.devices.is_empty() {
            self.fallback()
        }
        if changed || lost || default_changed || (waiting && self.active.is_some()) {
            self.menu()
        }
    }
    pub fn tick(&mut self) {
        while let Ok(e) = self.rx.try_recv() {
            match e {
                Event::Cmd(s) => self.command(&s),
                Event::Scan(list, d) => self.update(list, d),
            }
        }
    }
    pub fn push(&mut self, frames: &[[f32; 2]]) {
        self.tick();
        if let Some((_, p)) = &mut self.active {
            p.push(frames.iter().copied())
        }
    }
}
pub fn preview() -> anyhow::Result<()> {
    let mut r = Router::new(100, Arc::new(AtomicU32::new(100)), true)?;
    eprintln!("Prueba sin sonido. Pulsa Ctrl+C para salir.");
    loop {
        r.tick();
        thread::sleep(Duration::from_millis(30))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_new_stereo() {
        assert_eq!(
            newly_connected(&["USB"], &["TWS Hands-Free", "USB", "TWS"], |s| voice(s)),
            Some(2)
        );
        assert_eq!(
            newly_connected(&["USB"], &["USB", "TWS Hands-Free"], |s| voice(s)),
            None
        );
        assert_eq!(
            newly_connected(&["TWS", "USB"], &["USB", "TWS"], |s| voice(s)),
            None
        );
    }
}

#[cfg(test)]
#[test]
#[ignore = "requires two real audio endpoints"]
fn simulate_hotplug() {
    let mut r = Router::new(100, Arc::new(AtomicU32::new(100)), false).unwrap();
    let a = r.current().unwrap().clone();
    let b = r
        .devices
        .iter()
        .find(|d| **d != a && !voice(&d.name))
        .unwrap()
        .clone();
    let one = vec![a.clone()];
    let both = vec![a.clone(), b.clone()];
    r.update(one.clone(), Some(a.clone()));
    r.update(both.clone(), Some(a.clone()));
    assert!(r.current() == Some(&b));
    r.command("1");
    r.update(one.clone(), Some(a.clone()));
    r.update(both.clone(), Some(b.clone()));
    assert!(r.manual && r.current() == Some(&a));
    r.command("0");
    assert!(!r.manual && r.current() == Some(&b));
    r.command("2");
    r.update(one, Some(a.clone()));
    assert!(!r.manual && r.current() == Some(&a));
    r.update(vec![], None);
    assert!(r.current().is_none());
    r.update(both, Some(a));
    assert!(r.current().is_some());
}
