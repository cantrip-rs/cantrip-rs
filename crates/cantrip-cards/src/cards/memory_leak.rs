use cantrip_api::*;
use cantrip_mechanics::{hand, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent reveals their hand. You choose a nonland card from that player's graveyard or hand and exile it."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::exile_a_nonland_card_from_revealed_hand_or_graveyard(g, item)?;
    Ok(())
}

/// "Cycling {1}" (CR 702.29a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effect),
    abilities: &[triggers::cycling(mana("{1}"), "Cycling {1} ({1}, Discard this card: Draw a card.)")],
    ..oracle::MEMORY_LEAK
};
