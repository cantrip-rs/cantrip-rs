use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::exile_first_target, "{T}: Exile target creature card from a graveyard.")
            .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::THRABEN_HERETIC
};
