use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you gain 1 life for each card in your hand" (CR 119.3): counted as the ability resolves.
fn gain_one_life_per_card_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand = cards_in_hand(g, item.controller) as i32;
    g.gain_life(item.controller, hand);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        gain_one_life_per_card_in_hand,
        "At the beginning of your upkeep, you gain 1 life for each card in your hand.",
    )],
    // "You have no maximum hand size" (CR 402.2): a play rule of the Journal's controller alone, while it is on the battlefield.
    play_rules: &[PlayRule::MaximumHandSize(None)],
    ..oracle::VENSERS_JOURNAL
};
