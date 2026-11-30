use cantrip_api::*;
use cantrip_mechanics::{dredge::dredge, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Return up to three target land cards from your graveyard to your hand." Any number from none to three is chosen as
    // it is cast (CR 601.2c), and they return together.
    spell: spell(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD.between(0, 3)], effects::return_each_target_to_hand),
    // "Dredge 3 (If you would draw a card, you may mill three cards instead. If you do, return this card from your graveyard
    // to your hand.)" (CR 702.52)
    replacements: &[dredge::<3>()],
    ..oracle::LIFE_FROM_THE_LOAM
};
