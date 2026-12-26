use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Attacking creatures get +2/+0 until end of turn." (CR 611.2a, 611.2c): every attacking creature, the opponent's included,
/// and only those attacking when it resolves (CR 508.1). Cycling {2} (CR 702.29a): the card is discarded from hand to draw a card.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::attacking_creatures_get_until_end_of_turn::<2, 0>),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::PURSUE_GLORY
};
