use cantrip_api::*;
use cantrip_mechanics::{history, triggers};
use cantrip_oracle as oracle;

/// "Create a tapped token that's a copy of this creature" (CR 707.2, 110.5b, 608.2h): as it is, or as it last was. Tapped is no part of
/// what a copy of the token would copy.
fn create_a_tapped_copy_of_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let values = g.copiable_values(item.object);
    g.create_token_copies_tapped(values, item.controller, 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        create_a_tapped_copy_of_it,
        "At the beginning of your end step, if a creature died this turn, create a tapped token that's a copy of this creature.",
    )
    .condition(history::a_creature_died_this_turn)],
    ..oracle::COMPY_SWARM
};
