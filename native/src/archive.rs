use super::*;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct Car {
    pub code: String,
    pub name: String,
    pub color: [u8; 3],
    pub grid: u8,
    pub times: Vec<(u32, u8)>,
    pub pits: Vec<usize>,
    pub tyres: Vec<(usize, char, usize)>,
}
#[derive(Deserialize)]
pub struct Race {
    pub year: u16,
    pub round: u8,
    pub title: String,
    pub cars: Vec<Car>,
    pub points: Vec<(i16, i16, u8)>,
    pub weather: Vec<f32>,
    pub sc: Vec<(usize, usize)>,
    pub vsc: Vec<usize>,
}
pub static RACES: LazyLock<Vec<Race>> = LazyLock::new(|| {
    include_str!("../archive.jsonl")
        .lines()
        .map(|s| serde_json::from_str(s).expect("race archive"))
        .collect()
});
impl Car {
    pub fn stint(&self, lap: usize) -> (usize, char, usize) {
        let mut start = 0;
        for (i, &(n, c, age)) in self.tyres.iter().enumerate() {
            if lap <= start + n {
                return (i + 1, c, age + lap - start);
            }
            start += n;
        }
        (0, '?', 0)
    }
    pub fn summary(&self, lap: usize) -> String {
        let (i, c, age) = self.stint(lap);
        let mut stops = self
            .pits
            .iter()
            .filter(|&&n| n < lap)
            .map(|n| format!("L{n}"))
            .collect::<Vec<_>>()
            .join(" ");
        if stops.is_empty() {
            stops = "—".into()
        }
        let tyre = if i == 0 {
            "Tyre data unavailable".into()
        } else {
            let history = self
                .tyres
                .iter()
                .take(i)
                .map(|x| x.1.to_string())
                .collect::<Vec<_>>()
                .join(" → ");
            format!("Stint {i}    {history}    /    {c} age {age} laps")
        };
        format!("{tyre}      Pit laps  {stops}")
    }
    pub fn pace(&self, lap: usize) -> String {
        let done = &self.times[..lap.saturating_sub(1).min(self.times.len())];
        let Some(&(last, _)) = done.last() else {
            return "Awaiting first crossing".into();
        };
        let best = done.iter().map(|x| x.0).min().unwrap();
        let time = |t: u32| format!("{}:{:02}.{:03}", t / 60000, t / 1000 % 60, t % 1000);
        format!(
            "Last  {}     Best  {}     Delta  +{:.3} s",
            time(last),
            time(best),
            (last - best) as f32 / 1000.
        )
    }
}
impl Race {
    pub fn starts(&self) -> Vec<u32> {
        let mut starts = vec![0];
        for c in &self.cars {
            let mut t = 0;
            for (i, (ms, _)) in c.times.iter().enumerate() {
                t += ms;
                if starts.len() == i + 1 {
                    starts.push(t)
                } else {
                    starts[i + 1] = starts[i + 1].min(t)
                }
            }
        }
        starts
    }
    pub fn full(&self) -> bool {
        self.info().0.is_some_and(|k| matches!(k, 9472 | 10006))
    }
    pub fn open(&'static self) -> Replay {
        if self.info().0 == Some(10006) {
            return self
                .attach(Replay::load(include_bytes!("../suzuka.bird")).unwrap())
                .unwrap();
        }
        if self.full() {
            return Replay::load(DEMO).unwrap();
        }
        if let Some(a) = std::fs::read(self.cache())
            .ok()
            .and_then(|b| Replay::load(&b))
            .and_then(|a| self.attach(a))
        {
            return a;
        }
        self.reconstruct()
    }
    pub fn reconstruct(&'static self) -> Replay {
        let starts = self.starts();
        let laps = starts.len() - 1;
        let frames = (*starts.last().unwrap() as usize).div_ceil(250) + 1;
        let track: Vec<_> = self
            .points
            .iter()
            .map(|&(x, y, _)| pos2(x as f32, y as f32))
            .collect();
        let mut drivers = Vec::new();
        for c in &self.cars {
            let mut data = vec![0; frames * 16];
            let mut i = 0;
            let mut start = 0;
            for (j, f) in data.chunks_exact_mut(16).enumerate() {
                let t = j as u32 * 250;
                while i < c.times.len() && t >= start + c.times[i].0 {
                    start += c.times[i].0;
                    i += 1
                }
                if i == c.times.len() && i < laps {
                    f[8] = 99;
                    f[9] = i as u8;
                    f[10] = c.stint(i).1 as u8;
                    continue;
                }
                let u = if i == laps {
                    0.
                } else {
                    (t - start) as f32 / c.times[i].0 as f32
                };
                let x = u * track.len() as f32;
                let a = x as usize % track.len();
                let q = track[a].lerp(track[(a + 1) % track.len()], x.fract());
                f[..2].copy_from_slice(&(q.x as i16).to_le_bytes());
                f[2..4].copy_from_slice(&(q.y as i16).to_le_bytes());
                let gap = if i + 1 < starts.len() && start >= starts[i + 1] {
                    -1
                } else {
                    ((start - starts[i]) / 100).min(32767) as i16
                };
                f[4..6].copy_from_slice(&gap.to_le_bytes());
                f[8] = if i == 0 { c.grid } else { c.times[i - 1].1 };
                f[9] = (i + 1).min(laps) as u8;
                f[10] = c.stint(f[9] as usize).1 as u8;
            }
            let [r, g, b] = c.color;
            drivers.push(Driver {
                code: c.code.clone(),
                name: c.name.clone(),
                color: Color32::from_rgb(r, g, b),
                data,
            });
        }
        Replay {
            desk: Default::default(),
            tower: Default::default(),
            recorded: false,
            title: format!("{}  /  {}", self.title, self.year),
            drivers,
            track,
            laps,
            end: (frames - 1) as f64 / 4.,
            t: 0.,
            rate: 3,
            running: true,
            last: Instant::now(),
            selected: 0,
            labels: true,
            details: false,
            race: Some(self),
            starts,
            drs: self.points.iter().map(|p| p.2 > 0).collect(),
            zones: true,
        }
    }
}
pub fn detect(track: &[Pos2], drivers: &[Driver]) -> Vec<bool> {
    let mut counts = vec![0; track.len()];
    for f in drivers
        .iter()
        .flat_map(|d| d.data.chunks_exact(16))
        .filter(|f| f[14] >= 10 && f[14] != 255)
    {
        let q = point(f);
        let mut best = f32::MAX;
        let mut idx = 0;
        for (i, p) in track.iter().enumerate() {
            let dist = p.distance_sq(q);
            if dist < best {
                idx = i;
                best = dist
            }
        }
        counts[idx] += 1;
    }
    counts.iter().map(|&n| n >= 3).collect()
}

