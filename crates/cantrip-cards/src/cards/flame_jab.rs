use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Flame Jab deals 1 damage to any target." (CR 120.3)
    spell: spell(&[targets::ANY], effects::damage_first_target::<1>),
    // "Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)"
    // (CR 702.81a)
    keywords: Keywords::of(&[Keyword::Retrace]),
    ..oracle::FLAME_JAB
};
