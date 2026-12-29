use cantrip_api::*;
use cantrip_mechanics::{chosen_type, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "Choose a creature type. You gain 2 life for each permanent you control of that type" (CR 608.2d, 119.3): the type is
/// chosen as the spell resolves, and the permanents are counted then.
fn choose_a_type_and_gain_two_for_each_permanent_of_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let chosen = chosen_type::creature_type_now(g, you, item.object)?;
    let count = permanents_with_subtype_you_control(g, you, chosen) as i32;
    g.gain_life(you, 2 * count);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], choose_a_type_and_gain_two_for_each_permanent_of_it), ..oracle::LUMINESCENT_RAIN };
