use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}").and(TAP).and(discard_cards(1)), effects::target_player_gains::<3>, "{W}, {T}, Discard a card: Target player gains 3 life.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::TONIC_PEDDLER
};
