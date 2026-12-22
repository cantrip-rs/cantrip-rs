use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{2}").and(SACRIFICE_THIS).and(TAP),
                library::exile_three_cards_from_target_players_library,
                "{2}, {T}, Sacrifice this artifact: Search target player's library for three cards and exile them. Then that player shuffles.",
            )
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::JESTERS_CAP
};
