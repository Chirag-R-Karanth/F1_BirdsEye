use super::*;
use std::collections::HashMap;
use std::sync::{mpsc::Receiver, LazyLock};
// Index each driver's sector times only once. Prefix minima avoid scanning every lap on every frame.
struct History {
    times: Vec<[f32; 3]>,
    best: Vec<[f32; 3]>,
}
type Sectors = HashMap<String, HashMap<String, History>>;
static SECTORS: LazyLock<Sectors> = LazyLock::new(|| {
    let mut out = Sectors::new();
    let values: HashMap<String, [f32; 3]> =
        serde_json::from_str(include_str!("../sectors.json")).unwrap();
    for (key, times) in values {
        let (car, n) = key.rsplit_once('-').unwrap();
        let (race, code) = car.rsplit_once('-').unwrap();
        let n = n.parse::<usize>().unwrap();
        let entry = out
            .entry(race.to_owned())
            .or_default()
            .entry(code.to_owned())
            .or_insert_with(|| History {
                times: vec![],
                best: vec![],
            });
        if n >= entry.times.len() {
            entry.times.resize(n + 1, [f32::INFINITY; 3]);
        }
        entry.times[n] = times;
    }
    for h in out.values_mut().flat_map(|x| x.values_mut()) {
        let mut best = [f32::INFINITY; 3];
        for ts in &h.times {
            for j in 0..3 {
                best[j] = best[j].min(ts[j]);
            }
            h.best.push(best)
        }
    }
    out
});
#[derive(Default)]
pub struct Desk {
    pub show: bool,
    pub zoom: bool,
    pub direct: bool,
    pub compare: Option<usize>,
    tab: usize,
    loss: f32,
    delay: usize,
    pace: f32,
    wear: f32,
    compound: usize,
    rx: Option<Receiver<feed::Message>>,
    status: String,
}
pub fn pairs(a: &Replay, order: &[usize], idx: usize) -> Vec<(usize, usize, f32)> {
    let mut out = Vec::new();
    if idx == 0 {
        return out;
    }
    for pair in order.windows(2) {
        let (i, j) = (pair[0], pair[1]);
        let f = &a.drivers[i].data[idx..];
        let g = &a.drivers[j].data[idx..];
        if f[8] == 99 || g[8] == 99 || f[9] != g[9] || short(&f[4..]) < 0. || short(&g[4..]) < 0. {
            continue;
        }
        let delta = if !a.recorded {
            let n = f[9].saturating_sub(1) as usize;
            if n == 0 {
                continue;
            }
            let race = a.race.unwrap();
            let crossing =
                |i: usize| race.cars[i].times.iter().take(n).map(|x| x.0).sum::<u32>() as i64;
            (crossing(j) - crossing(i)) as f32 / 1000.
        } else {
            (short(&g[4..]) - if f[8] == 1 { 0. } else { short(&f[4..]) }) / 10.
        };
        if delta > 0. && delta <= 1. {
            out.push((i, j, delta))
        }
    }
    out.sort_by(|a, b| a.2.total_cmp(&b.2));
    out
}
fn forecast(laps: usize, delay: usize, loss: f32, pace: f32, wear: f32) -> f32 {
    let n = laps.saturating_sub(delay) as f32;
    loss - n * pace + n * (n - 1.) * wear / 2.
}
impl Replay {
    pub fn poll(&mut self, ctx: &Context) {
        if let Some(rx) = &self.desk.rx {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
            match rx.try_recv() {
                Ok(feed::Message::Progress(s)) => self.desk.status = s,
                Ok(feed::Message::Done(Ok(mut a))) => {
                    a.seek(self.t);
                    a.running = self.running;
                    a.last = Instant::now();
                    a.selected = self.selected.min(a.drivers.len() - 1);
                    a.tower.instant = self.tower.instant;
                    *self = *a;
                    ctx.request_repaint()
                }
                Ok(feed::Message::Done(Err(e))) => {
                    self.desk.status = format!("Download stopped. {e}");
                    self.desk.rx = None
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.desk.rx = None;
                    self.desk.status = "Download interrupted".into()
                }
                _ => (),
            }
        }
    }
    pub fn desk_ui(
        &mut self,
        ctx: &Context,
        order: &[usize],
        idx: usize,
        battles: &[(usize, usize, f32)],
    ) {
        let mut show = self.desk.show;
        if !show {
            return;
        }
        let mut seek = None;
        Window::new("Race engineer")
            .open(&mut show)
            .default_pos(pos2(ctx.screen_rect().width() - 418., 106.))
            .default_width(375.)
            .resizable(true)
            .vscroll(true)
            .max_height(ctx.screen_rect().height() - 210.)
            .show(ctx, |ui| {
                seek = self.panel(ui, order, idx, battles);
            });
        self.desk.show = show;
        if let Some(t) = seek {
            self.seek(t)
        }
    }
    fn panel(
        &mut self,
        ui: &mut Ui,
        order: &[usize],
        idx: usize,
        battles: &[(usize, usize, f32)],
    ) -> Option<f64> {
        let mut seek = None;
        ui.horizontal_wrapped(|ui| {
            for (i, s) in ["Battles", "Pit plan", "Events", "Points", "Telemetry"]
                .iter()
                .enumerate()
            {
                ui.selectable_value(&mut self.desk.tab, i, *s);
            }
        });
        ui.separator();
        let i = self.selected;
        let d = &self.drivers[i];
        let f = &d.data[idx..];
        let lap = f[9] as usize;
        let car = self
            .race
            .and_then(|r| r.cars.iter().find(|c| c.code == d.code));
        ui.colored_label(d.color, RichText::new(&d.name).strong().size(17.));
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.desk.zoom, "Follow 2.5×");
            ui.checkbox(&mut self.desk.direct, "Auto director");
        });
        ui.separator();
        match self.desk.tab {
            0 => {
                ui.strong(if self.recorded {
                    "Within 1 s  •  timing feed"
                } else {
                    "Within 1 s  •  last crossing"
                });
                if battles.is_empty() {
                    ui.weak("No confirmed close pairs");
                }
                for &(a, b, gap) in battles {
                    if ui
                        .button(format!(
                            "{}   /   {}      +{gap:.3} s",
                            self.drivers[a].code, self.drivers[b].code
                        ))
                        .clicked()
                    {
                        self.selected = a;
                        self.desk.compare = Some(b);
                        self.desk.direct = false;
                        return None;
                    }
                }
                ui.separator();
                let mut j = self
                    .desk
                    .compare
                    .filter(|x| *x != i)
                    .unwrap_or_else(|| *order.iter().find(|&&v| v != i).unwrap_or(&i));
                ComboBox::from_label("Compare with")
                    .selected_text(&self.drivers[j].code)
                    .show_ui(ui, |ui| {
                        for &k in order {
                            if i != k {
                                ui.selectable_value(&mut j, k, &self.drivers[k].code);
                            }
                        }
                    });
                self.desk.compare = Some(j);
                Grid::new("duel")
                    .striped(true)
                    .min_col_width(78.)
                    .show(ui, |ui| {
                        let drivers = [d, &self.drivers[j]];
                        ui.label("Driver");
                        for v in drivers {
                            ui.colored_label(v.color, &v.code);
                        }
                        ui.end_row();
                        for (row, label) in [
                            "Lap", "Tyre", "Speed", "Throttle", "Brake", "DRS", "Gear", "RPM",
                            "Last lap",
                        ]
                        .iter()
                        .enumerate()
                        {
                            if !self.recorded && (2..8).contains(&row) {
                                continue;
                            }
                            ui.label(*label);
                            for v in drivers {
                                let z = &v.data[idx..];
                                let value = match row {
                                    0 => z[9].to_string(),
                                    1 => (z[10] as char).to_string(),
                                    2 => format!("{} km/h", short(&z[6..])),
                                    3 => format!("{}%", z[12]),
                                    4 => if z[13] > 0 { "ON" } else { "OFF" }.into(),
                                    5 => self.drs_text(z).into(),
                                    6 => z[11].to_string(),
                                    7 => (z[15] as u32 * 100).to_string(),
                                    _ => self
                                        .race
                                        .and_then(|r| r.cars.iter().find(|c| c.code == v.code))
                                        .and_then(|c| c.times.get((z[9] as usize).wrapping_sub(2)))
                                        .map_or("—".into(), |x| {
                                            format!("{:.3}", x.0 as f32 / 1000.)
                                        }),
                                };
                                ui.monospace(if z[8] == 99 { "OUT".into() } else { value });
                            }
                            ui.end_row();
                        }
                        if let Some(r) = self.race {
                            for sector in 0..3 {
                                ui.label(format!("S{}", sector + 1));
                                for v in drivers {
                                    let last = v.data[idx + 9].saturating_sub(1) as usize;
                                    let table = SECTORS.get(&r.id());
                                    let history = |code: &str| table.and_then(|t| t.get(code));
                                    if let Some(t) = history(&v.code)
                                        .and_then(|h| h.times.get(last))
                                        .map(|s| s[sector])
                                        .filter(|v| v.is_finite())
                                    {
                                        let best = |code: &str, through: usize| {
                                            history(code).map_or(f32::INFINITY, |h| {
                                                h.best[through.min(h.best.len() - 1)][sector]
                                            })
                                        };
                                        let overall = self
                                            .drivers
                                            .iter()
                                            .map(|x| {
                                                best(
                                                    &x.code,
                                                    x.data[idx + 9].saturating_sub(1) as usize,
                                                )
                                            })
                                            .fold(f32::INFINITY, f32::min);
                                        ui.colored_label(
                                            if t <= overall {
                                                Color32::from_rgb(205, 139, 255)
                                            } else if t <= best(&v.code, last) {
                                                MINT
                                            } else {
                                                Color32::YELLOW
                                            },
                                            format!("{t:.3}"),
                                        );
                                    } else {
                                        ui.weak("—");
                                    }
                                }
                                ui.end_row()
                            }
                        }
                    });
            }
            1 => {
                ui.strong("What if I pit?");
                if let Some(c) = car {
                    ui.label(c.summary(lap));
                }
                let left = self.laps.saturating_sub(lap);
                if left == 0 || f[8] == 99 {
                    ui.weak("No further stop to simulate");
                    return None;
                }
                if self.desk.loss == 0. {
                    self.desk.loss = 22.;
                    self.desk.pace = 1.;
                    self.desk.wear = 0.03
                }
                ui.horizontal(|ui| {
                    for (j, s) in ["Soft", "Medium", "Hard"].iter().enumerate() {
                        if ui.selectable_label(self.desk.compound == j, *s).clicked() {
                            self.desk.compound = j;
                            (self.desk.pace, self.desk.wear) =
                                [(1., 0.03), (0.7, 0.015), (0.4, 0.005)][j];
                        }
                    }
                });
                ui.label("Editable assumptions • seconds");
                self.desk.delay = self.desk.delay.min(left - 1);
                ui.add(Slider::new(&mut self.desk.delay, 0..=left - 1).text("Laps to wait"));
                ui.add(Slider::new(&mut self.desk.loss, 1.0..=60.).text("Pit loss"));
                ui.add(Slider::new(&mut self.desk.pace, -2.0..=4.).text("Gain per lap"));
                ui.add(
                    Slider::new(&mut self.desk.wear, 0.0..=0.20)
                        .fixed_decimals(3)
                        .text("Gain decay / lap"),
                );
                let cost =
                    |wait| forecast(left, wait, self.desk.loss, self.desk.pace, self.desk.wear);
                let best = (0..left)
                    .min_by(|&a, &b| cost(a).total_cmp(&cost(b)))
                    .unwrap();
                ui.colored_label(
                    MINT,
                    format!(
                        "Pit L{}   /   {:+.2} s vs staying out",
                        lap + self.desk.delay,
                        cost(self.desk.delay)
                    ),
                );
                ui.label(if cost(best) < 0. {
                    format!("Best modelled stop   L{}", lap + best)
                } else {
                    "Staying out is quicker in this model".into()
                });
                let gap = short(&f[4..]) / 10.;
                if gap >= 0. && lap > 1 {
                    let place = 1 + order
                        .iter()
                        .filter(|&&k| {
                            let z = &self.drivers[k].data[idx..];
                            let g = short(&z[4..]) / 10.;
                            k != i
                                && z[8] != 99
                                && z[9] == f[9]
                                && g >= 0.
                                && g < gap + self.desk.loss
                        })
                        .count();
                    ui.label(format!("Pit now   ≈ P{place} among same-lap cars"));
                }
                ui.weak("Scenario only. Fixed gaps, no traffic, cautions or rival stops. Negative time is faster.");
            }
            2 => {
                if let Some(r) = self.race {
                    ui.label("Jump to an event lap");
                    let mut events = Vec::new();
                    for &(a, b) in &r.sc {
                        events.push((a, "Safety car".to_owned()));
                        events.push((b, "Restart".to_owned()))
                    }
                    for &n in &r.vsc {
                        events.push((n, "Estimated VSC".to_owned()))
                    }
                    if let Some(c) = car {
                        for &n in &c.pits {
                            events.push((n, format!("{} pit", c.code)))
                        }
                        for (k, p) in c.times.windows(2).enumerate() {
                            if p[0].1 != p[1].1 {
                                events.push((
                                    k + 2,
                                    format!("{}   P{} → P{}", c.code, p[0].1, p[1].1),
                                ))
                            }
                        }
                    }
                    for c in &r.cars {
                        if c.times.len() + 3 < self.laps {
                            events.push((c.times.len(), format!("{} last timed lap", c.code)))
                        }
                    }
                    events.sort();
                    for (n, s) in events {
                        if ui.button(format!("L{n:02}    {s}")).clicked() {
                            seek = self
                                .starts
                                .get(n.saturating_sub(1))
                                .map(|t| *t as f64 / 1000.)
                        }
                    }
                } else {
                    ui.weak("Event history requires a linked archive race");
                }
            }
            3 => {
                if let Some(r) = self.race {
                    ui.strong("If the race ended now");
                    ui.weak("Previous round plus standard GP points. Excludes current sprint, bonuses, penalties and partial points.");
                    let mut points = r.info().1.clone();
                    for (rank, &j) in order.iter().enumerate() {
                        let v = &self.drivers[j];
                        let award = [25, 18, 15, 12, 10, 8, 6, 4, 2, 1]
                            .get(rank)
                            .copied()
                            .unwrap_or(0);
                        *points.entry(v.code.clone()).or_default() += if v.data[idx + 8] == 99 {
                            0.
                        } else {
                            award as f32
                        };
                    }
                    let mut list: Vec<_> = points.into_iter().collect();
                    list.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
                    for (rank, (code, p)) in list.iter().enumerate() {
                        ui.colored_label(
                            if *code == d.code { MINT } else { WHITE },
                            RichText::new(format!("{:02}    {code}      {p:>6.1}", rank + 1))
                                .monospace(),
                        );
                    }
                } else {
                    ui.weak("No season linked");
                }
            }
            _ => {
                if let Some(r) = self.race {
                    ui.label(r.conditions(self.t));
                    r.weather_plot(ui, self.t, self.end);
                }
                ui.weak(
                    "Air and track readings only. No tyre, brake or engine temperature channels.",
                );
                if self.recorded {
                    ui.strong("Recorded car data");
                    ui.add(
                        ProgressBar::new(f[12] as f32 / 100.)
                            .fill(MINT)
                            .text(format!("Throttle {}%", f[12])),
                    );
                    ui.add(
                        ProgressBar::new(if f[13] > 0 { 1. } else { 0. })
                            .fill(Color32::LIGHT_RED)
                            .text(if f[13] > 0 {
                                "Brake engaged"
                            } else {
                                "Brake released"
                            }),
                    );
                    ui.label(format!(
                        "DRS {}   /   {} km/h   /   {} RPM",
                        self.drs_text(f),
                        short(&f[6..]),
                        f[15] as u32 * 100
                    ));
                    ui.label("Last 10 s   •   throttle / brake / DRS (blue)");
                    let (rect, _) = ui.allocate_exact_size(vec2(330., 76.), Sense::hover());
                    let start = (idx / 16).saturating_sub(40);
                    for (channel, color) in [
                        (12, MINT),
                        (13, Color32::LIGHT_RED),
                        (14, Color32::LIGHT_BLUE),
                    ] {
                        if channel == 14 && self.drs_text(f) == "N/A" {
                            continue;
                        }
                        let points = (start..=idx / 16)
                            .map(|k| {
                                let v = d.data[k * 16 + channel];
                                pos2(
                                    rect.right() - (idx / 16 - k) as f32 * rect.width() / 40.,
                                    rect.bottom()
                                        - rect.height()
                                            * (if channel == 12 {
                                                v.min(100) as f32 / 100.
                                            } else if channel == 14 {
                                                if v >= 10 && v < 255 {
                                                    0.82
                                                } else {
                                                    0.04
                                                }
                                            } else {
                                                v.min(1) as f32
                                            }),
                                )
                            })
                            .collect::<Vec<_>>();
                        if points.len() > 1 {
                            ui.painter()
                                .add(Shape::line(points, Stroke::new(2_f32, color)));
                        }
                    }
                } else if let Some(r) = self.race {
                    if r.info().0.is_some() {
                        ui.label("Fetch recorded positions, speed, pedals, RPM, gear and DRS from OpenF1. About 200 MB per race. Stay on this race while it loads.");
                        if self.desk.rx.is_none() && ui.button("Download telemetry").clicked() {
                            self.desk.status = "Loading timing…".into();
                            self.desk.rx = Some(feed::fetch(r, ui.ctx().clone()));
                        }
                        ui.label(&self.desk.status);
                    } else {
                        ui.label(
                            "For this season, import authenticated FastF1 data. See the README.",
                        );
                    }
                    ui.weak(format!("Cache path   {}", r.cache().display()));
                }
            }
        }
        seek
    }
    pub fn drs_text(&self, f: &[u8]) -> &'static str {
        if self.race.is_some_and(|r| r.year >= 2026) || f[14] == 255 {
            "N/A"
        } else if f[14] >= 10 {
            "OPEN"
        } else {
            "OFF"
        }
    }
}
#[test]
fn desk_modes() {
    let ctx = Context::default();
    for (year, round) in [(2021, 22), (2024, 1), (2025, 3)] {
        let r = RACES
            .iter()
            .find(|r| r.year == year && r.round == round)
            .unwrap();
        let mut a = r.open();
        a.running = false;
        a.desk.show = true;
        a.desk.zoom = true;
        assert_eq!(a.recorded, year != 2021);
        a.seek(425.);
        for tab in 0..5 {
            a.desk.tab = tab;
            for _ in 0..2 {
                let out = ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1152., 740.))),
                        ..Default::default()
                    },
                    |ctx| a.draw(ctx),
                );
                assert!(out.shapes.len() > 60)
            }
        }
    }
    assert_eq!(forecast(20, 0, 20., 1., 0.), 0.);
    assert!(forecast(20, 2, 20., 1., 0.) > 0.);
}
#[test]
fn same_lap_battles() {
    let a = RACES
        .iter()
        .find(|r| r.year == 2021 && r.round == 22)
        .unwrap()
        .reconstruct();
    assert!(pairs(&a, &[0, 1], 0).is_empty());
    let order: Vec<_> = (0..a.drivers.len()).collect();
    assert!((1..a.end as usize)
        .step_by(10)
        .any(|s| !pairs(&a, &order, s * 64).is_empty()));
}

#[test]
fn bundled_channels() {
    for r in RACES.iter().filter(|r| r.full()) {
        let app = r.open();
        assert_eq!(app.drivers.len(), 20);
        let samples = || app.drivers.iter().flat_map(|d| d.data.chunks_exact(16));
        assert!(samples().any(|f| f[12] > 90));
        assert!(samples().any(|f| f[13] > 0));
        assert!(samples().any(|f| app.drs_text(f) == "OPEN"));
        assert!(samples().any(|f| app.drs_text(f) == "OFF"));
        assert!(app.drs.iter().any(|&v| v));
        assert_ne!(r.conditions(0.), r.conditions(app.end));
    }
}

pub fn prepare_sectors() {
    LazyLock::force(&SECTORS);
}