type Weather = (i32, f32, f32, f32, f32, u8);
static WEATHER: LazyLock<std::collections::HashMap<String, Vec<Weather>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../weather.json")).unwrap());
impl Race {
    pub fn conditions(&self, t: f64) -> String {
        if let Some(samples) = WEATHER.get(&self.id()) {
            let i = samples
                .partition_point(|w| w.0 as f64 <= t)
                .saturating_sub(1);
            let (_, air, track, rh, wind, rain) = samples[i];
            return format!(
                "{}    Air {air}°C   Track {track}°C   RH {rh:.0}%   {wind} km/h",
                if rain == 0 { "DRY" } else { "RAIN" }
            );
        }
        if let [air, track, humidity, wind] = self.weather.as_slice() {
            format!(
                "AVG   Air {air:.1}°C   Track {track:.1}°C   RH {humidity:.0}%   {wind:.0} km/h"
            )
        } else {
            "Weather unavailable".into()
        }
    }
}
impl Car {
    pub fn trend(&self, lap: usize) -> String {
        let (stint, _, _) = self.stint(lap);
        if stint == 0 {
            return "Pace trend unavailable".into();
        }
        let start = self.tyres[..stint - 1].iter().map(|x| x.0).sum::<usize>();
        let end = lap.saturating_sub(1).min(self.times.len());
        if end < start + 7 {
            return "Trend after 7 laps".into();
        }
        let avg = |i: usize| self.times[i..i + 3].iter().map(|x| x.0 as f64).sum::<f64>() / 3000.;
        format!("Stint pace   {:+.2} s", avg(end - 3) - avg(start + 1))
    }
}
impl Race {
    pub fn weather_plot(&self, ui: &mut Ui, t: f64, end: f64) {
        let Some(samples) = WEATHER.get(&self.id()) else {
            return;
        };
        let (min, max) = samples
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), x| {
                (lo.min(x.1.min(x.2)), hi.max(x.1.max(x.2)))
            });
        ui.horizontal(|ui| {
            ui.colored_label(Color32::LIGHT_BLUE, "Air");
            ui.colored_label(Color32::GOLD, "Track");
            ui.label(format!("  {min:.0}–{max:.0} °C  /  elapsed race"));
        });
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width().min(340.), 70.), Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 3, BG);
        for (air, color) in [(true, Color32::LIGHT_BLUE), (false, Color32::GOLD)] {
            let mut pts = Vec::new();
            for w in samples.iter().take_while(|w| w.0 as f64 <= t) {
                let value = if air { w.1 } else { w.2 };
                let q = pos2(
                    rect.left() + rect.width() * (w.0.max(0) as f64 / end) as f32,
                    rect.bottom() - 4. - (rect.height() - 8.) * (value - min) / (max - min).max(1.),
                );
                if w.0 < 0 {
                    pts.clear()
                }
                pts.push(q)
            }
            if let Some(q) = pts.last().copied() {
                let last = pos2(rect.left() + rect.width() * (t / end) as f32, q.y);
                pts.push(last);
                p.add(Shape::line(pts, Stroke::new(2_f32, color)));
                p.circle_filled(last, 3., color);
            }
        }
    }
}

#[test]
fn archive_coverage() {
    let mut keys = std::collections::HashSet::new();
    for r in RACES.iter() {
        for c in &r.cars {
            assert_eq!(c.code.len(), 3);
        }
        if r.year < 2023 {
            continue;
        }
        assert!(keys.insert(r.info().0.unwrap()));
        let w = &WEATHER[&r.id()];
        assert!(w.len() > 10 && w.windows(2).all(|v| v[0].0 <= v[1].0));
    }
    assert_eq!(keys.len(), 88);
}
