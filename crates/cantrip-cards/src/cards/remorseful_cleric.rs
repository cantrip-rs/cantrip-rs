use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(SACRIFICE_THIS, effects::exile_first_target_players_graveyard, "Sacrifice this creature: Exile target player's graveyard.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::REMORSEFUL_CLERIC
};
