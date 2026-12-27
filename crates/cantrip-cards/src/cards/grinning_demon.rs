use cantrip_api::*;
use cantrip_mechanics::{morph, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you lose 2 life" (CR 503.1a): the controller of the trigger loses 2 life as it resolves.
/// Morph {2}{B}{B} (CR 702.37a).
fn you_lose_two_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{B}{B}")), "Morph {2}{B}{B}")],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        you_lose_two_life,
        "At the beginning of your upkeep, you lose 2 life.",
    )],
    ..oracle::GRINNING_DEMON
};
