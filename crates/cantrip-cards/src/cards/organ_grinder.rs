use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{T}, Exile three cards from your graveyard: Target player loses 3 life." (CR 119.3): the exiled cards are part of the cost
    // (CR 602.2b); the cost can't be paid without three cards in the graveyard (CR 118.3).
    abilities: &[ability(TAP.and(exile_from_graveyard(3)), effects::target_player_loses_life::<3>, "{T}, Exile three cards from your graveyard: Target player loses 3 life.")
        .targets(&[targets::PLAYER])],
    ..oracle::ORGAN_GRINDER
};
