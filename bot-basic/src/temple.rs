use super::{tactics::Board, *};

pub(super) fn decide(b: &Board<'_>) -> Option<Action> {
    if let Some(cart) = b.find("cart") {
        return Some(escort(b, cart));
    }
    if let Some(tree) = b.find("sprout") {
        return Some(nursery(b, tree));
    }
    if let Some(drake) = b.find("drake") {
        return Some(dragon(b, drake));
    }
    if b.find("elder").is_some() || b.find("younger").is_some() {
        return Some(brothers(b));
    }
    None
}

fn escort(b: &Board<'_>, cart: &Unit) -> Action {
    let priority = if b.knows("escort") { cart.x } else { b.me.x };
    let enemy =
        b.t.monsters
            .iter()
            .filter(|u| u.role == "monster")
            .min_by(|a, c| (a.x - priority).abs().total_cmp(&(c.x - priority).abs()));
    if b.knows("escort") && cart.hp_max - cart.hp >= b.r.heal as i32 && b.round() > 1 {
        return b.hit(cart, &["heal", "double"]);
    }
    if let Some(u) = enemy {
        b.hit(u, &["damage", "double"])
    } else if b.knows("escort") {
        b.hit(cart, &["heal", "double"])
    } else {
        Action::Skip
    }
}

fn nursery(b: &Board<'_>, tree: &Unit) -> Action {
    // The first healer can usually exhaust the allowance with two shells.
    if !b.knows("grow") || tree.status("heal_left") > 0 {
        return b.hit(tree, &["heal", "double"]);
    }
    let threat = b
        .t
        .monsters
        .iter()
        .filter(|u| u.role == "monster")
        .min_by(|a, c| {
            let score = |u: &Unit| (u.x - tree.x).abs() + if u.kind == "beetle" { 3. } else { 0. };
            score(a).total_cmp(&score(c))
        });
    if let Some(u) = threat {
        b.hit(u, &["damage", "double"])
    } else {
        Action::Skip
    }
}

fn brothers(b: &Board<'_>) -> Action {
    let targets = b.t.monsters.iter().filter(|u| u.role == "monster");
    // Leave both within range of a finishing volley before the first knockout.
    let u = if b.knows("together") {
        targets.max_by_key(|u| u.hp)
    } else {
        targets.min_by_key(|u| u.hp)
    }
    .unwrap();
    if u.next_move != "revive"
        && let Some(lock) = b.find("totem_lock")
    {
        return b.hit(lock, &["damage"]);
    }
    b.hit(u, &["damage", "double"])
}

fn dragon(b: &Board<'_>, drake: &Unit) -> Action {
    if drake.next_move == "breathe" && b.knows("cover") && !drake.shadows.is_empty() {
        // A teammate beyond both springs cannot be covered. Protect those behind one.
        let last =
            b.t.monsters
                .iter()
                .filter(|u| u.kind == "spring")
                .map(|u| u.x)
                .max_by(f64::total_cmp)
                .unwrap_or_default();
        let right = drake
            .shadows
            .iter()
            .map(|p| p[0])
            .filter(|x| *x < last)
            .max_by(f64::total_cmp)
            .unwrap_or(last);
        if let Some(spring) =
            b.t.monsters
                .iter()
                .filter(|u| u.kind == "spring" && u.x > right)
                .min_by(|a, c| a.x.total_cmp(&c.x))
        {
            return b.hit(spring, &["ice"]);
        }
    }
    // Return to distinct lanes before the next gust. Stacking prone
    // shooters at the same position would bury the whole team.
    let below =
        b.t.monsters
            .iter()
            .any(|u| u.kind == "spring" && u.y - b.me.y > b.me.height);
    if below
        && b.t.step == 0
        && b.me.plane_left > 0
        && b.me.plane_wait == 0
        && drake.next_move != "breathe"
    {
        return Action::Plane {
            facing: Facing::Right,
            angle: 75,
            power: 36,
        };
    }
    let anchor =
        b.t.monsters
            .iter()
            .filter(|u| u.kind == "spring")
            .map(|u| u.x)
            .min_by(f64::total_cmp)
            .unwrap_or(b.ground.span() * 0.4);
    let home = anchor + [1., -1., 2.25][b.t.you];
    let crowded =
        b.t.actors
            .iter()
            .any(|u| u.alive() && u.id != b.me.id && (u.x - b.me.x).abs() < b.me.width * 0.75);
    // Alone, a volley can take longer than the whole panting window.
    // Recover ground before the gust is already next in the queue.
    if (drake.next_move == "gust" || (b.t.actors.len() == 1 && b.me.x < anchor - 2.))
        && b.me.x < home - b.r.cell
        && let Some(a) = b.walk(home - b.me.x)
    {
        return a;
    }
    if crowded && let Some(a) = b.walk((home - b.me.x).signum() * b.me.width) {
        return a;
    }
    let overhead = b.knows("lob") && drake.status("panting") == 0;
    let tools: &[&str] = if drake.status("panting") > 0 || b.t.actors.len() == 1 {
        &["damage", "double"]
    } else {
        &["damage"]
    };
    b.shoot(drake, tools, overhead)
}
