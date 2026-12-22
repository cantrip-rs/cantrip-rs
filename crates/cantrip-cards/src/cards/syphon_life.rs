use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Target player loses 2 life and you gain 2 life." (CR 119.3, CR 119.4)
    spell: spell(&[targets::PLAYER], |g, item| effects::target_player_loses_life_you_gain_life(g, item, 2)),
    // "Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)"
    // (CR 702.81a)
    keywords: Keywords::of(&[Keyword::Retrace]),
    ..oracle::SYPHON_LIFE
};
