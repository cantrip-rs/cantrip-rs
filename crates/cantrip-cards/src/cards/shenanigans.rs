use cantrip_api::*;
use cantrip_mechanics::{dredge::dredge, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Destroy target artifact." (CR 701.8a)
    spell: spell(&[targets::ARTIFACT], effects::destroy_first_target),
    // "Dredge 1 (If you would draw a card, you may mill one card instead. If you do, return this card from your graveyard to your
    // hand.)" (CR 702.52a)
    replacements: &[dredge::<1>()],
    ..oracle::SHENANIGANS
};
