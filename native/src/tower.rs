use super::*;

const DURATION: f64 = 0.46;
#[derive(Clone)]
struct Motion {
    from: f32,
    target: usize,
    since: f64,
    gain: isize,
}
#[derive(Default)]
pub struct Tower {
    motion: Vec<Motion>,
    pub instant: bool,
}
#[derive(Debug)]
struct Row {
    driver: usize,
    rank: usize,
    slot: f32,
    lift: f32,
    gain: isize,
}
impl Motion {
    fn sample(&self, now: f64) -> (f32, f32) {
        let t = ((now - self.since) / DURATION).clamp(0., 1.) as f32;
        let ease = t * t * (3. - 2. * t);
        let lift = if t >= 1. || self.gain == 0 {
            0.
        } else {
            (t * std::f32::consts::PI).sin()
        };
        (self.from + (self.target as f32 - self.from) * ease, lift)
    }
}
impl Tower {
    pub fn reset(&mut self) {
        self.motion.clear()
    }
    fn layout(&mut self, order: &[usize], now: f64) -> Vec<Row> {
        if self.motion.len() != order.len() || self.instant {
            self.motion = vec![
                Motion {
                    from: 0.,
                    target: 0,
                    since: now,
                    gain: 0
                };
                order.len()
            ];
            for (rank, &driver) in order.iter().enumerate() {
                self.motion[driver].target = rank;
                self.motion[driver].from = rank as f32;
            }
        }
        let mut rows = Vec::with_capacity(order.len());
        for (rank, &driver) in order.iter().enumerate() {
            let m = &mut self.motion[driver];
            if m.target != rank {
                *m = Motion {
                    from: m.sample(now).0,
                    target: rank,
                    since: now,
                    gain: m.target as isize - rank as isize,
                };
            }
            let (slot, lift) = m.sample(now);
            let gain = if now - m.since < 1.25 { m.gain } else { 0 };
            rows.push(Row {
                driver,
                rank,
                slot,
                lift,
                gain,
            });
        }
        // Paint the advancing car above the rows it crosses.
        rows.sort_by_key(|r| (r.lift > 0., r.gain));
        rows
    }
    pub fn draw(
        &mut self,
        ui: &mut Ui,
        h: f32,
        order: &[usize],
        drivers: &[Driver],
        idx: usize,
        battles: &[(usize, usize, f32)],
        selected: usize,
        recorded: bool,
    ) -> Option<usize> {
        let p = ui.painter().clone();
        let now = ui.input(|i| i.time);
        let rows = self.layout(order, now);
        let rh = (h - 208.) / rows.len() as f32;
        let mut click = None;
        let header = |x, s| {
            p.text(
                pos2(x, 84.),
                Align2::LEFT_CENTER,
                s,
                FontId::proportional(11.),
                DIM,
            );
        };
        p.rect_filled(
            Rect::from_min_size(pos2(14., 64.), vec2(234., h - 162.)),
            6,
            PANEL,
        );
        header(23., "POS");
        header(60., "DRIVER");
        header(109., "GAP");
        header(165., "STATUS");
        header(214., "TYRE");
        for row in rows {
            let i = row.driver;
            let d = &drivers[i];
            let f = &d.data[idx..];
            let fighting = battles.iter().any(|&(a, b, _)| a == i || b == i);
            let x = 19. + row.lift * if row.gain > 0 { 10. } else { 4. };
            let y = 104. + rh * row.slot;
            let rect = Rect::from_min_size(pos2(x, y), vec2(224., rh - 1.));
            let resp = ui
                .interact(rect, Id::new(("row", i)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if resp.clicked() {
                click = Some(i)
            }
            if row.gain != 0 {
                ui.ctx().request_repaint();
            }
            if row.lift > 0. {
                p.rect_filled(
                    rect.translate(vec2(0., row.lift * 4.)).expand(1.),
                    4,
                    Color32::from_black_alpha(160),
                );
            }
            let emphasis = selected == i || resp.hovered() || row.lift > 0.;
            let bg = match (fighting, emphasis) {
                (true, true) => Color32::from_rgb(155, 29, 48),
                (true, false) => Color32::from_rgb(103, 20, 36),
                (false, true) => Color32::from_rgb(43, 61, 82),
                _ => PANEL,
            };
            p.rect_filled(rect, 4, bg);
            if selected == i || row.lift > 0. {
                p.rect_stroke(
                    rect,
                    4,
                    Stroke::new(1_f32, if selected == i { MINT } else { WHITE }),
                    StrokeKind::Inside,
                );
            }
            let cy = rect.center().y;
            let size = (rh * 0.64).min(15.);
            let text = |dx, s: &str, z, c| {
                p.text(
                    pos2(x + dx, cy),
                    Align2::LEFT_CENTER,
                    s,
                    FontId::proportional(z),
                    c,
                );
            };
            text(5., &format!("{:02}", row.rank + 1), size, WHITE);
            if row.gain != 0 {
                let dy = if row.gain > 0 { -4. } else { 4. };
                p.add(Shape::convex_polygon(
                    vec![
                        pos2(x + 28., cy + dy),
                        pos2(x + 24., cy - dy),
                        pos2(x + 32., cy - dy),
                    ],
                    if row.gain > 0 { MINT } else { Color32::GOLD },
                    Stroke::NONE,
                ));
            }
            p.rect_filled(
                Rect::from_center_size(pos2(x + 36., cy), vec2(3., size)),
                1,
                d.color,
            );
            text(42., &d.code, size, WHITE);
            let gap = short(&f[4..]) / 10.;
            let value = if f[8] == 99 {
                "OUT".into()
            } else if row.rank == 0 {
                "Leader".into()
            } else if !recorded && f[9] == 1 {
                "—".into()
            } else if gap < 0. {
                "Lapped".into()
            } else {
                format!("+{gap:.1}")
            };
            text(
                86.,
                &value,
                size.min(12.),
                if fighting { WHITE } else { DIM },
            );
            if fighting {
                let badge =
                    Rect::from_center_size(pos2(x + 167., cy), vec2(60., 17_f32.min(rh - 3.)));
                p.rect_filled(badge, 3, Color32::from_rgb(198, 21, 45));
                p.text(
                    badge.center(),
                    Align2::CENTER_CENTER,
                    "BATTLING",
                    FontId::proportional(10.5),
                    Color32::WHITE,
                );
            }
            let tyre = f[10] as char;
            text(
                205.,
                &tyre.to_string(),
                size,
                match tyre {
                    'S' => Color32::LIGHT_RED,
                    'M' => Color32::YELLOW,
                    'I' => MINT,
                    'W' => Color32::LIGHT_BLUE,
                    _ => WHITE,
                },
            );
        }
        click
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lift_cross_retarget_and_settle() {
        let mut t = Tower::default();
        t.layout(&[0, 1, 2], 0.);
        t.layout(&[1, 0, 2], 1.);
        let mid = t.layout(&[1, 0, 2], 1.23);
        assert_eq!(mid.last().unwrap().driver, 1);
        assert!(mid[2].lift > 0.99 && (mid[2].slot - 0.5).abs() < 0.001);
        assert_eq!(mid[1].gain, -1);
        let interrupted = t.layout(&[0, 2, 1], 1.23);
        assert!((interrupted.iter().find(|r| r.driver == 1).unwrap().slot - 0.5).abs() < 0.001);
        for row in t.layout(&[0, 2, 1], 3.) {
            assert_eq!(row.slot, row.rank as f32);
            assert_eq!(row.gain, 0);
        }
        t.reset();
        assert!(t.layout(&[2, 1, 0], 4.).iter().all(|r| r.gain == 0));
        t.instant = true;
        assert!(t.layout(&[1, 2, 0], 5.).iter().all(|r| r.gain == 0));
    }
    #[test]
    fn bahrain_swap_and_battle() {
        let a = Replay::load(DEMO).unwrap();
        let order = |k: usize| {
            let mut ids: Vec<_> = (0..a.drivers.len()).collect();
            ids.sort_by_key(|&i| a.drivers[i].data[k * 16 + 8]);
            ids
        };
        assert_eq!(a.drivers[order(137)[6]].code, "PIA");
        assert_eq!(a.drivers[order(138)[6]].code, "NOR");
        let ids = order(240);
        let pairs = desk::pairs(&a, &ids, 240 * 16);
        assert!(pairs.contains(&(ids[0], ids[1], 0.9)));
        assert!(pairs.contains(&(ids[1], ids[2], 0.9)));
    }
}

#[test]
fn rendered_badges_match_unique_battling_drivers() {
    let mut a = Replay::load(DEMO).unwrap();
    a.running = false;
    let ctx = Context::default();
    for second in [60, 0] {
        a.seek(second as f64);
        let idx = second * 64;
        let mut order: Vec<_> = (0..a.drivers.len()).collect();
        order.sort_by_key(|&i| a.drivers[i].data[idx + 8]);
        let pairs = desk::pairs(&a, &order, idx);
        let expected = order
            .iter()
            .filter(|&&i| pairs.iter().any(|&(x, y, _)| x == i || y == i))
            .count();
        if second == 60 {
            assert!(expected >= 3)
        } else {
            assert_eq!(expected, 0)
        }
        for size in [vec2(940., 660.), vec2(1280., 820.)] {
            let out = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ctx| a.draw(ctx),
            );
            let badges = out
                .shapes
                .iter()
                .filter(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text()=="BATTLING"))
                .count();
            let reds=out.shapes.iter().filter(|s|matches!(&s.shape, Shape::Rect(r) if r.fill==Color32::from_rgb(103,20,36)||r.fill==Color32::from_rgb(155,29,48))).count();
            assert_eq!((badges, reds), (expected, expected));
        }
    }
}
