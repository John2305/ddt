use crate::*;
impl Game {
    pub(crate) fn drop_box(&mut self) {
        let keys = self.r().boxes.keys().cloned().collect::<Vec<_>>();
        let h = self.r().box_size / 2.;
        for _ in 0..self.ground.width {
            let x = h + self.rand() * (self.ground.span() - 2. * h);
            let floor = self
                .ground
                .surface(x, self.ground.top(), h * 2.)
                .unwrap_or(0.)
                + h;
            let y = if self.pick(2) == 0 {
                floor
            } else {
                floor + self.rand() * (self.ground.top() - h - floor)
            };
            let b = Pickup {
                rotating: true,
                x,
                y,
                kind: keys[self.pick(keys.len())].clone(),
            };
            if self.ground.free(b.rect(self.r()))
                && !self
                    .units
                    .iter()
                    .any(|u| u.rect().overlaps(b.rect(self.r())))
                && !self
                    .boxes
                    .iter()
                    .any(|v| v.rect(self.r()).overlaps(b.rect(self.r())))
            {
                self.place_box(b);
                break;
            }
        }
    }
    pub(crate) fn take_box(&mut self, b: usize, contact: Option<usize>) {
        if !self.boxes[b].rotating {
            if contact.is_none_or(|i| self.units[i].alive()) {
                self.reveal(b, contact, "shot")
            }
            return;
        }
        let item = self.boxes.remove(b);
        let Some(i) = (0..self.seats)
            .filter(|&i| self.units[i].alive() && self.units[i].team == self.actor().team)
            .min_by_key(|&i| {
                if i == self.current {
                    0
                } else {
                    self.units[i].hp
                }
            })
        else {
            self.emit(
                "box_lost",
                Some(self.current),
                None,
                [item.x, item.y],
                json!({"item":item.kind}),
            );
            return;
        };
        self.expedition_bite(i);
        if !self.units[i].alive() {
            return;
        }
        let value = self.r().boxes[&item.kind];
        let u = &mut self.units[i];
        match item.kind.as_str() {
            "heal" => self.heal(i, value as i32),
            "plane" => u.plane_left += value as i32,
            "damage" => u.bonus += value,
            "stamina" => u.extra += value,
            "shield" => u.shield += value as i32,
            _ => (),
        }
        self.emit(
            "pickup",
            Some(self.current),
            Some(i),
            [item.x, item.y],
            json!({"item":item.kind,"seat":i}),
        );
    }

    pub(crate) fn place_box(&mut self, b: Pickup) {
        self.emit(
            "box",
            None,
            None,
            [b.x, b.y],
            json!({"item":b.kind,"rotating":b.rotating}),
        );
        self.boxes.push(b)
    }

    // No inactive monster in the world, so the order, targets and progress
    // cannot give away an ambush before the cross stops being a box.
    pub(crate) fn hide_box(&mut self, x: f64) {
        let size = self.r().box_size;
        let y = self
            .ground
            .surface(x, self.ground.top(), size)
            .unwrap_or(0.)
            + size * 0.5;
        self.place_box(Pickup {
            x,
            y,
            kind: "heal".into(),
            rotating: false,
        })
    }
    pub(crate) fn reveal_last(&mut self) {
        while let Some(b) = self.boxes.iter().position(|b| !b.rotating) {
            self.reveal(b, None, "last")
        }
    }
    pub(crate) fn pass_mimic(&mut self, i: usize, p: Point, q: Point) {
        if i >= self.seats || !self.units[i].alive() {
            return;
        }
        if let Some(b) = self.boxes.iter().position(|b| {
            !b.rotating && b.x >= p[0].min(q[0]) && b.x <= p[0].max(q[0]) && q[1] >= b.y
        }) {
            self.reveal(b, Some(i), "plane");
        }
    }
    fn reveal(&mut self, b: usize, contact: Option<usize>, reason: &str) {
        let hidden = self.boxes.remove(b);
        let reason = if contact.is_some() && reason == "shot" {
            "contact"
        } else {
            reason
        };
        self.spawn("mimic", hidden.x, String::new());
        let j = self.units.len() - 1;
        self.emit(
            "reveal",
            Some(j),
            contact,
            [hidden.x, hidden.y],
            json!({"reason":reason,"spec":self.data.monsters["mimic"]}),
        );
        self.mark(&format!("reveal_{reason}"));
        if let Some(seat) = contact {
            self.trigger(j, Phase::Contact(seat))
        }
    }
    pub(crate) fn touch(&mut self) {
        let rect = self.actor().rect();
        for b in (0..self.boxes.len()).rev() {
            if self.boxes[b].rect(self.r()).overlaps(rect) {
                self.take_box(b, Some(self.current))
            }
        }
    }
    pub(crate) fn touch_mimic(&mut self, i: usize) {
        if i < self.seats
            && self.units[i].alive()
            && let Some(b) = self
                .boxes
                .iter()
                .position(|v| !v.rotating && v.rect(self.r()).overlaps(self.units[i].rect()))
        {
            self.reveal(b, Some(i), "contact")
        }
    }
}
