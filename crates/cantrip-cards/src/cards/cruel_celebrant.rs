use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever this creature or another creature or planeswalker you control dies" (CR 700.4, 603.10a): a permanent put into a
/// graveyard from the battlefield, looked back on as it last was there, under its controller then. "This creature" is this
/// object whatever its types (CR 700.7); any other must have been a creature or a planeswalker, and one that was both is one
/// event, so it triggers once (the rulings). Several dying at once, this one among them, trigger it once each (CR 603.2c).
fn this_or_another_creature_or_planeswalker_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield)
                && to.is(ZoneKind::Graveyard)
                && q.controller(*old) == me.controller
                && (*old == me.source || {
                    let c = q.chars(*old);
                    c.is(CardType::Creature) || c.is(CardType::Planeswalker)
                }) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_creature_or_planeswalker_you_control_dies),
        effects::each_opponent_loses_1_life_you_gain_1,
        "Whenever this creature or another creature or planeswalker you control dies, each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::CRUEL_CELEBRANT
};
