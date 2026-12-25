use cantrip_api::*;
use cantrip_mechanics::{effects, hand::exile_chosen_nonland_from_revealed_hand, targets, triggers::{THIS_ENTERS, THIS_LEAVES}};
use cantrip_oracle as oracle;

/// "When this creature enters, target opponent reveals their hand. You choose a nonland card from it and exile that card."
/// (CR 701.20a, 701.13a, 608.2b): a target that is no longer legal does nothing.
fn reveal_hand_and_exile_nonland(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(opponent) = targets::player(g, item, 0) {
        exile_chosen_nonland_from_revealed_hand(g, item, opponent)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, reveal_hand_and_exile_nonland, "When this creature enters, target opponent reveals their hand. You choose a nonland card from it and exile that card.")
            .targets(&[targets::OPPONENT]),
        // "When this creature leaves the battlefield, target opponent draws a card." (CR 121.1, 603.10a)
        triggered(THIS_LEAVES, |g, item| Ok(effects::target_player_draws(g, item, 0, 1)), "When this creature leaves the battlefield, target opponent draws a card.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::THOUGHT_KNOT_SEER
};
