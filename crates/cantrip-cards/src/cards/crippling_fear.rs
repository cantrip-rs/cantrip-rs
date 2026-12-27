use cantrip_api::*;
use cantrip_mechanics::{chosen_type, effects};
use cantrip_oracle as oracle;

/// "Choose a creature type. Creatures that aren't of the chosen type get -3/-3 until end of turn." (CR 608.2d, 611.2c): the type
/// is chosen as the spell resolves; which creatures are affected is fixed then, whoever controls them.
fn frighten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = chosen_type::creature_type_now(g, item.controller, item.object)?;
    effects::pump_creatures_where(g, item.object, |g, id| !g.chars(id).has_subtype(chosen), -3, -3);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], frighten), ..oracle::CRIPPLING_FEAR };
