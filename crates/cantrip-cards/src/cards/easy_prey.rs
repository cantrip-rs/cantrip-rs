use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Destroy target creature with mana value 2 or less." (CR 701.8a): the target is chosen only among creatures whose mana value is
/// at most 2 (CR 115.1, 601.2c). Cycling {2} (CR 702.29a): the card is discarded from hand to draw a card.
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::creature_with_mana_value_at_most::<2>)], effects::destroy_first_target),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::EASY_PREY
};
