use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Vigilance",
    ],
    abilities: &[
        ability(TAP.and(SACRIFICE_THIS), effects::exile_first_target_players_graveyard, "{T}, Sacrifice this creature: Exile target player's graveyard.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::TORMODS_CRYPTKEEPER
};
