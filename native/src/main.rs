#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod archive;
mod desk;
mod feed;
use archive::{Race, RACES};
use eframe::egui::*;
use std::time::Instant;
const MINT: Color32 = Color32::from_rgb(92, 245, 192);
const WHITE: Color32 = Color32::from_rgb(234, 240, 250);
const DIM: Color32 = Color32::from_rgb(148, 164, 188);
const PANEL: Color32 = Color32::from_rgb(18, 25, 36);
const BG: Color32 = Color32::from_rgb(9, 14, 22);
const RATES: [f64; 13] = [
    0.1, 0.25, 0.5, 1., 2., 4., 8., 16., 32., 64., 100., 128., 256.,
];
struct Driver {
    code: String,
    name: String,
    color: Color32,
    data: Vec<u8>,
}
fn short(b: &[u8]) -> f32 {
    i16::from_le_bytes([b[0], b[1]]) as f32
}
fn point(b: &[u8]) -> Pos2 {
    pos2(short(b), short(&b[2..]))
}
fn string(b: &[u8]) -> String {
    String::from_utf8_lossy(b).trim_end_matches('\0').to_owned()
}
struct Replay {
    desk: desk::Desk,
    recorded: bool,
    title: String,
    drivers: Vec<Driver>,
    track: Vec<Pos2>,
    laps: usize,
    end: f64,
    t: f64,
    rate: usize,
    running: bool,
    last: Instant,
    selected: usize,
    labels: bool,
    details: bool,
    race: Option<&'static Race>,
    starts: Vec<u32>,
    drs: Vec<bool>,
    zones: bool,
}
impl Replay {
    fn load(b: &[u8]) -> Option<Self> {
        if b.get(..4)? != b"BE01" {
            return None;
        }
        let num = |i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize);
        let (count, size, n, laps) = (num(52)?, num(56)?, num(60)?, num(64)?);
        if !(1..=32).contains(&count)
            || !(4..=5000).contains(&size)
            || !(2..=200000).contains(&n)
            || b.len() != 68 + 4 * size + count * (39 + 16 * n)
        {
            return None;
        }
        let offset = 68 + 4 * size;
        let track: Vec<_> = b[68..offset].chunks_exact(4).map(point).collect();
        let drivers: Vec<_> = b[offset..]
            .chunks_exact(39 + 16 * n)
            .map(|d| Driver {
                code: string(&d[..3]),
                name: format!("#{}  {}", d[6], string(&d[7..39])),
                color: Color32::from_rgb(d[3], d[4], d[5]),
                data: d[39..].to_vec(),
            })
            .collect();
        let race = if b == DEMO {
            RACES.iter().find(|r| r.info().0 == Some(9472))
        } else {
            None
        };
        let starts = race.map(|r| r.starts()).unwrap_or_default();
        let drs = archive::detect(&track, &drivers);
        Some(Self {
            desk: Default::default(),
            recorded: true,
            details: false,
            race,
            starts,
            drs,
            zones: true,
            title: string(&b[4..52]),
            drivers,
            track,
            laps,
            end: (n - 1) as f64 / 4.,
            t: 0.,
            rate: 3,
            running: true,
            last: Instant::now(),
            selected: 0,
            labels: true,
        })
    }
    fn seek(&mut self, t: f64) {
        self.t = t.clamp(0., self.end);
        if self.t >= self.end {
            self.running = false
        }
    }
    fn toggle(&mut self) {
        if self.t >= self.end {
            self.t = 0.
        }
        self.running = !self.running
    }
    fn draw(&mut self, ctx: &Context) {
        self.poll(ctx);
        let mut change = None;
        let mut change_time = None;
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        if self.running {
            self.seek(self.t + dt * RATES[self.rate]);
            ctx.request_repaint()
        }
        let key = |k| ctx.input(|i| i.key_pressed(k));
        if key(Key::Space) {
            self.toggle()
        }
        if key(Key::R) {
            self.seek(0.)
        }
        if key(Key::ArrowLeft) {
            self.seek(self.t - 10.)
        }
        if key(Key::ArrowRight) {
            self.seek(self.t + 10.)
        }
        if key(Key::ArrowUp) {
            self.rate = (self.rate + 1).min(RATES.len() - 1)
        }
        if key(Key::ArrowDown) {
            self.rate = self.rate.saturating_sub(1)
        }
        if key(Key::L) {
            self.labels = !self.labels
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(BG))
            .show(ctx, |ui| {
                let p = ui.painter().clone();
                let w = ui.max_rect().width();
                let h = ui.max_rect().height();
                let block = |x, y, a, b, c| {
                    p.rect_filled(Rect::from_min_size(pos2(x, y), vec2(a, b)), 5, c);
                };
                let txt = |x, y, s: &str, z, c| {
                    p.text(
                        pos2(x, y),
                        Align2::LEFT_CENTER,
                        s,
                        FontId::proportional(z),
                        c,
                    );
                };
                let button = |x: f32, a: f32, s: &str, id: usize, c: Color32| {
                    let r = Rect::from_min_size(pos2(x, h - 54.), vec2(a, 36.));
                    let response = ui
                        .interact(r, Id::new(id), Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    block(
                        x,
                        h - 54.,
                        a,
                        36.,
                        if response.hovered() {
                            c.gamma_multiply(0.77)
                        } else {
                            c
                        },
                    );
                    p.text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        s,
                        FontId::proportional(15.),
                        if c == MINT { BG } else { WHITE },
                    );
                    response.clicked()
                };
                if button(
                    18.,
                    84.,
                    if self.running { "Pause" } else { "Play" },
                    101,
                    MINT,
                ) {
                    self.toggle()
                }
                if button(110., 60., "-10 s", 102, PANEL) {
                    self.seek(self.t - 10.)
                }
                if button(178., 60., "+10 s", 103, PANEL) {
                    self.seek(self.t + 10.)
                }
                if button(246., 74., "Restart", 104, PANEL) {
                    self.seek(0.)
                }
                if button(w - 220., 36., "-", 105, PANEL) {
                    self.rate = self.rate.saturating_sub(1)
                }
                if button(w - 122., 36., "+", 106, PANEL) {
                    self.rate = (self.rate + 1).min(RATES.len() - 1)
                }
                if button(
                    w - 78.,
                    62.,
                    "Labels",
                    107,
                    if self.labels { MINT } else { PANEL },
                ) {
                    self.labels = !self.labels
                }
                txt(
                    w - 174.,
                    h - 36.,
                    &format!("{}x", RATES[self.rate]),
                    16.,
                    WHITE,
                );
                let bar = Rect::from_min_max(pos2(18., h - 90.), pos2(w - 18., h - 62.));
                let response = ui
                    .interact(bar, Id::new("timeline"), Sense::click_and_drag())
                    .on_hover_cursor(CursorIcon::PointingHand);
                if let Some(pt) = response.interact_pointer_pos() {
                    self.seek(((pt.x - 18.) / bar.width()) as f64 * self.end)
                }
                let width = bar.width() * (self.t / self.end) as f32;
                block(18., h - 79., bar.width(), 6., Color32::from_gray(55));
                block(18., h - 79., width, 6., MINT);
                p.circle_filled(pos2(18. + width, h - 76.), 6., WHITE);
                let clock = |t: f64| {
                    let s = t as u32;
                    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
                };
                txt(
                    340.,
                    h - 36.,
                    &format!("{}   /   {}", clock(self.t), clock(self.end)),
                    15.,
                    WHITE,
                );
                let idx = (self.t * 4.) as usize * 16;
                let frac = (self.t * 4.).fract() as f32;
                let mut rows: Vec<_> = self
                    .drivers
                    .iter()
                    .enumerate()
                    .map(|(i, d)| (i, d, &d.data[idx..]))
                    .collect();
                if !self.recorded {
                    rows.sort_by_key(|r| (r.2[8] == 99, std::cmp::Reverse(r.2[9]), r.2[8]));
                } else {
                    rows.sort_by_key(|r| r.2[8]);
                }
                let order: Vec<_> = rows.iter().map(|x| x.0).collect();
                let battles = desk::pairs(self, &order, idx);
                if self.desk.direct {
                    if let Some(&(i, j, _)) = battles.first() {
                        self.selected = i;
                        self.desk.compare = Some(j)
                    }
                }
                let leader = rows[0].2;
                block(18., 20., 6., 24., MINT);
                txt(35., 32., "BIRD'S EYE", 23., WHITE);
                let reconstructed = !self.recorded;
                let extra = if self.details { 112. } else { 0. };
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(Rect::from_min_size(pos2(188., 16.), vec2(370., 36.))),
                    |ui| {
                        ui.set_min_height(32.);
                        ui.menu_button(
                            RichText::new(format!("  {}    ▾  ", self.title))
                                .size(18.)
                                .color(WHITE),
                            |ui| {
                                for year in 2021..=2026 {
                                    ui.menu_button(format!("  {year}     "), |ui| {
                                        ScrollArea::vertical().max_height(420.).show(ui, |ui| {
                                            for r in RACES.iter().filter(|r| r.year == year) {
                                                if ui
                                                    .selectable_label(
                                                        self.race
                                                            .is_some_and(|v| std::ptr::eq(r, v)),
                                                        format!(
                                                            "{:02}    {}{}",
                                                            r.round,
                                                            r.title,
                                                            if r.full() {
                                                                "   • telemetry"
                                                            } else {
                                                                ""
                                                            }
                                                        ),
                                                    )
                                                    .clicked()
                                                {
                                                    change = Some(r);
                                                    ui.close_menu()
                                                }
                                            }
                                        });
                                    });
                                }
                            },
                        );
                    },
                );
                txt(
                    w - 352.,
                    32.,
                    if reconstructed {
                        "LAP RECONSTRUCTION"
                    } else {
                        "CAR TELEMETRY"
                    },
                    13.,
                    MINT,
                );
                let lap = self
                    .starts
                    .partition_point(|&t| t as f64 <= self.t * 1000.)
                    .min(self.laps)
                    .max(1);
                let lap = if reconstructed {
                    lap
                } else {
                    leader[9] as usize
                };
                let status = self
                    .race
                    .map(|r| {
                        if r.sc.iter().any(|&(a, b)| lap >= a && lap < b) {
                            "SAFETY CAR"
                        } else if r.vsc.contains(&lap) {
                            "VSC ~"
                        } else {
                            "REPLAY"
                        }
                    })
                    .unwrap_or("REPLAY");
                let flag = if status == "REPLAY" {
                    DIM
                } else {
                    Color32::YELLOW
                };
                txt(268., 78., status, 14., flag);
                if let Some(r) = self.race {
                    txt(388., 78., &r.conditions(self.t), 13., DIM);
                    for &(a, b) in &r.sc {
                        if let (Some(t), Some(end)) = (
                            self.starts.get(a.saturating_sub(1)),
                            self.starts.get(b.saturating_sub(1)),
                        ) {
                            let x = 18. + bar.width() * (*t as f64 / 1000. / self.end) as f32;
                            block(
                                x,
                                h - 86.,
                                (bar.width() * ((*end - *t) as f64 / 1000. / self.end) as f32)
                                    .max(2.),
                                3.,
                                Color32::YELLOW,
                            );
                        }
                    }
                }
                if self.drs.iter().any(|&x| x) {
                    let r = Rect::from_min_size(pos2(w - 160., 65.), vec2(145., 26.));
                    block(r.left(), r.top(), r.width(), r.height(), PANEL);
                    txt(
                        r.left() + 10.,
                        78.,
                        "DRS use  /  toggle",
                        13.,
                        if self.zones { MINT } else { DIM },
                    );
                    if ui
                        .interact(r, Id::new("zones"), Sense::click())
                        .on_hover_text("Approximate sections inferred from recorded DRS use")
                        .clicked()
                    {
                        self.zones = !self.zones
                    }
                }
                if key(Key::D) {
                    self.zones = !self.zones
                }
                let engineer = Rect::from_min_size(pos2(504., h - 54.), vec2(186., 36.));
                block(504., h - 54., 186., 36., PANEL);
                txt(
                    514.,
                    h - 36.,
                    &format!("Engineer   /   {} battles", battles.len()),
                    15.,
                    MINT,
                );
                if ui
                    .interact(engineer, Id::new("engineer"), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .clicked()
                    || key(Key::E)
                {
                    self.desk.show = !self.desk.show
                }
                if key(Key::F) {
                    self.desk.zoom = !self.desk.zoom
                }
                if key(Key::S) {
                    if let Some(t) = self
                        .race
                        .and_then(|r| r.sc.iter().find(|x| x.0 > lap))
                        .and_then(|x| self.starts.get(x.0.saturating_sub(1)))
                    {
                        change_time = Some(*t as f64 / 1000.);
                    }
                }
                txt(
                    w - 150.,
                    32.,
                    &format!("LAP   {:02} / {}", lap, self.laps),
                    18.,
                    WHITE,
                );
                block(14., 64., 234., h - 162., PANEL);
                txt(
                    28.,
                    84.,
                    "POS     DRIVER           GAP          TYRE",
                    12.,
                    DIM,
                );
                let rh = (h - 208.) / rows.len() as f32;
                for (rank, (i, d, f)) in rows.iter().enumerate() {
                    let y = 104. + rh * rank as f32;
                    let r = Rect::from_min_size(pos2(19., y), vec2(224., rh));
                    let resp = ui
                        .interact(r, Id::new(("row", i)), Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if resp.clicked() {
                        self.details = self.selected != *i || !self.details;
                        self.desk.direct = false;
                        self.selected = *i
                    }
                    if self.selected == *i || resp.hovered() {
                        block(19., y, 224., rh, Color32::from_rgb(39, 54, 72))
                    }
                    let y = y + rh / 2.;
                    let z = (rh * 0.68).min(16.);
                    txt(28., y, &format!("{:02}", rank + 1), z, DIM);
                    block(55., y - z / 2., 3., z, d.color);
                    txt(68., y, &d.code, z, WHITE);
                    let gap = short(&f[4..]) / 10.;
                    txt(
                        124.,
                        y,
                        &if f[8] == 99 {
                            "OUT".into()
                        } else if rank == 0 {
                            "Leader".into()
                        } else if reconstructed && f[9] == 1 {
                            "—".into()
                        } else if gap < 0. {
                            "Lapped".into()
                        } else {
                            format!("+{gap:.1}")
                        },
                        z - 1.,
                        DIM,
                    );
                    let tyre = f[10] as char;
                    txt(
                        215.,
                        y,
                        &tyre.to_string(),
                        z,
                        match tyre {
                            'S' => Color32::LIGHT_RED,
                            'M' => Color32::YELLOW,
                            _ => WHITE,
                        },
                    );
                }
                let area = Rect::from_min_max(pos2(298., 144.), pos2(w - 54., h - 244. - extra));
                let bounds = Rect::from_points(&self.track);
                let scale = (area.width() / bounds.width().max(1.))
                    .min(area.height() / bounds.height().max(1.));
                let selected_frame = &self.drivers[self.selected].data[idx..];
                let zoom = self.desk.zoom && selected_frame[8] != 99;
                let center = if zoom {
                    point(selected_frame).lerp(
                        point(
                            selected_frame
                                .get(16..)
                                .filter(|s| !s.is_empty())
                                .unwrap_or(selected_frame),
                        ),
                        frac,
                    )
                } else {
                    bounds.center()
                };
                let project =
                    |q: Pos2| area.center() + (q - center) * scale * if zoom { 2.5 } else { 1. };
                let clip = Rect::from_min_max(pos2(254., 100.), pos2(w - 8., h - 193. - extra));
                let p = p.with_clip_rect(clip);
                let path: Vec<_> = self.track.iter().copied().map(project).collect();
                for (a, c) in [
                    (18_f32, Color32::from_rgb(66, 79, 97)),
                    (15., Color32::from_rgb(29, 39, 54)),
                    (1., DIM),
                ] {
                    p.add(Shape::closed_line(path.clone(), Stroke::new(a, c)));
                }
                if self.zones {
                    for (i, &active) in self.drs.iter().enumerate() {
                        if active {
                            p.line_segment(
                                [path[i], path[(i + 1) % path.len()]],
                                Stroke::new(4_f32, MINT),
                            );
                        }
                    }
                }
                for j in 0..4 {
                    for k in 0..2 {
                        p.rect_filled(
                            Rect::from_min_size(
                                path[0] + vec2(k as f32 * 4., j as f32 * 4. - 8.),
                                Vec2::splat(4.),
                            ),
                            0,
                            if (j + k) % 2 == 0 { WHITE } else { BG },
                        );
                    }
                }
                let mut used = Vec::<Rect>::new();
                for selected in [true, false] {
                    for &(i, d, f) in &rows {
                        if (self.selected == i) != selected || f[8] == 99 {
                            continue;
                        }
                        let q = project(point(f).lerp(
                            point(f.get(16..).filter(|s| !s.is_empty()).unwrap_or(f)),
                            frac,
                        ));
                        if !clip.contains(q) {
                            continue;
                        }
                        if battles.iter().any(|&(a, b, _)| i == a || i == b) {
                            p.circle_stroke(q, 10., Stroke::new(2_f32, MINT));
                        }
                        if selected {
                            p.circle_stroke(q, 12., Stroke::new(2_f32, WHITE));
                        }
                        p.circle_filled(q, 8., BG);
                        p.circle_filled(q, 6., d.color);
                        if ui
                            .interact(
                                Rect::from_center_size(q, Vec2::splat(16.)),
                                Id::new(("car", i)),
                                Sense::click(),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked()
                        {
                            self.desk.direct = false;
                            self.selected = i;
                            self.details = true
                        }
                        if self.labels || selected {
                            for dy in [-21., 21., -42., 42., -63., 63.] {
                                let r = Rect::from_center_size(q + vec2(0., dy), vec2(38., 18.));
                                if r.top() < 98.
                                    || r.bottom() > h - 193. - extra
                                    || used.iter().any(|u| u.intersects(r))
                                {
                                    continue;
                                }
                                used.push(r);
                                p.line_segment([q, r.center()], Stroke::new(1_f32, d.color));
                                p.rect_filled(r, 4, if selected { WHITE } else { PANEL });
                                p.text(
                                    r.center(),
                                    Align2::CENTER_CENTER,
                                    &d.code,
                                    FontId::proportional(12.),
                                    if selected { BG } else { WHITE },
                                );
                                break;
                            }
                        }
                    }
                }
                let p = ui.painter().clone();
                let d = &self.drivers[self.selected];
                let f = &d.data[idx..];
                let y = h - 186. - extra;
                block(262., y, w - 276., 88. + extra, PANEL);
                block(262., y, 4., 88. + extra, d.color);
                txt(280., y + 25., &d.name, 16., WHITE);
                txt(
                    280.,
                    y + 59.,
                    &if reconstructed {
                        format!("LAP {}    /    Timing only", f[9])
                    } else {
                        format!("LAP {}    /    {} RPM", f[9], f[15] as u32 * 100)
                    },
                    13.,
                    DIM,
                );
                let car = self
                    .race
                    .and_then(|r| r.cars.iter().find(|c| c.code == d.code));
                if self.details {
                    p.line_segment(
                        [pos2(280., y + 87.), pos2(w - 32., y + 87.)],
                        Stroke::new(1_f32, Color32::from_gray(54)),
                    );
                    if let Some(c) = car {
                        txt(280., y + 109., &c.summary(f[9] as usize), 15., WHITE);
                        let current = f[9] as usize;
                        txt(280., y + 141., &c.pace(current), 14., MINT);
                        txt(w - 222., y + 141., &c.trend(current), 14., WHITE);
                        let step = (w - 314.) / self.laps as f32;
                        for n in 1..=self.laps {
                            let color = if n > current {
                                Color32::from_rgb(41, 52, 66)
                            } else {
                                match c.stint(n).1 {
                                    'S' => Color32::LIGHT_RED,
                                    'M' => Color32::YELLOW,
                                    'H' => WHITE,
                                    'I' => MINT,
                                    'W' => Color32::LIGHT_BLUE,
                                    _ => DIM,
                                }
                            };
                            let x = 280. + (n - 1) as f32 * step;
                            block(x, y + 166., step - 1., 10., color);
                            if n <= current && c.pits.contains(&n) {
                                block(x + step - 2., y + 161., 2., 20., WHITE)
                            }
                        }
                        let strip = Rect::from_min_size(pos2(280., y + 159.), vec2(w - 314., 25.));
                        let resp = ui
                            .interact(strip, Id::new("strategy"), Sense::click())
                            .on_hover_cursor(CursorIcon::PointingHand);
                        if let Some(q) = resp.hover_pos() {
                            let n = (((q.x - 280.) / step) as usize).min(self.laps - 1);
                            if resp.clicked() {
                                change_time = self.starts.get(n).map(|t| *t as f64 / 1000.)
                            }
                            resp.on_hover_text(format!("Jump to leader lap {}", n + 1));
                        }
                    } else {
                        txt(
                            280.,
                            y + 115.,
                            "Stint history unavailable for this file",
                            15.,
                            DIM,
                        )
                    }
                }
                if reconstructed {
                    if let Some(c) = car {
                        let lap = f[9] as usize;
                        txt(
                            492.,
                            y + 26.,
                            "LAP TIMING     /     Pedals and gear unavailable",
                            13.,
                            DIM,
                        );
                        txt(
                            492.,
                            y + 55.,
                            &if self.details {
                                format!(
                                    "Grid P{}      Lap {} of {}      Tyre {}",
                                    c.grid, lap, self.laps, f[10] as char
                                )
                            } else {
                                c.pace(lap)
                            },
                            15.,
                            WHITE,
                        );
                    }
                } else {
                    for (j, (label, value, on)) in [
                        ("KM/H", short(&f[6..]).to_string(), true),
                        ("GEAR", f[11].to_string(), false),
                        ("THROTTLE", format!("{}%", f[12]), f[12] > 0),
                        (
                            "BRAKE",
                            if f[13] > 0 { "ON" } else { "OFF" }.into(),
                            f[13] > 0,
                        ),
                        ("DRS", self.drs_text(f).into(), self.drs_text(f) == "OPEN"),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let x = 490. + j as f32 * (w - 510.) / 5.;
                        txt(x, y + 24., label, 12., DIM);
                        let color = if j == 3 { Color32::LIGHT_RED } else { MINT };
                        txt(x, y + 50., value, 21., if *on { color } else { WHITE });
                        if j == 2 || j == 3 {
                            let fraction = if j == 2 {
                                f[12].min(100) as f32 / 100.
                            } else if f[13] > 0 {
                                1.
                            } else {
                                0.
                            };
                            let width = (w - 510.) / 5. - 14.;
                            for k in 0..16 {
                                let step = width / 16.;
                                block(
                                    x + k as f32 * step,
                                    y + 68.,
                                    step - 1.,
                                    9.,
                                    if (k as f32) < fraction * 16. {
                                        color
                                    } else {
                                        Color32::from_rgb(48, 59, 75)
                                    },
                                );
                            }
                        }
                    }
                }
                self.desk_ui(ctx, &order, idx, &battles);
            });
        if let Some(t) = change_time {
            self.seek(t)
        }
        if let Some(r) = change {
            *self = r.open();
            ctx.request_repaint()
        }
    }
}
impl eframe::App for Replay {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.draw(ctx)
    }
}
const DEMO: &[u8] = include_bytes!("../bahrain.bird");
fn main() -> eframe::Result {
    std::thread::spawn(desk::prepare_sectors);
    let bytes = std::env::args_os()
        .nth(1)
        .map(|path| std::fs::read(path).expect("Could not read replay"));
    let mut app = Replay::load(bytes.as_deref().unwrap_or(DEMO)).expect("Invalid .bird file");
    eframe::run_native(
        "Bird's Eye | Race replay",
        eframe::NativeOptions {
            viewport: ViewportBuilder::default()
                .with_inner_size([1280., 820.])
                .with_min_inner_size([940., 660.]),
            renderer: eframe::Renderer::Wgpu,
            ..Default::default()
        },
        Box::new(move |_| {
            app.last = Instant::now();
            Ok(Box::new(app))
        }),
    )
}
#[test]
fn replay() {
    let mut a = Replay::load(DEMO).unwrap();
    assert_eq!((a.drivers.len(), a.laps), (20, 57));
    assert!(Replay::load(&DEMO[..100]).is_none());
    a.seek(a.end + 10.);
    assert!(!a.running);
    let mut order: Vec<_> = a
        .drivers
        .iter()
        .map(|d| (&d.code, d.data[d.data.len() - 8]))
        .collect();
    order.sort_by_key(|x| x.1);
    assert_eq!(
        order[..3].iter().map(|t| t.0.as_str()).collect::<Vec<_>>(),
        ["VER", "PER", "SAI"]
    );
    a.toggle();
    assert_eq!(a.t, 0.);
    assert!(a.running);
    a.toggle();
    let ctx = Context::default();
    for t in [0., 300., 1512.12, a.end, 100., -1.] {
        a.seek(t);
        let out = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 820.))),
                ..Default::default()
            },
            |ctx| a.draw(ctx),
        );
        assert!(!ctx.tessellate(out.shapes, out.pixels_per_point).is_empty());
    }
    assert_eq!(a.t, 0.)
}

#[test]
fn archive_integrity() {
    let ctx = Context::default();
    for r in RACES.iter() {
        let mut a = r.open();
        assert!(a.end > 0. && a.laps > 0);
        assert!(a
            .drivers
            .iter()
            .all(|d| d.data.len() >= 16 * (1 + (a.end * 4.) as usize)));
        a.running = false;
        a.details = true;
        for t in [0., a.end * 0.56, a.end] {
            a.seek(t);
            let result = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(940., 660.))),
                    ..Default::default()
                },
                |ctx| a.draw(ctx),
            );
            assert!(!ctx
                .tessellate(result.shapes, result.pixels_per_point)
                .is_empty())
        }
    }
    let abu = RACES
        .iter()
        .find(|r| r.year == 2021 && r.round == 22)
        .unwrap();
    assert!(abu.sc.contains(&(54, 58)));
    assert_eq!(abu.starts().last(), Some(&5417345));
    assert_eq!(
        abu.cars.iter().find(|c| c.code == "VER").unwrap().stint(55),
        (4, 'S', 2)
    );
}
