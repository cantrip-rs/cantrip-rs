use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{B}, {T}, Discard a card: Each player loses 2 life." (CR 119.3): the discard is part of the cost (CR 118.1), then every player
    // loses 2 life together.
    abilities: &[ability(cost("{B}, {T}").and(discard_cards(1)), effects::each_player_loses_life::<2>, "{B}, {T}, Discard a card: Each player loses 2 life.")],
    ..oracle::SKIRSDAG_SUPPLICANT
};
