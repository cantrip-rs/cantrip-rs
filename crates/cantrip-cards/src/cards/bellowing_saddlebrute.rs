use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "You lose 4 life unless you attacked this turn" (CR 119.3, 508.1): no intervening "if" (CR 603.4), so the ability always triggers
/// and asks whether you attacked only as it resolves.
fn lose_four_life_unless_you_attacked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if history::creatures_attacked_with(g, item.controller) > 0 {
        return Ok(());
    }
    effects::you_lose_life::<4>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        lose_four_life_unless_you_attacked,
        "Raid \u{2014} When this creature enters, you lose 4 life unless you attacked this turn.",
    )],
    ..oracle::BELLOWING_SADDLEBRUTE
};
