use super::*;
use serde::Deserialize;
use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    sync::{mpsc, LazyLock},
    time::Duration,
};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
type Entry = (Option<u32>, HashMap<String, f32>);
static INDEX: LazyLock<HashMap<String, Entry>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../index.json")).unwrap());
impl Race {
    pub fn id(&self) -> String {
        format!("{}-{}", self.year, self.round)
    }
    pub fn info(&self) -> &'static Entry {
        &INDEX[&self.id()]
    }
    pub fn cache(&self) -> PathBuf {
        let base = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .unwrap_or_else(|| ".".into());
        PathBuf::from(base)
            .join(".birds-eye")
            .join(format!("{}.bird", self.id()))
    }
    pub fn attach(&'static self, mut a: Replay) -> Option<Replay> {
        if a.laps != self.starts().len() - 1
            || !a
                .drivers
                .iter()
                .all(|d| self.cars.iter().any(|c| c.code == d.code))
        {
            return None;
        }
        if self.year >= 2026 {
            a.drs.fill(false)
        }
        a.race = Some(self);
        a.starts = self.starts();
        a.title = format!("{}  /  {}", self.title, self.year);
        a.recorded = true;
        Some(a)
    }
}
#[derive(Deserialize)]
struct Lap {
    driver_number: u8,
    lap_number: usize,
    date_start: Option<String>,
    lap_duration: Option<f64>,
}
#[derive(Deserialize)]
struct Sample {
    date: String,
    x: Option<i16>,
    y: Option<i16>,
    speed: Option<i16>,
    n_gear: Option<u8>,
    throttle: Option<u8>,
    brake: Option<u8>,
    drs: Option<u8>,
    rpm: Option<u16>,
}
#[derive(Deserialize)]
struct Timing {
    date: String,
    driver_number: u8,
    position: Option<u8>,
    gap_to_leader: Option<serde_json::Value>,
}
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
fn stamp(s: &str) -> Result<i64> {
    Ok(chrono::DateTime::parse_from_rfc3339(s)?.timestamp_millis())
}
struct Source {
    dir: PathBuf,
    key: u32,
    agent: ureq::Agent,
}
impl Source {
    fn get<T: serde::de::DeserializeOwned>(&self, kind: &str, num: &str) -> Result<Vec<T>> {
        let path = self.dir.join(format!("{kind}{num}"));
        if !path.exists() {
            let mut url = format!("https://api.openf1.org/v1/{kind}?session_key={}", self.key);
            if !num.is_empty() {
                url += &format!("&driver_number={num}")
            }
            std::thread::sleep(Duration::from_millis(2200));
            let data = self
                .agent
                .get(url)
                .call()?
                .body_mut()
                .with_config()
                .limit(64 * 1024 * 1024)
                .read_to_vec()?;
            let parsed: Vec<T> = serde_json::from_slice(&data)?;
            if parsed.is_empty() {
                return Err(format!("No {kind} for {num}").into());
            }
            fs::write(&path, data)?;
            return Ok(parsed);
        }
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }
}
fn number(c: &archive::Car) -> u8 {
    c.name[1..]
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap()
}
fn at<T>(items: &[(i64, T)], t: i64) -> usize {
    items.partition_point(|p| p.0 <= t).saturating_sub(1)
}
fn compile(r: &'static Race, dir: PathBuf, progress: impl Fn(String) -> bool) -> Result<Replay> {
    let key = r.info().0.ok_or("No OpenF1 session")?;
    let agent = ureq::Agent::config_builder()
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .timeout_global(Some(Duration::from_secs(120)))
        .build()
        .new_agent();
    fs::create_dir_all(&dir)?;
    let source = Source { dir, key, agent };
    let laps: Vec<Lap> = source.get("laps", "")?;
    let pos: Vec<Timing> = source.get("position", "")?;
    let gaps: Vec<Timing> = source.get("intervals", "")?;
    let start = laps
        .iter()
        .filter(|x| x.lap_number == 1)
        .filter_map(|x| stamp(x.date_start.as_deref()?).ok())
        .min()
        .or_else(|| {
            // Recover a missing start (Miami 2025) from later crossings and completed lap times.
            let mut origins: Vec<_> = laps
                .iter()
                .filter_map(|l| {
                    let c = r.cars.iter().find(|c| number(c) == l.driver_number)?;
                    let elapsed = c
                        .times
                        .get(..l.lap_number.checked_sub(1)?)?
                        .iter()
                        .map(|x| x.0 as i64)
                        .sum::<i64>();
                    Some(stamp(l.date_start.as_deref()?).ok()? - elapsed)
                })
                .collect();
            origins.sort_unstable();
            origins.get(origins.len() / 2).copied()
        })
        .ok_or("No race start")?;
    let mut a = r.reconstruct();
    let mut best = f64::MAX;
    let mut line = None;
    for (i, (c, d)) in r.cars.iter().zip(&mut a.drivers).enumerate() {
        let n = number(c);
        if !progress(format!("{} / {}   {}", i + 1, r.cars.len(), d.code)) {
            return Err("Cancelled".into());
        }
        let rows = |kind: &str| -> Result<Vec<(i64, Sample)>> {
            let mut data = Vec::new();
            for v in source.get::<Sample>(kind, &n.to_string())? {
                if kind == "location" && (v.x.unwrap_or(0) == 0 && v.y.unwrap_or(0) == 0) {
                    continue;
                }
                data.push((stamp(&v.date)?, v))
            }
            data.sort_by_key(|v| v.0);
            if data.len() < 2 {
                return Err(format!("Missing {kind} for {}", c.code).into());
            }
            Ok(data)
        };
        let loc = rows("location")?;
        let car = rows("car_data")?;
        let mut order = Vec::new();
        let mut delta = Vec::new();
        let mut crossings = Vec::new();
        for v in pos.iter().filter(|v| v.driver_number == n) {
            if let Some(p) = v.position {
                order.push((stamp(&v.date)?, p))
            }
        }
        for v in gaps.iter().filter(|v| v.driver_number == n) {
            if let Some(g) = &v.gap_to_leader {
                delta.push((
                    stamp(&v.date)?,
                    g.as_f64().map(|v| (v * 10.).round() as i16).unwrap_or(-1),
                ))
            }
        }
        for v in laps.iter().filter(|v| v.driver_number == n) {
            if let Some(s) = &v.date_start {
                let t = stamp(s)?;
                crossings.push((t, v.lap_number));
                if let Some(duration) = v.lap_duration {
                    let from = ((t - start).max(0) / 250) as usize;
                    let count = (duration * 4.) as usize;
                    if duration > 40. && duration < best && from + count < d.data.len() / 16 {
                        best = duration;
                        line = Some((i, from, count))
                    }
                }
            }
        }
        order.sort_by_key(|x| x.0);
        delta.sort_by_key(|x| x.0);
        crossings.sort_by_key(|x| x.0);
        if order.is_empty() {
            return Err(format!("Timing unavailable for {}", c.code).into());
        }
        for (k, f) in d.data.chunks_exact_mut(16).enumerate() {
            let t = start + k as i64 * 250;
            let j = at(&loc, t);
            let (t0, p) = &loc[j];
            let (t1, q) = &loc[(j + 1).min(loc.len() - 1)];
            let mix = |x: Option<i16>, y: Option<i16>| -> Result<[u8; 2]> {
                let x = x.ok_or("Missing coordinate")? as f64;
                let y = y.ok_or("Missing coordinate")? as f64;
                Ok(
                    ((x + (y - x) * ((t - t0) as f64 / (t1 - t0).max(1) as f64).clamp(0., 1.))
                        .round() as i16)
                        .to_le_bytes(),
                )
            };
            f[..2].copy_from_slice(&mix(p.y, q.y)?);
            f[2..4].copy_from_slice(&mix(p.x, q.x)?);
            let v = &car[at(&car, t)].1;
            f[6..8].copy_from_slice(&v.speed.ok_or("Missing speed")?.to_le_bytes());
            f[8] = if t > loc.last().unwrap().0 + 5000 || t > car.last().unwrap().0 + 5000 {
                99
            } else {
                order[at(&order, t)].1
            };
            if !crossings.is_empty() && t >= crossings[0].0 {
                f[9] = crossings[at(&crossings, t)].1 as u8;
            }
            f[10] = c.stint(f[9] as usize).1 as u8;
            if !delta.is_empty() && t >= delta[0].0 {
                f[4..6].copy_from_slice(&delta[at(&delta, t)].1.to_le_bytes())
            }
            f[11] = v.n_gear.ok_or("Missing gear")?;
            f[12] = v.throttle.ok_or("Missing throttle")?.min(100);
            f[13] = v.brake.ok_or("Missing brake")?;
            f[14] = v.drs.unwrap_or(255);
            f[15] = (v.rpm.ok_or("Missing RPM")? / 100) as u8;
        }
    }
    let (i, j, n) = line.ok_or("No complete reference lap")?;
    a.track = a.drivers[i]
        .data
        .chunks_exact(16)
        .skip(j)
        .take(n)
        .map(point)
        .collect();
    a.drs = if r.year >= 2026 {
        vec![false; a.track.len()]
    } else {
        archive::detect(&a.track, &a.drivers)
    };
    a.recorded = true;
    Ok(a)
}
pub fn encode(a: &Replay, r: &Race) -> Vec<u8> {
    let mut b = vec![0; 68];
    b[..4].copy_from_slice(b"BE01");
    let title = a.title.as_bytes();
    b[4..4 + title.len()].copy_from_slice(title);
    for (i, v) in [
        a.drivers.len(),
        a.track.len(),
        a.drivers[0].data.len() / 16,
        a.laps,
    ]
    .iter()
    .enumerate()
    {
        b[52 + i * 4..56 + i * 4].copy_from_slice(&(*v as u32).to_le_bytes())
    }
    for p in &a.track {
        for x in [p.x, p.y] {
            b.extend((x as i16).to_le_bytes())
        }
    }
    for (d, c) in a.drivers.iter().zip(&r.cars) {
        b.extend(d.code.as_bytes());
        b.extend(c.color);
        b.push(number(c));
        let mut name = [0; 32];
        for (x, y) in name
            .iter_mut()
            .zip(d.name.split_once("  ").unwrap().1.bytes())
        {
            *x = y
        }
        b.extend(name);
        b.extend(&d.data)
    }
    b
}
pub enum Message {
    Progress(String),
    Done(std::result::Result<Box<Replay>, String>),
}
pub fn fetch(r: &'static Race, ctx: Context) -> mpsc::Receiver<Message> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let run = || -> Result<Box<Replay>> {
            let path = r.cache();
            let dir = path.with_extension("parts");
            let a = compile(r, dir.clone(), |s| {
                ctx.request_repaint();
                tx.send(Message::Progress(s)).is_ok()
            })?;
            let tmp = path.with_extension("tmp");
            fs::write(&tmp, encode(&a, r))?;
            fs::rename(tmp, &path)?;
            // Only discard raw responses created by this importer.
            for c in &r.cars {
                for kind in ["location", "car_data"] {
                    let _ = fs::remove_file(dir.join(format!("{kind}{}", number(c))));
                }
            }
            Ok(Box::new(a))
        };
        let _ = tx.send(Message::Done(run().map_err(|e| e.to_string())));
        ctx.request_repaint();
    });
    rx
}
#[test]
#[ignore = "requires local OpenF1 fixtures"]
fn fixture() {
    let r = RACES.iter().find(|r| r.info().0 == Some(10006)).unwrap();
    let a = compile(r, "work/10006".into(), |s| {
        println!("{s}");
        true
    })
    .unwrap();
    let bytes = encode(&a, r);
    assert!(Replay::load(&bytes).is_some());
    assert_eq!(bytes, include_bytes!("../suzuka.bird"))
}
#[test]
#[ignore = "requires OpenF1 network"]
fn live() {
    let agent = ureq::Agent::config_builder()
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .new_agent();
    let dir = PathBuf::from(format!("work/connection-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let source = Source {
        dir,
        key: 10006,
        agent,
    };
    assert!(source.get::<Lap>("laps", "").unwrap().len() > 900);
}
