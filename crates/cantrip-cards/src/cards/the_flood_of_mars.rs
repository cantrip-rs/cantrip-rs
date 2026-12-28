use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Another target creature or land" (CR 115.1): a creature or land on the battlefield other than the Flood of Mars.
fn another_creature_or_land(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_or_land_filter(q, asker, t) && t != Target::Object(asker.source)
}

/// "Put a flood counter on another target creature or land. If it's a creature, it becomes a copy of this creature. If it's a
/// land, it becomes an Island in addition to its other types" (CR 122.1, 707.2, 613.1d, 611.2c): the counter first, then the
/// change, with no duration, so it stays after the turn (CR 611.2a). A creature that is also a land becomes the copy, which is
/// not a land, so it gets no Island (the printed order, judged as each instruction comes). Nothing if the target is gone (CR 608.2b).
fn put_flood_and_change(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(other) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(other, CounterKind::Flood, 1);
    if g.chars(other).is(CardType::Creature) {
        let values = g.copiable_values(item.object);
        copy::become_copies(g, item.object, &[other], values, values, Duration::Indefinite);
    }
    if g.chars(other).is(CardType::Land) {
        let island = g.words(item.object).subtype(Subtype::Island);
        g.add_effect(item.object, other, EffectKind::AddSubtype(island), Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        put_flood_and_change,
        "Water Always Wins \u{2014} Whenever this creature attacks, put a flood counter on another target creature or land. If it's a creature, it becomes a copy of this creature. If it's a land, it becomes an Island in addition to its other types.",
    )
    .targets(&[target(another_creature_or_land)])],
    ..oracle::THE_FLOOD_OF_MARS
};
