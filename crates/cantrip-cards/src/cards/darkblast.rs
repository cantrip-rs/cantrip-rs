use cantrip_api::*;
use cantrip_mechanics::{dredge::dredge, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Target creature gets -1/-1 until end of turn." (CR 611.2a)
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<-1, -1>),
    // "Dredge 3 (If you would draw a card, you may mill three cards instead. If you do, return this card from your graveyard to
    // your hand.)" (CR 702.52)
    replacements: &[dredge::<3>()],
    ..oracle::DARKBLAST
};
