use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, create a Treasure token for each creature that died this turn" (CR 111.1, 700.4): counted
/// as the ability resolves, every creature that died this turn whoever controlled it.
fn treasure_for_each_creature_died_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let died = history::creatures_died_this_turn(g, None) as u32;
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, died, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        treasure_for_each_creature_died_this_turn,
        "At the beginning of your end step, create a Treasure token for each creature that died this turn.",
    )],
    ..oracle::MAHADI_EMPORIUM_MASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
