use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::first_target_player_draws::<1>),
    // "Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)"
    // (CR 702.81a)
    keywords: Keywords::of(&[Keyword::Retrace]),
    ..oracle::OONAS_GRACE
};
