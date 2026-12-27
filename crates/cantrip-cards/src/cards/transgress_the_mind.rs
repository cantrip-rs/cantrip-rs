use cantrip_api::*;
use cantrip_mechanics::{devoid, hand::exile_chosen_from_revealed_hand_of_kind, targets};
use cantrip_oracle as oracle;

/// "Target player reveals their hand. You choose a card from it with mana value 3 or greater and exile that card." The
/// reveal is the looking, so nothing is asked when no card in the hand has mana value 3 or greater. Exiled, not discarded
/// (CR 701.13).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    exile_chosen_from_revealed_hand_of_kind(g, item, player, "mana value 3 or greater", |q, c| q.mana_value(c) >= 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::PLAYER], effect),
    ..oracle::TRANSGRESS_THE_MIND
};
