use cantrip_api::*;
use cantrip_mechanics::dredge::dredge;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Dredge 3 (If you would draw a card, you may mill three cards instead. If you do, return this card from your graveyard to
    // your hand.)" (CR 702.52a)
    replacements: &[dredge::<3>()],
    ..oracle::GREATER_MOSSDOG
};
