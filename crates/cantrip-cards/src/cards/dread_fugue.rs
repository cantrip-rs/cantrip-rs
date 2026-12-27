use cantrip_api::*;
use cantrip_mechanics::{cleave, hand, targets};
use cantrip_oracle as oracle;

/// The card the spell takes when the bracketed words are there: "a nonland card [with mana value 2 or less]".
fn nonland_of_mana_value_two_or_less(q: &dyn Query, c: ObjectId) -> bool {
    !q.chars(c).is(CardType::Land) && q.mana_value(c) <= 2
}

/// "Target player reveals their hand. You choose a nonland card from it [with mana value 2 or less]. That player discards that card."
/// (CR 701.9a): cast for its cleave cost, any nonland card may be chosen (CR 702.148a).
fn target_player_discards_a_nonland_you_choose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    if cleave::cleaved(g, item.object) {
        hand::discard_chosen_nonland_from_revealed_hand(g, item, player)?;
    } else {
        hand::discard_chosen_from_revealed_hand(g, item, player, Purpose::TakeFromHand, nonland_of_mana_value_two_or_less)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_discards_a_nonland_you_choose),
    ways: &[cleave::way(mana("{2}{B}"), "Cleave {2}{B}")],
    ..oracle::DREAD_FUGUE
};
