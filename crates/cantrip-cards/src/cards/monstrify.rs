use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Target creature gets +4/+4 until end of turn." (CR 611.2a)
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<4, 4>),
    // "Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)"
    // (CR 702.81a)
    keywords: Keywords::of(&[Keyword::Retrace]),
    ..oracle::MONSTRIFY
};
