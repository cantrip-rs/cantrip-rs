use cantrip_api::*;
use cantrip_mechanics::{chosen_type, effects};
use cantrip_oracle as oracle;

/// "Creatures of the creature type of your choice get +0/+4 until end of turn" (CR 608.2d, 611.2c): the type is chosen as the
/// spell resolves, then the creatures of that type on the battlefield, whoever controls them, none that enter later.
fn creatures_of_chosen_type_get_plus_zero_plus_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = chosen_type::creature_type_now(g, item.controller, item.object)?;
    effects::pump_creatures_where(g, item.object, |q, id| q.chars(id).has_subtype(chosen), 0, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], creatures_of_chosen_type_get_plus_zero_plus_four),
    ..oracle::DEFENSIVE_MANEUVERS
};
