//! The processor's speed and temperature, as far as every program may read them.

use std::fmt;
use std::fs;

const CPU: &str = "/sys/devices/system/cpu";

fn number(path: &str) -> Option<i64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// Of the first core. The four cores of the device share one speed.
pub fn megahertz() -> String {
    speed().map_or("?".into(), |mhz| mhz.to_string())
}

fn speed() -> Option<i64> {
    Some(number(&format!("{CPU}/cpufreq/policy0/scaling_cur_freq"))? / 1000)
}

/// The hottest sensor of the system, in °C.
fn heat() -> Option<(f64, String)> {
    let zones = fs::read_dir("/sys/class/thermal").ok()?;
    let zones = zones.filter_map(|zone| {
        let path = zone.ok()?.path();
        let value = number(path.join("temp").to_str()?)? as f64;
        // Some systems count whole degrees, most of them thousandths.
        let degrees = if value.abs() > 1000.0 {
            value / 1000.0
        } else {
            value
        };
        let kind = fs::read_to_string(path.join("type")).ok()?;
        Some((degrees, kind.trim().to_owned()))
    });
    zones.max_by(|a, b| a.0.total_cmp(&b.0))
}

pub fn hottest() -> String {
    heat().map_or("no temperature readable".into(), |(degrees, kind)| {
        format!("{degrees:.0} °C ({kind})")
    })
}

pub struct State {
    speed: Option<i64>,
    heat: Option<(f64, String)>,
    /// Which cores work. A hot device can switch some off.
    cores: String,
}

impl State {
    pub fn now() -> Self {
        let cores = fs::read_to_string(format!("{CPU}/online"));
        Self {
            speed: speed(),
            heat: heat(),
            cores: cores.map_or("?".into(), |cores| cores.trim().to_owned()),
        }
    }

    /// The lower speed, the higher temperature and the shorter list of cores.
    pub fn worst(self, other: Self) -> Self {
        let hotter = |a: &(f64, String), b: &(f64, String)| a.0.total_cmp(&b.0);
        Self {
            speed: self.speed.into_iter().chain(other.speed).min(),
            heat: self.heat.into_iter().chain(other.heat).max_by(hotter),
            cores: if other.cores == self.cores {
                self.cores
            } else {
                format!("{}, then {}", self.cores, other.cores)
            },
        }
    }
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let speed = self.speed.map_or("?".into(), |mhz| mhz.to_string());
        let heat = self.heat.as_ref().map_or("?".into(), |(degrees, kind)| {
            format!("{degrees:.0} °C ({kind})")
        });
        write!(f, "{speed} | {heat} | {}", self.cores)
    }
}
