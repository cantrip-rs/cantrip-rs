use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}").and(TAP), effects::exile_first_target, "{3}, {T}: Exile target card from a graveyard.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD]),
        ability(cost("{1}").and(SACRIFICE_THIS), effects::exile_first_target, "{1}, Sacrifice this artifact: Exile target card from a graveyard.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::STEAMCLAW
};
