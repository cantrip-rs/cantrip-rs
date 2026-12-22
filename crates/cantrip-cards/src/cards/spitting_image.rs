use cantrip_api::*;
use cantrip_mechanics::{copy::create_token_copy_of_target, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Create a token that's a copy of target creature." (CR 707.2)
    spell: spell(&[targets::CREATURE], create_token_copy_of_target),
    // "Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)"
    // (CR 702.81a)
    keywords: Keywords::of(&[Keyword::Retrace]),
    ..oracle::SPITTING_IMAGE
};
