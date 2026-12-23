use cantrip_api::*;
use cantrip_mechanics::{effects, history, tokens, triggers};
use cantrip_oracle as oracle;
use super::undercity::CARD as UNDERCITY;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "Create a Treasure token. Create three of those tokens instead if you've completed a dungeon" (CR 111.10a, 309.7): the count is
/// read as the ability resolves, and the Treasures are made as one creation.
fn create_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = if history::completed_a_dungeon(g, item.controller) { 3 } else { 1 };
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, count, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        create_treasures,
        "At the beginning of your end step, if you have the initiative, create a Treasure token. Create three of those tokens instead if you've completed a dungeon.",
    )
    .condition(effects::you_have_the_initiative)],
    ..oracle::SAFANA_CALIMPORT_CUTTHROAT
};

/// The Treasure token it makes, and the Undercity dungeon that taking the initiative ventures into: the gate build
/// needs the dungeon in the card table.
pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE, &UNDERCITY];
