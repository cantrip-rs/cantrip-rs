use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Your commander costs {1} less to cast for each time it's been cast from the command zone this game" (CR 601.2f, 903.8): a commander
/// this enchantment's controller owns, whoever casts it and from whichever zone (the 2018-07-13 and 2018-12-07 rulings), by the casts of
/// that commander before this one. The tax is an additional cost, so the generic reduction takes from it too.
fn your_commander_costs_less(q: &dyn Query, source: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    let obj = q.obj(spell);
    match obj.commander_id.filter(|_| obj.owner == q.controller(source)) {
        Some(identity) => CostDelta::less(q.history().commander_casts_from_command_zone(q.state(), identity)),
        None => CostDelta::NONE,
    }
}

/// "Whenever your commander is put into the command zone from anywhere" (CR 603.6, 903.9): a commander you own arriving there.
fn your_commander_is_put_into_the_command_zone(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Command) && q.obj(*new).commander && q.obj(*new).owner == me.controller => {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[your_commander_costs_less],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, your_commander_is_put_into_the_command_zone),
        |g, item| effects::draw(g, item, 1),
        "Whenever your commander is put into the command zone from anywhere, draw a card.",
    )],
    ..oracle::MYTH_UNBOUND
};
