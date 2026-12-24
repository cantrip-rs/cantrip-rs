use cantrip_api::*;
use cantrip_mechanics::{adapt, convert, living_metal::LIVING_METAL, more_than_meets_the_eye, targets};
use cantrip_oracle as oracle;

/// "Target player adds that much {C}. This mana can't be spent to cast nonartifact spells. Convert Jetfire" (CR 106.4, 106.6): it has
/// a target, so it is no mana ability (CR 605.1a) and uses the stack.
fn add_mana_and_convert(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.add_restricted_mana(player, Mana::C, item.x, ManaRestriction::NotNonartifactSpells);
    convert::convert_self(g, item)
}

fn convert_then_adapt(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    convert::convert_self(g, item)?;
    adapt::adapt(g, item.object, 3);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    statics: &[LIVING_METAL],
    abilities: &[ability(
        cost("{U}{U}{U}"),
        convert_then_adapt,
        "{U}{U}{U}: Convert Jetfire, then adapt 3. (If it has no +1/+1 counters on it, put three +1/+1 counters on it.)",
    )],
    ..oracle::JETFIRE_AIR_GUARDIAN
};

pub static CARD: CardDef = CardDef {
    ways: &[more_than_meets_the_eye::way(mana("{3}{U}"), "More Than Meets the Eye {3}{U} (You may cast this card converted for {3}{U}.)")],
    abilities: &[ability(
        remove_one_or_more_kind_counters_among(CounterKind::PlusOne, targets::filters::artifact),
        add_mana_and_convert,
        "Remove one or more +1/+1 counters from among artifacts you control: Target player adds that much {C}. This mana can't be spent to cast nonartifact spells. Convert Jetfire.",
    )
    .targets(&[targets::PLAYER])],
    back: Some(&BACK),
    ..oracle::JETFIRE_INGENIOUS_SCIENTIST
};
