use cantrip_api::*;
use cantrip_mechanics::{copy, flashback, lands, targets};
use cantrip_oracle as oracle;

/// "Except it's a 1/1 green Frog" (CR 707.9b, 707.9d): green instead of its colors and a Frog instead of its creature types.
fn copy_as_a_frog(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let values = copy::copy_except_its_a(g, item.object, creature, Subtype::Frog, ColorSet::of(Color::Green), 1, 1);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::creature_not_of_subtype::<{ lands::sub(Subtype::Frog) }>)], copy_as_a_frog),
    ways: &[flashback::way(cost("{3}{G}{U}"), "Flashback {3}{G}{U}")],
    ..oracle::CROAKING_COUNTERPART
};
